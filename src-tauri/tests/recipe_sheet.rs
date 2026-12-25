//! The technical sheet of a recipe (CPT-07.7): what `read_shown_recipe_sheet_inner`, which the
//! command of the window calls, answers, the name of the venue at its foot (CPT-12.6). Examples,
//! on a fictional tart that nests a fictional dough and holds the example flour and jam, in a
//! fictional venue; every value is written by the core. Its column of allergens and values
//! (CPT-26.19), on the tartelette of the example data on SQLite.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod recipes_support;

use std::sync::Arc;

use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{Printing, add_step_inner, read_shown_recipe_sheet_inner};
use comptoir_lib::labelling::{CompositionsOfRecipes, FactsOfPurchasing};
use comptoir_profitability::testing::{InMemoryVenue, a_venue};
use comptoir_purchasing::testing::InMemoryPurchasing;
use recipes_support::{
    FIRST_CREATED, FLOUR, InMemory, JAM, NOW, TART, arguments, id, id_of, typed, unknown_recipe,
};
use serde_json::{Value, json};

/// The station in Paris, one hour ahead of UTC in winter, at the time of these tests: 2 March.
fn at_the_station() -> FixedStationTime {
    FixedStationTime::at(time(NOW), 1)
}

fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

/// Purchasing in memory without an offer: no ingredient of these sheets is pinned on one, which
/// the sheets of the recipes on SQLite show.
fn no_offer() -> InMemoryWriteUnit<InMemoryPurchasing> {
    InMemoryWriteUnit::new(InMemoryPurchasing::default(), recorder())
}

/// The venue in memory as the core makes it, without a name.
fn a_venue_without_a_name() -> InMemoryWriteUnit<InMemoryVenue> {
    InMemoryWriteUnit::new(InMemoryVenue::holding(a_venue().build()), recorder())
}

/// The venue in memory, named.
fn a_venue_named(name: &str) -> InMemoryWriteUnit<InMemoryVenue> {
    let venue = a_venue().named(name).build();
    InMemoryWriteUnit::new(InMemoryVenue::holding(venue), recorder())
}

impl InMemory {
    async fn sheet(&self, recipe: &str) -> Result<Value, Value> {
        self.sheet_where(recipe, Printing::Available).await
    }

    async fn sheet_where(&self, recipe: &str, printing: Printing) -> Result<Value, Value> {
        self.sheet_in(recipe, printing, &a_venue_without_a_name())
            .await
    }

    async fn sheet_in(
        &self,
        recipe: &str,
        printing: Printing,
        venue: &InMemoryWriteUnit<InMemoryVenue>,
    ) -> Result<Value, Value> {
        let (offers, station_time) = (no_offer(), at_the_station());
        let compositions = CompositionsOfRecipes {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            journal: &self.unit,
            station_time: &station_time,
        };
        let articles = FactsOfPurchasing {
            articles: &offers,
            journal: &offers,
            station_time: &station_time,
        };
        self.call(read_shown_recipe_sheet_inner(
            &self.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            &offers,
            venue,
            &station_time,
            printing,
            id_of(recipe),
        ))
        .await
    }

    async fn step(&self, recipe: &str, body: Value) {
        let added = add_step_inner(&self.ports(), id_of(recipe), arguments(body)).await;
        added.unwrap_or_else(|e| panic!("the step: {e:?}"));
    }
}

/// The tart (4), which nests the dough (5) noted "pour le fond", then holds 250 g of flour noted
/// "tamisée" and 1,2 kg of jam, with three steps that have every kind of time.
async fn the_tart_and_its_dough() -> InMemory {
    let station = InMemory::with_a_tart().await;
    let dough = station
        .recipe(json!({ "name": "Pâte exemple", "yield": typed("1,2", "kilogram") }))
        .await;
    assert_eq!(dough, id(FIRST_CREATED));
    let tart = id(TART);
    for component in [
        json!({ "recipeId": dough, "quantity": typed("300", "gram"), "note": "pour le fond" }),
        json!({ "articleId": id(FLOUR), "quantity": typed("250", "gram"), "note": "tamisée" }),
        json!({ "articleId": id(JAM), "quantity": typed("1,2", "kilogram") }),
    ] {
        station.component(&tart, component).await;
    }
    station
        .step(
            &tart,
            json!({ "text": "Foncer les cercles.", "workingTime": 40 }),
        )
        .await;
    station
        .step(
            &tart,
            json!({ "text": "Cuire à blanc.", "appliance": "Four exemple", "applianceTime": 25 }),
        )
        .await;
    station
        .step(
            &tart,
            json!({ "text": "Laisser prendre.", "restingTime": 120 }),
        )
        .await;
    station
}

#[tokio::test]
async fn cpt_07_7_ac1_the_sheet_lists_the_bases_apart_from_what_to_weigh_with_their_notes_counts_quantities_and_the_day()
 {
    let station = the_tart_and_its_dough().await;

    let sheet = station.sheet(&id(TART)).await.expect("the sheet");

    assert_eq!(sheet["name"], "Tarte exemple");
    assert_eq!(sheet["categoryId"], Value::Null);
    assert_eq!(sheet["batchShown"], "8 parts");
    assert_eq!(
        sheet["bases"],
        json!([{
            "id": sheet["bases"][0]["id"],
            "recipeId": id(FIRST_CREATED),
            "categoryId": null,
            "icon": "pot-pate",
            "nameShown": "Pâte exemple, pour le fond",
            "quantityShown": "300 g",
        }])
    );
    assert_eq!(sheet["basesShown"], "1 recette");
    let ingredients: Vec<Value> = sheet["ingredients"]
        .as_array()
        .expect("the ingredients")
        .iter()
        .map(|line| json!([line["type"], line["nameShown"], line["quantityShown"]]))
        .collect();
    assert_eq!(
        ingredients,
        [
            json!(["ingredient", "Farine exemple T55, tamisée", "250 g"]),
            json!(["resold_as_it_is", "Confiture exemple", "1,2 kg"]),
        ]
    );
    assert_eq!(sheet["ingredientsShown"], "2 ingrédients");
    assert_eq!(sheet["dayShown"], "2 mars 2026");
}

#[tokio::test]
async fn cpt_12_6_ac4_the_foot_of_the_sheet_gives_the_name_of_the_venue_beside_the_day() {
    let station = InMemory::with_a_tart().await;

    let named = station
        .sheet_in(
            &id(TART),
            Printing::Available,
            &a_venue_named("Pâtisserie exemple"),
        )
        .await
        .expect("the sheet");

    assert_eq!(named["venueName"], "Pâtisserie exemple");
    assert_eq!(named["dayShown"], "2 mars 2026");
}

#[tokio::test]
async fn cpt_12_6_ac4_a_venue_without_a_name_gives_none_at_the_foot_of_the_sheet() {
    let station = InMemory::with_a_tart().await;

    let unnamed = station.sheet(&id(TART)).await.expect("the sheet");
    let before_the_venue = station
        .sheet_in(
            &id(TART),
            Printing::Available,
            &InMemoryWriteUnit::new(InMemoryVenue::default(), recorder()),
        )
        .await
        .expect("the sheet");

    assert_eq!(unnamed["venueName"], Value::Null);
    assert_eq!(before_the_venue["venueName"], Value::Null);
    assert_eq!(unnamed["dayShown"], "2 mars 2026");
}

#[tokio::test]
async fn cpt_07_7_ac4_the_facts_of_the_printed_head_are_the_batch_then_each_total_of_the_times_its_value_apart()
 {
    let station = the_tart_and_its_dough().await;

    let sheet = station.sheet(&id(TART)).await.expect("the sheet");

    assert_eq!(
        sheet["facts"],
        json!([
            { "kind": "batch", "value": "8", "said": "parts" },
            { "kind": "working", "value": "40 min", "said": "de travail" },
            { "kind": "appliance", "value": "25 min", "said": "de Four exemple" },
            { "kind": "resting", "value": "2 h", "said": "de repos" },
        ])
    );
    assert_eq!(
        sheet["stepTotals"],
        "40 min de travail, 25 min de Four exemple, 2 h de repos"
    );
    let numbers: Vec<&Value> = sheet["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| &step["number"])
        .collect();
    assert_eq!(numbers, ["1", "2", "3"]);
    assert_eq!(sheet["steps"][1]["appliance"]["time"]["shown"], "25 min");
    assert!(sheet.get("cost").is_none(), "no cost on a sheet");
}

#[tokio::test]
async fn cpt_07_7_a_recipe_without_component_nor_time_counts_none_and_says_its_batch_in_its_unit() {
    let station = InMemory::with_a_tart().await;
    let dough = station
        .recipe(json!({ "name": "Pâte exemple", "yield": typed("1,2", "kilogram") }))
        .await;

    let sheet = station.sheet(&dough).await.expect("the sheet");

    assert_eq!(
        sheet["facts"],
        json!([{ "kind": "batch", "value": "1,2", "said": "kg" }])
    );
    assert_eq!(sheet["basesShown"], "0 recette");
    assert_eq!(sheet["ingredientsShown"], "0 ingrédient");
    assert_eq!(sheet["bases"], json!([]));
    assert_eq!(sheet["stepTotals"], Value::Null);
    let tart = station.sheet(&id(TART)).await.expect("the sheet");
    assert_eq!(
        tart["facts"],
        json!([{ "kind": "batch", "value": "8", "said": "parts" }])
    );
}

#[tokio::test]
async fn cpt_07_7_the_sheet_of_a_recipe_no_one_has_is_refused_unknown_recipe() {
    let station = InMemory::new();

    let refused = station.sheet(&id(0xb9)).await;

    assert_eq!(refused, Err(unknown_recipe(0xb9)));
}

#[tokio::test]
async fn cpt_07_7_the_sheet_says_whether_the_system_can_print_it() {
    let station = InMemory::with_a_tart().await;

    let printable = station.sheet(&id(TART)).await.expect("the sheet");
    let unprintable = station
        .sheet_where(&id(TART), Printing::Unavailable)
        .await
        .expect("the sheet");

    assert_eq!(printable["printAvailable"], true);
    assert_eq!(unprintable["printAvailable"], false);
}

#[test]
fn cpt_07_7_a_mac_prints_its_webview_from_macos_11_or_the_10_16_it_says_to_an_older_build() {
    assert_eq!(Printing::on_macos(10, 13), Printing::Unavailable);
    assert_eq!(Printing::on_macos(10, 15), Printing::Unavailable);
    assert_eq!(Printing::on_macos(10, 16), Printing::Available);
    assert_eq!(Printing::on_macos(11, 0), Printing::Available);
    assert_eq!(Printing::on_macos(26, 1), Printing::Available);
}

/// CPT-26.19 AC1: the column of the tartelette's sheet says its allergens, each with its cereals,
/// and the values of a piece of 100 g in four lines, the citron vert to type.
#[tokio::test]
async fn cpt_26_19_ac1_the_column_of_the_sheet_says_the_allergens_and_the_values_of_a_piece() {
    let on = labelling_support::ExampleOnSqlite::loaded().await;
    let citron_vert = labelling_support::article_of_the_set("Citron vert");

    let sheet = on
        .sheet(labelling_support::recipe_of_the_set(
            "Tartelette citron meringuée",
        ))
        .await;

    let allergens = &sheet["allergens"];
    assert_eq!(allergens["countShown"], "3 sur 14");
    let tags: Vec<&Value> = (allergens["contained"].as_array().expect("the tags").iter())
        .map(|tag| &tag["shown"])
        .collect();
    assert_eq!(tags, ["Gluten (blé)", "Œufs", "Lait"]);
    assert_eq!(allergens["traces"], json!([]));
    assert_eq!(allergens["noneShown"], Value::Null);
    assert_eq!(
        allergens["toType"],
        json!([{
            "label": "Citron vert",
            "detail": "allergènes et valeurs pas saisis",
            "opens": { "kind": "article", "articleId": citron_vert.to_string() },
        }])
    );
    let line =
        |label: &str, value: &str| json!({ "label": label, "values": [value], "muted": false });
    assert_eq!(
        sheet["values"],
        json!({
            "state": "drawn",
            "givenFor": "une pièce de 100 g",
            "lines": [
                line("Énergie", "494 kcal"),
                line("Matières grasses", "27 g"),
                line("Sucres", "47 g"),
                line("Sel", "0,13 g"),
            ],
            "toType": [],
        })
    );
}
