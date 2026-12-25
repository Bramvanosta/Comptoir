//! The product labels (CPT-26.12) on the example data on SQLite, at noon on 30 November 2026 at the
//! venue, read back with a reader of PDF: the sheets, the place of each label to the tenth of a
//! millimetre and its text (AC2), the size of every text by the metrics of its font and the label
//! holding inside its size, the short declaration and the label left out (AC3), the day the batch
//! was made and the same bytes (AC4); held as a document and printed on the fake printers. No test
//! reaches a printer of the system. Every recipe, article and figure is an example of a fictional
//! pastry shop, "Recette mi-longue exemple" and "Recette longue exemple" two recipes of these
//! tests added to the set.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use std::collections::BTreeMap;
use std::sync::Arc;

use comptoir_example_data::{
    ExampleAllergen, ExampleAllergens, ExampleArticle, ExampleArticleType, ExampleCereal,
    ExampleComponent, ExampleData, ExampleIngredient, ExampleNut, ExampleNutrition, ExampleRecipe,
    ExampleValuesSource, ExampleYield, example_data,
};
use comptoir_journal::testing::IdsInOrder;
use comptoir_kernel::{Quantity, Ratio, Unit};
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{
    DrawnPage, InvoicePages, print_document_inner, write_product_labels_inner,
};
use comptoir_lib::contract::{ProductLabelsOfARecipe, ProductLabelsWritten};
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::printing::WrittenDocuments;
use comptoir_lib::printing::testing::FakePrinters;
use labelling_support::{ExampleOnSqlite, recipe_of_the_set};
use lopdf::{Document, Encoding, Object};
use serde_json::{Value, json};
use uuid::Uuid;

const TARTELETTE: &str = "Tartelette citron meringu\u{E9}e";
const COOKIE: &str = "Cookie chocolat";
const MID: &str = "Recette mi-longue exemple";
const LONG: &str = "Recette longue exemple";

/// What the sheet says of the tartelette, whose citron vert is not typed.
const TARTELETTE_SAID: &str = "Tartelette citron meringu\u{E9}e\u{A0}: citron vert, allerg\u{E8}nes et valeurs pas saisis. Ses \u{E9}tiquettes impriment ce qui est connu.";

/// The faces of the text the labels are set in, as `comptoir-typeset` embeds them.
const INTER_REGULAR: &[u8] = include_bytes!("../crates/typeset/fonts/inter/Inter-Regular.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../crates/typeset/fonts/inter/Inter-Bold.ttf");

/// The least x-height of article 13(2) of Regulation (EU) 1169/2011, in millimetres.
const LEAST_X_HEIGHT: f64 = 1.2;

// ---------- the two recipes of the tests ----------

fn id(kind: u32, count: u32) -> Uuid {
    Uuid::parse_str(&format!("7{kind}000000-0000-4000-8000-{count:012}")).expect("an identifier")
}

fn grams(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|_| panic!("{text} is a figure"))
}

/// An ingredient of the tests, its name on the label given, its allergens, and the values of
/// `AL-R-produit-court` per 100 g: 403 kcal and 1 684 kJ by Annex XIV, 24 g of fat, 13 g of
/// saturates, 40 g of carbohydrate, 31 g of sugars, 6,8 g of protein and 0,11 g of salt.
fn article(
    set: &ExampleData,
    count: u32,
    label_name: &'static str,
    contained: Vec<ExampleAllergen>,
    cereals: Vec<ExampleCereal>,
    nuts: Vec<ExampleNut>,
) -> ExampleArticle {
    ExampleArticle {
        id: id(1, count),
        name: name_of(label_name),
        r#type: ExampleArticleType::Ingredient,
        unit: Unit::Gram,
        piece_weight: None,
        allergens: Some(ExampleAllergens {
            contained,
            traces: Vec::new(),
            cereals,
            nuts,
        }),
        nutrition: Some(ExampleNutrition {
            energy: grams("403"),
            fat: grams("24"),
            saturates: grams("13"),
            carbohydrate: grams("40"),
            sugars: grams("31"),
            protein: grams("6,8"),
            salt: grams("0,11"),
            source: ExampleValuesSource::Estimated,
            date: set.today,
            offer_id: None,
        }),
        label_name: Some(label_name),
    }
}

/// The name of an article of the tests: its name on the label up to its own list, its first
/// letter raised.
fn name_of(label_name: &str) -> &'static str {
    let before = label_name.split(" (").next().unwrap_or(label_name);
    let mut letters = before.chars();
    let first = letters
        .next()
        .map(|letter| letter.to_uppercase().collect::<String>());
    Box::leak(format!("{}{}", first.unwrap_or_default(), letters.as_str()).into_boxed_str())
}

/// A recipe of the tests in the category of the entremets, ten pieces of 90 g after baking: its
/// values per 100 g those of its articles.
fn recipe(
    set: &ExampleData,
    count: u32,
    name: &'static str,
    parts: &[(Uuid, u32)],
) -> ExampleRecipe {
    let entremets = (set.recipes.iter())
        .find(|recipe| recipe.name == "Entremets framboise")
        .expect("the entremets of the set");
    ExampleRecipe {
        id: id(2, count),
        name,
        category_id: entremets.category_id,
        r#yield: ExampleYield {
            quantity: Quantity::of(Ratio::from(10), Unit::Piece),
            noun: Some("pi\u{E8}ces"),
        },
        icon: entremets.icon,
        piece_weight_after_baking: Some(Quantity::of(
            Ratio::from(i64::from(
                parts.iter().map(|(_, weight)| weight).sum::<u32>() / 10,
            )),
            Unit::Gram,
        )),
        without_nutrition_values: false,
        components: (parts.iter().enumerate())
            .map(|(at, (article, weight))| {
                ExampleComponent::Ingredient(ExampleIngredient {
                    id: id(3, count * 100 + u32::try_from(at).expect("a few")),
                    article_id: *article,
                    quantity: Quantity::of(Ratio::from(i64::from(*weight)), Unit::Gram),
                    note: None,
                    loss: None,
                    on_demand: false,
                })
            })
            .collect(),
        steps: Vec::new(),
    }
}

/// The set with "Recette mi-longue exemple", the list of `AL-R-produit-court` in five compound
/// articles and two more, a sablé and a décor, so that its label fits only with the short
/// declaration (gap G-26.12-4), and "Recette longue exemple", thirty
/// articles with long names on the label, which does not fit even so.
fn with_the_recipes_of_the_tests() -> ExampleData {
    use ExampleAllergen::{Eggs, Gluten, Milk, Nuts, Soybeans};
    let mut set = example_data();
    let mid = [
        article(
            &set,
            1,
            "biscuit joconde (poudre d'*amande*, sucre glace, *\u{153}ufs*, farine de *bl\u{E9}*, *beurre*)",
            vec![Gluten, Eggs, Milk, Nuts],
            vec![ExampleCereal::Wheat],
            vec![ExampleNut::Almonds],
        ),
        article(
            &set,
            2,
            "mousse au chocolat (chocolat noir 64 % (p\u{E2}te de cacao, sucre, beurre de cacao, \u{E9}mulsifiant : l\u{E9}cithine de *soja*, *lait* entier en poudre), cr\u{E8}me (*lait*), *\u{153}ufs*, sucre)",
            vec![Eggs, Soybeans, Milk],
            Vec::new(),
            Vec::new(),
        ),
        article(
            &set,
            3,
            "insert framboise (framboise, sucre, pectine)",
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
        article(
            &set,
            4,
            "pralin\u{E9} (*noisettes*, sucre)",
            vec![Nuts],
            Vec::new(),
            vec![ExampleNut::Hazelnuts],
        ),
        article(
            &set,
            5,
            "gla\u{E7}age (sucre, cr\u{E8}me (*lait*), sirop de glucose, cacao maigre en poudre, g\u{E9}latine)",
            vec![Milk],
            Vec::new(),
            Vec::new(),
        ),
        article(
            &set,
            6,
            "sabl\u{E9} breton (farine de *bl\u{E9}*, *beurre*, sucre, jaune d'*\u{153}uf*, sel)",
            vec![Gluten, Eggs, Milk],
            vec![ExampleCereal::Wheat],
            Vec::new(),
        ),
        article(
            &set,
            7,
            "d\u{E9}cor (sucre glace, amidon de ma\u{EF}s, colorant : carmin)",
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    ];
    let long: Vec<ExampleArticle> = (1..=30)
        .map(|count| {
            let name: &'static str = Box::leak(
                format!("article exemple num\u{E9}ro {count} au nom long sur l'\u{E9}tiquette d'un cas fictif")
                    .into_boxed_str(),
            );
            article(&set, 100 + count, name, Vec::new(), Vec::new(), Vec::new())
        })
        .collect();
    let mid_parts: Vec<(Uuid, u32)> = mid
        .iter()
        .map(|one| one.id)
        .zip([300, 250, 150, 100, 100, 60, 40])
        .collect();
    let long_parts: Vec<(Uuid, u32)> = long.iter().map(|one| (one.id, 30)).collect();
    let recipes = [
        recipe(&set, 1, MID, &mid_parts),
        recipe(&set, 2, LONG, &long_parts),
    ];
    set.articles.extend(mid);
    set.articles.extend(long);
    set.recipes.extend(recipes);
    set
}

fn of_the_tests(name: &str) -> Uuid {
    match name {
        MID => id(2, 1),
        LONG => id(2, 2),
        name => recipe_of_the_set(name),
    }
}

/// The recipes given, each with its labels, none for a recipe just added.
fn on_the_sheet(recipes: &[(&str, Option<u32>)]) -> Vec<ProductLabelsOfARecipe> {
    (recipes.iter())
        .map(|(name, labels)| ProductLabelsOfARecipe {
            recipe_id: of_the_tests(name),
            labels: *labels,
        })
        .collect()
}

// ---------- the PDF read back ----------

/// A text as a test compares it: every space, the narrow ones among them, as one space.
fn normalized(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{A0}' || c == '\u{202F}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A run of text as the page draws it, from its origin, in millimetres from the left and from the
/// top; its size in points and whether its face is the bold.
#[derive(Debug, Clone)]
struct Placed {
    text: String,
    x: f64,
    y: f64,
    size: f64,
    bold: bool,
}

/// A rectangle a page clips to, in millimetres from the left and from the top: a label.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Clip {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug)]
struct PageRead {
    size: (f64, f64),
    runs: Vec<Placed>,
    clips: Vec<Clip>,
}

impl PageRead {
    fn inside(&self, clip: Clip) -> Vec<&Placed> {
        (self.runs.iter())
            .filter(|run| {
                run.x >= clip.x
                    && run.x < clip.x + clip.width
                    && run.y >= clip.y
                    && run.y < clip.y + clip.height
            })
            .collect()
    }

    /// The text of a label, its runs joined in the order drawn, those of a line as they are, a
    /// line after the other with a space.
    fn text_inside(&self, clip: Clip) -> String {
        let mut text = String::new();
        let mut line: Option<f64> = None;
        for run in self.inside(clip) {
            if line.is_some_and(|y| (y - run.y).abs() > 0.1) {
                text.push(' ');
            }
            line = Some(run.y);
            text.push_str(&run.text);
        }
        normalized(&text)
    }
}

type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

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

fn number(operands: &[Object], at: usize) -> f64 {
    (operands.get(at)).map_or(0.0, |one| one.as_float_f64().unwrap_or(0.0))
}

fn matrix_of(operands: &[Object]) -> Matrix {
    [0, 1, 2, 3, 4, 5].map(|at| number(operands, at))
}

/// The pages of a PDF read back, in their order: their runs of text with the size each is drawn
/// at, the text matrix and the page's matrix applied, and the rectangles they clip to.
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
            let fonts = document
                .get_page_fonts(page)
                .expect("the fonts of the page");
            let encodings: BTreeMap<Vec<u8>, Encoding> = (fonts.iter())
                .filter_map(|(name, font)| {
                    Some((name.clone(), font.get_font_encoding(&document).ok()?))
                })
                .collect();
            let bold: BTreeMap<Vec<u8>, bool> = (fonts.iter())
                .map(|(name, font)| {
                    let base = font
                        .get(b"BaseFont")
                        .and_then(Object::as_name)
                        .unwrap_or_default();
                    (name.clone(), String::from_utf8_lossy(base).contains("Bold"))
                })
                .collect();
            let content = document
                .get_and_decode_page_content(page)
                .expect("the content");
            let (mut ctm, mut saved, mut tm, mut line) = (IDENTITY, Vec::new(), IDENTITY, IDENTITY);
            let (mut encoding, mut font_size, mut is_bold) = (None, 0.0, false);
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
                        let name = (operands.first()).and_then(|name| name.as_name().ok());
                        encoding = name.and_then(|name| encodings.get(name));
                        is_bold = name
                            .and_then(|name| bold.get(name))
                            .copied()
                            .unwrap_or(false);
                        font_size = number(operands, 1);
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
                            text,
                            x: mm(at[4]),
                            y: size.1 - mm(at[5]),
                            size: font_size * at[2].hypot(at[3]),
                            bold: is_bold,
                        });
                    }
                    _ => {}
                }
            }
            PageRead { size, runs, clips }
        })
        .collect()
}

/// The labels of a page: the rectangles of 70 × 42,3 mm it clips to, from the top, then from the
/// left.
fn labels_of(page: &PageRead) -> Vec<Clip> {
    let mut labels: Vec<Clip> = (page.clips.iter())
        .filter(|clip| (clip.width - 70.0).abs() < 0.3 && (clip.height - 42.3).abs() < 0.3)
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

/// The x-height of a face over its size, by its metrics: `sxHeight` of its table `OS/2` over
/// `unitsPerEm` of its table `head`.
fn x_height_of(face: &[u8]) -> f64 {
    let be16 = |at: usize| u16::from_be_bytes([face[at], face[at + 1]]);
    let be32 = |at: usize| u32::from_be_bytes([face[at], face[at + 1], face[at + 2], face[at + 3]]);
    let table = |tag: &[u8; 4]| {
        (0..usize::from(be16(4)))
            .map(|at| 12 + 16 * at)
            .find(|record| &face[*record..*record + 4] == tag)
            .map(|record| usize::try_from(be32(record + 8)).expect("an offset"))
            .expect("the table")
    };
    let units_per_em = f64::from(be16(table(b"head") + 18));
    let x_height = f64::from(be16(table(b"OS/2") + 86));
    x_height / units_per_em
}

/// The x-height a run is drawn at, in millimetres.
fn x_height(run: &Placed) -> f64 {
    let face = if run.bold { INTER_BOLD } else { INTER_REGULAR };
    run.size * 25.4 / 72.0 * x_height_of(face)
}

// ---------- the tests ----------

/// The sheet of `AL-imprimer-produit`: the tartelette at 12, the cookie added after it.
fn tartelette_and_cookie() -> Vec<ProductLabelsOfARecipe> {
    on_the_sheet(&[(TARTELETTE, None), (COOKIE, None)])
}

/// AC1: the tartelette starts at 12, the pieces of its batch; the cookie added after it at 9,
/// what is left of the sheet of 21 though its batch gives 24; the sheet says what the tartelette
/// misses.
#[tokio::test]
async fn ac1_the_tartelette_starts_at_12_and_the_cookie_at_9_what_is_left() {
    let on = ExampleOnSqlite::loaded().await;

    let (_, alone, _) = on
        .product_labels(&on_the_sheet(&[(TARTELETTE, None)]), None)
        .await
        .expect("labels");
    let (_, both, said) = on
        .product_labels(&tartelette_and_cookie(), None)
        .await
        .expect("labels");

    assert_eq!(alone[0].labels, 12);
    assert_eq!(
        both.iter().map(|row| row.labels).collect::<Vec<_>>(),
        [12, 9]
    );
    assert!(
        both.iter()
            .all(|row| row.shown.is_none() && !row.does_not_fit)
    );
    assert_eq!(said, [TARTELETTE_SAID]);
}

/// AC2: that sheet is one A4 page of 21 labels of 70 × 42,3 mm, three columns at 0, 70 and 140 mm
/// and seven rows from 0,45 mm at a pitch of 42,3 mm, to the tenth of a millimetre.
#[tokio::test]
async fn ac2_twenty_one_labels_of_70_by_42_3_mm_three_by_seven_from_0_45_mm() {
    let on = ExampleOnSqlite::loaded().await;

    let (labels, _, _) = on
        .product_labels(&tartelette_and_cookie(), None)
        .await
        .expect("labels");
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
            let hundredth = |mm: f64| (mm * 100.0).round() / 100.0;
            (
                hundredth(clip.x),
                hundredth(clip.y),
                hundredth(clip.width),
                hundredth(clip.height),
            )
        })
        .collect();
    let expected: Vec<(f64, f64, f64, f64)> = (0..7)
        .flat_map(|row| {
            [0.0, 70.0, 140.0].map(|column| {
                let top = (45.0 + 423.0 * f64::from(row) * 10.0) / 100.0;
                (column, (top * 100.0).round() / 100.0, 70.0, 42.3)
            })
        })
        .collect();
    assert_eq!(placed, expected, "each label at its place");
    assert_eq!(labels.file_name, "\u{C9}tiquettes produit.pdf");
}

/// AC2: the cookie's label says its name, its list with its allergens in bold, its trace, its
/// declaration in the words of Annex XV and its foot, word for word; the tartelette's its own.
#[tokio::test]
async fn ac2_the_cookie_says_its_list_its_trace_its_declaration_and_its_foot() {
    let on = ExampleOnSqlite::loaded().await;

    let (labels, _, _) = on
        .product_labels(&tartelette_and_cookie(), None)
        .await
        .expect("labels");
    let pages = pages_of(&labels.pdf);
    let page = &pages[0];
    let clips = labels_of(page);
    let texts: Vec<String> = clips.iter().map(|clip| page.text_inside(*clip)).collect();

    let cookie = normalized(
        "Cookie chocolat \
         Ingr\u{E9}dients : farine de bl\u{E9}, chocolat noir 64 % (p\u{E2}te de cacao, sucre, beurre de cacao, \u{E9}mulsifiant : l\u{E9}cithine de soja, lait entier en poudre), beurre, sucre, \u{153}ufs. \
         Peut contenir : fruits \u{E0} coque. \
         Pour 100 g : \u{E9}nergie 2 157 kJ / 517 kcal ; mati\u{E8}res grasses 33 g, dont acides gras satur\u{E9}s 20 g ; glucides 47 g, dont sucres 25 g ; prot\u{E9}ines 7,2 g ; sel 0,06 g. \
         P\u{E2}tisserie exemple, fait le 30 nov. 2026",
    );
    for (at, text) in texts.iter().enumerate().skip(12) {
        assert_eq!(*text, cookie, "the cookie's label {at}");
    }
    for text in texts.iter().take(12) {
        assert!(text.starts_with(TARTELETTE), "{text}");
        assert!(
            text.contains("Pour 100 g : \u{E9}nergie 2 065 kJ / 494 kcal"),
            "{text}"
        );
        assert!(
            text.ends_with("P\u{E2}tisserie exemple, fait le 30 nov. 2026"),
            "{text}"
        );
    }
    // The allergens of the list in bold, the rest of it in the regular.
    let runs = page.inside(clips[12]);
    let bold: Vec<String> = (runs.iter())
        .filter(|run| run.bold)
        .flat_map(|run| {
            run.text
                .split([' ', ',', '.', '(', ')'])
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|word| !word.is_empty())
        .collect();
    for word in [
        "Cookie",
        "Ingr\u{E9}dients",
        "bl\u{E9}",
        "soja",
        "lait",
        "beurre",
        "\u{153}ufs",
    ] {
        assert!(bold.contains(&word.to_string()), "{word} in bold: {bold:?}");
    }
    for word in ["farine", "chocolat", "sucre", "Peut", "Pour"] {
        assert!(
            !bold.iter().any(|one| one == word && word != "chocolat"),
            "{word} not in bold"
        );
    }
}

/// AC3: every text of the tartelette's label and of the cookie's is drawn at an x-height of 1,2 mm
/// at least, its size times `sxHeight` over `unitsPerEm` of its face, and the label holds inside
/// its 70 × 42,3 mm, its foot above its padding.
#[tokio::test]
async fn ac3_every_text_keeps_an_x_height_of_1_2_mm_and_the_label_holds_inside_its_size() {
    let on = ExampleOnSqlite::loaded().await;

    let (labels, _, _) = on
        .product_labels(&tartelette_and_cookie(), None)
        .await
        .expect("labels");
    let pages = pages_of(&labels.pdf);
    let page = &pages[0];

    assert!(!page.runs.is_empty());
    for run in &page.runs {
        assert!(
            x_height(run) >= LEAST_X_HEIGHT,
            "{:.3} mm: {run:?}",
            x_height(run)
        );
    }
    for clip in labels_of(page) {
        let runs = page.inside(clip);
        let foot = runs.last().expect("a foot");
        assert!(
            foot.text.trim_start().starts_with("P\u{E2}tisserie"),
            "{foot:?}"
        );
        for run in &runs {
            assert!(
                run.x >= clip.x + 2.4 && run.x < clip.x + clip.width - 2.4,
                "inside: {run:?} in {clip:?}"
            );
            assert!(
                run.y <= clip.y + clip.height - 2.2 + 0.05,
                "above the padding: {run:?} in {clip:?}"
            );
        }
    }
}

/// AC3: "Recette mi-longue exemple" added holds with the short declaration in the words of Annex
/// XV, "sucres" without "glucides" nor "protéines", its row saying "avec la déclaration courte"
/// unflagged and the sheet why; "Recette longue exemple" added is flagged at 0, the sheet saying
/// it does not fit even with the short declaration, and the sheet leaves it out.
#[tokio::test]
async fn ac3_the_mid_recipe_takes_the_short_declaration_and_the_long_one_is_left_out_at_0() {
    let on = ExampleOnSqlite::loaded_with(&with_the_recipes_of_the_tests()).await;

    let (labels, rows, said) = on
        .product_labels(
            &on_the_sheet(&[(TARTELETTE, None), (MID, None), (LONG, Some(1))]),
            None,
        )
        .await
        .expect("labels");
    let pages = pages_of(&labels.pdf);
    let page = &pages[0];
    let clips = labels_of(page);
    let texts: Vec<String> = clips.iter().map(|clip| page.text_inside(*clip)).collect();

    assert_eq!(
        rows.iter().map(|row| row.labels).collect::<Vec<_>>(),
        [12, 9, 0]
    );
    assert_eq!(
        rows[1].shown.as_deref(),
        Some("avec la d\u{E9}claration courte")
    );
    assert!(!rows[1].does_not_fit);
    assert_eq!(
        rows[2].shown.as_deref(),
        Some("ne tient pas sur l'\u{E9}tiquette")
    );
    assert!(rows[2].does_not_fit);
    assert_eq!(
        said,
        [
            TARTELETTE_SAID.to_string(),
            "Recette mi-longue exemple\u{A0}: avec toute sa d\u{E9}claration, elle ne tient pas. Elle s'imprime avec la d\u{E9}claration courte\u{A0}: \u{E9}nergie, mati\u{E8}res grasses, acides gras satur\u{E9}s, sucres et sel.".to_string(),
            "Recette longue exemple\u{A0}: m\u{EA}me avec la d\u{E9}claration courte, son \u{E9}tiquette ne tient pas sans r\u{E9}duire le texte sous 1,2\u{A0}mm de hauteur de x. Elle n'est pas imprim\u{E9}e.".to_string(),
        ]
    );
    assert_eq!(clips.len(), 21);
    let short = "Pour 100 g : \u{E9}nergie 1 684 kJ / 403 kcal ; mati\u{E8}res grasses 24 g, dont acides gras satur\u{E9}s 13 g ; sucres 31 g ; sel 0,11 g.";
    for text in &texts[12..21] {
        assert!(text.starts_with(MID), "{text}");
        assert!(text.contains(short), "{text}");
        assert!(
            !text.contains("glucides") && !text.contains("prot\u{E9}ines"),
            "{text}"
        );
        assert!(text.contains("lait entier en poudre"), "{text}");
    }
    assert!(
        page.runs
            .iter()
            .all(|run| !run.text.contains("longue exemple") || run.text.contains("mi-longue"))
    );
    for clip in &clips[12..21] {
        for run in page.inside(*clip) {
            assert!(x_height(run) >= LEAST_X_HEIGHT, "{run:?}");
            assert!(
                run.y <= clip.y + clip.height - 2.2 + 0.05,
                "above the padding: {run:?}"
            );
        }
    }
}

/// AC4: "Fait le" changed to 1 December 2026, every label says it; the same choices on the same
/// day give the same bytes; a text that is no day is refused on `made`.
#[tokio::test]
async fn ac4_the_day_made_is_on_every_label_and_the_same_choices_give_the_same_bytes() {
    let on = ExampleOnSqlite::loaded().await;

    let (first, _, _) = on
        .product_labels(&tartelette_and_cookie(), Some("1er d\u{E9}c. 2026"))
        .await
        .expect("labels");
    let (again, _, _) = on
        .product_labels(&tartelette_and_cookie(), Some("1/12/2026"))
        .await
        .expect("labels");
    let refused = on
        .product_labels(&tartelette_and_cookie(), Some("31 nov."))
        .await
        .expect_err("refused");
    let pages = pages_of(&first.pdf);

    for clip in labels_of(&pages[0]) {
        assert!(
            pages[0]
                .text_inside(clip)
                .ends_with("P\u{E2}tisserie exemple, fait le 1er d\u{E9}c. 2026"),
            "{}",
            pages[0].text_inside(clip)
        );
    }
    assert_eq!(first.pdf, again.pdf, "the same bytes");
    assert_eq!(refused["kind"], json!("invalid_input"), "{refused}");
    assert_eq!(refused["data"]["field"], json!("made"), "{refused}");
}

/// A recipe of more than 99 labels is refused on `labels`, nothing written.
#[tokio::test]
async fn a_recipe_of_more_than_99_labels_is_refused() {
    let on = ExampleOnSqlite::loaded().await;

    let refused = on
        .product_labels(&on_the_sheet(&[(TARTELETTE, Some(100))]), None)
        .await
        .expect_err("refused");

    assert_eq!(refused["kind"], json!("invalid_input"), "{refused}");
    assert_eq!(refused["data"]["field"], json!("labels"), "{refused}");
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

async fn written(
    on: &ExampleOnSqlite,
    documents: &WrittenDocuments,
    recipes: &[ProductLabelsOfARecipe],
    sheet: u32,
) -> Result<ProductLabelsWritten, Value> {
    let purchasing = on.purchasing.ports().await;
    let sqlite = LabellingOnSqlite::on(purchasing.unit, &on.database, &on.station_time);
    let (compositions, articles) = (sqlite.compositions(), sqlite.facts());
    write_product_labels_inner(
        LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        },
        purchasing.unit,
        &on.station_time,
        documents,
        &PagesStandIn,
        recipes,
        None,
        sheet,
    )
    .await
    .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
}

/// The sheet as the format shows it: "21 sur 21", "30 nov. 2026", the rows and what the sheet
/// says; the cookie raised to 24, "36 sur 42, 2 feuilles", the second sheet drawn; "Imprimer"
/// sends the labels held to the printer with their copies.
#[tokio::test]
async fn the_sheet_says_its_count_its_day_and_prints_the_labels_held() {
    let on = ExampleOnSqlite::loaded().await;
    let documents = WrittenDocuments::new(Arc::new(IdsInOrder::default()));

    let shown = written(&on, &documents, &tartelette_and_cookie(), 1)
        .await
        .expect("written");
    let two = written(
        &on,
        &documents,
        &on_the_sheet(&[(TARTELETTE, Some(12)), (COOKIE, Some(24))]),
        2,
    )
    .await
    .expect("written");
    let (again, _, _) = on
        .product_labels(&tartelette_and_cookie(), None)
        .await
        .expect("labels");
    let printers = FakePrinters::listing(&["Imprimante du bureau"], Some(0));
    let document = (shown.document.as_deref())
        .expect("held")
        .parse()
        .expect("an identifier");
    print_document_inner(&documents, &printers, document, "Imprimante du bureau", 2)
        .await
        .expect("printed");

    assert_eq!(shown.count_shown, "21 sur 21");
    assert_eq!(
        shown.page_shown,
        "A4, 21 \u{E9}tiquettes de 70 \u{D7} 42,3 mm"
    );
    assert_eq!(shown.made_shown, "30 nov. 2026");
    assert_eq!(shown.said, [TARTELETTE_SAID]);
    assert_eq!(two.count_shown, "36 sur 42, 2 feuilles");
    assert_eq!((two.sheet, two.sheets), (2, 2));
    assert_eq!(
        two.preview.map(|preview| preview.base64),
        Some("cGFnZSAy".to_string())
    );
    let printed = FakePrinters::printed(&printers);
    assert_eq!(printed.len(), 1);
    assert_eq!(printed[0].copies, 2);
    assert_eq!(printed[0].pdf, again.pdf, "the labels' bytes");
}
