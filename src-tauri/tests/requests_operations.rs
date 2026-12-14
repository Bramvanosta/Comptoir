//! The requests to validate (CPT-16.11) as the application composes them on the example data set on
//! SQLite: asked by `Assistant exemple` through `ask_request_inner`, each operation through the use
//! case of its context, listed on top of Activité with their sentences and their count. The words
//! are those of the mockups `Activite-demandes` and `Activite-demande-refusee`. Examples of a
//! fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{article_id, offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::{ask_request_inner, duplicate_recipe_inner, list_requests_inner};
use comptoir_lib::contract::{ErrorDto, ShownRequests};
use serde_json::{Value, json};
use support::{arguments, json_of};
use undo_support::UndoOnSqlite;

/// The example set with a copy of Pâte sucrée, `Pâte sucrée (copie)`: its identifier.
async fn with_a_copy(set: &UndoOnSqlite) -> String {
    duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id
}

/// A request asked by `Assistant exemple`, as the tools send it: its identifier, or its refusal.
async fn asked(set: &UndoOnSqlite, asks: Value) -> Result<String, ErrorDto> {
    ask_request_inner(&set.assistant.ports().await, arguments(asks)).await
}

/// The requests the query asks, as Activité lists them.
async fn listed(set: &UndoOnSqlite, query: Value) -> ShownRequests {
    let journal = set.journal.ports().await.expect("the journal");
    let purchasing = set.purchasing.ports().await;
    list_requests_inner(purchasing.unit, &journal, arguments(query))
        .await
        .expect("the requests")
}

fn deletion_of(kind: &str, id: &str) -> Value {
    json!({ "asks": "deletion", "objectKind": kind, "objectId": id })
}

/// Six prices of Grossiste exemple from 1 December 2026, none priced that day yet.
fn six_prices() -> Value {
    let price = |offer: uuid::Uuid, amount: &str| json!({ "offerId": offer, "amount": amount });
    json!({
        "asks": "supplierPrices",
        "supplierId": supplier_id::GROSSISTE,
        "day": "2026-12-01",
        "prices": [
            price(offer_id::SUCRE, "14,10"),
            price(offer_id::OEUFS, "23,40"),
            price(offer_id::THE_VERT, "31,00"),
            price(offer_id::LIMONADE, "18,90"),
            price(offer_id::CAFE, "27,50"),
            price(offer_id::MATCHA, "42,00"),
        ],
    })
}

/// A recipe written whole: `Tarte amandine exemple`, four components, two of them new articles,
/// and three steps.
fn almond_tart() -> Value {
    let line = |content: Value, value: &str, unit: &str| json!({ "content": content, "quantity": { "value": value, "unit": unit } });
    let article = |id: uuid::Uuid| json!({ "kind": "article", "id": id });
    let new = |name: &str| json!({ "kind": "new_ingredient", "name": name, "unit": "gram" });
    json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Tarte amandine exemple",
            "yield": { "value": "8", "unit": "piece" },
            "yieldNoun": "parts",
            "lines": [
                line(json!({ "kind": "recipe", "id": recipe_id::PATE_SUCREE }), "250", "gram"),
                line(article(article_id::BEURRE), "100", "gram"),
                line(new("Poudre d'amande exemple"), "100", "gram"),
                line(new("Amandes effil\u{E9}es exemple"), "30", "gram"),
            ],
            "steps": [
                { "text": "Foncer le cercle.", "workingTime": "10" },
                { "text": "Garnir de cr\u{E8}me d'amande.", "workingTime": "5" },
                { "text": "Cuire \u{E0} 170 \u{B0}C.", "appliance": "Four exemple", "applianceTime": "30" },
            ],
        },
    })
}

/// The three requests of AC1, asked in that order: their identifiers.
async fn three_requests(set: &UndoOnSqlite, copy: &str) -> [String; 3] {
    let deletion = asked(set, deletion_of("recipe", copy))
        .await
        .expect("asked");
    let prices = asked(set, six_prices()).await.expect("asked");
    let recipe = asked(set, almond_tart()).await.expect("asked");
    [deletion, prices, recipe]
}

/// CPT-16.11 AC1: three requests asked are listed latest first, each with its sentence and its
/// detail, and the count said.
#[tokio::test]
async fn ac1_three_requests_are_listed_latest_first_with_their_sentences_and_their_count() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let [deletion, prices, recipe] = three_requests(&set, &copy).await;

    let shown = json_of(listed(&set, json!({})).await);

    assert_eq!(shown["countShown"], "3 demandes \u{E0} valider");
    let lines = shown["requests"].as_array().expect("the requests");
    let ids: Vec<&str> = lines
        .iter()
        .map(|line| line["id"].as_str().expect("an id"))
        .collect();
    assert_eq!(ids, [recipe.as_str(), prices.as_str(), deletion.as_str()]);
    let said = |line: &Value| {
        (
            line["actor"]["nameShown"]
                .as_str()
                .expect("its actor")
                .to_string(),
            line["verbShown"].as_str().expect("its verb").to_string(),
            line["objectShown"]
                .as_str()
                .expect("its object")
                .to_string(),
        )
    };
    assert_eq!(
        lines.iter().map(said).collect::<Vec<_>>(),
        [
            (
                "Assistant exemple",
                "propose de cr\u{E9}er la recette",
                "Tarte amandine exemple"
            ),
            (
                "Assistant exemple",
                "propose de changer 6 prix de",
                "Grossiste exemple"
            ),
            (
                "Assistant exemple",
                "demande de supprimer la recette",
                "P\u{E2}te sucr\u{E9}e (copie)"
            ),
        ]
        .map(|(actor, verb, object)| (
            actor.to_string(),
            verb.to_string(),
            object.to_string()
        ))
    );
    let detail = |line: &Value| line["detailShown"].as_str().expect("a detail").to_string();
    let time = |line: &Value| line["time"].as_str().expect("a time").to_string();
    assert_eq!(
        detail(&lines[0]),
        format!(
            "4 composants dont 2 nouveaux articles, 3 \u{E9}tapes. Demand\u{E9} \u{E0} {}.",
            time(&lines[0])
        )
    );
    assert_eq!(
        detail(&lines[1]),
        format!(
            "Sucre semoule, Oeufs entiers liquides, Th\u{E9} vert en vrac et 3 autres, \u{E0} partir du 1er d\u{E9}c. Demand\u{E9} \u{E0} {}.",
            time(&lines[1])
        )
    );
    assert!(
        detail(&lines[2]).ends_with(&format!("Demand\u{E9} \u{E0} {}.", time(&lines[2]))),
        "{}",
        detail(&lines[2])
    );
    assert!(lines.iter().all(|line| line["state"] == "waiting"));
}

/// A request whose operation its own rules refuse is refused at once with that refusal, as its
/// command refuses it, and nothing is written: neither the operation nor the request.
#[tokio::test]
async fn a_request_its_operation_refuses_is_refused_at_once_and_writes_nothing() {
    let set = UndoOnSqlite::new().await;
    let entries_before = set.database.recorded().await.len();

    // Pâte sucrée is used by recipes: its deletion is refused as the command refuses it.
    let in_use = asked(
        &set,
        deletion_of("recipe", &recipe_id::PATE_SUCREE.to_string()),
    )
    .await
    .expect_err("refused");
    let mut carton = six_prices();
    carton["prices"][2] = json!({ "offerId": offer_id::BEURRE_GROSSISTE, "amount": "91,00" });
    let priced = asked(&set, carton).await.expect_err("refused");

    assert_eq!(json_of(&in_use)["kind"], "recipe_in_use");
    let priced = json_of(&priced);
    assert_eq!(priced["kind"], "price_of_the_list_refused");
    assert_eq!(priced["data"]["place"], 2);
    assert_eq!(priced["data"]["reason"], "date_already_priced");
    assert_eq!(
        priced["data"]["said"],
        "Le prix 3 de la liste est refus\u{E9}\u{A0}: son offre a d\u{E9}j\u{E0} un prix ce jour-l\u{E0}."
    );
    assert_eq!(set.database.recorded().await.len(), entries_before);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
}

/// Only an assistant asks: the person at the station is refused, and an object of a kind no
/// request deletes is refused on its field.
#[tokio::test]
async fn only_an_assistant_asks_and_only_a_kind_a_request_deletes() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;

    let by_the_person = ask_request_inner(
        &set.purchasing.ports().await,
        arguments(deletion_of("recipe", &copy)),
    )
    .await
    .expect_err("refused");
    let of_a_request = asked(&set, deletion_of("request", &copy))
        .await
        .expect_err("refused");

    assert_eq!(json_of(&by_the_person)["kind"], "not_an_assistant");
    assert_eq!(json_of(&of_a_request)["data"]["field"], "objectKind");
}
