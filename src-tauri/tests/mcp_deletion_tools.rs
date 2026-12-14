//! The tools of the deletions and the removals (CPT-16.3), the real binary driven by rmcp's client
//! on a throwaway data folder holding the example data set: each asks its deletion as a request to
//! validate, which waits in Activité until a person accepts it, and writes nothing else; a deletion
//! its rules refuse is refused now and nothing is asked. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{article_id, channel_id, recipe_id};
use comptoir_lib::commands::{
    accept_request_inner, duplicate_recipe_inner, list_requests_inner, request_waiting_said,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_profitability::SaleReading;
use comptoir_requests::{Asked, JournalObject, list_waiting_requests};
use mcp_example_support::{Station, client_on, example_folder};
use mcp_support::{CLIENT_NAME, answered, called, closed, entries_journaled, refusal_of};
use serde_json::{Value, json};
use std::path::Path;

/// The example set with a copy of Pâte sucrée, `Pâte sucrée (copie)`: its identifier.
async fn with_a_copy(folder: &Path) -> String {
    let station = Station::opened(folder).await;
    let copy = duplicate_recipe_inner(&station.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    station.closed().await;
    copy
}

/// The requests waiting in Activité.
async fn waiting(folder: &Path) -> Vec<comptoir_requests::Request> {
    let station = Station::opened(folder).await;
    let waiting = list_waiting_requests(station.purchasing.ports().await.unit)
        .await
        .expect("the requests");
    station.closed().await;
    waiting
}

/// The line of the request of the identifier as `list_requests_inner` gives it on top of
/// Activité.
async fn line_listed(folder: &Path, id: &Value) -> Value {
    let station = Station::opened(folder).await;
    let journal = station.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let query = serde_json::from_value(json!({})).expect("a query");
    let listed = list_requests_inner(purchasing.unit, &journal, &costs, query)
        .await
        .expect("the requests");
    drop((journal, purchasing, recipes, venue));
    station.closed().await;
    let listed = serde_json::to_value(listed).expect("JSON");
    listed["requests"]
        .as_array()
        .expect("the requests")
        .iter()
        .find(|line| &line["id"] == id)
        .unwrap_or_else(|| panic!("the request {id}: {listed}"))
        .clone()
}

/// AC2: "Pâte sucrée (copie)" asked for deletion by the assistant is still there, one request
/// waits, asked by the client's name, and the answer holds its identifier and the state waiting.
#[tokio::test]
async fn ac2_a_deletion_asked_keeps_the_recipe_and_leaves_one_request_waiting_asked_by_the_client()
{
    let folder = example_folder().await;
    let copy = with_a_copy(folder.path()).await;
    let journaled = entries_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let answer = answered(&client, "delete_recipe", json!({ "id": copy })).await;
    let read = answered(&client, "read_recipe", json!({ "id": copy })).await;
    closed(client).await;

    assert_eq!(
        read["recipe"]["name"], "P\u{E2}te sucr\u{E9}e (copie)",
        "{read}"
    );
    let waiting = waiting(folder.path()).await;
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(request.asked_by, CLIENT_NAME);
    assert_eq!(
        request.asks,
        Asked::Deletion {
            object: JournalObject {
                kind: "recipe".to_string(),
                id: copy.clone(),
            },
        }
    );
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(answer["state"], "waiting");
    assert_eq!(answer["said"], request_waiting_said());
    // What the person will be asked: the line of the request as Activité lists it.
    assert_eq!(
        answer["request"],
        line_listed(folder.path(), &answer["requestId"]).await
    );
    assert_eq!(
        answer["request"]["verbShown"],
        "demande de supprimer la recette"
    );
    assert_eq!(
        answer["request"]["objectShown"],
        "P\u{E2}te sucr\u{E9}e (copie)"
    );
    // What the call journaled is the asking of the request alone.
    let entries = entries_journaled(folder.path()).await;
    assert!(entries.len() > journaled, "{entries:?}");
    assert!(
        entries[journaled..]
            .iter()
            .all(|(kind, _)| kind == "request"),
        "{entries:?}"
    );
}

/// AC3: Pâte sucrée, which the tart holds, asked for deletion: refused `recipe_in_use` naming the
/// tart, and no request kept.
#[tokio::test]
async fn ac3_a_recipe_the_tart_holds_is_refused_in_use_naming_it_and_no_request_is_kept() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await;
    let client = client_on(folder.path()).await;

    let answer = called(
        &client,
        "delete_recipe",
        json!({ "id": recipe_id::PATE_SUCREE }),
    )
    .await;
    closed(client).await;

    let (refusal, _) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "recipe_in_use", "{refusal}");
    let uses = refusal["data"]["uses"].as_array().expect("the uses");
    assert!(
        uses.iter()
            .any(|used| used["name"] == "Tartelette citron meringu\u{E9}e"),
        "{refusal}"
    );
    assert!(waiting(folder.path()).await.is_empty());
    assert_eq!(entries_journaled(folder.path()).await, journaled);
}

/// The tart, Tartelette citron meringuée, as a product.
fn the_tart() -> Value {
    json!({ "kind": "recipe", "id": recipe_id::TARTELETTE })
}

/// The margin of the tart on Commande, as `read_full_cost` answers it.
async fn margin_on_commande(client: &mcp_support::Client) -> Value {
    let read = answered(
        client,
        "read_full_cost",
        json!({ "id": recipe_id::TARTELETTE }),
    )
    .await;
    let channels = read["channels"].as_array().expect("the channels");
    let commande = channel_id::COMMANDE.to_string();
    channels
        .iter()
        .find(|channel| channel["channelId"] == commande.as_str())
        .unwrap_or_else(|| panic!("Commande: {read}"))["margin"]
        .clone()
}

/// AC4: the tart taken off Commande by the assistant, then the request accepted in the
/// application: `read_full_cost` answers `null` for Commande, which it did not before.
#[tokio::test]
async fn ac4_the_tart_taken_off_commande_once_accepted_has_no_margin_there() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let answer = answered(
        &client,
        "stop_selling",
        json!({ "channelId": channel_id::COMMANDE, "product": the_tart() }),
    )
    .await;
    let asked = margin_on_commande(&client).await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let journal = station.journal.ports().await.expect("the journal");
    let request = answer["requestId"].as_str().expect("an identifier");
    accept_request_inner(
        &station.purchasing.ports().await,
        &journal,
        request.parse().expect("a UUID"),
    )
    .await
    .expect("the request accepted");
    drop(journal);
    station.closed().await;
    let client = client_on(folder.path()).await;
    let accepted = margin_on_commande(&client).await;
    closed(client).await;

    assert!(!asked.is_null(), "still sold while it waits: {asked}");
    assert_eq!(accepted, Value::Null);
}

/// A packaging of the tart on Commande asked off by the channel, the product and its article is
/// asked by the identifier of the packaging; a product the channel does not sell and an article
/// that does not pack it are refused as their commands refuse them, and nothing is asked.
#[tokio::test]
async fn a_packaging_is_asked_off_by_its_identifier_and_what_is_not_sold_or_packed_is_refused() {
    let folder = example_folder().await;
    let station = Station::opened(folder.path()).await;
    let sales = station
        .purchasing
        .ports()
        .await
        .unit
        .sales_on_channel(channel_id::COMMANDE.into())
        .await
        .expect("the sales");
    station.closed().await;
    let tart = sales
        .iter()
        .find(|sale| {
            sale.product() == comptoir_profitability::Product::Recipe(recipe_id::TARTELETTE.into())
        })
        .expect("the tart on Commande");
    let packaging = uuid::Uuid::from(tart.packaging()[0].id).to_string();
    let client = client_on(folder.path()).await;

    let not_sold = called(
        &client,
        "stop_selling",
        json!({ "channelId": channel_id::COMMANDE, "product": { "kind": "recipe", "id": recipe_id::PATE_SUCREE } }),
    )
    .await;
    let not_packing = called(
        &client,
        "remove_packaging",
        json!({ "channelId": channel_id::COMMANDE, "product": the_tart(), "articleId": article_id::BEURRE }),
    )
    .await;
    assert!(waiting(folder.path()).await.is_empty());
    let answer = answered(
        &client,
        "remove_packaging",
        json!({ "channelId": channel_id::COMMANDE, "product": the_tart(), "articleId": article_id::BOITE_A_TARTELETTE }),
    )
    .await;
    closed(client).await;

    assert_eq!(refusal_of(&not_sold).0["kind"], "product_not_sold");
    assert_eq!(refusal_of(&not_packing).0["kind"], "article_not_packing");
    let waiting = waiting(folder.path()).await;
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(
        request.asks,
        Asked::Deletion {
            object: JournalObject {
                kind: "sale-packaging".to_string(),
                id: packaging,
            },
        }
    );
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(answer["state"], "waiting");
    assert_eq!(
        answer["request"],
        line_listed(folder.path(), &answer["requestId"]).await
    );
}
