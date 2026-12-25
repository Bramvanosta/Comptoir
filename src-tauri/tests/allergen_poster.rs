//! The poster of the allergens of a recipe (CPT-26.10) on the example data on SQLite, at noon on
//! 30 November 2026 at the venue, read back with a reader of PDF: its text (AC2, AC3), its colours,
//! its bytes and its page, its blocks placed from the top inside its margins (AC4); held as a
//! document, printed on the fake printers with its copies and saved under the name proposed
//! (AC5). No test reaches a printer of the system. Every recipe, article and figure is an example
//! of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use comptoir_journal::testing::IdsInOrder;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{
    DrawnPage, InvoicePages, change_article_inner, print_document_inner, save_document_inner,
    write_allergen_poster_inner,
};
use comptoir_lib::contract::{DocumentSaved, PrintColour};
use comptoir_lib::export::{ExportDialogs, ExportSaid, SavedFile};
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::printing::testing::FakePrinters;
use comptoir_lib::printing::{WrittenDocument, WrittenDocuments};
use labelling_support::{ExampleOnSqlite, article_of_the_set, recipe_of_the_set};
use lopdf::{Document, Encoding, Object};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tempfile::TempDir;

const TARTELETTE: &str = "Tartelette citron meringu\u{E9}e";
const COOKIE: &str = "Cookie chocolat";

/// The eleven allergens the tartelette does not contain, as the screens name them.
const NOT_IN_THE_TARTELETTE: [&str; 11] = [
    "Crustac\u{E9}s",
    "Poissons",
    "Arachides",
    "Soja",
    "Fruits \u{E0} coque",
    "C\u{E9}leri",
    "Moutarde",
    "S\u{E9}same",
    "Sulfites",
    "Lupin",
    "Mollusques",
];

fn arguments<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("the arguments are unreadable: {e}"))
}

/// A text as a test compares it: every space, the narrow ones among them, as one space.
fn normalized(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{A0}' || c == '\u{202F}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The poster of a recipe of the set, written.
async fn poster_of(on: &ExampleOnSqlite, recipe: &str, colour: PrintColour) -> WrittenDocument {
    on.poster(recipe_of_the_set(recipe), colour)
        .await
        .unwrap_or_else(|e| panic!("the poster of {recipe}: {e}"))
        .0
}

/// The text of the only page of a PDF, its spaces normalized.
fn text_of(pdf: &[u8]) -> String {
    let document = Document::load_mem(pdf).expect("a PDF a reader opens");
    let pages: Vec<u32> = document.get_pages().into_keys().collect();
    normalized(&document.extract_text(&pages).expect("the text"))
}

/// The article of the set changed through its use case.
async fn changed(on: &ExampleOnSqlite, article: &str, change: Value) {
    change_article_inner(
        &on.purchasing.ports().await,
        article_of_the_set(article),
        arguments(change),
    )
    .await
    .unwrap_or_else(|e| panic!("{article} changed: {e:?}"));
}

/// A run of text as the page draws it, from its origin: millimetres from the left and from the top.
#[derive(Debug)]
struct Placed {
    text: String,
    x: f64,
    y: f64,
}

/// A matrix of PDF, `[a b c d e f]`.
type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `first` then `then`, as PDF composes them.
fn times(first: Matrix, then: Matrix) -> Matrix {
    let [a, b, c, d, e, f] = first;
    let [a2, b2, c2, d2, e2, f2] = then;
    [
        a * a2 + b * c2,
        a * b2 + b * d2,
        c * a2 + d * c2,
        c * b2 + d * d2,
        e * a2 + f * c2 + e2,
        e * b2 + f * d2 + f2,
    ]
}

fn matrix_of(operands: &[Object]) -> Matrix {
    let at =
        |index: usize| (operands.get(index)).map_or(0.0, |one| one.as_float_f64().unwrap_or(0.0));
    [at(0), at(1), at(2), at(3), at(4), at(5)]
}

/// The runs of text of the only page, each where it starts, in the order drawn; and the height of
/// the page in millimetres.
fn placed(pdf: &[u8]) -> (Vec<Placed>, (f64, f64)) {
    let document = Document::load_mem(pdf).expect("a PDF a reader opens");
    let pages = document.get_pages();
    assert_eq!(pages.len(), 1, "one page");
    let page = pages[&1];
    let media_box = document
        .get_dictionary(page)
        .and_then(|page| page.get(b"MediaBox"))
        .and_then(Object::as_array)
        .expect("a page with its media box");
    let mm = |points: f64| points * 25.4 / 72.0;
    let point = |at: usize| f64::from(media_box[at].as_float().expect("a number"));
    let size = (mm(point(2) - point(0)), mm(point(3) - point(1)));
    let encodings: BTreeMap<Vec<u8>, Encoding> = (document.get_page_fonts(page))
        .expect("the fonts of the page")
        .into_iter()
        .filter_map(|(name, font)| Some((name, font.get_font_encoding(&document).ok()?)))
        .collect();
    let content = document
        .get_and_decode_page_content(page)
        .expect("the content of the page");
    let (mut ctm, mut saved, mut tm, mut line) = (IDENTITY, Vec::new(), IDENTITY, IDENTITY);
    let mut encoding = None;
    let mut runs = Vec::new();
    for operation in &content.operations {
        let operands = &operation.operands;
        match operation.operator.as_str() {
            "q" => saved.push(ctm),
            "Q" => ctm = saved.pop().unwrap_or(ctm),
            "cm" => ctm = times(matrix_of(operands), ctm),
            "BT" => (tm, line) = (IDENTITY, IDENTITY),
            "Tm" => (tm, line) = (matrix_of(operands), matrix_of(operands)),
            "Td" | "TD" => {
                let moved = [
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    matrix_of(operands)[0],
                    matrix_of(operands)[1],
                ];
                line = times(moved, line);
                tm = line;
            }
            "Tf" => {
                encoding = (operands.first())
                    .and_then(|name| name.as_name().ok())
                    .and_then(|name| encodings.get(name));
            }
            "Tj" | "TJ" => {
                let Some(encoding) = encoding else { continue };
                let mut text = String::new();
                let mut add = |object: &Object| {
                    if let Object::String(bytes, _) = object {
                        text.push_str(&Document::decode_text(encoding, bytes).unwrap_or_default());
                    }
                };
                for operand in operands {
                    match operand {
                        Object::Array(items) => items.iter().for_each(&mut add),
                        other => add(other),
                    }
                }
                let at = times(tm, ctm);
                runs.push(Placed {
                    text: normalized(&text),
                    x: mm(at[4]),
                    y: size.1 - mm(at[5]),
                });
            }
            _ => {}
        }
    }
    (runs, size)
}

/// The colours the document is drawn in, its page and the forms it draws (the icons), each as its
/// three channels.
fn colours_of(pdf: &[u8]) -> Vec<[f64; 3]> {
    let document = Document::load_mem(pdf).expect("a PDF a reader opens");
    let mut colours = Vec::new();
    for object in document.objects.values() {
        let Object::Stream(stream) = object else {
            continue;
        };
        let subtype = stream.dict.get(b"Subtype").and_then(Object::as_name).ok();
        let is_drawn = match subtype {
            Some(name) => name == b"Form",
            None => stream.dict.get(b"Length1").is_err() && stream.dict.get(b"N").is_err(),
        };
        if !is_drawn {
            continue;
        }
        let content = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        let text = String::from_utf8_lossy(&content);
        let tokens: Vec<&str> = text.split_whitespace().collect();
        for (at, token) in tokens.iter().enumerate() {
            if at >= 3 && ["scn", "SCN", "rg", "RG", "sc", "SC"].contains(token) {
                let channel = |back: usize| tokens[at - back].parse::<f64>().ok();
                if let (Some(r), Some(g), Some(b)) = (channel(3), channel(2), channel(1)) {
                    colours.push([r, g, b]);
                }
            }
        }
    }
    colours
}

fn is_grey([r, g, b]: [f64; 3]) -> bool {
    (r - g).abs() < 0.005 && (g - b).abs() < 0.005
}

/// AC2: the tartelette's poster says the venue, "Allergènes", its category and its name, "Contient"
/// with its three allergens, gluten with its cereal, each with the components that bring it, and
/// its foot; no "Ne contient pas"; the sheet says the citron vert is not typed before printing.
#[tokio::test]
async fn ac2_the_poster_of_the_tartelette_says_what_it_contains_and_the_sheet_the_citron_vert_not_typed()
 {
    let on = ExampleOnSqlite::loaded().await;

    let (poster, said) = on
        .poster(recipe_of_the_set(TARTELETTE), PrintColour::BlackAndWhite)
        .await
        .expect("the poster");
    let text = text_of(&poster.pdf);

    for says in [
        "P\u{C2}TISSERIE EXEMPLE",
        "ALLERG\u{C8}NES",
        "TARTES ET FLANS",
        TARTELETTE,
        "CONTIENT",
        "Gluten (bl\u{E9})",
        "Crème citron, pâte sucrée",
        "\u{152}ufs",
        "Crème citron, pâte sucrée, meringue italienne",
        "Lait",
        "Crème citron, pâte sucrée, beurre doux 82 % pour les moules",
        "P\u{E2}tisserie exemple, allerg\u{E8}nes de Tartelette citron meringu\u{E9}e, \u{E0} jour du 30 nov. 2026",
        "Imprim\u{E9}e le 30 nov. 2026",
    ] {
        assert!(text.contains(says), "the poster says {says}: {text}");
    }
    for never in [
        "Ne contient pas",
        "NE CONTIENT PAS",
        "PEUT CONTENIR",
        "par farine",
    ] {
        assert!(
            !text.contains(never),
            "the poster never says {never}: {text}"
        );
    }
    for allergen in NOT_IN_THE_TARTELETTE {
        assert!(!text.contains(allergen), "no {allergen}: {text}");
    }
    assert_eq!(
        said.as_deref(),
        Some(
            "Citron vert, allerg\u{E8}nes pas saisis. L'affiche imprime les trois allerg\u{E8}nes connus."
        )
    );
    assert_eq!(
        poster.file_name,
        "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf"
    );
}

/// AC3: the citron vert typed with none, the poster still says neither "Ne contient pas" nor an
/// allergen the tartelette does not contain, and the sheet says nothing more before printing.
#[tokio::test]
async fn ac3_the_citron_vert_typed_with_none_the_poster_says_no_allergen_it_does_not_contain() {
    let on = ExampleOnSqlite::loaded().await;
    changed(&on, "Citron vert", json!({ "allergens": [], "traces": [] })).await;

    let (poster, said) = on
        .poster(recipe_of_the_set(TARTELETTE), PrintColour::Colour)
        .await
        .expect("the poster");
    let text = text_of(&poster.pdf);

    assert!(text.contains("Gluten (bl\u{E9})"), "{text}");
    for never in ["Ne contient pas", "NE CONTIENT PAS", "PEUT CONTENIR"] {
        assert!(
            !text.contains(never),
            "the poster never says {never}: {text}"
        );
    }
    for allergen in NOT_IN_THE_TARTELETTE {
        assert!(!text.contains(allergen), "no {allergen}: {text}");
    }
    assert_eq!(said, None);
}

/// AC3: the cookie's poster says "Contient" with its four allergens in the order of Annex II, then
/// "Peut contenir" with "Fruits à coque", by its group alone, a trace of its chocolate.
#[tokio::test]
async fn ac3_the_cookie_contains_four_allergens_then_may_contain_fruits_à_coque() {
    let on = ExampleOnSqlite::loaded().await;

    let (poster, said) = on
        .poster(recipe_of_the_set(COOKIE), PrintColour::BlackAndWhite)
        .await
        .expect("the poster");
    let (runs, _) = placed(&poster.pdf);
    let at = |word: &str| -> f64 {
        let run = (runs.iter())
            .find(|run| run.text.contains(word))
            .unwrap_or_else(|| panic!("the poster says {word}: {runs:?}"));
        run.y * 1000.0 + run.x
    };

    let order = [
        "CONTIENT",
        "Gluten (bl\u{E9})",
        "\u{152}ufs",
        "Soja",
        "Lait",
        "PEUT CONTENIR",
        "Fruits \u{E0} coque",
        "traces possibles, chocolat noir 64 %",
    ];
    let places: Vec<f64> = order.iter().map(|word| at(word)).collect();
    assert!(
        places.windows(2).all(|two| two[0] < two[1]),
        "in the order {order:?}: {places:?}"
    );
    let text = text_of(&poster.pdf);
    assert!(
        !text.contains("Fruits \u{E0} coque ("),
        "a trace names no nut: {text}"
    );
    assert!(!text.contains("NE CONTIENT PAS"), "{text}");
    assert_eq!(said, None);
}

/// AC3: an article's gluten of blé and épeautre, the poster names both cereals.
#[tokio::test]
async fn ac3_the_gluten_of_blé_and_épeautre_is_named_with_both_cereals() {
    let on = ExampleOnSqlite::loaded().await;
    changed(
        &on,
        "Farine T55",
        json!({ "allergens": ["gluten"], "cereals": ["wheat", "spelt"] }),
    )
    .await;

    let poster = poster_of(&on, COOKIE, PrintColour::Colour).await;

    let text = text_of(&poster.pdf);
    assert!(text.contains("Gluten (bl\u{E9}, \u{E9}peautre)"), "{text}");
}

/// AC4: in black and white the PDF holds only greys, in colour the gold of the tartelette's badge;
/// the same recipe on the same day gives the same bytes.
#[tokio::test]
async fn ac4_black_and_white_holds_only_greys_and_the_same_day_gives_the_same_bytes() {
    let on = ExampleOnSqlite::loaded().await;

    let in_greys = poster_of(&on, TARTELETTE, PrintColour::BlackAndWhite).await;
    let again = poster_of(&on, TARTELETTE, PrintColour::BlackAndWhite).await;
    let in_colour = poster_of(&on, TARTELETTE, PrintColour::Colour).await;

    let greys = colours_of(&in_greys.pdf);
    assert!(!greys.is_empty(), "the poster is drawn in colours");
    let not_grey: Vec<_> = greys.iter().filter(|colour| !is_grey(**colour)).collect();
    assert!(not_grey.is_empty(), "only greys: {not_grey:?}");
    let gold = [0xf7, 0xee, 0xca].map(|channel| f64::from(channel) / 255.0);
    assert!(
        colours_of(&in_colour.pdf)
            .iter()
            .any(|colour| (colour.iter().zip(gold)).all(|(one, other)| (one - other).abs() < 0.01)),
        "the badge of Tartes et flans in its gold"
    );
    assert_eq!(in_greys.pdf, again.pdf, "the same bytes");
}

/// AC4: one A4 page, whose blocks come from the top in the order venue, "Allergènes", recipe,
/// "Contient", "Peut contenir" and foot, each inside the margins of 15 mm.
#[tokio::test]
async fn ac4_one_a4_page_its_blocks_from_the_top_inside_the_margins_of_15_mm() {
    let on = ExampleOnSqlite::loaded().await;

    let poster = poster_of(&on, COOKIE, PrintColour::BlackAndWhite).await;
    let (runs, size) = placed(&poster.pdf);

    assert_eq!((size.0.round(), size.1.round()), (210.0, 297.0), "A4");
    for run in &runs {
        assert!(
            (14.99..=195.01).contains(&run.x) && (14.99..=282.01).contains(&run.y),
            "inside the margins of 15 mm: {run:?}"
        );
    }
    let first = |word: &str| -> &Placed {
        (runs.iter())
            .find(|run| run.text.contains(word))
            .unwrap_or_else(|| panic!("the poster says {word}: {runs:?}"))
    };
    let venue = first("P\u{C2}TISSERIE EXEMPLE");
    let title = first("ALLERG\u{C8}NES");
    let recipe = first(COOKIE);
    let contains = first("CONTIENT");
    let may_contain = first("PEUT CONTENIR");
    let foot = first("Imprim\u{E9}e le");
    assert!(
        (venue.y - title.y).abs() < 0.5,
        "the venue and Allergènes on one line"
    );
    assert!(venue.x < title.x, "the venue on the left");
    let tops = [venue.y, recipe.y, contains.y, may_contain.y, foot.y];
    assert!(
        tops.windows(2).all(|two| two[0] < two[1]),
        "from the top: {tops:?}"
    );
    assert!(foot.y > 270.0, "the foot at the bottom: {}", foot.y);
}

/// AC4: a recipe that holds all fourteen, gluten with its six cereals and the nuts with their
/// eight kinds, still prints on one page, every allergen named.
#[tokio::test]
async fn ac4_the_fourteen_print_on_one_page() {
    let on = ExampleOnSqlite::loaded().await;
    changed(
        &on,
        "Farine T55",
        json!({
            "allergens": [
                "gluten", "crustaceans", "eggs", "fish", "peanuts", "soybeans", "milk", "nuts",
                "celery", "mustard", "sesame", "sulphites", "lupin", "molluscs"
            ],
            "cereals": ["wheat", "rye", "barley", "oats", "spelt", "kamut"],
            "nutKinds": [
                "almonds", "hazelnuts", "walnuts", "cashews", "pecans", "brazil_nuts",
                "pistachios", "macadamia"
            ],
            "traces": [],
        }),
    )
    .await;

    let poster = poster_of(&on, COOKIE, PrintColour::BlackAndWhite).await;
    let (runs, _) = placed(&poster.pdf);

    let text = text_of(&poster.pdf);
    for allergen in ["Mollusques", "Lupin", "Crustac\u{E9}s", "kamut"] {
        assert!(text.contains(allergen), "{allergen}: {text}");
    }
    for run in &runs {
        assert!((14.99..=282.01).contains(&run.y), "on the page: {run:?}");
    }
}

/// The save dialog of the tests: the name it is offered, and the folder it answers.
struct DialogsStandIn {
    answer: Option<PathBuf>,
    asked: Mutex<Vec<String>>,
}

impl ExportDialogs for DialogsStandIn {
    async fn ask_destination(&self, _file: &SavedFile, suggested: &str) -> Option<PathBuf> {
        (self.asked.lock().expect("asked")).push(suggested.to_string());
        self.answer.clone()
    }

    fn say(&self, _file: &SavedFile, _said: &ExportSaid) {}
}

/// A page drawn as the fake of the tests draws it: a few bytes standing for a PNG.
struct PagesStandIn;

impl InvoicePages for PagesStandIn {
    async fn page_of(&self, pdf: &[u8], page: usize) -> Option<DrawnPage> {
        assert!(pdf.starts_with(b"%PDF"), "a PDF is drawn");
        Some(DrawnPage {
            png: b"page drawn".to_vec(),
            page,
            pages: Some(1),
        })
    }
}

/// AC5: the poster written is held as a document with its page drawn; printed with 2 copies, the
/// fake printer receives its bytes and the copies; saved, the dialog proposes "Allergènes,
/// Tartelette citron meringuée.pdf" and the file is written there.
#[tokio::test]
async fn ac5_the_poster_held_is_printed_with_its_copies_and_saved_under_its_name() {
    let on = ExampleOnSqlite::loaded().await;
    let documents = WrittenDocuments::new(Arc::new(IdsInOrder::default()));
    let purchasing = on.purchasing.ports().await;
    let sqlite = LabellingOnSqlite::on(purchasing.unit, &on.database, &on.station_time);
    let (compositions, articles) = (sqlite.compositions(), sqlite.facts());

    let written = write_allergen_poster_inner(
        &on.recipes.ports(),
        LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        },
        purchasing.unit,
        &on.station_time,
        &documents,
        &PagesStandIn,
        recipe_of_the_set(TARTELETTE),
        PrintColour::BlackAndWhite,
    )
    .await
    .expect("the poster written");
    let document = written.document.parse().expect("an identifier");
    let expected = poster_of(&on, TARTELETTE, PrintColour::BlackAndWhite).await;

    assert_eq!(written.page_shown, "A4, une recette par page");
    assert_eq!(
        written
            .preview
            .map(|preview| (preview.media_type, preview.base64)),
        Some(("image/png".to_string(), "cGFnZSBkcmF3bg==".to_string()))
    );
    assert!(written.said.is_some());

    let printers = FakePrinters::listing(&["Imprimante du bureau"], Some(0));
    print_document_inner(&documents, &printers, document, "Imprimante du bureau", 2)
        .await
        .expect("printed");
    let printed = printers.printed();
    assert_eq!(printed.len(), 1);
    assert_eq!(printed[0].copies, 2);
    assert_eq!(printed[0].pdf, expected.pdf, "the poster's bytes");

    let folder = TempDir::new().expect("a folder");
    let destination = folder.path().join("affiche.pdf");
    let dialogs = DialogsStandIn {
        answer: Some(destination.clone()),
        asked: Mutex::new(Vec::new()),
    };
    let saved = save_document_inner(&documents, &dialogs, document)
        .await
        .expect("saved");
    assert_eq!(
        *dialogs.asked.lock().expect("asked"),
        ["Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf"]
    );
    assert!(matches!(saved, DocumentSaved::Written { .. }));
    assert_eq!(std::fs::read(destination).expect("the file"), expected.pdf);
}
