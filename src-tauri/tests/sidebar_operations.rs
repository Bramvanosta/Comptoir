//! The read of the sidebar (`read_sidebar_inner`), on the example data loaded into a SQLite of the
//! test helper: the name of the venue, and the counts under Recettes and under Achats, written,
//! and read again after a write; and the list of recipes on a channel (`list_recipe_tiles_inner`),
//! whose group "À regarder" the sidebar counts on the channel the station keeps (CPT-14.4).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::StationId;
use comptoir_journal::testing::at_once;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    ChosenInvoiceFiles, ShownOn, add_offer_inner, add_purchase_price_inner, ask_request_inner,
    change_venue_inner, choose_channel_inner, create_appliance_inner, create_category_inner,
    create_channel_inner, create_recipe_inner, list_recipe_tiles_inner, read_invoice_files_inner,
    read_sidebar_inner, read_station_preferences_inner, recipes_counted_inner,
};
use comptoir_lib::contract::{
    CountedParts, InvoiceFileGiven, MarginStateShown, RecipeTiles, TileOfARecipe, TileOnAChannel,
};
use comptoir_lib::example_data::{
    LoadOptions, load_example_data, load_example_data_with, the_invoice_to_read_as_read,
};
use comptoir_lib::forecast::ForecastOfTheStation;
use comptoir_lib::invoice_reading::InvoiceReadings;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_profitability::testing::{InMemoryChannels, InMemoryVenueSettings};
use comptoir_purchasing::InvoiceFileRead;
use comptoir_purchasing::testing::ScriptedInvoiceReading;
use comptoir_sqlite::Database;
use comptoir_sqlite::test_database::TestDatabase;
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{StationOfM2, venue_of_the_set};
use serde_json::{Value, json};
use uuid::Uuid;

/// The example data loaded into a migrated database, its venue made as the core makes it at the
/// opening, and Purchasing and Recipes on it as the person at the station writes and reads them,
/// at the set's today.
async fn the_example_data() -> (TestDatabase, Contexts) {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    (database, contexts)
}

async fn the_example_data_and_its_station() -> (TestDatabase, StationId) {
    the_example_data_as(None).await
}

/// The example data loaded as `options` ask, the whole set for none.
async fn the_example_data_as(options: Option<LoadOptions>) -> (TestDatabase, StationId) {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    match options {
        Some(options) => {
            load_example_data_with(database.database(), station, &example_data(), options).await
        }
        None => load_example_data(database.database(), station, &example_data()).await,
    }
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

/// Purchasing, Recipes, the venue settings and the forecast of the person at the station.
struct Contexts {
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
    forecast: ForecastOfTheStation,
}

async fn the_contexts(database: &Database, station: StationId) -> Contexts {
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
        Arc::clone(&station_time),
    );
    let forecast = ForecastOfTheStation::of_the_person_at_the_station(
        database,
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
        station_time,
    );
    let recipes = Recipes::of_the_person_at_the_station(
        database,
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
    );
    let venue = the_venue_settings(database, station).await;
    Contexts {
        purchasing,
        recipes,
        venue,
        forecast,
    }
}

/// A station that never chose a channel nor the labour: the first channel, labour counted.
const NEVER_CHOSEN: ShownOn = ShownOn {
    channel_id: None,
    counted_parts: CountedParts::ALL,
};

/// The sidebar as the wire carries it, "À regarder" on the channel and the labour given.
async fn the_sidebar_on(contexts: &Contexts, shown_on: ShownOn) -> Value {
    let (purchasing, recipes) = (contexts.purchasing.ports().await, contexts.recipes.ports());
    let venue = contexts.venue.ports().await;
    let full_costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let forecast = contexts.forecast.ports().await;
    let sidebar = read_sidebar_inner(&purchasing, &full_costs, forecast.unit, shown_on)
        .await
        .expect("the sidebar is read");
    serde_json::to_value(sidebar).expect("the sidebar as JSON")
}

/// The sidebar of a station that never chose a channel nor the labour.
async fn the_sidebar(contexts: &Contexts) -> Value {
    the_sidebar_on(contexts, NEVER_CHOSEN).await
}

/// The list of recipes as the screen asks it, on the channel and with the labour given.
async fn the_list(contexts: &Contexts, filter: Value, shown_on: ShownOn) -> RecipeTiles {
    let (purchasing, recipes) = (contexts.purchasing.ports().await, contexts.recipes.ports());
    let venue = contexts.venue.ports().await;
    let full_costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let filter = serde_json::from_value(filter).expect("a filter");
    list_recipe_tiles_inner(
        &full_costs,
        filter,
        shown_on.channel_id,
        shown_on.counted_parts,
    )
    .await
    .expect("the list is read")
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
    let (_database, contexts) = the_example_data().await;
    let set = example_data();

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(
        categories_of(&sidebar),
        owned(&[
            ("Tartes et flans", "gold", "citrus", "2"),
            ("Biscuits", "amber", "cookie", "2"),
            ("Choux", "copper", "croissant", "1"),
            ("Entremets", "rose", "cake-slice", "1"),
            ("Boissons", "green", "tasse-the", "4"),
            ("Bases", "lavender", "layers", "4"),
            ("Formules", "lavender", "cake-slice", "1"),
        ])
    );
    // On Salon de thé, the first channel: the paris-brest under its target and the entremets,
    // whose cost is incomplete (CPT-14.4).
    assert_eq!(sidebar["recipes"]["toLookAtShown"], json!("2"));
    assert_eq!(
        sidebar["purchasing"],
        json!({
            "articlesShown": set.articles.len().to_string(),
            "suppliersShown": set.suppliers.len().to_string(),
            "invoicesShown": "0",
        })
    );
}

/// CPT-29.13 AC1: beside Factures, the invoices to read or to review, none of the ten recorded of
/// the set: none before the PDF of EX-2041 and a photo are given, 2 once they are given, still 2
/// once they are read, to review.
#[tokio::test]
async fn cpt_29_13_ac1_the_sidebar_counts_the_invoices_to_read_or_to_review_beside_factures() {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    let set = example_data();
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(set.today), SystemClock, database.database())
        .await
        .expect("a noon");
    let readings = InvoiceReadings::on(
        database.database(),
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
        ScriptedInvoiceReading::answering(InvoiceFileRead {
            answer: Ok(the_invoice_to_read_as_read(&set)),
            reading: None,
        }),
    );
    let ex_2041 = invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let photo = [0xFF, 0xD8, 0xFF, 0xE0, b'e', b'x'];
    let given = |name: &str, bytes: &[u8]| InvoiceFileGiven::Bytes {
        base64: BASE64.encode(bytes),
        name: name.to_string(),
    };
    let before = the_sidebar(&contexts).await;

    read_invoice_files_inner(
        &readings,
        &ChosenInvoiceFiles::default(),
        vec![
            given("EX-2041.pdf", &ex_2041.bytes),
            given("IMG_0412.HEIC", &photo),
        ],
    )
    .await
    .expect("the files given");
    let to_read = the_sidebar(&contexts).await;
    for _ in 0..400 {
        if !readings.is_reading() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let to_review = the_sidebar(&contexts).await;

    assert_eq!(before["purchasing"]["invoicesShown"], json!("0"));
    assert_eq!(to_read["purchasing"]["invoicesShown"], json!("2"));
    assert!(!readings.is_reading(), "the readings ended");
    assert_eq!(to_review["purchasing"]["invoicesShown"], json!("2"));
}

#[tokio::test]
async fn cpt_25_10_ac2_a_recipe_created_in_a_category_counts_one_more_there_when_the_sidebar_is_read_again()
 {
    let (_database, contexts) = the_example_data().await;
    let before = the_sidebar(&contexts).await;
    let choux = before["recipes"]["categories"][2]["category"]["id"].clone();

    let creation = serde_json::from_value(json!({
        "name": "Chou exemple",
        "yield": { "value": "10", "unit": "piece" },
        "yieldNoun": "choux",
        "categoryId": choux,
    }))
    .expect("a creation");
    create_recipe_inner(&contexts.recipes.ports(), creation)
        .await
        .expect("the recipe is created");
    let after = the_sidebar(&contexts).await;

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
    let (_database, contexts) = the_example_data().await;
    let creation = serde_json::from_value(json!({
        "name": "Catégorie exemple",
        "colour": "slate",
        "icon": "macaron",
    }))
    .expect("a creation");
    create_category_inner(&contexts.recipes.ports(), creation)
        .await
        .expect("the category is created");

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(
        categories_of(&sidebar).last(),
        owned(&[("Catégorie exemple", "slate", "macaron", "0")]).first()
    );
}

#[tokio::test]
async fn cpt_12_6_ac4_the_sidebar_gives_the_name_of_the_venue_once_it_is_named() {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    let unnamed = the_sidebar(&contexts).await;

    the_venue_named(database.database(), station, "Pâtisserie exemple").await;
    let named = the_sidebar(&contexts).await;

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
    let contexts = the_contexts(database.database(), station).await;

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(sidebar["venueName"], Value::Null);
}

/// CPT-11.10 AC4: under Rentabilité, the sidebar counts the appliances of the example data, five
/// since the kettle (CPT-14.14), and none on a database that has none.
#[tokio::test]
async fn cpt_11_10_ac4_the_sidebar_counts_the_four_appliances_of_the_example_data() {
    let (_database, contexts) = the_example_data().await;
    let empty = TestDatabase::new().await;
    let station = empty
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let nothing = the_contexts(empty.database(), station).await;

    let sidebar = the_sidebar(&contexts).await;
    let without_any = the_sidebar(&nothing).await;

    assert_eq!(sidebar["profitability"]["appliancesShown"], json!("5"));
    assert_eq!(without_any["profitability"]["appliancesShown"], json!("0"));
}

/// CPT-13.11 AC1: under Rentabilité, the sidebar counts the four channels of the example data, then
/// five once "Traiteur" is created, and none on a database that has none.
#[tokio::test]
async fn cpt_13_11_ac1_the_sidebar_counts_the_four_channels_of_the_example_data_then_five() {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    let empty = TestDatabase::new().await;
    let no_station = empty
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let nothing = the_contexts(empty.database(), no_station).await;

    let four = the_sidebar(&contexts).await;
    let creation = serde_json::from_value(json!({ "name": "Traiteur" })).expect("a creation");
    create_channel_inner(&contexts.venue.ports().await, creation)
        .await
        .expect("the channel is created");
    let five = the_sidebar(&contexts).await;
    let none = the_sidebar(&nothing).await;

    assert_eq!(
        four["profitability"],
        json!({ "channelsShown": "4", "appliancesShown": "5" })
    );
    assert_eq!(five["profitability"]["channelsShown"], json!("5"));
    assert_eq!(none["profitability"]["channelsShown"], json!("0"));
}

// The list of recipes on a channel (CPT-14.4), on the example data: Salon de thé at a target of
// 40 %, Marché at 35 %, the tart sold on both, the paris-brest on Salon de thé alone, the entremets
// incomplete, the purée de framboise having no offer.

const TART: &str = "Tartelette citron meringu\u{E9}e";
const PARIS_BREST: &str = "Paris-brest individuel";
const ENTREMETS: &str = "Entremets framboise pistache";
const PASTRY: &str = "P\u{E2}te sucr\u{E9}e";

fn every_recipe() -> Value {
    json!({ "search": "", "toLookAt": false, "categoryId": null })
}

/// The identifier of a recipe or a channel of the example data, by its name.
fn id_of(name: &str) -> Uuid {
    let set = example_data();
    set.recipes
        .iter()
        .map(|recipe| (recipe.name, recipe.id))
        .chain(
            set.channels
                .iter()
                .map(|channel| (channel.name, channel.id)),
        )
        .find_map(|(named, id)| (named == name).then_some(id))
        .unwrap_or_else(|| panic!("The example data set has no {name}."))
}

fn on(channel: &str, counted_parts: CountedParts) -> ShownOn {
    ShownOn {
        channel_id: Some(id_of(channel)),
        counted_parts,
    }
}

/// A recipe of the list, by its name, in the first line that holds it.
fn tile<'a>(list: &'a RecipeTiles, name: &str) -> &'a TileOfARecipe {
    list.lines
        .iter()
        .flat_map(|line| &line.recipes)
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("no tile of {name}"))
}

/// The names of the recipes to look at, in the order of the lines.
fn to_look_at(list: &RecipeTiles) -> Vec<&str> {
    list.lines
        .iter()
        .flat_map(|line| &line.recipes)
        .filter(|recipe| recipe.tile.as_ref().is_some_and(|tile| tile.is_to_look_at))
        .map(|recipe| recipe.name.as_str())
        .collect()
}

/// A figure written as the core writes it: a space that never breaks before `€` and `%`.
fn written(figure: &str) -> String {
    figure.replace(' ', "\u{A0}")
}

/// A sentence written as the core writes it: a space that never breaks before `€` and `%`, and a
/// narrow one before a colon.
fn said(sentence: &str) -> String {
    sentence
        .replace(" \u{20AC}", "\u{A0}\u{20AC}")
        .replace(" %", "\u{A0}%")
        .replace(" :", "\u{202F}:")
}

#[tokio::test]
async fn cpt_14_4_ac1_on_salon_de_the_a_regarder_holds_the_paris_brest_and_the_entremets_the_tart_reads_3_74_and_40_3_reached_and_the_sidebar_counts_2()
 {
    let (_database, contexts) = the_example_data().await;

    let list = the_list(&contexts, every_recipe(), NEVER_CHOSEN).await;
    let sidebar = the_sidebar(&contexts).await;

    let channel = list.channel.as_ref().expect("a channel");
    assert_eq!(channel.name, "Salon de th\u{E9}");
    assert_eq!(list.channels.len(), 4);
    assert_eq!(to_look_at(&list), [PARIS_BREST, ENTREMETS]);
    assert_eq!(list.to_look_at_shown.as_deref(), Some("2"));
    assert_eq!(list.to_look_at_kept_shown.as_deref(), Some("2 recettes"));
    assert_eq!(
        list.summary_shown,
        format!(
            "{}, 2 \u{E0} regarder sur Salon de th\u{E9}",
            list.count_shown
        )
    );
    let tart = tile(&list, TART).tile.as_ref().expect("its tile");
    assert_eq!(tart.on_the_channel, TileOnAChannel::Sold);
    assert_eq!(
        (tart.amount_shown.as_str(), tart.per_shown.as_str()),
        (written("3,74 €").as_str(), "/ pi\u{E8}ce")
    );
    let rate = tart.rate.as_ref().expect("its rate");
    assert_eq!(
        (rate.rate_shown.clone(), rate.state),
        (written("40,3 %"), MarginStateShown::Reached)
    );
    assert_eq!(
        (rate.rate_drawn.as_deref(), rate.target_drawn.as_deref()),
        (Some("40.31"), Some("40"))
    );
    assert!(!tart.is_to_look_at && tart.foot_shown.is_none());
    // Recette M2 2: its selling price, and what its bar says on hover.
    assert_eq!(
        tart.sold_at_shown.as_deref(),
        Some(said("Vendue 6,90 \u{20AC} TTC").as_str())
    );
    assert_eq!(
        tart.margin_said.as_deref(),
        Some(
            said(
                "Vendue 6,90 \u{20AC} TTC sur Salon de th\u{E9}, co\u{FB}t complet 3,74 \u{20AC}, \
                 marge 2,53 \u{20AC}\nTaux de marque 40,3 %, objectif 40 % : objectif atteint"
            )
            .as_str()
        )
    );
    let entremets = tile(&list, ENTREMETS).tile.as_ref().expect("its tile");
    assert_eq!(
        entremets
            .rate
            .as_ref()
            .map(|rate| (rate.rate_shown.as_str(), rate.state)),
        Some(("incomplet", MarginStateShown::Incomplete))
    );
    assert!(entremets.is_foot_a_warning);
    // Not sold on Salon de thé: no price, nothing for a bar to say.
    assert_eq!(
        (&entremets.sold_at_shown, &entremets.margin_said),
        (&None, &None)
    );
    assert_eq!(sidebar["recipes"]["toLookAtShown"], json!("2"));
}

#[tokio::test]
async fn cpt_14_4_ac2_on_marche_the_tiles_the_group_its_count_and_the_summary_follow_its_prices_and_its_target()
 {
    let (_database, contexts) = the_example_data().await;
    let marche = on("March\u{E9}", CountedParts::ALL);

    let list = the_list(&contexts, every_recipe(), marche).await;
    let sidebar = the_sidebar_on(&contexts, marche).await;

    assert_eq!(to_look_at(&list), [TART, ENTREMETS]);
    assert_eq!(
        list.summary_shown,
        format!("{}, 2 \u{E0} regarder sur March\u{E9}", list.count_shown)
    );
    let tart = tile(&list, TART).tile.as_ref().expect("its tile");
    assert_eq!(tart.amount_shown, written("4,17 €"));
    let rate = tart.rate.as_ref().expect("its rate");
    assert_eq!(
        (
            rate.rate_shown.clone(),
            rate.state,
            rate.target_drawn.as_deref()
        ),
        (written("11,9 %"), MarginStateShown::Under, Some("35"))
    );
    assert_eq!(
        tart.margin_said.as_deref(),
        Some(
            said(
                "Vendue 5,00 \u{20AC} TTC sur March\u{E9}, co\u{FB}t complet 4,17 \u{20AC}, \
                 marge 0,57 \u{20AC}\nTaux de marque 11,9 %, objectif 35 % : sous l'objectif"
            )
            .as_str()
        )
    );
    let paris_brest = tile(&list, PARIS_BREST).tile.as_ref().expect("its tile");
    assert_eq!(paris_brest.on_the_channel, TileOnAChannel::NotSold);
    assert_eq!(paris_brest.foot_shown.as_deref(), Some("Pas vendue ici"));
    assert!(paris_brest.rate.is_none() && !paris_brest.is_foot_a_warning);
    assert_eq!(sidebar["recipes"]["toLookAtShown"], json!("2"));
    // The group alone, as "À regarder" chosen in the sidebar asks it.
    let group = the_list(
        &contexts,
        json!({ "search": "", "toLookAt": true, "categoryId": null }),
        marche,
    )
    .await;
    assert_eq!(to_look_at(&group), [TART, ENTREMETS]);
    assert_eq!(group.kept_shown.as_deref(), Some("2 recettes"));
    assert!(
        group
            .lines
            .iter()
            .all(|line| line.count_shown == "1 recette")
    );
}

#[tokio::test]
async fn cpt_14_4_ac3_without_labour_on_salon_de_the_the_tart_reads_1_74_and_72_2() {
    let (_database, contexts) = the_example_data().await;

    let list = the_list(
        &contexts,
        every_recipe(),
        on(
            "Salon de th\u{E9}",
            CountedParts {
                labour: false,
                ..CountedParts::ALL
            },
        ),
    )
    .await;

    let tart = tile(&list, TART).tile.as_ref().expect("its tile");
    assert_eq!(tart.amount_shown, written("1,74 €"));
    assert_eq!(
        tart.rate.as_ref().map(|rate| rate.rate_shown.clone()),
        Some(written("72,2 %"))
    );
}

#[tokio::test]
async fn cpt_14_4_ac4_a_base_reads_its_cost_per_kilogram_without_a_rate_and_without_a_channel_each_tile_is_on_none()
 {
    let (_database, contexts) = the_example_data().await;
    let list = the_list(&contexts, every_recipe(), NEVER_CHOSEN).await;
    let pastry = tile(&list, PASTRY).tile.as_ref().expect("its tile");
    assert_eq!(pastry.on_the_channel, TileOnAChannel::Base);
    assert_eq!(pastry.per_shown, "/ kg");
    assert!(pastry.rate.is_none() && pastry.foot_shown.is_none());

    // The example data without its channels, in memory: every tile is on none.
    let today = example_data().today.to_string();
    let venue = InMemoryVenueSettings {
        channels: InMemoryChannels::holding(&[]),
        ..venue_of_the_set()
    };
    let station = StationOfM2::of(the_example_set_with_its_steps().on(&today), venue, &today);
    let without_a_channel = at_once(list_recipe_tiles_inner(
        &station.ports(),
        serde_json::from_value(every_recipe()).expect("a filter"),
        None,
        CountedParts::ALL,
    ))
    .expect("the list is read");
    let sidebar = at_once(read_sidebar_of_memory(&station)).expect("the sidebar");
    assert!(without_a_channel.channel.is_none() && without_a_channel.channels.is_empty());
    let tart = tile(&without_a_channel, TART)
        .tile
        .as_ref()
        .expect("its tile");
    assert_eq!(tart.on_the_channel, TileOnAChannel::NoChannel);
    assert_eq!(tart.foot_shown.as_deref(), Some("Sur aucun canal"));
    assert!(tart.rate.is_none() && !tart.is_to_look_at);
    assert_eq!(to_look_at(&without_a_channel), [ENTREMETS]);
    assert_eq!(
        without_a_channel.summary_shown,
        format!("{}, 1 \u{E0} regarder", without_a_channel.count_shown)
    );
    assert_eq!(sidebar.to_look_at_shown, "1");
}

/// "À regarder" and the categories of the sidebar of a station in memory that never chose a
/// channel nor the labour.
async fn read_sidebar_of_memory(
    station: &StationOfM2,
) -> Result<comptoir_lib::contract::RecipesInTheSidebar, comptoir_lib::contract::ErrorDto> {
    recipes_counted_inner(&station.ports(), None, CountedParts::ALL).await
}

#[tokio::test]
async fn cpt_14_4_ac5_with_none_under_its_target_nor_incomplete_a_regarder_is_counted_none_and_marche_chosen_is_shown_once_started_again()
 {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    // The purée de framboise given an offer and a price, and the "Four à sole" of its step 3
    // created, the entremets is complete; Événement sells nothing, so no recipe is under its
    // target there.
    let purchasing = contexts.purchasing.ports().await;
    let offer = add_offer_inner(
        &purchasing,
        comptoir_example_data::article_id::PUREE_DE_FRAMBOISE,
        serde_json::from_value(json!({
            "supplierId": comptoir_example_data::supplier_id::PRIMEUR,
            "packSize": { "value": "1", "unit": "kilogram" },
        }))
        .expect("an offer"),
    )
    .await
    .expect("the offer is added");
    add_purchase_price_inner(
        &purchasing,
        Uuid::parse_str(&offer.id).expect("an identifier"),
        serde_json::from_value(json!({ "date": "2026-11-02", "amount": "9,00" })).expect("a price"),
    )
    .await
    .expect("the price is added");
    create_appliance_inner(
        &contexts.venue.ports().await,
        serde_json::from_value(
            json!({ "name": "Four \u{E0} sole", "power": "6", "utilisation": "" }),
        )
        .expect("an appliance"),
    )
    .await
    .expect("the appliance is created");
    let evenement = on("\u{C9}v\u{E9}nement", CountedParts::ALL);

    let list = the_list(&contexts, every_recipe(), evenement).await;
    let sidebar = the_sidebar_on(&contexts, evenement).await;

    assert!(to_look_at(&list).is_empty(), "{:?}", tile(&list, ENTREMETS));
    assert_eq!(
        (
            list.to_look_at_shown.as_deref(),
            list.to_look_at_kept_shown.as_deref()
        ),
        (None, None)
    );
    assert_eq!(list.summary_shown, list.count_shown);
    assert_eq!(sidebar["recipes"]["toLookAtShown"], json!("0"));

    // Marché chosen, then the application started again: the preferences read from the folder.
    let folder = tempfile::tempdir().expect("a folder");
    let venue = contexts.venue.ports().await;
    choose_channel_inner(folder.path(), &venue, id_of("March\u{E9}"))
        .await
        .expect("Marché is kept");
    let kept = read_station_preferences_inner(folder.path(), &venue)
        .await
        .expect("the preferences");
    let started_again = ShownOn::kept_in(folder.path());
    let list = the_list(
        &contexts,
        every_recipe(),
        ShownOn {
            channel_id: kept
                .channel_id
                .map(|id| Uuid::parse_str(&id).expect("an identifier")),
            counted_parts: kept.counted_parts,
        },
    )
    .await;
    assert_eq!(
        list.channel.map(|channel| channel.name),
        Some("March\u{E9}".to_string())
    );
    assert_eq!(started_again.channel_id, Some(id_of("March\u{E9}")));
    assert!(list.summary_shown.ends_with("sur March\u{E9}"));
}

/// Recette M2 2: on Commande, the entremets, sold there and its cost incomplete, says its price,
/// its cost at least and its margin and its rate at most, and that its cost is incomplete.
#[tokio::test]
async fn recette_m2_2_on_commande_the_bar_of_the_entremets_says_its_cost_is_incomplete() {
    let (_database, contexts) = the_example_data().await;

    let list = the_list(&contexts, every_recipe(), on("Commande", CountedParts::ALL)).await;

    let entremets = tile(&list, ENTREMETS).tile.as_ref().expect("its tile");
    assert_eq!(entremets.on_the_channel, TileOnAChannel::Sold);
    assert_eq!(
        entremets.sold_at_shown.as_deref(),
        Some(said("Vendue 48,00 \u{20AC} TTC").as_str())
    );
    assert_eq!(
        entremets.margin_said.as_deref(),
        Some(
            said(
                "Vendue 48,00 \u{20AC} TTC sur Commande, co\u{FB}t complet au moins 16,65 \u{20AC}, \
                 marge au plus 28,85 \u{20AC}\nTaux de marque au plus 63,4 %, objectif 35 % : \
                 co\u{FB}t incomplet"
            )
            .as_str()
        )
    );
}

/// Purchasing of `Assistant exemple` on the database, as the connector writes and asks.
async fn the_assistant(database: &Database, station: StationId) -> Purchasing {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    Purchasing::on(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
        comptoir_journal::Actor::Assistant {
            name: "Assistant exemple".to_string(),
        },
    )
}

/// CPT-16.11 AC1: three requests asked by the assistant, the sidebar answers 3 beside Activité,
/// and 0 before any.
#[tokio::test]
async fn cpt_16_11_ac1_the_sidebar_counts_the_requests_waiting_beside_activite() {
    let (database, station) = the_example_data_and_its_station().await;
    let contexts = the_contexts(database.database(), station).await;
    let assistant = the_assistant(database.database(), station).await;
    let before = the_sidebar(&contexts).await;

    for name in [
        "Essai un exemple",
        "Essai deux exemple",
        "Essai trois exemple",
    ] {
        let creation = serde_json::from_value(json!({
            "name": name,
            "yield": { "value": "1", "unit": "kilogram" },
        }))
        .expect("a creation");
        let recipe = create_recipe_inner(&contexts.recipes.ports(), creation)
            .await
            .expect("the recipe is created");
        let asks = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": recipe.id });
        ask_request_inner(
            &assistant.ports().await,
            serde_json::from_value(asks).expect("a request"),
        )
        .await
        .expect("the request is asked");
    }
    let after = the_sidebar(&contexts).await;

    assert_eq!(before["activity"], json!({ "requestsShown": "0" }));
    assert_eq!(after["activity"], json!({ "requestsShown": "3" }));
}

/// CPT-27.21 AC1: the example data without its forecast has no entry under Prévisionnel; started,
/// the forecast gains its entries, no sale beside "Ventes".
#[tokio::test]
async fn cpt_27_21_ac1_the_sidebar_gains_the_entries_of_the_forecast_once_it_is_started() {
    let options = LoadOptions {
        forecast: false,
        subject_to_vat: false,
    };
    let (database, station) = the_example_data_as(Some(options)).await;
    let contexts = the_contexts(database.database(), station).await;
    let before = the_sidebar(&contexts).await;

    comptoir_lib::forecast_ports!(
        contexts.purchasing,
        contexts.recipes,
        contexts.venue,
        contexts.forecast,
        |ports| comptoir_lib::commands::start_forecast_inner(&ports, None)
            .await
            .expect("the forecast is started")
    );
    let after = the_sidebar(&contexts).await;

    assert_eq!(before["forecast"], Value::Null);
    assert_eq!(
        after["forecast"],
        json!({ "salesShown": "0", "investmentsShown": "0", "scenariosShown": "0" })
    );
}

/// CPT-27.21 AC2: the example data with its forecast counts its 4 sales beside "Ventes".
#[tokio::test]
async fn cpt_27_21_ac2_the_sidebar_counts_the_four_sales_of_the_forecast_beside_ventes() {
    let (_database, contexts) = the_example_data().await;

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(sidebar["forecast"]["salesShown"], json!("4"));
}

/// CPT-27.32 AC1: the example data with its forecast counts its 9 investments beside
/// "Investissements".
#[tokio::test]
async fn cpt_27_32_ac1_the_sidebar_counts_the_nine_investments_beside_investissements() {
    let (_database, contexts) = the_example_data().await;

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(sidebar["forecast"]["investmentsShown"], json!("9"));
}

/// CPT-27.24 AC1: the example data with its forecast counts its 2 scenarios beside "Scénarios".
#[tokio::test]
async fn cpt_27_24_ac1_the_sidebar_counts_the_two_scenarios_beside_scenarios() {
    let (_database, contexts) = the_example_data().await;

    let sidebar = the_sidebar(&contexts).await;

    assert_eq!(
        sidebar["forecast"],
        json!({ "salesShown": "4", "investmentsShown": "9", "scenariosShown": "2" })
    );
}
