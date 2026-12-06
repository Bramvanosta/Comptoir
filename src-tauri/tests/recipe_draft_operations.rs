//! The operation of the draft of a recipe read from a photo on Purchasing and Recipes in memory
//! (CPT-24.4): the sheet as read matched to the articles and the recipes the station keeps, the
//! draft answered as the screen shows it. Examples on the fictional sheet of the mockup, a lemon
//! and poppy seed cake.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use comptoir_journal::testing::at_once;
use comptoir_kernel::{Quantity, Unit};
use comptoir_lib::commands::draft_of_a_sheet_inner;
use comptoir_profitability::testing::an_appliance;
use comptoir_purchasing::ArticleType;
use comptoir_purchasing::testing::an_article;
use comptoir_recipes::testing::{a_category, a_recipe};
use comptoir_recipes::{
    ApplianceAsRead, LineAsRead, PhotoShows, ReadAndProposed, SheetAsRead, StepAsRead, TimeAsRead,
};
use costs_support::{Kept, Station};
use serde_json::{Value, json};
use uuid::Uuid;

const FLOUR: u128 = 0x101;
const EGGS: u128 = 0x102;
const BOX: u128 = 0x103;
const LEMON_CURD: u128 = 0x201;
const BISCUITS: u128 = 0x301;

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

/// A station with flour and whole eggs dosed in grams, a cake box, a lemon curd, and the category
/// Biscuits.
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
    let biscuits = a_category()
        .with_id(example_id(BISCUITS).into())
        .named("Biscuits")
        .build();
    kept.holding_recipe(&curd)
        .holding_category(&biscuits)
        .on("2026-12-03")
}

fn line(written: &str, quantity: &str, unit: &str, name: &str) -> LineAsRead {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    LineAsRead {
        written: written.to_string(),
        quantity: given(quantity),
        unit: given(unit),
        name: ReadAndProposed {
            written: given(name),
            proposed: None,
        },
        note: None,
        is_legible: true,
    }
}

fn step(text: &str) -> StepAsRead {
    StepAsRead {
        text: ReadAndProposed::as_written(text),
        ..StepAsRead::default()
    }
}

fn time(written: &str, minutes: i64) -> Option<TimeAsRead> {
    Some(TimeAsRead {
        written: written.to_string(),
        minutes,
    })
}

/// The draft of the sheet of the cake on the station, as JSON.
fn drafted(lines: Vec<LineAsRead>, steps: Vec<StepAsRead>) -> Value {
    drafted_from(SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: ReadAndProposed::as_written("Cake citron pavot"),
        r#yield: Some("Pour 2 cakes".to_string()),
        category: None,
        lines,
        steps,
    })
}

/// The draft of a sheet on the station, as JSON.
fn drafted_from(sheet: SheetAsRead) -> Value {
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
            "isInterpreted": false,
            "quantity": grams("250"),
            "unitWritten": null,
            "note": null,
            "toReview": null,
            "toReviewShown": null,
        })
    );
    assert_eq!(draft["name"], "Cake citron pavot");
    assert_eq!(draft["nameReadShown"], Value::Null);
    assert_eq!(draft["category"], Value::Null);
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
        json!({ "kind": "new_ingredient", "name": "Boîte à cake", "unit": "piece", "icon": "boite" })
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
            &json!({ "kind": "new_ingredient", "name": "Graines de pavot", "unit": "gram", "icon": "nut" }),
            &json!({ "kind": "new_ingredient", "name": "Lait entier", "unit": "millilitre", "icon": "milk" }),
            &json!({ "kind": "new_ingredient", "name": "Citrons jaunes", "unit": "piece", "icon": "citron" }),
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
            StepAsRead {
                working: time("10 min", 10),
                ..step("Blanchir les oeufs et le sucre.")
            },
            StepAsRead {
                appliance: Some(ApplianceAsRead {
                    name: "Four ventilé".to_string(),
                    time: time("45 min", 45).expect("a time"),
                }),
                ..step("Cuire.")
            },
            StepAsRead {
                resting: time("une nuit", 720),
                ..step("Laisser reposer.")
            },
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
    let none = json!({
        "textReadShown": null,
        "readShown": null,
        "workingMinutes": null,
        "workingShown": null,
        "restingMinutes": null,
        "restingShown": null,
        "appliance": null,
    });
    let with = |text: &str, more: Value| {
        let mut step = none.clone();
        step["text"] = json!(text);
        for (key, value) in more.as_object().expect("an object") {
            step[key] = value.clone();
        }
        step
    };
    assert_eq!(
        draft["steps"],
        json!([
            with(
                "Blanchir les oeufs et le sucre.",
                json!({ "workingMinutes": 10, "workingShown": "10 min" })
            ),
            with(
                "Cuire.",
                json!({ "appliance": { "name": "Four ventilé", "applianceId": null, "minutes": 45, "timeShown": "45 min" } })
            ),
            with("Laisser reposer.", json!({})),
        ])
    );
}

/// A fictional brioche written short, as the reading reads it and proposes it.
fn the_brioche(category: &str) -> SheetAsRead {
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: ReadAndProposed::proposing("Recette brioche", "Brioche"),
        r#yield: None,
        category: Some(category.to_string()),
        lines: vec![LineAsRead {
            name: ReadAndProposed::proposing("farine", "Farine T55"),
            note: Some("dont 25 g mis de côté".to_string()),
            ..line("500 g farine, → 25g (475g restants)", "500", "g", "farine")
        }],
        steps: vec![
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "laisser pousser 1h à 1h15 a température",
                    "Laisser pousser 1 h à 1 h 15 à température ambiante.",
                ),
                resting: time("1h à 1h15", 75),
                ..StepAsRead::default()
            },
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "petrir encore 8 a 12 min",
                    "Pétrir encore 8 à 12 min.",
                ),
                appliance: Some(ApplianceAsRead {
                    name: "pétrin".to_string(),
                    time: time("8 a 12 min", 12).expect("a time"),
                }),
                ..StepAsRead::default()
            },
        ],
    }
}

#[test]
fn recette_rc5_entries_9_10_and_13_what_differs_from_the_sheet_is_marked_and_what_was_read_quoted()
{
    let draft = drafted_from(the_brioche("Biscuits"));

    assert_eq!(draft["name"], "Brioche");
    assert_eq!(
        draft["nameReadShown"],
        "Lu «\u{202F}Recette brioche\u{202F}»"
    );
    assert_eq!(draft["lines"][0]["isInterpreted"], true);
    assert_eq!(draft["lines"][0]["content"]["name"], "Farine T55");
    assert_eq!(draft["lines"][0]["note"], "dont 25 g mis de côté");
    assert_eq!(
        draft["steps"][0]["text"],
        "Laisser pousser 1 h à 1 h 15 à température ambiante."
    );
    assert_eq!(
        draft["steps"][0]["textReadShown"],
        "Lu «\u{202F}laisser pousser 1h à 1h15 a température\u{202F}»"
    );
}

#[test]
fn recette_rc5_entries_11_12_and_19_a_rise_is_a_rest_at_its_upper_bound_and_a_kneading_its_appliance()
 {
    let draft = drafted_from(the_brioche("Biscuits"));

    assert_eq!(draft["steps"][0]["restingMinutes"], 75);
    assert_eq!(draft["steps"][0]["restingShown"], "1 h 15");
    assert_eq!(draft["steps"][0]["appliance"], Value::Null);
    assert_eq!(
        draft["steps"][1]["appliance"],
        json!({ "name": "Pétrin", "applianceId": null, "minutes": 12, "timeShown": "12 min" })
    );
    assert_eq!(draft["steps"][1]["restingMinutes"], Value::Null);
}

#[test]
fn recette_rc5_entry_16_a_category_proposed_is_the_stations_by_its_folded_name_or_one_to_create() {
    let existing = drafted_from(the_brioche("biscuits"));
    let new = drafted_from(the_brioche("viennoiseries"));

    assert_eq!(
        existing["category"],
        json!({ "kind": "existing", "id": example_id(BISCUITS).to_string(), "name": "Biscuits" })
    );
    assert_eq!(
        new["category"],
        json!({ "kind": "new", "name": "Viennoiseries" })
    );
}

const CONVECTION_OVEN: u128 = 0x401;
const MIXER: u128 = 0x402;

/// The fictional brioche of CPT-11.11, read on a venue whose appliances are "Four ventilé" and
/// "Batteur mélangeur": its kneading read on "batteur melangeur", its baking on "Four à sole".
#[test]
fn cpt_11_11_ac1_and_ac2_a_step_names_the_appliance_of_the_venue_by_its_identifier_or_a_name_alone()
{
    let station = Kept::default()
        .holding_appliance(
            an_appliance()
                .with_id(example_id(CONVECTION_OVEN).into())
                .named("Four ventilé")
                .build(),
        )
        .holding_appliance(
            an_appliance()
                .with_id(example_id(MIXER).into())
                .named("Batteur mélangeur")
                .build(),
        )
        .on("2026-12-06");
    let sheet = SheetAsRead {
        steps: vec![
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "petrir 5 min + sel",
                    "Pétrir 5 min, puis ajouter le sel.",
                ),
                appliance: Some(ApplianceAsRead {
                    name: "batteur melangeur".to_string(),
                    time: time("5 min", 5).expect("a time"),
                }),
                ..StepAsRead::default()
            },
            StepAsRead {
                appliance: Some(ApplianceAsRead {
                    name: "Four ventilé".to_string(),
                    time: time("20 min", 20).expect("a time"),
                }),
                ..step("Cuire 20 min.")
            },
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "cuire 20 min four à sole 180",
                    "Cuire 20 min à 180 °C.",
                ),
                appliance: Some(ApplianceAsRead {
                    name: "four à sole".to_string(),
                    time: time("20 min", 20).expect("a time"),
                }),
                ..StepAsRead::default()
            },
        ],
        ..the_brioche("Biscuits")
    };

    let draft = at_once(draft_of_a_sheet_inner(&station.ports(), &sheet)).expect("a draft");
    let draft = serde_json::to_value(draft).expect("JSON");

    let mixer = example_id(MIXER).to_string();
    let oven = example_id(CONVECTION_OVEN).to_string();
    assert_eq!(
        draft["steps"][0]["appliance"],
        json!({ "name": "Batteur mélangeur", "applianceId": mixer, "minutes": 5, "timeShown": "5 min" })
    );
    assert_eq!(
        draft["steps"][0]["readShown"],
        "Lu «\u{202F}petrir 5 min + sel\u{202F}», au batteur mélangeur de l'établissement"
    );
    assert_eq!(draft["steps"][1]["appliance"]["applianceId"], json!(oven));
    assert_eq!(
        draft["steps"][1]["readShown"],
        "Au four ventilé de l'établissement"
    );
    assert_eq!(
        draft["steps"][2]["appliance"],
        json!({ "name": "Four à sole", "applianceId": null, "minutes": 20, "timeShown": "20 min" })
    );
    assert_eq!(
        draft["steps"][2]["readShown"],
        "Lu «\u{202F}cuire 20 min four à sole 180\u{202F}»"
    );
}
