//! The requests listed on SQLite (`list_requests_inner`, CPT-16.11) ask as many statements
//! whatever the number of requests: the writes of their askings read at once and named in one
//! pass, the articles of every offer of prices read at once, and the figures of their lines
//! (CPT-16.17) read for every request at once, the recipes with their components and the channels
//! with their sales, and the articles kept, which a recipe written whole does not create. A page of
//! the requests of every state with who decided each (`list_requests_of_a_page_inner`, CPT-16.5)
//! asks as many too, the decisions of the page read at once. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary. Examples of a fictional
//! pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{article_id, offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::{
    accept_request_inner, add_component_inner, ask_request_inner, create_article_inner,
    duplicate_recipe_inner, list_requests_inner, list_requests_of_a_page_inner,
    refuse_request_inner,
};
use comptoir_lib::contract::{RequestPageAsked, RequestStateShown};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use serde_json::{Value, json};
use support::{arguments, id_of};
use undo_support::UndoOnSqlite;

async fn asked(set: &UndoOnSqlite, asks: Value) -> uuid::Uuid {
    let id = ask_request_inner(&set.assistant.ports().await, arguments(asks))
        .await
        .expect("asked");
    id_of(&id)
}

/// The request of the identifier accepted by the person.
async fn accepted(set: &UndoOnSqlite, id: uuid::Uuid) {
    let journal = set.journal.ports().await.expect("the journal");
    accept_request_inner(&set.purchasing.ports().await, &journal, id)
        .await
        .expect("accepted");
}

/// The request of the identifier refused by the person.
async fn refused(set: &UndoOnSqlite, id: uuid::Uuid) {
    refuse_request_inner(&set.purchasing.ports().await, id)
        .await
        .expect("refused");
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

/// The deletion of a copy of Pâte sucrée, asked.
async fn deletion_of_a_copy(set: &UndoOnSqlite) -> uuid::Uuid {
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    asked(
        set,
        json!({ "asks": "deletion", "objectKind": "recipe", "objectId": copy }),
    )
    .await
}

/// The merge into Beurre doux 82 % of an article made for the test, in the copy of Pâte sucrée
/// made for it, asked.
async fn merge_of_an_article(set: &UndoOnSqlite, name: &str) {
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": name, "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let article = id_of(&created.expect("the article").id);
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    let component = json!({ "articleId": article, "quantity": { "value": "10", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&copy), arguments(component))
        .await
        .expect("the component");
    asked(
        set,
        json!({ "asks": "merge", "mergedArticleId": article, "keptArticleId": article_id::BEURRE }),
    )
    .await;
}

/// A recipe written whole with a new article.
fn recipe_of(name: &str) -> Value {
    let new = json!({ "content": { "kind": "new_ingredient", "name": "Poire exemple", "unit": "gram" }, "quantity": { "value": "300", "unit": "gram" } });
    json!({
        "asks": "wholeRecipe",
        "recipe": { "name": name, "yield": { "value": "1", "unit": "kilogram" }, "lines": [new], "steps": [] },
    })
}

/// Four requests asked, a deletion accepted and a recipe written whole refused: two wait.
async fn four_asked_two_decided(set: &UndoOnSqlite, day: &str, names: (&str, &str)) {
    asked(set, prices_of(day)).await;
    let deletion = deletion_of_a_copy(set).await;
    merge_of_an_article(set, names.0).await;
    let recipe = asked(set, recipe_of(names.1)).await;
    accepted(set, deletion).await;
    refused(set, recipe).await;
}

#[tokio::test]
async fn the_requests_are_listed_in_as_many_statements_for_four_as_for_eight() {
    let set = UndoOnSqlite::new().await;
    let listed = async || {
        let journal = set.journal.ports().await.expect("the journal");
        let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
        let venue = set.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let read = async || {
            list_requests_inner(purchasing.unit, &journal, &costs, arguments(json!({})))
                .await
                .expect("the requests")
                .requests
                .len()
        };
        read().await;
        let waiting = comptoir_sqlite::testing::statements::counted(read).await;
        let page = async || {
            let asked = RequestPageAsked {
                states: vec![
                    RequestStateShown::Waiting,
                    RequestStateShown::Accepted,
                    RequestStateShown::Refused,
                ],
                skipped: 0,
                count: 50,
            };
            let page = list_requests_of_a_page_inner(purchasing.unit, &journal, &costs, asked)
                .await
                .expect("the page");
            let decided = page
                .requests
                .iter()
                .filter(|request| request.decided.is_some())
                .count();
            (page.requests.len(), decided)
        };
        page().await;
        (
            waiting,
            comptoir_sqlite::testing::statements::counted(page).await,
        )
    };
    four_asked_two_decided(
        &set,
        "2026-12-01",
        ("Beurre doux exemple", "Compote exemple"),
    )
    .await;
    let ((four, asked_for_four), (page_of_four, asked_for_the_page_of_four)) = listed().await;
    four_asked_two_decided(
        &set,
        "2026-11-28",
        ("Beurre demi-sel exemple", "Compote fine exemple"),
    )
    .await;
    let ((eight, asked_for_eight), (page_of_eight, asked_for_the_page_of_eight)) = listed().await;

    assert_eq!((four, eight), (2, 4), "the requests waiting listed");
    assert_eq!(
        (page_of_four, page_of_eight),
        ((4, 2), (8, 4)),
        "the requests of the pages and those decided"
    );
    assert!(asked_for_four > 0, "the statements are counted");
    assert_eq!(asked_for_eight, asked_for_four, "the statements asked");
    assert_eq!(
        asked_for_the_page_of_eight, asked_for_the_page_of_four,
        "the statements asked for a page"
    );
}
