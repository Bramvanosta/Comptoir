//! The reading tools of M2 of the local MCP server (CPT-14.5), its real binary driven by rmcp's
//! client on a throwaway data folder: the example data set loaded into it through the use cases
//! of the three contexts, the venue made by the core in Paris, and the binary started on the set's
//! today (`COMPTOIR_MCP_DAY`, a development build alone). Each tool answers what the operation of
//! the commands answers, its figures written by the core, with their exact values beside them
//! under `exact`.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;
mod mcp_support;

use std::path::Path;
use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    list_channels_inner, list_fixed_charges_inner, read_appliances_page_inner,
    read_full_cost_inner, read_kwh_price_inner, read_margins_of_product_inner,
    read_products_sold_on_channel_inner, read_venue_inner, read_work_settings_inner,
    remove_target_hourly_rate_inner,
};
use comptoir_lib::contract::{Labour, ProductKind, SoldProduct};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::Database;
use full_costs_support::{id_of_example, written};
use mcp_support::{
    CLIENT_NAME, Client, answered, called, client_on_the_day, closed, json_of, refusal_of,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

const TART: &str = "Tartelette citron meringuée";
const ENTREMETS: &str = "Entremets framboise pistache";
const SALON_DE_THE: &str = "Salon de thé";

/// The set's today, the day the binary is started on.
fn today() -> String {
    example_data().today.to_string()
}

/// The database of a folder with the three contexts composed on it as the person at the station
/// reads and writes them, on the set's today: what the data of a test is written with, and what
/// the operations of the commands are read with, to compare the tools to them.
struct Station {
    database: Database,
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
}

impl Station {
    async fn opened(folder: &Path) -> Self {
        let database = Database::open(folder).await.expect("the database opens");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(example_data().today), SystemClock, &database)
            .await
            .expect("a noon");
        let ids = || Arc::new(UuidV7Generator);
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            ids(),
            Arc::clone(&station_time),
        );
        let recipes =
            Recipes::of_the_person_at_the_station(&database, station, Arc::clone(&clock), ids());
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            clock,
            ids(),
            station_time,
        );
        Self {
            database,
            purchasing,
            recipes,
            venue,
        }
    }

    async fn closed(self) {
        drop((self.purchasing, self.recipes, self.venue));
        self.database.close().await;
    }
}

/// A throwaway data folder as the application leaves it, the example data set loaded into it and
/// the venue made by the core in Paris.
async fn example_folder() -> TempDir {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path())
        .await
        .expect("the database opens");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    load_example_data(&database, station, &example_data())
        .await
        .expect("the set loaded");
    let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
    venue_made_when_none(
        &database,
        station,
        MADE_AT_THE_OPENING,
        VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &paris,
        },
    )
    .await
    .expect("the venue made");
    database.close().await;
    folder
}

/// The binary started on the folder on the set's today.
async fn client_on(folder: &Path) -> Client {
    let (client, _stderr) = client_on_the_day(folder, CLIENT_NAME, &today()).await;
    client
}

/// An answer without the exact values a tool gives beside the figures: what the operation of the
/// commands answers.
fn without_exact(mut value: Value) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(object) => {
                object.remove("exact");
                object.values_mut().for_each(strip);
            }
            Value::Array(values) => values.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut value);
    value
}

/// The decimal text a tool gives beside an exact value.
fn rounded(exact: &Value) -> &str {
    exact["rounded"]
        .as_str()
        .unwrap_or_else(|| panic!("an exact value: {exact}"))
}

/// The channel of a product named so among those a tool answers.
fn channel_named<'a>(channels: &'a Value, name: &str) -> &'a Value {
    channels
        .as_array()
        .expect("the channels")
        .iter()
        .find(|channel| channel["name"] == name)
        .unwrap_or_else(|| panic!("the channel {name}: {channels}"))
}

#[tokio::test]
async fn cpt_14_5_ac2_the_tart_read_through_the_tools_answers_its_full_cost_and_its_margins_as_the_operations_of_cpt_14_12()
 {
    let folder = example_folder().await;
    let tart = id_of_example(TART);
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let full_cost = read_full_cost_inner(&ports, tart, Labour::Included)
        .await
        .expect("the full cost");
    let product = SoldProduct {
        kind: ProductKind::Recipe,
        id: tart,
    };
    let margins = read_margins_of_product_inner(&ports, product, Labour::Included)
        .await
        .expect("the margins");
    station.closed().await;
    let client = client_on(folder.path()).await;

    let answer = answered(&client, "read_full_cost", json!({"id": tart})).await;
    closed(client).await;

    assert_eq!(
        without_exact(answer["fullCost"].clone()),
        json_of(&full_cost)
    );
    assert_eq!(without_exact(answer["channels"].clone()), json_of(&margins));
    let cost = &answer["fullCost"];
    assert_eq!(cost["costShown"], written("3,74 €"));
    assert_eq!(cost["isIncomplete"], false);
    let parts: Vec<&str> = cost["parts"]
        .as_array()
        .expect("the parts")
        .iter()
        .map(|part| part["part"].as_str().expect("a kind"))
        .collect();
    assert_eq!(parts, ["material", "labour", "energy", "workshop"]);
    assert_eq!(rounded(&cost["exact"]["perUnit"]), "3,74");
    let exact_parts: Vec<&str> = cost["exact"]["parts"]
        .as_array()
        .expect("the exact parts")
        .iter()
        .map(|part| rounded(&part["batch"]))
        .collect();
    assert_eq!(exact_parts, ["9,60", "24,00", "0,53", "10,80"]);
    let salon = channel_named(&answer["channels"], SALON_DE_THE);
    let margin = &salon["margin"];
    assert_eq!(margin["marginShown"], written("2,53 €"));
    assert_eq!(margin["rateShown"], written("40,3 %"));
    assert_eq!(margin["state"], "reached");
    assert_eq!(
        margin["noteShown"],
        written("À l'objectif de 40 % dès 6,87 € TTC.")
    );
    let exact = &salon["exact"]["margin"];
    assert_eq!(rounded(&exact["fullCost"]), "3,74");
    assert_eq!(rounded(&exact["margin"]), "2,53");
    assert_eq!(rounded(&exact["rate"]), "40,31");
    assert_eq!(rounded(&exact["minimumPrice"]), "6,87");
    assert_eq!(rounded(&salon["exact"]["target"]), "40,00");
}

#[tokio::test]
async fn cpt_14_5_ac3_without_labour_the_tart_answers_1_74_a_piece_and_a_venue_without_a_target_hourly_rate_makes_no_cost_incomplete()
 {
    let folder = example_folder().await;
    let station = Station::opened(folder.path()).await;
    let venue = station.venue.ports().await;
    for rate in example_data().target_hourly_rates {
        remove_target_hourly_rate_inner(&venue, rate.id)
            .await
            .expect("the rate removed");
    }
    station.closed().await;
    let client = client_on(folder.path()).await;

    let tart = answered(
        &client,
        "read_full_cost",
        json!({"id": id_of_example(TART), "labour": "left_out"}),
    )
    .await;
    let mut incomplete_without_labour = Vec::new();
    let mut incomplete_with_labour = Vec::new();
    for recipe in example_data().recipes {
        for (labour, incomplete) in [
            ("left_out", &mut incomplete_without_labour),
            ("included", &mut incomplete_with_labour),
        ] {
            let read = answered(
                &client,
                "read_full_cost",
                json!({"id": recipe.id, "labour": labour}),
            )
            .await;
            if read["fullCost"]["isIncomplete"] == true {
                incomplete.push(recipe.name);
            }
        }
    }
    closed(client).await;

    let cost = &tart["fullCost"];
    assert_eq!(cost["labour"], "left_out");
    assert_eq!(cost["costShown"], written("1,74 €"));
    assert_eq!(cost["isIncomplete"], false, "{cost}");
    assert_eq!(rounded(&cost["exact"]["perUnit"]), "1,74");
    assert_eq!(cost["parts"][1]["isCounted"], false);
    assert_eq!(incomplete_without_labour, [ENTREMETS]);
    assert_eq!(
        incomplete_with_labour.len(),
        example_data().recipes.len(),
        "{incomplete_with_labour:?}"
    );
}

#[tokio::test]
async fn cpt_14_5_ac4_the_settings_read_through_the_tools_hold_the_history_the_workshop_and_the_names_without_an_appliance()
 {
    let folder = example_folder().await;
    let station = Station::opened(folder.path()).await;
    let venue = station.venue.ports().await;
    let expected_venue = json_of(read_venue_inner(&venue).await.expect("the venue"));
    let expected_settings = json_of(
        read_work_settings_inner(&venue)
            .await
            .expect("the settings"),
    );
    let expected_kwh = json_of(read_kwh_price_inner(&venue).await.expect("the kWh"));
    let expected_charges = json_of(list_fixed_charges_inner(&venue).await.expect("the charges"));
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let expected_appliances = json_of(
        read_appliances_page_inner(&ports)
            .await
            .expect("the appliances"),
    );
    station.closed().await;
    let client = client_on(folder.path()).await;

    let read = answered(&client, "read_venue", json!({})).await;
    let charges = answered(&client, "read_fixed_charges", json!({})).await;
    let appliances = answered(&client, "read_appliances", json!({})).await;
    closed(client).await;

    assert_eq!(read["venue"], expected_venue);
    assert_eq!(
        without_exact(read["workSettings"].clone()),
        expected_settings
    );
    assert_eq!(without_exact(read["kwhPrice"].clone()), expected_kwh);
    assert_eq!(without_exact(charges.clone()), expected_charges);
    assert_eq!(without_exact(appliances.clone()), expected_appliances);
    let settings = &read["workSettings"];
    let rates: Vec<(&str, &str)> = settings["targetHourlyRate"]["values"]
        .as_array()
        .expect("the history")
        .iter()
        .map(|value| {
            (
                value["amount"].as_str().expect("an amount"),
                value["standing"].as_str().expect("a standing"),
            )
        })
        .collect();
    assert_eq!(
        rates,
        [
            (written("20,00 €").as_str(), "current"),
            (written("18,00 €").as_str(), "past")
        ]
    );
    let exact_rates: Vec<&str> = settings["exact"]["targetHourlyRates"]
        .as_array()
        .expect("the exact history")
        .iter()
        .map(|value| rounded(&value["amount"]))
        .collect();
    assert_eq!(exact_rates, ["20,00", "18,00"]);
    let workshop = &settings["workshopHourlyCost"];
    assert_eq!(workshop["productionHoursPerMonth"], "115 h");
    let exact_workshop = &settings["exact"]["workshopHourlyCost"];
    assert_eq!(rounded(&exact_workshop["fixedChargesPerMonth"]), "1035,00");
    assert_eq!(
        rounded(&exact_workshop["productionHoursPerMonth"]),
        "115,00"
    );
    assert_eq!(rounded(&exact_workshop["perHour"]), "9,00");
    assert_eq!(rounded(&charges["exact"]["totalPerMonth"]), "1035,00");
    let names = appliances["namesWithoutAnAppliance"]
        .as_array()
        .expect("the names");
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(names[0]["name"], "Four à sole");
    let steps = names[0]["steps"].as_array().expect("its steps");
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert_eq!(steps[0]["recipeId"], id_of_example(ENTREMETS).to_string());
}

#[tokio::test]
async fn cpt_14_5_the_channels_and_the_products_of_a_channel_answer_what_their_operations_answer() {
    let folder = example_folder().await;
    let salon = id_of_example(SALON_DE_THE);
    let station = Station::opened(folder.path()).await;
    let venue = station.venue.ports().await;
    let expected_channels = list_channels_inner(&venue).await.expect("the channels");
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let expected_products = json_of(
        read_products_sold_on_channel_inner(&ports, salon, Labour::LeftOut)
            .await
            .expect("the products"),
    );
    station.closed().await;
    let client = client_on(folder.path()).await;

    let channels = answered(&client, "list_channels", json!({})).await;
    let products = answered(
        &client,
        "read_products_of_channel",
        json!({"channelId": salon, "labour": "left_out"}),
    )
    .await;
    closed(client).await;

    assert_eq!(
        without_exact(channels["channels"].clone()),
        json_of(&expected_channels.channels)
    );
    assert_eq!(channels["countShown"], expected_channels.count_shown);
    assert_eq!(channels["next"], Value::Null);
    let salon_listed = &channels["channels"][0];
    assert_eq!(salon_listed["name"], SALON_DE_THE);
    assert_eq!(rounded(&salon_listed["exact"]["targetMarginRate"]), "40,00");
    assert_eq!(without_exact(products.clone()), expected_products);
    let tart = products["products"]
        .as_array()
        .expect("the products")
        .iter()
        .find(|product| product["name"] == TART)
        .expect("the tart");
    assert_eq!(tart["margin"]["labour"], "left_out");
    assert_eq!(rounded(&tart["exact"]["fullCost"]), "1,74");
}

#[tokio::test]
async fn cpt_14_5_a_recipe_or_a_channel_none_has_and_a_labour_of_another_shape_are_refused() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;
    let none = Uuid::nil();

    let refused = [
        (
            called(&client, "read_full_cost", json!({"id": none})).await,
            "unknown_recipe",
            None,
        ),
        (
            called(
                &client,
                "read_products_of_channel",
                json!({"channelId": none}),
            )
            .await,
            "unknown_channel",
            Some("channelId"),
        ),
        (
            called(
                &client,
                "read_full_cost",
                json!({"id": id_of_example(TART), "labour": null}),
            )
            .await,
            "invalid_input",
            Some("labour"),
        ),
        (
            called(
                &client,
                "read_full_cost",
                json!({"id": id_of_example(TART), "labour": "sometimes"}),
            )
            .await,
            "invalid_input",
            Some("labour"),
        ),
        (
            called(&client, "read_venue", json!({"labour": "included"})).await,
            "invalid_input",
            Some("labour"),
        ),
    ];
    closed(client).await;

    for (answer, kind, field) in refused {
        let (refusal, _) = refusal_of(&answer);
        assert_eq!(refusal["kind"], kind, "{refusal}");
        if let Some(field) = field {
            assert_eq!(refusal["data"]["field"], field, "{refusal}");
        }
    }
}
