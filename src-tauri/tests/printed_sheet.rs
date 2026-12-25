//! The technical sheet of a recipe on paper (CPT-26.13) on the example data on SQLite, at noon on
//! 30 November 2026 at the venue, read back with a reader of PDF: the text of each page with its
//! places (AC1, AC2), its bytes (AC4); held as a document, printed on the fake printers with its
//! copies and saved under the name proposed (AC3, AC4). No test reaches a printer of the system.
//! Every recipe, article and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use comptoir_journal::testing::IdsInOrder;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{
    DrawnPage, InvoicePages, add_step_on_its_page_inner, change_article_inner, create_recipe_inner,
    print_document_inner, save_document_inner, write_printed_sheet_inner,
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
use uuid::Uuid;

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

/// The margins of the page "Impression": 11 mm at the top, 12 mm at the sides, 9 mm at the bottom.
const LEFT: f64 = 12.0;
const RIGHT: f64 = 198.0;
const TOP: f64 = 11.0;
const BOTTOM: f64 = 288.0;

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

/// The sheet of a recipe, written.
async fn sheet_of(on: &ExampleOnSqlite, recipe: Uuid, colour: PrintColour) -> WrittenDocument {
    on.printed_sheet(recipe, colour)
        .await
        .unwrap_or_else(|e| panic!("the sheet: {e}"))
        .0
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

/// A run of text as the page draws it, from its origin: millimetres from the left and from the top,
/// and the size of its type in points.
#[derive(Debug)]
struct Placed {
    text: String,
    x: f64,
    y: f64,
    size: f64,
}

impl Placed {
    fn has(&self, word: &str) -> bool {
        self.text.contains(word)
    }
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

/// The runs of text of each page, each where it starts, in the order drawn; and the size of the
/// pages in millimetres.
fn pages_of(pdf: &[u8]) -> (Vec<Vec<Placed>>, (f64, f64)) {
    let document = Document::load_mem(pdf).expect("a PDF a reader opens");
    let mut size = (0.0, 0.0);
    let mut pages = Vec::new();
    for page in document.get_pages().into_values() {
        let media_box = document
            .get_dictionary(page)
            .and_then(|page| page.get(b"MediaBox"))
            .and_then(Object::as_array)
            .expect("a page with its media box");
        let mm = |points: f64| points * 25.4 / 72.0;
        let point = |at: usize| f64::from(media_box[at].as_float().expect("a number"));
        size = (mm(point(2) - point(0)), mm(point(3) - point(1)));
        let encodings: BTreeMap<Vec<u8>, Encoding> = (document.get_page_fonts(page))
            .expect("the fonts of the page")
            .into_iter()
            .filter_map(|(name, font)| Some((name, font.get_font_encoding(&document).ok()?)))
            .collect();
        let content = document
            .get_and_decode_page_content(page)
            .expect("the content of the page");
        let (mut ctm, mut saved, mut tm, mut line) = (IDENTITY, Vec::new(), IDENTITY, IDENTITY);
        let (mut encoding, mut font_size) = (None, 0.0);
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
                    font_size = (operands.get(1))
                        .and_then(|size| size.as_float_f64().ok())
                        .unwrap_or(0.0);
                }
                "Tj" | "TJ" => {
                    let Some(encoding) = encoding else { continue };
                    let mut text = String::new();
                    let mut add = |object: &Object| {
                        if let Object::String(bytes, _) = object {
                            text.push_str(
                                &Document::decode_text(encoding, bytes).unwrap_or_default(),
                            );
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
                        size: font_size * (at[0] * at[3] - at[1] * at[2]).abs().sqrt(),
                    });
                }
                _ => {}
            }
        }
        pages.push(runs);
    }
    (pages, size)
}

/// The text of a page, its runs in the order drawn.
fn text_of(runs: &[Placed]) -> String {
    normalized(
        &runs
            .iter()
            .map(|run| run.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The first run of a page that says the word.
fn first<'a>(runs: &'a [Placed], word: &str) -> &'a Placed {
    (runs.iter())
        .find(|run| run.has(word))
        .unwrap_or_else(|| panic!("the page says {word}: {runs:?}"))
}

/// AC1: the tartelette's sheet is one A4 page: the head, "Bases à préparer" with its three bases,
/// "À peser" with its two ingredients, "Allergènes" "3 sur 14" with "Gluten (blé)", "Œufs" and
/// "Lait", and the method; no cost, no "Matériel", nothing it does not contain; the sheet says the
/// citron vert is not typed before printing.
#[tokio::test]
async fn ac1_the_sheet_of_the_tartelette_holds_its_head_its_column_and_its_method_and_nothing_else()
{
    let on = ExampleOnSqlite::loaded().await;

    let (sheet, count, said) = on
        .printed_sheet(recipe_of_the_set(TARTELETTE), PrintColour::BlackAndWhite)
        .await
        .expect("the sheet");
    let (pages, size) = pages_of(&sheet.pdf);

    assert_eq!((size.0.round(), size.1.round()), (210.0, 297.0), "A4");
    assert_eq!((pages.len(), count), (1, 1), "one page");
    let text = text_of(&pages[0]);
    for says in [
        "TARTES ET FLANS, FICHE TECHNIQUE",
        TARTELETTE,
        "12 pi\u{E8}ces de 100 g par fourn\u{E9}e, 3 h 05 du d\u{E9}but \u{E0} la fin",
        "Travail 40 min",
        "Four ventil\u{E9} 25 min",
        "Repos 2 h",
        "Bases \u{E0} pr\u{E9}parer 3 fiches \u{E0} part",
        "Cr\u{E8}me citron 600 g",
        "P\u{E2}te sucr\u{E9}e 360 g",
        "Meringue italienne 300 g",
        "\u{C0} peser 2 ingr\u{E9}dients",
        "Beurre doux 82 % pour les moules 20 g",
        "Citron vert zestes 1 pi\u{E8}ce",
        "Allerg\u{E8}nes 3 sur 14",
        "Gluten (bl\u{E9})",
        "\u{152}ufs",
        "Lait",
        "D\u{E9}roul\u{E9} 6 \u{E9}tapes",
        "Abaisser la p\u{E2}te sucr\u{E9}e",
        "Au moment de servir",
        "NOTES",
        "P\u{E2}tisserie exemple, Tartelette citron meringu\u{E9}e, fiche \u{E0} jour du 30 nov. 2026",
        "Imprim\u{E9}e le 30 nov. 2026, page 1 sur 1",
    ] {
        assert!(text.contains(says), "the sheet says {says}: {text}");
    }
    for never in [
        "\u{20AC}",
        "Co\u{FB}t",
        "Mat\u{E9}riel",
        "Ne contient",
        "aucun des 14",
        "Peut contenir",
        "PEUT CONTENIR",
        "Valeurs",
        "494 kcal",
    ] {
        assert!(
            !text.contains(never),
            "the sheet never says {never}: {text}"
        );
    }
    for allergen in NOT_IN_THE_TARTELETTE {
        assert!(!text.contains(allergen), "no {allergen}: {text}");
    }
    assert_eq!(
        said.as_deref(),
        Some(
            "Citron vert, allerg\u{E8}nes pas saisis\u{A0}: la fiche imprime les trois allerg\u{E8}nes connus."
        )
    );
    assert_eq!(
        sheet.file_name,
        "Tartelette citron meringu\u{E9}e, fiche technique.pdf"
    );
}

/// AC1: read with its places, the head stands above both columns, the narrow column on the left
/// in the order "Bases à préparer", "À peser", "Allergènes", the method on the right, every block
/// inside the margins of the page and the foot at its bottom.
#[tokio::test]
async fn ac1_the_head_above_the_narrow_column_on_the_left_and_the_method_on_the_right_inside_the_margins()
 {
    let on = ExampleOnSqlite::loaded().await;

    let sheet = sheet_of(&on, recipe_of_the_set(TARTELETTE), PrintColour::Colour).await;
    let (pages, _) = pages_of(&sheet.pdf);
    let runs = &pages[0];

    for run in runs {
        assert!(
            (LEFT - 0.01..=RIGHT + 0.01).contains(&run.x)
                && (TOP - 0.01..=BOTTOM + 0.01).contains(&run.y),
            "inside the margins: {run:?}"
        );
    }
    let name = first(runs, TARTELETTE);
    let bases = first(runs, "Bases \u{E0} pr\u{E9}parer");
    let weighed = first(runs, "\u{C0} peser");
    let allergens = first(runs, "Allerg\u{E8}nes");
    let gluten = first(runs, "Gluten (bl\u{E9})");
    let method = first(runs, "D\u{E9}roul\u{E9}");
    let foot = first(runs, "Imprim\u{E9}e le");
    let column = [bases.y, weighed.y, allergens.y, gluten.y];
    assert!(
        column.windows(2).all(|two| two[0] < two[1]),
        "the narrow column in its order: {column:?}"
    );
    assert!(
        name.y < bases.y && name.y < method.y,
        "the head above both columns"
    );
    assert!(
        (bases.y - method.y).abs() < 1.0,
        "both columns start on one line"
    );
    for left in [bases, weighed, allergens, gluten] {
        assert!(left.x < 80.0, "on the left: {left:?}");
    }
    assert!(method.x > 80.0, "the method on the right: {method:?}");
    assert!(
        first(runs, "Au moment de servir").x > 80.0,
        "its steps on the right"
    );
    assert!(foot.y > 280.0, "the foot at the bottom: {}", foot.y);
}

/// A recipe of the tests whose method is too long for one page: fourteen steps of several
/// sentences, each marked at its start and at its end.
async fn a_recipe_of_fourteen_steps(on: &ExampleOnSqlite) -> Uuid {
    let ports = on.recipes.ports();
    let created = create_recipe_inner(
        &ports,
        arguments(json!({
            "name": "Entremets exemple",
            "yield": { "value": "10", "unit": "piece" },
            "yieldNoun": "parts",
        })),
    )
    .await
    .expect("the recipe created");
    let id: Uuid = created.id.parse().expect("an identifier");
    for step in 1..=14 {
        add_step_on_its_page_inner(
            &ports,
            id,
            arguments(json!({
                "text": format!(
                    "D\u{E9}but {step}. \u{C9}taler la pr\u{E9}paration sur une plaque chemis\u{E9}e, en une couche r\u{E9}guli\u{E8}re de deux centim\u{E8}tres, puis la lisser \u{E0} la spatule coud\u{E9}e. Laisser prendre au froid avant de d\u{E9}tailler, en essuyant la lame entre chaque coupe pour garder des bords nets. Fin {step}."
                ),
            })),
        )
        .await
        .unwrap_or_else(|e| panic!("step {step}: {e:?}"));
    }
    id
}

/// AC2: a recipe of fourteen steps continues on a second page under its name and "Déroulé, suite",
/// each step whole on one page, and the type of its steps the size of the first page.
#[tokio::test]
async fn ac2_fourteen_steps_continue_on_a_second_page_no_step_broken_the_type_the_same() {
    let on = ExampleOnSqlite::loaded().await;
    let recipe = a_recipe_of_fourteen_steps(&on).await;

    let (sheet, count, _) = on
        .printed_sheet(recipe, PrintColour::BlackAndWhite)
        .await
        .expect("the sheet");
    let (pages, _) = pages_of(&sheet.pdf);

    assert_eq!((pages.len(), count), (2, 2), "two pages");
    let texts: Vec<String> = pages.iter().map(|runs| text_of(runs)).collect();
    assert!(
        texts[1].starts_with("Entremets exemple D\u{C9}ROUL\u{C9}, SUITE"),
        "the second page under its name and Déroulé, suite: {}",
        texts[1]
    );
    for (at, text) in texts.iter().enumerate() {
        assert!(
            text.contains(&format!("page {} sur 2", at + 1)),
            "page {} of 2: {text}",
            at + 1
        );
    }
    let mut on_the_second = 0;
    for step in 1..=14 {
        let start = format!("D\u{E9}but {step}.");
        let end = format!("Fin {step}.");
        let page = (texts.iter())
            .position(|text| text.contains(&start))
            .unwrap_or_else(|| panic!("step {step} printed"));
        assert!(
            texts[page].contains(&end),
            "step {step} whole on page {}",
            page + 1
        );
        on_the_second += usize::from(page == 1);
    }
    assert!(
        (1..14).contains(&on_the_second),
        "the steps on both pages: {on_the_second} on the second"
    );
    let size_on = |runs: &[Placed]| first(runs, "D\u{E9}but").size;
    assert!(
        (size_on(&pages[0]) - size_on(&pages[1])).abs() < 0.01,
        "the type the same: {} and {}",
        size_on(&pages[0]),
        size_on(&pages[1])
    );
    assert!((size_on(&pages[1]) - 10.5).abs() < 0.01, "10.5 points");
    for runs in &pages {
        for run in runs {
            assert!(
                (LEFT - 0.01..=RIGHT + 0.01).contains(&run.x)
                    && (TOP - 0.01..=BOTTOM + 0.01).contains(&run.y),
                "inside the margins: {run:?}"
            );
        }
    }
}

/// The cookie's sheet: its four allergens, then "Peut contenir" with "Fruits à coque" by its group
/// alone, a trace of its chocolate; a gluten of blé and épeautre names both cereals.
#[tokio::test]
async fn a_trace_keeps_its_group_alone_and_a_gluten_names_its_cereals() {
    let on = ExampleOnSqlite::loaded().await;
    changed(
        &on,
        "Farine T55",
        json!({ "allergens": ["gluten"], "cereals": ["wheat", "spelt"] }),
    )
    .await;

    let (sheet, _, said) = on
        .printed_sheet(recipe_of_the_set(COOKIE), PrintColour::Colour)
        .await
        .expect("the sheet");
    let (pages, _) = pages_of(&sheet.pdf);

    let text = text_of(&pages[0]);
    let order = [
        "Allerg\u{E8}nes 4 sur 14",
        "Gluten (bl\u{E9}, \u{E9}peautre)",
        "Soja",
        "PEUT CONTENIR",
        "Fruits \u{E0} coque",
    ];
    let places: Vec<usize> = (order.iter())
        .map(|word| {
            text.find(word)
                .unwrap_or_else(|| panic!("the sheet says {word}: {text}"))
        })
        .collect();
    assert!(
        places.windows(2).all(|two| two[0] < two[1]),
        "in the order {order:?}: {text}"
    );
    assert!(
        !text.contains("Fruits \u{E0} coque ("),
        "a trace names no nut: {text}"
    );
    assert_eq!(said, None);
}

/// A recipe complete with no allergen prints no "Allergènes", and the sheet says it prints none.
#[tokio::test]
async fn a_recipe_with_no_allergen_prints_none_and_the_sheet_says_it() {
    let on = ExampleOnSqlite::loaded().await;
    let recipe = a_recipe_of_fourteen_steps(&on).await;

    let (sheet, _, said) = on
        .printed_sheet(recipe, PrintColour::Colour)
        .await
        .expect("the sheet");
    let (pages, _) = pages_of(&sheet.pdf);

    let text: String = pages.iter().map(|runs| text_of(runs)).collect();
    assert!(!text.contains("Allerg\u{E8}nes"), "{text}");
    assert!(!text.contains("aucun"), "{text}");
    assert!(text.contains("FICHE TECHNIQUE"), "{text}");
    assert_eq!(
        said.as_deref(),
        Some(
            "Aucun allerg\u{E8}ne n'est tir\u{E9} de ses composants\u{A0}: la fiche n'en imprime aucun."
        )
    );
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

/// AC4: the same recipe on the same day gives the same bytes; AC3 and AC4: the sheet written is
/// held as a document with its first page drawn and what its pages are; printed with 2 copies, the
/// fake printer receives its bytes and the copies; saved, the dialog proposes "Tartelette citron
/// meringuée, fiche technique.pdf" and the file is written there.
#[tokio::test]
async fn ac3_ac4_the_same_bytes_printed_with_its_copies_and_saved_under_its_name() {
    let on = ExampleOnSqlite::loaded().await;
    let documents = WrittenDocuments::new(Arc::new(IdsInOrder::default()));
    let purchasing = on.purchasing.ports().await;
    let sqlite = LabellingOnSqlite::on(purchasing.unit, &on.database, &on.station_time);
    let (compositions, articles) = (sqlite.compositions(), sqlite.facts());

    let written = write_printed_sheet_inner(
        &on.recipes.ports(),
        LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        },
        purchasing.unit,
        purchasing.unit,
        purchasing.unit,
        &on.station_time,
        &documents,
        &PagesStandIn,
        recipe_of_the_set(TARTELETTE),
        PrintColour::BlackAndWhite,
    )
    .await
    .expect("the sheet written");
    let document = written.document.parse().expect("an identifier");
    let expected = sheet_of(
        &on,
        recipe_of_the_set(TARTELETTE),
        PrintColour::BlackAndWhite,
    )
    .await;
    let again = sheet_of(
        &on,
        recipe_of_the_set(TARTELETTE),
        PrintColour::BlackAndWhite,
    )
    .await;

    assert_eq!(expected.pdf, again.pdf, "the same bytes");
    assert_eq!(written.page_shown, "A4, une page");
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
    assert_eq!(printed[0].pdf, expected.pdf, "the sheet's bytes");

    let folder = TempDir::new().expect("a folder");
    let destination = folder.path().join("fiche.pdf");
    let dialogs = DialogsStandIn {
        answer: Some(destination.clone()),
        asked: Mutex::new(Vec::new()),
    };
    let saved = save_document_inner(&documents, &dialogs, document)
        .await
        .expect("saved");
    assert_eq!(
        *dialogs.asked.lock().expect("asked"),
        ["Tartelette citron meringu\u{E9}e, fiche technique.pdf"]
    );
    assert!(matches!(saved, DocumentSaved::Written { .. }));
    assert_eq!(std::fs::read(destination).expect("the file"), expected.pdf);
}
