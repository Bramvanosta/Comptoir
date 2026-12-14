//! The tools of the deletions and the removals (CPT-16.3), the real binary driven by rmcp's client
//! on a throwaway data folder holding the example data set: each asks its deletion as a request to
//! validate, which waits in Activité until a person accepts it, and writes nothing else; a deletion
//! its rules refuse is refused now and nothing is asked. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::recipe_id;
use comptoir_lib::commands::{duplicate_recipe_inner, request_waiting_said};
use comptoir_requests::{Asked, JournalObject, list_waiting_requests};
use mcp_example_support::{Station, client_on, example_folder};
use mcp_support::{CLIENT_NAME, answered, called, closed, entries_journaled, refusal_of};
use serde_json::json;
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
