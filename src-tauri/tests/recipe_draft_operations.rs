//! The operation of the draft of a recipe read from a photo on Purchasing and Recipes in memory
//! (CPT-24.4): the sheet as read matched to the articles and the recipes the station keeps, the
//! draft answered as the screen shows it. Examples on the fictional sheet of the mockup, a lemon
//! and poppy seed cake.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use comptoir_journal::testing::at_once;
use comptoir_kernel::{Quantity, Unit};
use comptoir_lib::commands::draft_of_a_sheet_inner;
use comptoir_purchasing::ArticleType;
use comptoir_purchasing::testing::an_article;
use comptoir_recipes::testing::a_recipe;
use comptoir_recipes::{LineAsRead, PhotoShows, SheetAsRead, StepAsRead};
use costs_support::{Kept, Station};
use serde_json::{Value, json};
use uuid::Uuid;

const FLOUR: u128 = 0x101;
const EGGS: u128 = 0x102;
const BOX: u128 = 0x103;
const LEMON_CURD: u128 = 0x201;

fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn article(kept: Kept, last: u128, name: &str, r#type: ArticleType) -> Kept {
    kept.holding_article(
        an_article()
            .with_id(example_id(last).into())
            .named(name)
            .of_type(r#type)
            .dosed_in(Unit::Gram)
            .build(),
    )
}

/// A station with flour and whole eggs dosed in grams, a cake box, and a lemon curd.
fn station() -> Station {
    let kept = article(
        Kept::default(),
        FLOUR,
        "Farine T55",
        ArticleType::Ingredient,
    );
    let kept = article(kept, EGGS, "Oeufs entiers", ArticleType::Ingredient);
    let kept = article(kept, BOX, "Boîte à cake", ArticleType::Packaging);
    let curd = a_recipe()
        .with_id(example_id(LEMON_CURD).into())
        .named("Crème citron")
        .yielding(Quantity::of(1, Unit::Kilogram), None)
        .build();
    kept.holding_recipe(&curd).on("2026-12-03")
}

fn line(written: &str, quantity: &str, unit: &str, name: &str) -> LineAsRead {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    LineAsRead {
        written: written.to_string(),
        quantity: given(quantity),
        unit: given(unit),
        name: given(name),
        note: None,
        is_legible: true,
    }
}

fn step(text: &str, times: &[&str]) -> StepAsRead {
    StepAsRead {
        text: text.to_string(),
        times: times.iter().map(ToString::to_string).collect(),
    }
}

/// The draft of the sheet of the cake on the station, as JSON.
fn drafted(lines: Vec<LineAsRead>, steps: Vec<StepAsRead>) -> Value {
    let sheet = SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: Some("Cake citron pavot".to_string()),
        r#yield: Some("Pour 2 cakes".to_string()),
        lines,
        steps,
    };
    let station = station();
    let draft = at_once(draft_of_a_sheet_inner(&station.ports(), &sheet)).expect("a draft");
    serde_json::to_value(draft).expect("JSON")
}

fn grams(value: &str) -> Value {
    json!({ "value": value, "unit": "gram", "unitShown": "g" })
}

#[test]
fn ac1_a_line_the_search_answers_alone_is_that_article_in_the_quantity_read_with_its_icon() {
    let draft = drafted(vec![line("250 g farine", "250", "g", "farine")], vec![]);

    assert_eq!(
        draft["lines"][0],
        json!({
            "written": "250 g farine",
            "readShown": "Lu «\u{202F}250 g farine\u{202F}»",
            "content": {
                "kind": "article",
                "id": example_id(FLOUR).to_string(),
                "name": "Farine T55",
                "icon": "farine",
            },
            "quantity": grams("250"),
            "unitWritten": null,
            "note": null,
            "toReview": null,
            "toReviewShown": null,
        })
    );
    assert_eq!(draft["name"], "Cake citron pavot");
    assert_eq!(draft["linesToReview"], 0);
    assert_eq!(draft["linesToReviewShown"], Value::Null);
}

#[test]
fn a_line_named_as_a_recipe_is_that_recipe_with_its_icon_and_a_packaging_is_never_matched() {
    let draft = drafted(
        vec![
            line("300 g crème citron", "300", "g", "creme citron"),
            line("1 boîte à cake", "1", "", "boîte à cake"),
        ],
        vec![],
    );

    assert_eq!(
        draft["lines"][0]["content"],
        json!({
            "kind": "recipe",
            "id": example_id(LEMON_CURD).to_string(),
            "name": "Crème citron",
            "icon": "creme",
            "categoryId": null,
        })
    );
    assert_eq!(
        draft["lines"][1]["content"],
        json!({ "kind": "new_ingredient", "name": "boîte à cake", "unit": "piece", "icon": "boite" })
    );
}

#[test]
fn ac2_a_line_of_nothing_known_is_a_new_ingredient_in_the_unit_read_with_the_icon_its_name_suggests()
 {
    let draft = drafted(
        vec![
            line("20 g graines de pavot", "20", "g", "graines de pavot"),
            line("10 cl lait", "10", "cl", "lait entier"),
            line("2 citrons jaunes", "2", "", "citrons jaunes"),
        ],
        vec![],
    );

    let contents: Vec<&Value> = (0..3).map(|at| &draft["lines"][at]["content"]).collect();
    assert_eq!(
        contents,
        vec![
            &json!({ "kind": "new_ingredient", "name": "graines de pavot", "unit": "gram", "icon": "wheat" }),
            &json!({ "kind": "new_ingredient", "name": "lait entier", "unit": "millilitre", "icon": "milk" }),
            &json!({ "kind": "new_ingredient", "name": "citrons jaunes", "unit": "piece", "icon": "citron" }),
        ]
    );
    assert_eq!(
        draft["lines"][1]["quantity"],
        json!({ "value": "100", "unit": "millilitre", "unitShown": "ml" })
    );
}

#[test]
fn ac3_the_lines_to_review_say_their_reason_and_are_counted() {
    let mut illegible = line("1 pinc… s…", "", "", "");
    illegible.is_legible = false;
    let draft = drafted(
        vec![
            line("1 sachet levure", "1", "sachet", "levure"),
            line("4 oeufs", "4", "", "oeufs"),
            line("farine pour les moules", "", "", "farine"),
            illegible,
        ],
        vec![],
    );

    let reasons: Vec<&Value> = (0..4).map(|at| &draft["lines"][at]["toReview"]).collect();
    assert_eq!(
        reasons,
        vec![
            &json!("unknown_unit"),
            &json!("another_dimension"),
            &json!("no_quantity"),
            &json!("illegible"),
        ]
    );
    assert_eq!(draft["lines"][0]["unitWritten"], "sachet");
    assert_eq!(draft["linesToReview"], 4);
    assert_eq!(draft["linesToReviewShown"], "4 lignes à revoir");
    assert_eq!(
        draft["lines"][0]["toReviewShown"],
        "Unité «\u{202F}sachet\u{202F}» inconnue\u{202F}: tape la quantité, ou laisse la ligne."
    );
    assert_eq!(
        draft["lines"][3]["toReviewShown"],
        "Tape l'article, ou laisse la ligne."
    );
    assert_eq!(
        draft["toReviewLeftShown"],
        json!([
            null,
            "1 ligne à revoir",
            "2 lignes à revoir",
            "3 lignes à revoir",
            "4 lignes à revoir"
        ])
    );
}

#[test]
fn ac4_the_yield_and_the_times_are_read_and_a_time_unread_is_left_empty() {
    let draft = drafted(
        vec![],
        vec![
            step("Blanchir les oeufs et le sucre.", &["10 min"]),
            step("Cuire.", &["45 min four ventilé"]),
            step("Laisser reposer.", &["une nuit"]),
        ],
    );

    assert_eq!(
        draft["yield"],
        json!({
            "written": "Pour 2 cakes",
            "quantity": { "value": "2", "unit": "piece", "unitShown": "pièces" },
            "noun": "cakes",
        })
    );
    assert_eq!(
        draft["steps"],
        json!([
            { "text": "Blanchir les oeufs et le sucre.", "workingMinutes": 10, "workingShown": "10 min", "appliance": null },
            { "text": "Cuire.", "workingMinutes": null, "workingShown": null, "appliance": { "name": "Four ventilé", "minutes": 45, "timeShown": "45 min" } },
            { "text": "Laisser reposer.", "workingMinutes": null, "workingShown": null, "appliance": null },
        ])
    );
}
