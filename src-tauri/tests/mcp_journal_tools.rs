//! The reading tools of the journal and of the requests (CPT-16.5), the real binary driven by
//! rmcp's client on a throwaway data folder holding the example data set: `list_changes` answers
//! the changes by write as `list_changes_inner` reads them, an undo by the person on top and the
//! write it undid marked; `list_requests` answers the requests of every state, each with who
//! decided it and when. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{offer_id, recipe_id};
use comptoir_lib::commands::{
    duplicate_recipe_inner, list_changes_inner, list_requests_inner, refuse_request_inner,
    undo_write_inner,
};
use comptoir_lib::contract::JournalQuery;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use mcp_example_support::{Station, client_on, example_folder, today};
use mcp_support::{CLIENT_NAME, answered, called, closed, json_of, refusal_of, without_rounded};
use serde_json::{Value, json};

/// The changes of the journal as `list_changes_inner` reads them, of every actor.
async fn changes_read(folder: &std::path::Path) -> Value {
    let station = Station::opened(folder).await;
    let journal = station.journal.ports().await.expect("the journal");
    let query = JournalQuery {
        actor: None,
        after: None,
        search: None,
    };
    let read = list_changes_inner(&journal, query).await;
    drop(journal);
    station.closed().await;
    json_of(read.expect("the changes"))
}

/// AC2: a price of 9,70 € added by the assistant to the plaque of Beurre doux 82 % at Laiterie
/// exemple, then undone in the application: the first change `list_changes` answers is the undo by
/// the person, and the assistant's change is marked undone by it.
#[tokio::test]
async fn ac2_a_price_added_by_the_assistant_then_undone_reads_the_undo_first_and_the_price_undone()
{
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;
    answered(
        &client,
        "add_purchase_price",
        json!({ "offerId": offer_id::BEURRE_LAITERIE, "date": today(), "amount": "9,70" }),
    )
    .await;
    let added = answered(&client, "list_changes", json!({})).await;
    closed(client).await;
    let write = added["changes"][0]["write"]
        .as_str()
        .expect("the write of the price")
        .to_string();
    let station = Station::opened(folder.path()).await;
    let journal = station.journal.ports().await.expect("the journal");
    let purchasing = station.purchasing.ports().await;
    undo_write_inner(
        &journal,
        purchasing.unit,
        purchasing.actor,
        write.parse().expect("a UUID"),
    )
    .await
    .expect("the price undone");
    drop((journal, purchasing));
    station.closed().await;

    let client = client_on(folder.path()).await;
    let answer = answered(&client, "list_changes", json!({})).await;
    let of_the_assistant = answered(
        &client,
        "list_changes",
        json!({ "actor": added["changes"][0]["actor"]["key"] }),
    )
    .await;
    closed(client).await;

    assert_eq!(
        without_rounded(answer.clone()),
        changes_read(folder.path()).await
    );
    let [undo, price, ..] = answer["changes"]
        .as_array()
        .expect("the changes")
        .as_slice()
    else {
        panic!("two changes at least: {answer}");
    };
    assert_eq!(undo["actor"]["kind"], "person", "{undo}");
    assert_eq!(undo["undoes"], write.as_str(), "{undo}");
    assert_eq!(price["write"], write.as_str(), "{price}");
    assert_eq!(price["actor"]["kind"], "assistant", "{price}");
    assert_eq!(price["actor"]["name"], CLIENT_NAME, "{price}");
    assert_eq!(price["undoneBy"], undo["write"], "{price}");
    assert_eq!(
        price["fields"]
            .as_array()
            .expect("the fields")
            .iter()
            .find(|field| field["name"] == "amount")
            .map(|field| field["after"]["rounded"].clone()),
        Some(json!("9,70")),
        "{price}"
    );
    let theirs = of_the_assistant["changes"].as_array().expect("the changes");
    assert_eq!(theirs.len(), 1, "{of_the_assistant}");
    assert_eq!(theirs[0]["undoneBy"], undo["write"]);
}

/// AC3: a deletion asked by the assistant and refused in the application: `list_requests` without
/// a state answers it refused by the person at the station, with its time; it no longer waits.
#[tokio::test]
async fn ac3_a_deletion_refused_in_the_application_reads_refused_by_the_person_with_its_time() {
    let folder = example_folder().await;
    let station = Station::opened(folder.path()).await;
    let copy = duplicate_recipe_inner(&station.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    station.closed().await;
    let client = client_on(folder.path()).await;
    let asked = answered(&client, "delete_recipe", json!({ "id": copy })).await;
    closed(client).await;
    let id = asked["requestId"].as_str().expect("an identifier");
    let station = Station::opened(folder.path()).await;
    refuse_request_inner(
        &station.purchasing.ports().await,
        id.parse().expect("a UUID"),
    )
    .await
    .expect("the request refused");
    let journal = station.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (station.purchasing.ports().await, station.recipes.ports());
    let venue = station.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let query = serde_json::from_value(json!({ "states": ["refused"] })).expect("a query");
    let listed = list_requests_inner(purchasing.unit, &journal, &costs, query).await;
    drop(costs);
    drop((journal, purchasing, recipes, venue));
    station.closed().await;

    let client = client_on(folder.path()).await;
    let answer = answered(&client, "list_requests", json!({})).await;
    let waiting = answered(&client, "list_requests", json!({ "states": ["waiting"] })).await;
    let refused = called(&client, "list_requests", json!({ "states": ["decided"] })).await;
    closed(client).await;

    let [request] = answer["requests"]
        .as_array()
        .expect("the requests")
        .as_slice()
    else {
        panic!("one request: {answer}");
    };
    assert_eq!(request["id"], id);
    assert_eq!(request["state"], "refused");
    let line = json_of(listed.expect("the requests"))["requests"][0].clone();
    let mut without_decision = request.clone();
    without_decision
        .as_object_mut()
        .expect("a request")
        .remove("decided");
    assert_eq!(without_decision, line, "the line Activité lists");
    let decided = &request["decided"];
    assert_eq!(decided["actor"]["kind"], "person", "{decided}");
    assert_eq!(decided["actor"]["nameShown"], "Ce poste", "{decided}");
    let time = decided["time"].as_str().expect("a time");
    assert!(time.len() == 5 && time.as_bytes()[2] == b':', "{decided}");
    assert_eq!(decided["day"], today(), "{decided}");
    assert!(decided["decidedAt"].as_str().is_some(), "{decided}");
    assert_eq!(answer["countShown"], "Aucune demande \u{E0} valider");
    assert_eq!(answer["next"], Value::Null);
    assert_eq!(waiting["requests"], json!([]), "{waiting}");
    assert_eq!(refusal_of(&refused).0["data"]["field"], "states[0]");
}
