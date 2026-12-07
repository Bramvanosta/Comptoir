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

use comptoir_lib::commands::{
    list_appliances_inner, list_channels_inner, read_appliances_page_inner, read_full_cost_inner,
    read_margins_of_product_inner, read_venue_inner, read_work_settings_inner,
};
use comptoir_lib::contract::{Labour, ProductKind, ShownChannelOfAProduct, SoldProduct};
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
    let margins = read_margins_of_product_inner(&ports, the_tart(), Labour::Included)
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
    let full_cost = read_full_cost_inner(&ports, id_of_example(TART), Labour::Included)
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
    let margins = read_margins_of_product_inner(&full_costs, the_tart(), Labour::Included)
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
