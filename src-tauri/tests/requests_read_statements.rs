//! The requests listed on SQLite (`list_requests_inner`, CPT-16.11) ask as many statements
//! whatever the number of requests: the writes of their askings read at once and named in one
//! pass, the articles of every offer of prices read at once. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Examples of a fictional
//! pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::{ask_request_inner, duplicate_recipe_inner, list_requests_inner};
use serde_json::{Value, json};
use support::arguments;
use undo_support::UndoOnSqlite;

async fn asked(set: &UndoOnSqlite, asks: Value) {
    ask_request_inner(&set.assistant.ports().await, arguments(asks))
        .await
        .expect("asked");
}

/// Prices of Grossiste exemple from a day, none priced that day yet.
fn prices_of(day: &str) -> Value {
    let price = |offer: uuid::Uuid, amount: &str| json!({ "offerId": offer, "amount": amount });
    json!({
        "asks": "supplierPrices",
        "supplierId": supplier_id::GROSSISTE,
        "day": day,
        "prices": [price(offer_id::SUCRE, "14,10"), price(offer_id::OEUFS, "23,40")],
    })
}

#[tokio::test]
async fn the_requests_are_listed_in_as_many_statements_for_one_as_for_three() {
    let set = UndoOnSqlite::new().await;
    let listed = async || {
        let journal = set.journal.ports().await.expect("the journal");
        let purchasing = set.purchasing.ports().await;
        let read = async || {
            list_requests_inner(purchasing.unit, &journal, arguments(json!({})))
                .await
                .expect("the requests")
                .requests
                .len()
        };
        read().await;
        comptoir_sqlite::testing::statements::counted(read).await
    };
    asked(&set, prices_of("2026-12-01")).await;

    let (one, asked_for_one) = listed().await;
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    asked(
        &set,
        json!({ "asks": "deletion", "objectKind": "recipe", "objectId": copy }),
    )
    .await;
    asked(&set, prices_of("2026-11-28")).await;
    let (three, asked_for_three) = listed().await;

    assert_eq!((one, three), (1, 3), "what was listed");
    assert!(asked_for_one > 0, "the statements are counted");
    assert_eq!(asked_for_three, asked_for_one, "the statements asked");
}
