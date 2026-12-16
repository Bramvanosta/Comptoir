//! The writing tools of M2 of the local MCP server (CPT-14.11), its real binary driven by rmcp's
//! client on a throwaway data folder holding the example data set, started on the set's today
//! (`COMPTOIR_MCP_DAY`, a development build alone). Each tool calls the operation of the command,
//! journaled with the assistant as its actor under the name its client declared; what it writes is
//! read by the operations of the commands, and a value a rule refuses writes nothing.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::example_data;
use comptoir_lib::commands::{
    correct_kwh_price_inner, list_appliances_inner, list_channels_inner, list_fixed_charges_inner,
    read_appliances_page_inner, read_full_cost_inner, read_kwh_price_inner,
    read_margins_of_product_inner, read_venue_inner, read_work_settings_inner,
};
use comptoir_lib::contract::{
    CountedParts, KwhPriceCorrection, ProductKind, ShownChannelOfAProduct, SoldProduct,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_profitability::TARGET_MARGIN_RATE_MESSAGE;
use full_costs_support::{id_of_example, written};
use mcp_example_support::{Station, client_on, example_folder, rounded, today};
use mcp_support::{
    CLIENT_NAME, actors_journaled, answered, called, closed, entries_journaled, json_of, refusal_of,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TART: &str = "Tartelette citron meringuée";
const ENTREMETS: &str = "Entremets framboise pistache";
const LIMONADE: &str = "Limonade 33 cl";
const COMMANDE: &str = "Commande";
const BOITE: &str = "Boîte à tartelette";
const SACHET: &str = "Sachet kraft";

/// The actor of every write of the tools: the assistant, under the name its client declared.
fn the_assistant() -> (String, Option<String>) {
    ("assistant".to_string(), Some(CLIENT_NAME.to_string()))
}

/// The tart as a product of a channel.
fn the_tart() -> SoldProduct {
    SoldProduct {
        kind: ProductKind::Recipe,
        id: id_of_example(TART),
    }
}

/// The channel named so among the channels of a product.
fn on_the_channel<'a>(
    channels: &'a [ShownChannelOfAProduct],
    name: &str,
) -> &'a ShownChannelOfAProduct {
    channels
        .iter()
        .find(|channel| channel.name == name)
        .unwrap_or_else(|| panic!("the channel {name}: {channels:?}"))
}

#[tokio::test]
async fn cpt_14_11_ac2_the_price_of_the_tart_on_commande_set_through_the_tools_is_read_by_the_operations_and_journaled_as_the_assistant()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let sale = answered(
        &client,
        "change_selling_price",
        json!({
            "channelId": id_of_example(COMMANDE),
            "product": {"kind": "recipe", "id": id_of_example(TART)},
            "price": "6,60",
        }),
    )
    .await;
    let read = answered(
        &client,
        "read_full_cost",
        json!({"id": id_of_example(TART)}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let margins = read_margins_of_product_inner(&ports, the_tart(), CountedParts::ALL)
        .await
        .expect("the margins");
    station.closed().await;

    assert_eq!(sale["price"], written("6,60 €"));
    let commande = on_the_channel(&margins, COMMANDE);
    let margin = commande
        .margin
        .as_ref()
        .expect("the tart is sold on Commande");
    assert_eq!(margin.price_shown, written("6,60 €"));
    assert_eq!(
        margin.rate_shown.as_deref(),
        Some(written("35,7 %").as_str())
    );
    let through_the_tools = read["channels"]
        .as_array()
        .expect("the channels")
        .iter()
        .find(|channel| channel["name"] == COMMANDE)
        .expect("Commande");
    assert_eq!(through_the_tools["margin"]["rateShown"], written("35,7 %"));
    assert_eq!(
        rounded(&through_the_tools["exact"]["margin"]["rate"]),
        "35,68"
    );
    let actors = actors_journaled(folder.path()).await;
    assert_eq!(actors[seeded..], [the_assistant()]);
    let entries = entries_journaled(folder.path()).await;
    assert_eq!(entries[seeded..].len(), 1, "{entries:?}");
}

#[tokio::test]
async fn cpt_14_11_ac3_a_target_of_120_percent_sent_for_a_channel_writes_nothing_and_is_refused_naming_the_rule()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let answer = called(
        &client,
        "change_channel",
        json!({"id": id_of_example(COMMANDE), "targetMarginRate": "120"}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let channels = list_channels_inner(&station.venue.ports().await)
        .await
        .expect("the channels");
    station.closed().await;

    let (refusal, message) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "targetMarginRate", "{refusal}");
    assert_eq!(
        refusal["data"]["reason"], "not_below_a_hundred",
        "{refusal}"
    );
    let mut sentence = TARGET_MARGIN_RATE_MESSAGE.to_string();
    sentence[..1].make_ascii_uppercase();
    assert_eq!(message, format!("{sentence}."));
    let commande = channels
        .channels
        .iter()
        .find(|channel| channel.name == COMMANDE)
        .expect("Commande");
    assert_eq!(
        commande.target_margin_rate.as_deref(),
        Some(written("35 %").as_str())
    );
    assert_eq!(actors_journaled(folder.path()).await.len(), seeded);
}

#[tokio::test]
async fn cpt_14_11_ac4_a_target_hourly_rate_of_21_from_today_sent_through_the_tools_makes_the_tart_cost_3_84_a_piece()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let settings = answered(
        &client,
        "set_target_hourly_rate",
        json!({"date": today(), "amount": "21,00"}),
    )
    .await;
    let read = answered(
        &client,
        "read_full_cost",
        json!({"id": id_of_example(TART)}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let full_cost = read_full_cost_inner(&ports, id_of_example(TART), CountedParts::ALL)
        .await
        .expect("the full cost");
    station.closed().await;

    assert_eq!(
        settings["targetHourlyRate"]["values"][0]["amount"],
        written("21,00 €")
    );
    assert_eq!(
        settings["targetHourlyRate"]["values"][0]["standing"],
        "current"
    );
    assert_eq!(full_cost.cost_shown, written("3,84 €"));
    assert_eq!(read["fullCost"]["costShown"], written("3,84 €"));
    assert_eq!(
        rounded(&read["fullCost"]["exact"]["parts"][1]["batch"]),
        "25,20"
    );
    assert_eq!(
        actors_journaled(folder.path()).await[seeded..],
        [the_assistant()]
    );
}

/// CPT-16.15 AC4: the target hourly rate of 20,00 € from 1 November 2026 of the example data,
/// corrected to 21,00 € through `correct_target_hourly_rate`, keeps its day and makes the tart's
/// full cost 3,84 € a piece on the set's today, read by the tool and by the operation of the
/// commands, journaled with the assistant as its actor.
#[tokio::test]
async fn cpt_16_15_ac4_the_target_hourly_rate_of_1_november_corrected_to_21_makes_the_tart_cost_3_84_a_piece()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let rate = example_data()
        .target_hourly_rates
        .iter()
        .find(|rate| rate.date.to_string() == "2026-11-01")
        .map(|rate| rate.id)
        .expect("the rate of 1 November");
    let client = client_on(folder.path()).await;

    let settings = answered(
        &client,
        "correct_target_hourly_rate",
        json!({"id": rate, "amount": "21,00"}),
    )
    .await;
    let read = answered(
        &client,
        "read_full_cost",
        json!({"id": id_of_example(TART)}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let full_cost = read_full_cost_inner(&ports, id_of_example(TART), CountedParts::ALL)
        .await
        .expect("the full cost");
    station.closed().await;

    let corrected = &settings["targetHourlyRate"]["values"][0];
    assert_eq!(corrected["id"], json!(rate.to_string()), "{settings}");
    assert_eq!(corrected["amount"], written("21,00 €"));
    assert_eq!(corrected["standing"], "current");
    assert_eq!(full_cost.cost_shown, written("3,84 €"));
    assert_eq!(read["fullCost"]["costShown"], written("3,84 €"));
    assert_eq!(
        actors_journaled(folder.path()).await[seeded..],
        [the_assistant()]
    );
}

/// CPT-16.15: the production hours, a price of the kWh and an amount of a fixed charge corrected,
/// a fixed charge and an appliance renamed through the tools answer what the operations of the
/// commands read afterwards, each journaled with the assistant as its actor; a correction a rule
/// refuses and one of an unknown value write nothing and answer their refusal.
#[tokio::test]
async fn cpt_16_15_the_corrections_and_the_renamings_through_the_tools_are_read_by_the_operations()
{
    let set = example_data();
    let hours = set.production_hours.last().expect("production hours").id;
    let kwh = set.kwh_prices.last().expect("a price of the kWh").id;
    let charge = set.fixed_charges.first().expect("a fixed charge");
    let amount = charge.amounts.first().expect("an amount").id;
    let appliance = set.appliances.first().expect("an appliance").id;
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let corrected_hours = answered(
        &client,
        "correct_production_hours",
        json!({"id": hours, "hoursPerWeek": "35", "weeksPerYear": "46"}),
    )
    .await;
    let corrected_kwh = answered(
        &client,
        "correct_kwh_price",
        json!({"id": kwh, "amount": "0,30"}),
    )
    .await;
    answered(
        &client,
        "correct_fixed_charge_amount",
        json!({"chargeId": charge.id, "id": amount, "amount": "100,00", "period": "month"}),
    )
    .await;
    let renamed_charge = answered(
        &client,
        "rename_fixed_charge",
        json!({"id": charge.id, "name": "Charge exemple renomm\u{E9}e"}),
    )
    .await;
    let renamed_appliance = answered(
        &client,
        "rename_appliance",
        json!({"id": appliance, "name": "Appareil exemple renomm\u{E9}"}),
    )
    .await;
    let written_by_the_tools = actors_journaled(folder.path()).await.len();
    let not_a_number = called(
        &client,
        "correct_target_hourly_rate",
        json!({"id": hours, "amount": "abc"}),
    )
    .await;
    let unknown = called(
        &client,
        "correct_kwh_price",
        json!({"id": Uuid::nil(), "amount": "0,30"}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let ports = station.venue.ports().await;
    let settings = read_work_settings_inner(&ports)
        .await
        .expect("the settings");
    let kwh_price = read_kwh_price_inner(&ports).await.expect("the kWh");
    let charges = list_fixed_charges_inner(&ports).await.expect("the charges");
    let appliances = list_appliances_inner(&ports).await.expect("the appliances");
    let unknown_by_the_operation = correct_kwh_price_inner(
        &ports,
        Uuid::nil(),
        KwhPriceCorrection {
            amount: "0,30".to_string(),
        },
    )
    .await
    .expect_err("an unknown value is refused");
    station.closed().await;
    let unknown_by_the_operation_sentence = json_of(&unknown_by_the_operation)["message"]
        .as_str()
        .expect("a sentence")
        .to_string();

    let corrected = |answer: &Value, id: Uuid| {
        answer["values"]
            .as_array()
            .and_then(|values| values.iter().find(|value| value["id"] == id.to_string()))
            .cloned()
            .unwrap_or_else(|| panic!("the value {id}: {answer}"))
    };
    let hours_read = corrected(&corrected_hours["productionHours"], hours);
    assert_eq!(
        (&hours_read["hoursPerWeek"], &hours_read["weeksPerYear"]),
        (&json!("35"), &json!("46"))
    );
    // The amount of a charge corrected after it changes the hourly cost of the workshop, not the
    // hours.
    assert_eq!(
        corrected_hours["productionHours"],
        json_of(&settings)["productionHours"]
    );
    let kwh_read = corrected(&corrected_kwh, kwh);
    assert_eq!(kwh_read["amount"], written("0,30 €"), "{kwh_read}");
    assert_eq!(corrected_kwh, json_of(&kwh_price));
    assert_eq!(renamed_charge, json_of(&charges));
    let charge_read = renamed_charge["charges"]
        .as_array()
        .and_then(|charges| {
            charges
                .iter()
                .find(|read| read["id"] == charge.id.to_string())
        })
        .expect("the charge renamed");
    assert_eq!(charge_read["name"], "Charge exemple renomm\u{E9}e");
    let amount_read = charge_read["amounts"]
        .as_array()
        .and_then(|amounts| amounts.iter().find(|read| read["id"] == amount.to_string()))
        .expect("the amount corrected");
    assert_eq!(
        (&amount_read["amount"], &amount_read["period"]),
        (&json!(written("100,00 €")), &json!("month")),
        "{amount_read}"
    );
    assert_eq!(renamed_appliance["name"], "Appareil exemple renomm\u{E9}");
    assert!(
        json_of(&appliances)
            .as_array()
            .expect("the appliances")
            .contains(&renamed_appliance)
    );
    let (refusal, _) = refusal_of(&not_a_number);
    assert_eq!(
        (&refusal["kind"], &refusal["data"]["field"]),
        (&json!("invalid_input"), &json!("amount")),
        "{refusal}"
    );
    // The refusal the operation of the command gives, its sentence the first text of the tool's.
    let (refusal, sentence) = refusal_of(&unknown);
    assert_eq!(refusal["kind"], "unknown_dated_value", "{refusal}");
    assert_eq!(refusal, json_of(&unknown_by_the_operation));
    assert_eq!(sentence, unknown_by_the_operation_sentence);
    let actors = actors_journaled(folder.path()).await;
    assert_eq!(actors.len(), written_by_the_tools);
    assert_eq!(actors[seeded..], vec![the_assistant(); 5]);
}

/// The identifier a tool answered in `id`, as a UUID.
fn id_in(answer: &Value) -> Uuid {
    answer["id"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or_else(|| panic!("an identifier: {answer}"))
}

#[tokio::test]
async fn cpt_14_11_the_venue_its_settings_its_appliances_and_its_channels_written_through_the_tools_are_read_by_the_operations()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let venue = answered(
        &client,
        "change_venue",
        json!({"name": "Pâtisserie exemple"}),
    )
    .await;
    answered(
        &client,
        "set_production_hours",
        json!({"date": "2026-12-01", "hoursPerWeek": "35", "weeksPerYear": "46"}),
    )
    .await;
    let kwh = answered(
        &client,
        "set_kwh_price",
        json!({"date": "2026-12-01", "amount": "0,27"}),
    )
    .await;
    let charges = answered(
        &client,
        "create_fixed_charge",
        json!({"name": "Logiciel exemple", "amount": "30", "period": "month", "date": "2026-11-01"}),
    )
    .await;
    let charge = charges["charges"]
        .as_array()
        .expect("the charges")
        .iter()
        .find(|charge| charge["name"] == "Logiciel exemple")
        .expect("the charge created");
    let charges = answered(
        &client,
        "add_fixed_charge_amount",
        json!({"chargeId": id_in(charge), "amount": "420", "period": "year", "date": "2026-12-01"}),
    )
    .await;
    let appliance = answered(
        &client,
        "create_appliance",
        json!({"name": "Four à pain", "power": "9"}),
    )
    .await;
    let changed = answered(
        &client,
        "change_appliance",
        json!({"id": id_in(&appliance), "utilisation": "80"}),
    )
    .await;
    let linked = answered(
        &client,
        "link_name_to_appliance",
        json!({"name": "four a sole", "applianceId": id_in(&appliance)}),
    )
    .await;
    let channel = answered(
        &client,
        "create_channel",
        json!({"name": "Livraison exemple"}),
    )
    .await;
    let channel = answered(
        &client,
        "change_channel",
        json!({"id": id_in(&channel), "defaultVatRate": "5,5", "targetMarginRate": "30"}),
    )
    .await;
    let tart = json!({"kind": "recipe", "id": id_of_example(TART)});
    let limonade = json!({"kind": "article", "id": id_of_example(LIMONADE)});
    answered(
        &client,
        "sell_product",
        json!({
            "channelId": id_in(&channel),
            "product": tart,
            "price": "7,00",
            "packaging": [{"articleId": id_of_example(BOITE), "quantityPerPiece": "1"}],
        }),
    )
    .await;
    answered(
        &client,
        "add_packaging",
        json!({
            "channelId": id_in(&channel),
            "product": tart,
            "articleId": id_of_example(SACHET),
            "quantityPerPiece": "1",
        }),
    )
    .await;
    let packed = answered(
        &client,
        "change_packaging_quantity",
        json!({
            "channelId": id_in(&channel),
            "product": tart,
            "articleId": id_of_example(SACHET),
            "quantityPerPiece": "2",
        }),
    )
    .await;
    answered(
        &client,
        "sell_product",
        json!({"channelId": id_in(&channel), "product": limonade, "price": "3,50"}),
    )
    .await;
    answered(
        &client,
        "change_selling_price",
        json!({"channelId": id_in(&channel), "product": limonade, "price": "3,80"}),
    )
    .await;
    let resold = answered(
        &client,
        "change_product_vat_rate",
        json!({"channelId": id_in(&channel), "product": limonade, "vatRate": "10"}),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let ports = station.venue.ports().await;
    let read_venue = read_venue_inner(&ports).await.expect("the venue");
    let settings = read_work_settings_inner(&ports)
        .await
        .expect("the settings");
    let appliances = list_appliances_inner(&ports).await.expect("the appliances");
    let channels = list_channels_inner(&ports).await.expect("the channels");
    let full_costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &ports);
    let page = read_appliances_page_inner(&full_costs)
        .await
        .expect("the appliances page");
    let margins = read_margins_of_product_inner(&full_costs, the_tart(), CountedParts::ALL)
        .await
        .expect("the margins");
    station.closed().await;

    assert_eq!(venue, json_of(&read_venue));
    assert_eq!(read_venue.name.as_deref(), Some("Pâtisserie exemple"));
    assert_eq!(settings.production_hours.values[0].date, "2026-12-01");
    assert_eq!(kwh["values"][0]["amount"], written("0,27 €"));
    let charge = charges["charges"]
        .as_array()
        .expect("the charges")
        .iter()
        .find(|charge| charge["name"] == "Logiciel exemple")
        .expect("the charge");
    assert_eq!(charge["amounts"].as_array().map(Vec::len), Some(2));
    assert_eq!(appliance["utilisation"], written("100 %"));
    assert_eq!(changed["utilisation"], written("80 %"));
    assert!(
        appliances.iter().any(|listed| json_of(listed) == changed),
        "{appliances:?}"
    );
    assert_eq!(linked["appliance"], "Four à pain");
    let steps = linked["steps"].as_array().expect("the steps linked");
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert_eq!(steps[0]["recipeId"], id_of_example(ENTREMETS).to_string());
    assert_eq!(json_of(&page)["namesWithoutAnAppliance"], json!([]));
    assert!(
        channels
            .channels
            .iter()
            .any(|listed| json_of(listed) == channel),
        "{channels:?}"
    );
    assert_eq!(channel["targetMarginRate"], written("30 %"));
    let packaging: Vec<(&str, &str)> = packed["packaging"]
        .as_array()
        .expect("the packaging")
        .iter()
        .map(|packaging| {
            (
                packaging["articleId"].as_str().expect("an article"),
                packaging["quantityPerPiece"].as_str().expect("a quantity"),
            )
        })
        .collect();
    let (boite, sachet) = (
        id_of_example(BOITE).to_string(),
        id_of_example(SACHET).to_string(),
    );
    assert_eq!(packaging, [(boite.as_str(), "1"), (sachet.as_str(), "2")]);
    let delivered = on_the_channel(&margins, "Livraison exemple");
    let margin = delivered.margin.as_ref().expect("the tart is sold there");
    assert_eq!(margin.price_shown, written("7,00 €"));
    assert_eq!(resold["price"], written("3,80 €"));
    assert_eq!(resold["vatRate"], written("10 %"));
    let actors = actors_journaled(folder.path()).await;
    assert!(actors.len() > seeded);
    assert!(
        actors[seeded..]
            .iter()
            .all(|actor| *actor == the_assistant()),
        "{actors:?}"
    );
}

#[tokio::test]
async fn cpt_14_11_a_write_a_rule_refuses_or_of_another_shape_writes_nothing_and_answers_its_refusal()
 {
    let folder = example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;
    let none = Uuid::nil();
    let tart = json!({"kind": "recipe", "id": id_of_example(TART)});
    let limonade = json!({"kind": "article", "id": id_of_example(LIMONADE)});

    let refused = [
        (
            called(
                &client,
                "set_target_hourly_rate",
                json!({"date": today(), "amount": "0"}),
            )
            .await,
            "invalid_input",
            Some("amount"),
        ),
        (
            called(
                &client,
                "change_selling_price",
                json!({"channelId": id_of_example("Événement"), "product": tart, "price": "6,60"}),
            )
            .await,
            "product_not_sold",
            None,
        ),
        (
            called(
                &client,
                "sell_product",
                json!({"channelId": id_of_example(COMMANDE), "product": limonade, "price": "3,50", "vatRate": null}),
            )
            .await,
            "invalid_input",
            Some("vatRate"),
        ),
        (
            called(
                &client,
                "link_name_to_appliance",
                json!({"name": "Four à sole", "applianceId": none}),
            )
            .await,
            "unknown_appliance",
            None,
        ),
        (
            called(
                &client,
                "add_fixed_charge_amount",
                json!({"chargeId": none, "amount": "30", "period": "week", "date": today()}),
            )
            .await,
            "invalid_input",
            Some("period"),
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
    assert_eq!(actors_journaled(folder.path()).await.len(), seeded);
}
