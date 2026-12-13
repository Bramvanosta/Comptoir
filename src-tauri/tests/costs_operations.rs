//! The operations of the costs on Purchasing and Recipes in memory, composed as the application
//! composes them: every cost, and the cost of the recipe that holds every other, are read in as
//! many reads of the stores whatever the number of recipes and articles. The case of the
//! TypeScript routes (removed in CPT-08.6) that counted the queries of PostgreSQL, counted here on
//! the reads asked of the stores; and every recipe to cost carries the times of its steps, read in
//! as many reads (CPT-11.3).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::cell::Cell;

use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Duration, Quantity, Ratio, Unit};
use comptoir_lib::commands::{
    list_recipe_costs_inner, read_recipe_cost_inner, read_recipe_cost_on_its_page_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::profitability::CostsPorts;
use comptoir_profitability::testing::an_appliance;
use comptoir_profitability::{
    Appliance, ApplianceOfAStepToCost, RecipeToCost, RecipesToCost, StepApplianceToCost, StepToCost,
};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, an_article, an_offer};
use comptoir_recipes::testing::{StepBuilder, a_component, a_recipe, a_step};
use costs_support::{Counted, Kept};
use serde_json::{Value, json};
use uuid::Uuid;

/// The day the costs are read on, at the example venue.
const TODAY: &str = "2026-11-30";
const SUPPLIER: u128 = 0x5;

fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn article_id(number: u128) -> Uuid {
    example_id(0x1_0000 + number)
}

fn recipe_id(number: u128) -> Uuid {
    example_id(0x2_0000 + number)
}

/// The oven of the venue the second step of every recipe uses: its identifier.
fn oven() -> Uuid {
    example_id(0x8_0000)
}

/// The oven of the venue, 6 kW at 60 %, as Profitability keeps it.
fn the_oven() -> Appliance {
    an_appliance()
        .with_id(oven().into())
        .named("Four ventil\u{E9} exemple")
        .of_power(Ratio::of(6, 1))
        .used_at(Ratio::of(60, 1))
        .build()
}

/// The three steps of the recipe of a number, given last to first: a working time of that many
/// minutes and one, the oven for 25 minutes, then "Four à sole exemple", a name without an
/// appliance, for 15 minutes.
fn steps_of(number: u128) -> [StepBuilder; 3] {
    let step = |position: u128| {
        a_step()
            .with_id(example_id(0x7_0000 + number * 4 + position).into())
            .at(i64::try_from(position).expect("a position"))
    };
    [
        step(3)
            .saying("Dorer.")
            .using("Four \u{E0} sole exemple", 15),
        step(2)
            .saying("Cuire.")
            .using_the_appliance(oven().into(), 25),
        step(1)
            .saying("Peser.")
            .working(i64::try_from(number + 1).expect("minutes")),
    ]
}

/// The times of the steps of the recipe of a number, in their order, as the costs read them.
fn times_of_the_steps(number: u128) -> Vec<StepToCost> {
    let minutes = |count: u128| {
        let count = i64::try_from(count).expect("minutes");
        Duration::of_minutes(count, "a time").unwrap_or_else(|r| panic!("{r:?}"))
    };
    vec![
        StepToCost {
            working_time: Some(minutes(number + 1)),
            appliance: None,
        },
        StepToCost {
            working_time: None,
            appliance: Some(StepApplianceToCost {
                appliance: ApplianceOfAStepToCost::Appliance(the_oven()),
                time: minutes(25),
            }),
        },
        StepToCost {
            working_time: None,
            appliance: Some(StepApplianceToCost {
                appliance: ApplianceOfAStepToCost::NameWithoutAnAppliance(
                    "Four \u{E0} sole exemple".to_string(),
                ),
                time: minutes(15),
            }),
        },
    ]
}

/// Examples of a fictional pastry shop: `count` articles, each with an offer of 1 kg at 2 € from
/// one supplier, the oven of the venue, and `count` recipes of 1 kg, each with 100 g of its own
/// article, its three steps and, but the first, 500 g of the recipe before it: the last holds
/// every other.
fn kept_with(count: u128) -> Kept {
    let mut kept = Kept::default()
        .holding_supplier(
            a_supplier()
                .with_id(example_id(SUPPLIER).into())
                .named("Grossiste exemple")
                .build(),
        )
        .holding_appliance(the_oven());
    for number in 0..count {
        let offer = example_id(0x3_0000 + number);
        kept = kept
            .holding_article(
                an_article()
                    .with_id(article_id(number).into())
                    .named(&format!("Farine exemple numéro {number}"))
                    .build(),
            )
            .holding_offer(
                an_offer()
                    .with_id(offer.into())
                    .of_article(article_id(number).into())
                    .from_supplier(example_id(SUPPLIER).into())
                    .packed_by(Quantity::of(1, Unit::Kilogram))
                    .preferred()
                    .build(),
            )
            .holding_purchase_price(
                a_purchase_price()
                    .with_id(example_id(0x4_0000 + number).into())
                    .of_offer(offer.into())
                    .dated("2026-11-02")
                    .of(Amount::of_cents(200))
                    .build(),
            );
        let ingredient = a_component()
            .with_id(example_id(0x5_0000 + number).into())
            .of(article_id(number).into())
            .measuring(Quantity::of(100, Unit::Gram))
            .at(1);
        let recipe = a_recipe()
            .with_id(recipe_id(number).into())
            .named(&format!("Recette exemple numéro {number}"))
            .yielding(Quantity::of(1, Unit::Kilogram), None)
            .with([ingredient])
            .with_steps(steps_of(number));
        let recipe = match number.checked_sub(1) {
            None => recipe,
            Some(before) => recipe.with([a_component()
                .with_id(example_id(0x6_0000 + number).into())
                .nesting(recipe_id(before).into())
                .measuring(Quantity::of(500, Unit::Gram))
                .at(2)]),
        };
        kept = kept.holding_recipe(&recipe.build());
    }
    kept
}

/// The reads asked of the stores while the cost of the recipe that holds every other is read, then
/// while every cost is read, with how many costs each answered.
fn reads_with(count: u128) -> [(usize, usize); 2] {
    let station = kept_with(count).on(TODAY);
    let reads = Cell::new(0);
    let purchasing = Counted {
        stores: &station.purchasing,
        reads: &reads,
    };
    let recipes = Counted {
        stores: &station.recipes,
        reads: &reads,
    };
    let ingredients = Counted {
        stores: &station.ingredients,
        reads: &reads,
    };
    let ports = CostsPorts {
        purchasing: &purchasing,
        station_time: &station.station_time,
        recipes: &recipes,
        ingredient_reading: &ingredients,
        appliances: &station.appliances,
    };
    let last = recipe_id(count - 1);

    let one = at_once(read_recipe_cost_inner(&ports, last)).expect("the cost of the last");
    let one_read = reads.replace(0);
    let every = at_once(list_recipe_costs_inner(&ports)).expect("every cost");
    let every_read = reads.replace(0);

    assert!(one.missing.is_empty() && every.costs.iter().all(|cost| cost.missing.is_empty()));
    [(one_read, one.lines.len()), (every_read, every.costs.len())]
}

#[test]
fn cpt_08_5_ac3_reads_the_cost_of_one_recipe_and_every_cost_in_as_many_reads_of_the_stores_with_ten_recipes_and_articles_as_with_a_hundred()
 {
    let ten = reads_with(10);
    let a_hundred = reads_with(100);

    // One recipe: the recipe and every recipe below it, their ingredients, the articles, the
    // preferred offers, every offer, every variant. Every cost: every recipe, their ingredients,
    // the articles, the preferred offers, every offer, every variant.
    assert_eq!(ten, [(8, 2), (8, 10)]);
    assert_eq!(a_hundred, [(8, 2), (8, 100)]);
}

/// The reads asked of the stores of Recipes while every recipe to cost is read, then the last
/// with every recipe below it, with what each read gave.
fn recipes_to_cost_read_with(count: u128) -> [(usize, Vec<RecipeToCost>); 2] {
    let station = kept_with(count).on(TODAY);
    let reads = Cell::new(0);
    let recipes = Counted {
        stores: &station.recipes,
        reads: &reads,
    };
    let ingredients = Counted {
        stores: &station.ingredients,
        reads: &reads,
    };
    let ports = CostsPorts {
        purchasing: &station.purchasing,
        station_time: &station.station_time,
        recipes: &recipes,
        ingredient_reading: &ingredients,
        appliances: &station.appliances,
    };
    let to_cost = ports.recipes_to_cost();

    let every = at_once(to_cost.every_recipe_to_cost()).expect("every recipe");
    let every_read = reads.replace(0);
    let below =
        at_once(to_cost.recipe_to_cost_with_every_recipe_below(recipe_id(count - 1).into()));
    let below = below.expect("the recipes below").expect("the last");
    let below_read = reads.replace(0);

    [(every_read, every), (below_read, below)]
}

/// Holds that every recipe read carries the times of its steps in their order.
#[track_caller]
fn assert_each_carries_its_steps(read: &[RecipeToCost], count: u128) {
    assert_eq!(
        read.len(),
        usize::try_from(count).expect("a count"),
        "the recipes read"
    );
    for number in 0..count {
        let id = recipe_id(number).into();
        let recipe = read
            .iter()
            .find(|recipe| recipe.id == id)
            .unwrap_or_else(|| panic!("the recipe {number} among those read"));
        assert_eq!(
            recipe.steps,
            times_of_the_steps(number),
            "the steps of {number}"
        );
    }
}

#[test]
fn cpt_11_3_ac5_every_recipe_to_cost_carries_the_times_of_its_steps_in_their_order_in_as_many_reads_with_ten_recipes_as_with_a_hundred()
 {
    let [(every_of_ten, ten), (below_of_ten, ten_below)] = recipes_to_cost_read_with(10);
    let [
        (every_of_a_hundred, a_hundred),
        (below_of_a_hundred, a_hundred_below),
    ] = recipes_to_cost_read_with(100);

    for (read, count) in [
        (&ten, 10),
        (&ten_below, 10),
        (&a_hundred, 100),
        (&a_hundred_below, 100),
    ] {
        assert_each_carries_its_steps(read, count);
    }
    // Every recipe with its components and its steps, then their ingredients; the same for the
    // last and every recipe below it.
    assert_eq!([every_of_ten, below_of_ten], [2, 2]);
    assert_eq!([every_of_a_hundred, below_of_a_hundred], [2, 2]);
}

#[test]
fn reads_neither_the_articles_nor_the_offers_for_the_cost_of_a_recipe_no_recipe_has() {
    let station = kept_with(10).on(TODAY);
    let (of_purchasing, of_recipes) = (Cell::new(0), Cell::new(0));
    let purchasing = Counted {
        stores: &station.purchasing,
        reads: &of_purchasing,
    };
    let recipes = Counted {
        stores: &station.recipes,
        reads: &of_recipes,
    };
    let ingredients = Counted {
        stores: &station.ingredients,
        reads: &of_recipes,
    };
    let ports = CostsPorts {
        purchasing: &purchasing,
        station_time: &station.station_time,
        recipes: &recipes,
        ingredient_reading: &ingredients,
        appliances: &station.appliances,
    };
    let nothing = example_id(0xb9);

    let read = at_once(read_recipe_cost_inner(&ports, nothing));

    assert!(
        matches!(read, Err(ErrorDto::UnknownRecipe { .. })),
        "{read:?}"
    );
    // Recipes is asked the recipe and every recipe below it, and answers none: nothing more.
    assert_eq!((of_recipes.get(), of_purchasing.get()), (1, 0));
}

/// The names of the example articles, by their number.
const ARTICLES: [&str; 10] = [
    "",
    "Farine exemple",
    "Sucre exemple",
    "Beurre exemple",
    "Vanille exemple",
    "Œuf exemple",
    "Lait exemple",
    "Crème exemple",
    "Sel exemple",
    "Levure exemple",
];

/// An article of the example pastry shop dosed in `unit`, named by its number, with a preferred
/// offer of a pack at `cents` from the example supplier, or with no offer.
fn holding_an_article(
    kept: Kept,
    number: u128,
    unit: Unit,
    offer: Option<(Quantity, i64)>,
) -> Kept {
    let kept = kept.holding_article(
        an_article()
            .with_id(article_id(number).into())
            .named(ARTICLES[usize::try_from(number).expect("a small number")])
            .dosed_in(unit)
            .build(),
    );
    match offer {
        None => kept,
        Some((pack, cents)) => kept
            .holding_offer(
                an_offer()
                    .with_id(example_id(0x3_0000 + number).into())
                    .of_article(article_id(number).into())
                    .from_supplier(example_id(SUPPLIER).into())
                    .packed_by(pack)
                    .preferred()
                    .build(),
            )
            .holding_purchase_price(
                a_purchase_price()
                    .with_id(example_id(0x4_0000 + number).into())
                    .of_offer(example_id(0x3_0000 + number).into())
                    .dated("2026-11-02")
                    .of(Amount::of_cents(cents))
                    .build(),
            ),
    }
}

fn a_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

/// Examples of a fictional pastry shop: a tart of 12 pieces holding 1 kg of a flour at 6,15 € the
/// kilogram, 1 kg of a sugar at 1,66 € and 1 kg of a pastry of 1 kg made of 1 kg of a butter at
/// 1,39 €, each holding what the arguments add.
fn a_tart_of(
    kept: Kept,
    more: impl IntoIterator<Item = comptoir_recipes::testing::ComponentBuilder>,
) -> Kept {
    let kept = kept.holding_supplier(
        a_supplier()
            .with_id(example_id(SUPPLIER).into())
            .named("Grossiste exemple")
            .build(),
    );
    let kept = holding_an_article(kept, 1, Unit::Kilogram, Some((a_kilogram(), 615)));
    let kept = holding_an_article(kept, 2, Unit::Kilogram, Some((a_kilogram(), 166)));
    let kept = holding_an_article(kept, 3, Unit::Kilogram, Some((a_kilogram(), 139)));
    let pastry = a_recipe()
        .with_id(recipe_id(2).into())
        .named("Pâte exemple")
        .yielding(a_kilogram(), None)
        .with([a_component()
            .with_id(example_id(0x5_0003).into())
            .of(article_id(3).into())
            .measuring(a_kilogram())
            .at(1)]);
    let tart = a_recipe()
        .with_id(recipe_id(1).into())
        .named("Tarte exemple")
        .yielding(Quantity::of(12, Unit::Piece), Some("parts"))
        .with([
            a_component()
                .with_id(example_id(0x5_0001).into())
                .of(article_id(1).into())
                .measuring(a_kilogram())
                .at(1),
            a_component()
                .with_id(example_id(0x5_0002).into())
                .of(article_id(2).into())
                .measuring(a_kilogram())
                .at(2),
            a_component()
                .with_id(example_id(0x6_0002).into())
                .nesting(recipe_id(2).into())
                .measuring(a_kilogram())
                .at(3),
        ])
        .with(more);
    kept.holding_recipe(&pastry.build())
        .holding_recipe(&tart.build())
}

fn on_its_page(kept: Kept, id: Uuid) -> Result<Value, ErrorDto> {
    let station = kept.on(TODAY);
    at_once(read_recipe_cost_on_its_page_inner(&station.ports(), id))
        .map(|cost| serde_json::to_value(cost).expect("the cost as JSON"))
}

fn a_priced_line(component: u128, cost: &str) -> Value {
    json!({
        "componentId": example_id(component).to_string(),
        "outcome": "priced",
        "costShown": cost,
    })
}

fn a_part(component: Option<u128>, name: &str, cost: &str, share: Value) -> Value {
    json!({
        "componentId": component.map(|last| example_id(last).to_string()),
        "name": name,
        "costShown": cost,
        "share": share,
    })
}

#[test]
fn cpt_23_8_ac2_answers_the_total_the_cost_per_unit_and_each_line_its_cost_its_share_in_whole_percent_and_its_part_of_the_bar_written()
 {
    let cost = on_its_page(a_tart_of(Kept::default(), []), recipe_id(1));

    assert_eq!(
        cost,
        Ok(json!({
            "recipeId": recipe_id(1).to_string(),
            "totalShown": "9,20\u{A0}\u{20AC}",
            "perUnitShown": "0,77\u{A0}\u{20AC}",
            "atLeastShown": null,
            "perShown": "par pi\u{E8}ce",
            "isIncomplete": false,
            // The shares said for assistive technology, each by the name of its line.
            "sharesShown": "Farine exemple 67\u{A0}%, Sucre exemple 18\u{A0}%, P\u{E2}te exemple 15\u{A0}%",
            // The parts of the bar, the costliest first.
            "parts": [
                a_part(Some(0x5_0001), "Farine exemple", "6,15\u{A0}\u{20AC}", json!({
                    "shown": "67\u{A0}%", "drawnStart": "0", "drawnWidth": "66.85",
                })),
                a_part(Some(0x5_0002), "Sucre exemple", "1,66\u{A0}\u{20AC}", json!({
                    "shown": "18\u{A0}%", "drawnStart": "66.85", "drawnWidth": "18.04",
                })),
                a_part(Some(0x6_0002), "P\u{E2}te exemple", "1,39\u{A0}\u{20AC}", json!({
                    "shown": "15\u{A0}%", "drawnStart": "84.89", "drawnWidth": "15.11",
                })),
            ],
            "lines": [
                a_priced_line(0x5_0001, "6,15\u{A0}\u{20AC}"),
                a_priced_line(0x5_0002, "1,66\u{A0}\u{20AC}"),
                a_priced_line(0x6_0002, "1,39\u{A0}\u{20AC}"),
            ],
            "missing": [],
            // Each price the cost is costed at, with its day, 28 days before the day at the
            // station: the butter down the pastry on the line of the pastry.
            "datedPrices": [
                a_dated_price(0x5_0001, 1, "Farine exemple", None),
                a_dated_price(0x5_0002, 2, "Sucre exemple", None),
                a_dated_price(0x6_0002, 3, "Beurre exemple", Some("P\u{E2}te exemple")),
            ],
            // The flour, the sugar and the pastry, 1 kg each.
            "ingredientsWeightShown": "3 kg",
        }))
    );
}

fn a_dated_price(component: u128, article: u128, name: &str, through: Option<&str>) -> Value {
    json!({
        "componentId": example_id(component).to_string(),
        "article": { "id": article_id(article).to_string(), "name": name },
        "throughShown": through,
        "dayShown": "2 nov.",
        "daysOld": 28,
    })
}

#[test]
fn cpt_23_8_ac2_answers_a_line_without_a_price_and_a_line_that_does_not_convert_as_what_each_misses_and_the_cost_as_incomplete()
 {
    let kept = holding_an_article(Kept::default(), 4, Unit::Gram, None);
    let kept = holding_an_article(
        kept,
        5,
        Unit::Piece,
        Some((Quantity::of(1, Unit::Kilogram), 300)),
    );
    let kept = a_tart_of(
        kept,
        [
            a_component()
                .with_id(example_id(0x5_0004).into())
                .of(article_id(4).into())
                .measuring(Quantity::of(10, Unit::Gram))
                .at(4),
            a_component()
                .with_id(example_id(0x5_0005).into())
                .of(article_id(5).into())
                .measuring(Quantity::of(2, Unit::Piece))
                .at(5),
        ],
    );

    let cost = on_its_page(kept, recipe_id(1)).expect("the cost");

    assert_eq!(cost["isIncomplete"], json!(true));
    // An at least: written before the total, and before the cost per unit apart.
    assert_eq!(
        [
            cost["totalShown"].clone(),
            cost["atLeastShown"].clone(),
            cost["perUnitShown"].clone()
        ],
        [
            json!("au moins 9,20\u{A0}\u{20AC}"),
            json!("au moins"),
            json!("0,77\u{A0}\u{20AC}")
        ]
    );
    // Each article said after its name: no offer, and the weight of a piece of eggs bought by
    // the kilogram.
    assert_eq!(
        cost["missing"],
        json!([
            {
                "article": { "id": article_id(4).to_string(), "name": "Vanille exemple" },
                "saidShown": "aucune offre",
            },
            {
                "article": { "id": article_id(5).to_string(), "name": "\u{152}uf exemple" },
                "saidShown": "poids d'une pi\u{E8}ce manquant",
            },
        ])
    );
    assert_eq!(
        cost["lines"][3],
        json!({
            "componentId": example_id(0x5_0004).to_string(),
            "outcome": "missing",
            "misses": "price",
        })
    );
    assert_eq!(
        cost["lines"][4],
        json!({
            "componentId": example_id(0x5_0005).to_string(),
            "outcome": "missing",
            "misses": "conversion",
        })
    );
    assert_eq!(cost["parts"][0]["share"]["shown"], json!("67\u{A0}%"));
    // Recette M2 4: the vanilla without an offer weighs its 10 g all the same; the eggs, which
    // have no weight of a piece, are left out and said.
    assert_eq!(
        cost["ingredientsWeightShown"],
        json!("3,01 kg, sans 1 composant")
    );
}

#[test]
fn cpt_23_8_ac2_draws_no_share_when_the_total_is_zero() {
    let kept = holding_an_article(Kept::default(), 1, Unit::Kilogram, Some((a_kilogram(), 0)))
        .holding_supplier(
            a_supplier()
                .with_id(example_id(SUPPLIER).into())
                .named("Grossiste exemple")
                .build(),
        )
        .holding_recipe(
            &a_recipe()
                .with_id(recipe_id(1).into())
                .named("Eau exemple")
                .yielding(a_kilogram(), None)
                .with([a_component()
                    .with_id(example_id(0x5_0001).into())
                    .of(article_id(1).into())
                    .measuring(a_kilogram())
                    .at(1)])
                .build(),
        );

    let cost = on_its_page(kept, recipe_id(1)).expect("the cost");

    assert_eq!(
        [
            cost["totalShown"].clone(),
            cost["perShown"].clone(),
            cost["lines"][0].clone(),
            cost["parts"].clone()
        ],
        [
            json!("0,00\u{A0}\u{20AC}"),
            json!("par kg"),
            a_priced_line(0x5_0001, "0,00\u{A0}\u{20AC}"),
            json!([]),
        ]
    );
}

#[test]
fn the_bar_of_a_cost_of_more_than_six_lines_shows_the_five_costliest_and_the_others_together() {
    let mut kept = Kept::default();
    let mut more = Vec::new();
    for (number, cents) in [(6, 100), (7, 50), (8, 20), (9, 10)] {
        kept = holding_an_article(kept, number, Unit::Kilogram, Some((a_kilogram(), cents)));
        more.push(
            a_component()
                .with_id(example_id(0x5_0000 + number).into())
                .of(article_id(number).into())
                .measuring(a_kilogram())
                .at(i64::try_from(number).expect("a small number")),
        );
    }

    let cost = on_its_page(a_tart_of(kept, more), recipe_id(1)).expect("the cost");

    let parts = cost["parts"].as_array().expect("the parts");
    let named: Vec<(&Value, &Value)> = parts
        .iter()
        .map(|part| (&part["name"], &part["costShown"]))
        .collect();
    assert_eq!(
        named,
        [
            (&json!("Farine exemple"), &json!("6,15\u{A0}\u{20AC}")),
            (&json!("Sucre exemple"), &json!("1,66\u{A0}\u{20AC}")),
            (&json!("P\u{E2}te exemple"), &json!("1,39\u{A0}\u{20AC}")),
            (&json!("Lait exemple"), &json!("1,00\u{A0}\u{20AC}")),
            (&json!("Cr\u{E8}me exemple"), &json!("0,50\u{A0}\u{20AC}")),
            (&json!("2 autres composants"), &json!("0,30\u{A0}\u{20AC}")),
        ]
    );
    assert_eq!(parts[5]["componentId"], Value::Null);
    // The last part ends the bar.
    let start: f64 = parts[5]["share"]["drawnStart"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let width: f64 = parts[5]["share"]["drawnWidth"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((start + width - 100.0).abs() < 0.001);
    // Every line is still answered, in the order of the components.
    assert_eq!(cost["lines"].as_array().map(Vec::len), Some(7));
}

#[test]
fn cpt_23_8_ac2_says_where_an_article_is_missing_through_one_two_and_three_paths_joined_as_french_joins_them()
 {
    let mut kept = holding_an_article(Kept::default(), 4, Unit::Gram, None);
    let mut component = 0x7_0000;
    let mut recipe = |kept: Kept, number: u128, name: &str, nested: &[u128], vanilla: bool| {
        let mut built = a_recipe()
            .with_id(recipe_id(number).into())
            .named(name)
            .yielding(a_kilogram(), None);
        let mut at = 0;
        for held in nested {
            component += 1;
            at += 1;
            built = built.with([a_component()
                .with_id(example_id(component).into())
                .nesting(recipe_id(*held).into())
                .measuring(Quantity::of(100, Unit::Gram))
                .at(at)]);
        }
        if vanilla {
            component += 1;
            at += 1;
            built = built.with([a_component()
                .with_id(example_id(component).into())
                .of(article_id(4).into())
                .measuring(Quantity::of(10, Unit::Gram))
                .at(at)]);
        }
        kept.holding_recipe(&built.build())
    };
    for (number, name, nested, vanilla) in [
        (10, "Crème exemple", &[][..], true),
        (11, "Meringue exemple", &[][..], true),
        (12, "Sablé exemple", &[][..], true),
        (13, "Pâte exemple", &[10][..], false),
        (20, "Tarte exemple", &[][..], true),
        (21, "Tarte pâte exemple", &[13][..], false),
        (22, "Tarte deux exemple", &[10, 11][..], false),
        (23, "Tarte trois exemple", &[10, 11, 12][..], false),
    ] {
        kept = recipe(kept, number, name, nested, vanilla);
    }
    let station = kept.on(TODAY);
    let said = |number: u128| {
        let cost = at_once(read_recipe_cost_on_its_page_inner(
            &station.ports(),
            recipe_id(number),
        ))
        .expect("the cost");
        serde_json::to_value(cost).expect("the cost as JSON")["missing"][0]["saidShown"].clone()
    };

    assert_eq!(
        [20, 21, 22, 23].map(said),
        [
            json!("aucune offre"),
            json!("aucune offre (dans P\u{E2}te exemple \u{203A} Cr\u{E8}me exemple)"),
            json!("aucune offre (dans Cr\u{E8}me exemple et Meringue exemple)"),
            json!("aucune offre (dans Cr\u{E8}me exemple, Meringue exemple et Sabl\u{E9} exemple)"),
        ]
    );
}
