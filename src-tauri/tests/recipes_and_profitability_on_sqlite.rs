//! Recipes and Profitability composed by the app crate on one SQLite (CPT-11.9): Recipes reads the
//! appliances of Profitability inside a unit and outside any (`AppliancesOfProfitability`), a
//! recipe read at one time names its steps' appliances as they are now (`RecipeReadAtOneTime`),
//! and the steps of a name are linked in the unit that creates or renames the appliance
//! (`RecipesAndPurchasing`), kept with it or undone with it. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;

use std::sync::Arc;

use comptoir_example_data::recipe_id;
use comptoir_journal::UndoOutcome;
use comptoir_lib::commands::{change_recipe_inner, duplicate_recipe_inner};
use comptoir_lib::undo::UndoWriteOutcome;
use moves_support::MovesOnSqlite;

use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder};
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::Name;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::commands::{
    Printing, list_appliances_inner, read_recipe_on_its_page_inner, read_shown_recipe_sheet_inner,
    rename_appliance_inner,
};
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::recipes::{AppliancesOfProfitability, RecipesAndPurchasing};
use comptoir_lib::venue::StepsNamingAnAppliance;
use comptoir_profitability::testing::an_appliance;
use comptoir_profitability::{ApplianceAddition, create_appliance_in_a_unit};
use comptoir_recipes::{Appliance, ApplianceId, ApplianceReading, Appliances};
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, RecipesAndVenueOnSqlite, arguments, json_of};
use uuid::Uuid;

/// The offers of Purchasing on the database of the station, which the sheet reads for the
/// ingredients pinned on one: none of these recipes is.
fn offers_of(station: &RecipesAndVenueOnSqlite) -> SqliteWriteUnit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(FIRST_OF_DECEMBER))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    SqliteWriteUnit::new(station.on.database.pool().clone(), recorder)
}

const FOUR_VENTILE: &str = "Four ventil\u{E9}";

fn name(text: &str) -> Name {
    Name::parse(text, "an appliance").expect("a name")
}

/// What a unit of the person on the database gives, its work undone: it reads and keeps nothing.
async fn read_in_a_unit<R>(
    station: &RecipesAndVenueOnSqlite,
    work: impl AsyncFnOnce(&mut SqliteStores) -> Result<R, sqlx::Error>,
) -> R {
    let ports = station.recipes.ports();
    let unit = ports.unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, _: &mut Entries| Ok(Outcome::Undo(work(stores).await?)),
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

#[tokio::test]
async fn the_appliances_of_profitability_are_found_inside_a_unit_by_their_identifier_or_by_a_name_whatever_its_accents_and_case()
 {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;
    station.appliance("Plaque exemple", "3,5 kW", "").await;
    let appliances = AppliancesOfProfitability::new(&());
    let the_oven = Appliance {
        id: oven.into(),
        name: name(FOUR_VENTILE),
    };

    let found = read_in_a_unit(&station, async |stores: &mut SqliteStores| {
        Ok([
            appliances.find_appliance(stores, oven.into()).await?,
            appliances
                .find_appliance(stores, Uuid::nil().into())
                .await?,
            appliances
                .find_appliance_named(stores, &name("FOUR VENTILE"))
                .await?,
            appliances
                .find_appliance_named(stores, &name("Four \u{E0} sole"))
                .await?,
        ])
    })
    .await;

    assert_eq!(found, [Some(the_oven.clone()), None, Some(the_oven), None]);
}

#[tokio::test]
async fn the_appliances_of_the_steps_are_read_outside_any_unit_each_once_by_their_names_of_now() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;
    let ports = station.recipes.ports();
    let id: ApplianceId = oven.into();

    let read = ports.appliances.appliances_of_steps(&[id, id]).await;
    let none = ports.appliances.appliances_of_steps(&[]).await;
    let unknown = ports
        .appliances
        .appliances_of_steps(&[Uuid::nil().into()])
        .await;

    assert_eq!(
        read.expect("the appliances"),
        [Appliance {
            id,
            name: name(FOUR_VENTILE),
        }]
    );
    assert_eq!(none.expect("no appliance"), []);
    let failure = unknown
        .expect_err("an appliance no step can hold")
        .to_string();
    assert!(failure.contains("is not kept"), "{failure}");
}

#[tokio::test]
async fn ac1_the_steps_of_a_name_are_linked_in_the_unit_that_creates_the_appliance_kept_with_it_or_undone_with_it()
 {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let step = json!({ "text": "Cuire.", "appliance": "four ventil\u{E9}", "applianceTime": 25 });
    station.step(tart, step).await;
    let entries = station.on.entries().await;
    let oven = an_appliance()
        .with_id(Uuid::from_u128(0xf01).into())
        .named(FOUR_VENTILE)
        .build();
    let ports = station.recipes.ports();
    let created_and_linked = |keep: bool| {
        let oven = oven.clone();
        async move |stores: &mut SqliteStores, entries: &mut Entries| {
            let added = create_appliance_in_a_unit(stores, entries, &oven).await?;
            assert_eq!(added, ApplianceAddition::Added);
            RecipesAndPurchasing
                .link_steps_named_as(stores, entries, &oven)
                .await?;
            Ok(if keep {
                Outcome::Commit(())
            } else {
                Outcome::Undo(())
            })
        }
    };

    ports
        .unit
        .run(&Actor::Person, created_and_linked(false))
        .await
        .expect("the unit undone");
    let after_the_undone = (
        station.read(tart).await["steps"][0]["applianceId"].clone(),
        station.on.entries().await,
    );
    ports
        .unit
        .run(&Actor::Person, created_and_linked(true))
        .await
        .expect("the unit kept");

    assert_eq!(after_the_undone, (Value::Null, entries));
    let listed = list_appliances_inner(&station.venue().await)
        .await
        .expect("the appliances");
    assert_eq!(listed.len(), 1);
    assert_eq!(
        station.read(tart).await["steps"][0]["applianceId"],
        json!(Uuid::from_u128(0xf01).to_string())
    );
    assert_eq!(station.on.entries().await, entries + 2);
}

#[tokio::test]
async fn ac2_an_appliance_renamed_is_named_so_by_the_recipe_read_its_page_and_its_sheet_whose_totals_group_its_times_under_it()
 {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;
    for step in [
        json!({ "text": "Cuire les fonds.", "applianceId": oven, "applianceTime": 25 }),
        json!({ "text": "Cuire la garniture.", "appliance": "four ventile", "applianceTime": 10 }),
        json!({ "text": "Gratiner.", "appliance": "Salamandre exemple", "applianceTime": 5 }),
    ] {
        station.step(tart, step).await;
    }

    let renamed = rename_appliance_inner(
        &station.venue().await,
        oven,
        arguments(json!({ "name": "Four mixte" })),
    )
    .await;

    assert_eq!(json_of(renamed.expect("renamed"))["name"], "Four mixte");
    let read = station.read(tart).await;
    let names: Vec<&Value> = read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| &step["appliance"])
        .collect();
    assert_eq!(
        names,
        [
            &json!("Four mixte"),
            &json!("Four mixte"),
            &json!("Salamandre exemple")
        ]
    );
    assert_eq!(
        read["stepTotals"]["applianceTimes"],
        json!([
            { "appliance": "Four mixte", "time": 35 },
            { "appliance": "Salamandre exemple", "time": 5 },
        ])
    );
    let ports = station.recipes.ports();
    let page = json_of(
        read_recipe_on_its_page_inner(&ports, tart)
            .await
            .expect("the page"),
    );
    let station_time = FixedStationTime::at(time(FIRST_OF_DECEMBER), 1);
    let offers = offers_of(&station);
    let labelling = LabellingOnSqlite::on(&offers, &station.on.database, &station_time);
    let (compositions, articles) = (labelling.compositions(), labelling.facts());
    let sheet = json_of(
        read_shown_recipe_sheet_inner(
            &ports,
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            &offers_of(&station),
            &offers_of(&station),
            &station_time,
            Printing::Available,
            tart,
        )
        .await
        .expect("the sheet"),
    );
    for shown in [&page, &sheet] {
        let names: Vec<&Value> = shown["steps"]
            .as_array()
            .expect("the steps")
            .iter()
            .map(|step| &step["appliance"]["name"])
            .collect();
        assert_eq!(
            names,
            [
                &json!("Four mixte"),
                &json!("Four mixte"),
                &json!("Salamandre exemple")
            ]
        );
        let totals = shown["stepTotals"].as_str().expect("the totals");
        assert!(
            totals.contains("35 min de Four mixte") && !totals.contains("ventil"),
            "{totals}"
        );
    }
}

/// How many sales of the recipe the database keeps, and how many components and steps.
async fn kept_of(station: &MovesOnSqlite, recipe: Uuid) -> [i64; 4] {
    let id = [recipe.to_string()];
    [
        station
            .number("SELECT count(*) FROM recipe WHERE id = ?", &id)
            .await,
        station
            .number("SELECT count(*) FROM sale WHERE recipe_id = ?", &id)
            .await,
        station
            .number(
                "SELECT count(*) FROM recipe_component WHERE recipe_id = ?",
                &id,
            )
            .await,
        station
            .number("SELECT count(*) FROM recipe_step WHERE recipe_id = ?", &id)
            .await,
    ]
}

/// CPT-16.18 AC2: the flan of the example data duplicated, its copy sold on Commande and Marché
/// as the flan is, the duplication undone deletes the copy and its two sales in one unit; the undo
/// of that undo brings them back.
#[tokio::test]
async fn cpt_16_18_ac2_the_copy_of_the_flan_undone_goes_with_its_two_sales_and_comes_back() {
    let station = MovesOnSqlite::new().await;
    let copy = duplicate_recipe_inner(&station.recipes.ports(), recipe_id::FLAN)
        .await
        .expect("the copy");
    let copy = Uuid::parse_str(&copy.id).expect("its id");
    let made = kept_of(&station, copy).await;
    assert_eq!(made[..2], [1, 2]);
    let write = station.latest_write().await;

    assert_eq!(station.undone(write).await, Ok(()));
    assert_eq!(kept_of(&station, copy).await, [0, 0, 0, 0]);
    assert_eq!(kept_of(&station, recipe_id::FLAN).await[..2], [1, 2]);

    let undo = station.latest_write().await;
    assert_eq!(station.undone(undo).await, Ok(()));
    assert_eq!(kept_of(&station, copy).await, made);
}

/// CPT-16.18: the copy of the flan renamed since refuses the undo of the duplication, naming that
/// change; once the change is undone, it no longer counts and the duplication undoes: a later
/// write undone never blocks it.
#[tokio::test]
async fn cpt_16_18_a_later_write_on_the_copy_undone_lets_the_duplication_undo() {
    let station = MovesOnSqlite::new().await;
    let copy = duplicate_recipe_inner(&station.recipes.ports(), recipe_id::FLAN)
        .await
        .expect("the copy");
    let copy = Uuid::parse_str(&copy.id).expect("its id");
    let write = station.latest_write().await;
    let renamed = json!({ "name": "Flan exemple renommé" });
    change_recipe_inner(&station.recipes.ports(), copy, arguments(renamed))
        .await
        .expect("the change");
    let later = station.latest_write().await;

    let refused = station.undone(write).await.expect_err("a refusal");
    assert!(
        matches!(refused, UndoWriteOutcome::Undo(UndoOutcome::ChangedSince(ref since)) if since.write == later),
        "{refused:?}"
    );
    assert_eq!(station.undone(later).await, Ok(()));
    assert_eq!(station.undone(write).await, Ok(()));
    assert_eq!(kept_of(&station, copy).await, [0, 0, 0, 0]);
}
