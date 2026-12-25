//! The window labels (CPT-26.11) on the example data on SQLite, at noon on 30 November 2026 at the
//! venue, read back with a reader of PDF: the sheets, the place of each label to the tenth of a
//! millimetre and its text (AC2, AC3); held as a document, printed on the fake printers with its
//! sheets as copies, the same choices giving the same bytes (AC4). No test reaches a printer of
//! the system. Every recipe, article and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use std::collections::BTreeMap;
use std::sync::Arc;

use comptoir_journal::testing::IdsInOrder;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{
    DrawnPage, InvoicePages, change_article_inner, print_document_inner, write_window_labels_inner,
};
use comptoir_lib::contract::{WindowLabelsOfARecipe, WindowLabelsWritten};
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::printing::WrittenDocuments;
use comptoir_lib::printing::testing::FakePrinters;
use labelling_support::{ExampleOnSqlite, article_of_the_set, recipe_of_the_set};
use lopdf::{Document, Encoding, Object};
use serde_json::{Value, json};

const TARTELETTE: &str = "Tartelette citron meringu\u{E9}e";
const FLAN: &str = "Flan vanille";
const COOKIE: &str = "Cookie chocolat";
const FINANCIER: &str = "Financier";

/// What the sheet says of the tartelette, whose citron vert is not typed.
const TARTELETTE_SAID: &str = "Tartelette citron meringu\u{E9}e\u{A0}: citron vert, allerg\u{E8}nes pas saisis. Ses \u{E9}tiquettes impriment ce qui est connu.";

/// The recipes of the set given, each with its number of labels.
fn on_the_sheet(recipes: &[(&str, u32)]) -> Vec<WindowLabelsOfARecipe> {
    (recipes.iter())
        .map(|(name, labels)| WindowLabelsOfARecipe {
            recipe_id: recipe_of_the_set(name),
            labels: *labels,
        })
        .collect()
}

/// The sheet of `AL-imprimer-vitrine`: the tartelette, the flan, the cookie and the financier, two
/// labels each.
fn eight() -> Vec<WindowLabelsOfARecipe> {
    on_the_sheet(&[(TARTELETTE, 2), (FLAN, 2), (COOKIE, 2), (FINANCIER, 2)])
}

/// A text as a test compares it: every space, the narrow ones among them, as one space.
fn normalized(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{A0}' || c == '\u{202F}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A run of text as the page draws it, from its origin: millimetres from the left and from the top.
#[derive(Debug, Clone)]
struct Placed {
    text: String,
    x: f64,
    y: f64,
}

/// A rectangle a page clips to, in millimetres from the left and from the top: a label.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Clip {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// A page read back: its size in millimetres, its runs of text and the rectangles it clips to.
#[derive(Debug)]
struct PageRead {
    size: (f64, f64),
    runs: Vec<Placed>,
    clips: Vec<Clip>,
}

impl PageRead {
    /// The runs of text inside a rectangle.
    fn inside(&self, clip: Clip) -> Vec<&Placed> {
        (self.runs.iter())
            .filter(|run| {
                run.x >= clip.x
                    && run.x <= clip.x + clip.width
                    && run.y >= clip.y
                    && run.y <= clip.y + clip.height
            })
            .collect()
    }

    /// The text inside a rectangle, its runs joined in the order drawn.
    fn text_inside(&self, clip: Clip) -> String {
        let runs: Vec<&str> = self
            .inside(clip)
            .iter()
            .map(|run| run.text.as_str())
            .collect();
        normalized(&runs.join(" "))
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

fn number(operands: &[Object], at: usize) -> f64 {
    (operands.get(at)).map_or(0.0, |one| one.as_float_f64().unwrap_or(0.0))
}

/// The pages of a PDF read back, in their order.
fn pages_of(pdf: &[u8]) -> Vec<PageRead> {
    let document = Document::load_mem(pdf).expect("a PDF a reader opens");
    let mm = |points: f64| points * 25.4 / 72.0;
    (document.get_pages().into_values())
        .map(|page| {
            let media_box = document
                .get_dictionary(page)
                .and_then(|page| page.get(b"MediaBox"))
                .and_then(Object::as_array)
                .expect("a page with its media box");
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
            let mut clips = Vec::new();
            let mut path: Vec<(f64, f64)> = Vec::new();
            let on_the_page = |ctm: Matrix, x: f64, y: f64| {
                let at = times([1.0, 0.0, 0.0, 1.0, x, y], ctm);
                (mm(at[4]), size.1 - mm(at[5]))
            };
            for operation in &content.operations {
                let operands = &operation.operands;
                match operation.operator.as_str() {
                    "q" => saved.push(ctm),
                    "Q" => ctm = saved.pop().unwrap_or(ctm),
                    "cm" => ctm = times(matrix_of(operands), ctm),
                    "re" => {
                        let (x, y, w, h) = (
                            number(operands, 0),
                            number(operands, 1),
                            number(operands, 2),
                            number(operands, 3),
                        );
                        path.push(on_the_page(ctm, x, y));
                        path.push(on_the_page(ctm, x + w, y + h));
                    }
                    "m" | "l" => {
                        path.push(on_the_page(ctm, number(operands, 0), number(operands, 1)))
                    }
                    "c" => path.push(on_the_page(ctm, number(operands, 4), number(operands, 5))),
                    "W" | "W*" => {
                        let xs = path.iter().map(|point| point.0);
                        let ys = path.iter().map(|point| point.1);
                        let (left, right) = (
                            xs.clone().fold(f64::MAX, f64::min),
                            xs.fold(f64::MIN, f64::max),
                        );
                        let (top, bottom) = (
                            ys.clone().fold(f64::MAX, f64::min),
                            ys.fold(f64::MIN, f64::max),
                        );
                        clips.push(Clip {
                            x: left,
                            y: top,
                            width: right - left,
                            height: bottom - top,
                        });
                    }
                    "n" | "S" | "s" | "f" | "F" | "f*" | "B" | "B*" | "b" | "b*" => path.clear(),
                    "BT" => (tm, line) = (IDENTITY, IDENTITY),
                    "Tm" => (tm, line) = (matrix_of(operands), matrix_of(operands)),
                    "Td" | "TD" => {
                        let moved = [1.0, 0.0, 0.0, 1.0, number(operands, 0), number(operands, 1)];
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
                        });
                    }
                    _ => {}
                }
            }
            PageRead { size, runs, clips }
        })
        .collect()
}

/// The labels of a page: the rectangles of 105 × 74 mm it clips to, from the top, then from the
/// left.
fn labels_of(page: &PageRead) -> Vec<Clip> {
    let mut labels: Vec<Clip> = (page.clips.iter())
        .filter(|clip| (clip.width - 105.0).abs() < 0.5 && (clip.height - 74.0).abs() < 0.5)
        .copied()
        .collect();
    labels.sort_by(|one, other| {
        (one.y, one.x)
            .partial_cmp(&(other.y, other.x))
            .expect("numbers")
    });
    labels.dedup();
    labels
}

/// AC2: the sheet of the tartelette, the flan, the cookie and the financier, two labels each, is
/// one A4 page of eight labels of 105 × 74 mm, two columns at 0 and 105 mm and four rows from
/// 0,5 mm at a pitch of 74 mm, to the tenth of a millimetre.
#[tokio::test]
async fn ac2_eight_labels_of_105_by_74_mm_two_by_four_from_half_a_millimetre() {
    let on = ExampleOnSqlite::loaded().await;

    let (labels, _) = on.window_labels(&eight()).await.expect("the labels");
    let pages = pages_of(&labels.pdf);

    assert_eq!(pages.len(), 1, "one page");
    let page = &pages[0];
    assert_eq!(
        ((page.size.0 * 10.0).round(), (page.size.1 * 10.0).round()),
        (2100.0, 2970.0),
        "A4"
    );
    let placed: Vec<(f64, f64, f64, f64)> = (labels_of(page).iter())
        .map(|clip| {
            let tenth = |mm: f64| (mm * 10.0).round() / 10.0;
            (
                tenth(clip.x),
                tenth(clip.y),
                tenth(clip.width),
                tenth(clip.height),
            )
        })
        .collect();
    let expected: Vec<(f64, f64, f64, f64)> = (0..4)
        .flat_map(|row| {
            [0.0, 105.0].map(|column| (column, 0.5 + 74.0 * f64::from(row), 105.0, 74.0))
        })
        .collect();
    assert_eq!(placed, expected, "each label at its place");
    for clip in labels_of(page) {
        let (x, y) = (clip.x * 10.0, clip.y * 10.0);
        assert!(
            (x - x.round()).abs() < 0.01 && (y - y.round()).abs() < 0.01,
            "to the tenth of a millimetre: {clip:?}"
        );
    }
}

/// AC2: each label says its name, "Contient" and its allergens by name, "Œufs" as Annex II writes
/// it and gluten as "Gluten (blé)"; the cookie "Peut contenir" "Fruits à coque", by its group; no
/// label says what a recipe does not contain, nor a date line; the name stands beside the badge.
#[tokio::test]
async fn ac2_each_label_says_its_name_contient_and_its_allergens_the_cookie_peut_contenir() {
    let on = ExampleOnSqlite::loaded().await;

    let (labels, said) = on.window_labels(&eight()).await.expect("the labels");
    let pages = pages_of(&labels.pdf);
    let page = &pages[0];
    let texts: Vec<String> = (labels_of(page).into_iter())
        .map(|clip| page.text_inside(clip))
        .collect();

    let says = |at: usize, words: &[&str]| {
        for word in words {
            assert!(
                texts[at].contains(word),
                "label {at} says {word}: {}",
                texts[at]
            );
        }
    };
    for at in [0, 1] {
        says(
            at,
            &[
                TARTELETTE,
                "CONTIENT",
                "Gluten (bl\u{E9})",
                "\u{152}ufs",
                "Lait",
            ],
        );
    }
    for at in [2, 3] {
        says(at, &[FLAN, "CONTIENT", "Gluten (bl\u{E9})", "\u{152}ufs"]);
    }
    for at in [4, 5] {
        says(
            at,
            &[
                COOKIE,
                "CONTIENT",
                "Gluten (bl\u{E9})",
                "\u{152}ufs",
                "Soja",
                "Lait",
                "PEUT CONTENIR",
                "Fruits \u{E0} coque",
            ],
        );
        assert!(
            !texts[at].contains("Fruits \u{E0} coque ("),
            "a trace names no nut"
        );
    }
    for at in [6, 7] {
        says(at, &[FINANCIER, "CONTIENT"]);
    }
    for text in &texts {
        for never in ["NE CONTIENT PAS", "Ne contient pas", "Fait le", "consommer"] {
            assert!(!text.contains(never), "never {never}: {text}");
        }
    }
    for (at, text) in texts
        .iter()
        .enumerate()
        .filter(|(at, _)| ![4, 5].contains(at))
    {
        assert!(!text.contains("PEUT CONTENIR"), "label {at}: {text}");
    }
    // The cookie in the order of `AL-R-vitrine`: its name, "Contient" and its four allergens, then
    // "Peut contenir" and its trace.
    let cookie = page.inside(labels_of(page)[4]);
    let at = |word: &str| -> f64 {
        let run = (cookie.iter())
            .find(|run| run.text.contains(word))
            .unwrap_or_else(|| panic!("the cookie says {word}: {cookie:?}"));
        run.y * 1000.0 + run.x
    };
    let order = [
        COOKIE,
        "CONTIENT",
        "Gluten",
        "\u{152}ufs",
        "Soja",
        "Lait",
        "PEUT CONTENIR",
        "Fruits",
    ];
    let places: Vec<f64> = order.iter().map(|word| at(word)).collect();
    assert!(
        places.windows(2).all(|two| two[0] < two[1]),
        "in the order {order:?}: {places:?}"
    );
    // The name beside the badge of 38 pixels, 2,6 mm after it, 6 mm inside the label.
    for clip in labels_of(page) {
        let name = page.inside(clip)[0].clone();
        assert!(
            (name.x - clip.x - 18.65).abs() < 0.1,
            "the name 18,65 mm inside its label: {name:?} in {clip:?}"
        );
    }
    assert_eq!(said.as_deref(), Some(TARTELETTE_SAID));
    assert_eq!(labels.file_name, "\u{C9}tiquettes vitrine.pdf");
}

/// A recipe that holds all fourteen, gluten with its six cereals and the nuts with their eight
/// kinds, still holds inside its label: its pills drawn smaller, every allergen named above the
/// padding of its foot.
#[tokio::test]
async fn the_fourteen_hold_inside_a_label() {
    let on = ExampleOnSqlite::loaded().await;
    change_article_inner(
        &on.purchasing.ports().await,
        article_of_the_set("Farine T55"),
        serde_json::from_value(json!({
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
        }))
        .expect("a change"),
    )
    .await
    .expect("changed");

    let (labels, _) = on
        .window_labels(&on_the_sheet(&[(COOKIE, 1)]))
        .await
        .expect("the labels");
    let pages = pages_of(&labels.pdf);
    let label = labels_of(&pages[0])[0];

    let text = pages[0].text_inside(label);
    for allergen in [
        "Mollusques",
        "Lupin",
        "Crustac\u{E9}s",
        "kamut",
        "macadamia",
    ] {
        assert!(text.contains(allergen), "{allergen}: {text}");
    }
    for run in &pages[0].runs {
        assert!(
            run.y < label.y + label.height - 5.0,
            "inside the label: {run:?}"
        );
    }
}

/// A page drawn as the fake of the tests draws it: its number, standing for a PNG.
struct PagesStandIn;

impl InvoicePages for PagesStandIn {
    async fn page_of(&self, pdf: &[u8], page: usize) -> Option<DrawnPage> {
        assert!(pdf.starts_with(b"%PDF"), "a PDF is drawn");
        Some(DrawnPage {
            png: format!("page {page}").into_bytes(),
            page,
            pages: None,
        })
    }
}

/// The labels written and held, the sheet asked drawn by the fake.
async fn written(
    on: &ExampleOnSqlite,
    documents: &WrittenDocuments,
    recipes: &[WindowLabelsOfARecipe],
    sheet: u32,
) -> Result<WindowLabelsWritten, Value> {
    let purchasing = on.purchasing.ports().await;
    let sqlite = LabellingOnSqlite::on(purchasing.unit, &on.database, &on.station_time);
    let (compositions, articles) = (sqlite.compositions(), sqlite.facts());
    write_window_labels_inner(
        &on.recipes.ports(),
        LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        },
        &on.station_time,
        documents,
        &PagesStandIn,
        recipes,
        sheet,
    )
    .await
    .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
}

fn documents() -> WrittenDocuments {
    WrittenDocuments::new(Arc::new(IdsInOrder::default()))
}

/// AC3: the tartelette raised to 6 beside the three others at 2, the count says "12 sur 16, 2
/// feuilles" and the PDF has two pages, the second holding the four labels left from its first
/// place; the second sheet asked is drawn.
#[tokio::test]
async fn ac3_twelve_labels_take_two_sheets_the_second_from_its_first_place() {
    let on = ExampleOnSqlite::loaded().await;
    let recipes = on_the_sheet(&[(TARTELETTE, 6), (FLAN, 2), (COOKIE, 2), (FINANCIER, 2)]);

    let shown = written(&on, &documents(), &recipes, 2)
        .await
        .expect("written");
    let (labels, _) = on.window_labels(&recipes).await.expect("the labels");
    let pages = pages_of(&labels.pdf);

    assert_eq!(shown.count_shown, "12 sur 16, 2 feuilles");
    assert_eq!((shown.sheet, shown.sheets), (2, 2));
    assert_eq!(
        shown.preview.map(|preview| preview.base64),
        Some("cGFnZSAy".to_string())
    );
    assert_eq!(pages.len(), 2);
    assert_eq!(labels_of(&pages[0]).len(), 8);
    let second = labels_of(&pages[1]);
    assert_eq!(
        (second.iter())
            .map(|clip| ((clip.x * 10.0).round(), (clip.y * 10.0).round()))
            .collect::<Vec<_>>(),
        [(0.0, 5.0), (1050.0, 5.0), (0.0, 745.0), (1050.0, 745.0)],
        "from the first place"
    );
    let names: Vec<String> = (second.iter())
        .map(|clip| pages[1].inside(*clip)[0].text.clone())
        .collect();
    assert_eq!(names, [COOKIE, COOKIE, FINANCIER, FINANCIER]);
}

/// AC3: no recipe left on the sheet, nothing is held to print, the count says "0 sur 8", and the
/// empty sheet is drawn; a sheet asked beyond the last shows the last.
#[tokio::test]
async fn ac3_no_recipe_left_nothing_is_held_and_the_count_says_0_sur_8() {
    let on = ExampleOnSqlite::loaded().await;

    let empty = written(&on, &documents(), &[], 1).await.expect("written");
    let beyond = written(&on, &documents(), &on_the_sheet(&[(TARTELETTE, 1)]), 3)
        .await
        .expect("written");

    assert_eq!(empty.document, None);
    assert_eq!(empty.count_shown, "0 sur 8");
    assert_eq!((empty.sheet, empty.sheets), (1, 1));
    assert!(empty.preview.is_some(), "the empty sheet drawn");
    assert_eq!(empty.said, None);
    assert_eq!(beyond.count_shown, "1 sur 8");
    assert_eq!(
        beyond.page_shown,
        "A4, 8 \u{E9}tiquettes de 105 \u{D7} 74 mm"
    );
    assert_eq!((beyond.sheet, beyond.sheets), (1, 1));
    assert!(beyond.document.is_some());
    assert_eq!(beyond.said.as_deref(), Some(TARTELETTE_SAID));
}

/// AC4: "Imprimer" with 2 sheets sends the labels held and 2 copies to the printer; the same
/// choices on the same day give the same bytes.
#[tokio::test]
async fn ac4_the_labels_held_are_printed_with_their_sheets_as_copies_and_the_same_day_gives_the_same_bytes()
 {
    let on = ExampleOnSqlite::loaded().await;
    let documents = documents();

    let shown = written(&on, &documents, &eight(), 1)
        .await
        .expect("written");
    let (again, _) = on.window_labels(&eight()).await.expect("the labels");
    let (once_more, _) = on.window_labels(&eight()).await.expect("the labels");
    let printers = FakePrinters::listing(&["Imprimante du bureau"], Some(0));
    let document = (shown.document.as_deref())
        .expect("held")
        .parse()
        .expect("an identifier");
    print_document_inner(&documents, &printers, document, "Imprimante du bureau", 2)
        .await
        .expect("printed");

    let printed = printers.printed();
    assert_eq!(printed.len(), 1);
    assert_eq!(printed[0].copies, 2);
    assert_eq!(printed[0].pdf, again.pdf, "the labels' bytes");
    assert_eq!(again.pdf, once_more.pdf, "the same bytes");
    assert_eq!(shown.count_shown, "8 sur 8");
}

/// A recipe of no label, or of more than 99, is refused on `labels`, nothing written.
#[tokio::test]
async fn a_recipe_of_no_label_or_of_more_than_99_is_refused() {
    let on = ExampleOnSqlite::loaded().await;

    for labels in [0, 100] {
        let refused = on
            .window_labels(&on_the_sheet(&[(TARTELETTE, labels)]))
            .await
            .expect_err("refused");
        assert_eq!(refused["kind"], json!("invalid_input"), "{refused}");
        assert_eq!(refused["data"]["field"], json!("labels"), "{refused}");
    }
}
