//! The read of the sidebar (`read_sidebar_inner`), on the example data loaded into a SQLite of the
//! test helper: the name of the venue, and the counts under Recettes and under Achats, written,
//! and read again after a write.

use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::StationId;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    change_venue_inner, create_category_inner, create_channel_inner, create_recipe_inner,
    read_sidebar_inner,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::Database;
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::{Value, json};

/// The example data loaded into a migrated database, its venue made as the core makes it at the
/// opening, and Purchasing and Recipes on it as the person at the station writes and reads them,
/// at the set's today.
async fn the_example_data() -> (TestDatabase, Purchasing, Recipes) {
    let (database, station) = the_example_data_and_its_station().await;
    let (purchasing, recipes) = the_contexts(database.database(), station).await;
    (database, purchasing, recipes)
}

async fn the_example_data_and_its_station() -> (TestDatabase, StationId) {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    load_example_data(database.database(), station, &example_data())
        .await
        .expect("the example data is loaded");
    let zone = TimeZone::parse("Europe/Paris").expect("a zone of the tz database");
    let making = VenueMakingPorts {
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7Generator),
        time_zone: &zone,
    };
    venue_made_when_none(database.database(), station, MADE_AT_THE_OPENING, making)
        .await
        .expect("the venue");
    (database, station)
}

/// The venue settings of the person at the station, on the set's today.
async fn the_venue_settings(database: &Database, station: StationId) -> VenueSettings {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    VenueSettings::of_the_person_at_the_station(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    )
}

/// Names the venue as Établissement does, the person at the station its actor.
async fn the_venue_named(database: &Database, station: StationId, name: &str) {
    let venue = the_venue_settings(database, station).await;
    let change = serde_json::from_value(json!({ "name": name })).expect("a change");
    change_venue_inner(&venue.ports().await, change)
        .await
        .expect("the venue is named");
}

async fn the_contexts(database: &Database, station: StationId) -> (Purchasing, Recipes) {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    let purchasing = Purchasing::of_the_person_at_the_station(
        database,
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
        station_time,
    );
    let recipes =
        Recipes::of_the_person_at_the_station(database, station, clock, Arc::new(UuidV7Generator));
    (purchasing, recipes)
}

/// The sidebar as the wire carries it.
async fn the_sidebar(purchasing: &Purchasing, recipes: &Recipes) -> Value {
    let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
    let sidebar = read_sidebar_inner(&purchasing, &recipes, purchasing.unit)
        .await
        .expect("the sidebar is read");
    serde_json::to_value(sidebar).expect("the sidebar as JSON")
}

/// Each category of the sidebar, its name, its hue, its icon and its count written.
fn categories_of(sidebar: &Value) -> Vec<(String, String, String, String)> {
    sidebar["recipes"]["categories"]
        .as_array()
        .expect("the categories")
        .iter()
        .map(|chip| {
            let text = |value: &Value| value.as_str().expect("a text").to_string();
            (
                text(&chip["category"]["name"]),
                text(&chip["category"]["colour"]),
                text(&chip["category"]["icon"]),
                text(&chip["countShown"]),
            )
        })
        .collect()
}

fn owned(rows: &[(&str, &str, &str, &str)]) -> Vec<(String, String, String, String)> {
    rows.iter()
        .map(|(name, colour, icon, count)| {
            (
                name.to_string(),
                colour.to_string(),
                icon.to_string(),
                count.to_string(),
            )
        })
        .collect()
}

#[tokio::test]
async fn cpt_25_10_ac1_the_sidebar_of_the_example_data_counts_each_category_the_recipes_to_complete_the_articles_and_the_suppliers()
 {
    let (_database, purchasing, recipes) = the_example_data().await;
    let set = example_data();

    let sidebar = the_sidebar(&purchasing, &recipes).await;

    assert_eq!(
        categories_of(&sidebar),
        owned(&[
            ("Tartes et flans", "gold", "citrus", "2"),
            ("Biscuits", "amber", "cookie", "2"),
            ("Choux", "copper", "croissant", "1"),
            ("Entremets", "rose", "cake-slice", "1"),
            ("Bases", "lavender", "layers", "4"),
        ])
    );
    assert_eq!(sidebar["recipes"]["toCompleteShown"], json!("1"));
    assert_eq!(
        sidebar["purchasing"],
        json!({
            "articlesShown": set.articles.len().to_string(),
            "suppliersShown": set.suppliers.len().to_string(),
        })
    );
}

#[tokio::test]
async fn cpt_25_10_ac2_a_recipe_created_in_a_category_counts_one_more_there_when_the_sidebar_is_read_again()
 {
    let (_database, purchasing, recipes) = the_example_data().await;
    let before = the_sidebar(&purchasing, &recipes).await;
    let choux = before["recipes"]["categories"][2]["category"]["id"].clone();

    let creation = serde_json::from_value(json!({
        "name": "Chou exemple",
        "yield": { "value": "10", "unit": "piece" },
        "yieldNoun": "choux",
        "categoryId": choux,
    }))
    .expect("a creation");
    create_recipe_inner(&recipes.ports(), creation)
        .await
        .expect("the recipe is created");
    let after = the_sidebar(&purchasing, &recipes).await;

    assert_eq!(categories_of(&after)[2].0, "Choux");
    assert_eq!(categories_of(&after)[2].3, "2");
    let others = |sidebar: &Value| {
        let mut categories = categories_of(sidebar);
        categories.remove(2);
        categories
    };
    assert_eq!(others(&after), others(&before));
    assert_eq!(after["purchasing"], before["purchasing"]);
}

#[tokio::test]
async fn cpt_25_10_ac1_a_category_without_a_recipe_comes_last_with_a_count_of_zero() {
    let (_database, purchasing, recipes) = the_example_data().await;
    let creation = serde_json::from_value(json!({
        "name": "Catégorie exemple",
        "colour": "slate",
        "icon": "macaron",
    }))
    .expect("a creation");
    create_category_inner(&recipes.ports(), creation)
        .await
        .expect("the category is created");

    let sidebar = the_sidebar(&purchasing, &recipes).await;

    assert_eq!(
        categories_of(&sidebar).last(),
        owned(&[("Catégorie exemple", "slate", "macaron", "0")]).first()
    );
}

#[tokio::test]
async fn cpt_12_6_ac4_the_sidebar_gives_the_name_of_the_venue_once_it_is_named() {
    let (database, station) = the_example_data_and_its_station().await;
    let (purchasing, recipes) = the_contexts(database.database(), station).await;
    let unnamed = the_sidebar(&purchasing, &recipes).await;

    the_venue_named(database.database(), station, "Pâtisserie exemple").await;
    let named = the_sidebar(&purchasing, &recipes).await;

    assert_eq!(unnamed["venueName"], Value::Null);
    assert_eq!(named["venueName"], json!("Pâtisserie exemple"));
    assert_eq!(named["recipes"], unnamed["recipes"]);
    assert_eq!(named["purchasing"], unnamed["purchasing"]);
}

#[tokio::test]
async fn cpt_12_6_ac4_a_database_whose_venue_is_not_made_yet_gives_no_name() {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let (purchasing, recipes) = the_contexts(database.database(), station).await;

    let sidebar = the_sidebar(&purchasing, &recipes).await;

    assert_eq!(sidebar["venueName"], Value::Null);
}

/// CPT-11.10 AC4: under Rentabilité, the sidebar counts the four appliances of the example data,
/// and none on a database that has none.
#[tokio::test]
async fn cpt_11_10_ac4_the_sidebar_counts_the_four_appliances_of_the_example_data() {
    let (_database, purchasing, recipes) = the_example_data().await;
    let empty = TestDatabase::new().await;
    let station = empty
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let (no_purchasing, no_recipes) = the_contexts(empty.database(), station).await;

    let sidebar = the_sidebar(&purchasing, &recipes).await;
    let without_any = the_sidebar(&no_purchasing, &no_recipes).await;

    assert_eq!(sidebar["profitability"]["appliancesShown"], json!("4"));
    assert_eq!(without_any["profitability"]["appliancesShown"], json!("0"));
}

/// CPT-13.11 AC1: under Rentabilité, the sidebar counts the four channels of the example data, then
/// five once "Traiteur" is created, and none on a database that has none.
#[tokio::test]
async fn cpt_13_11_ac1_the_sidebar_counts_the_four_channels_of_the_example_data_then_five() {
    let (database, station) = the_example_data_and_its_station().await;
    let (purchasing, recipes) = the_contexts(database.database(), station).await;
    let empty = TestDatabase::new().await;
    let no_station = empty
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let (no_purchasing, no_recipes) = the_contexts(empty.database(), no_station).await;

    let four = the_sidebar(&purchasing, &recipes).await;
    let venue = the_venue_settings(database.database(), station).await;
    let creation = serde_json::from_value(json!({ "name": "Traiteur" })).expect("a creation");
    create_channel_inner(&venue.ports().await, creation)
        .await
        .expect("the channel is created");
    let five = the_sidebar(&purchasing, &recipes).await;
    let none = the_sidebar(&no_purchasing, &no_recipes).await;

    assert_eq!(
        four["profitability"],
        json!({ "channelsShown": "4", "appliancesShown": "4" })
    );
    assert_eq!(five["profitability"]["channelsShown"], json!("5"));
    assert_eq!(none["profitability"]["channelsShown"], json!("0"));
}
