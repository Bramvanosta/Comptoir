//! The tools that write many objects in one call (CPT-16.12), the real binary driven by rmcp's
//! client on a throwaway data folder holding the example data set: a recipe written whole and the
//! prices of a supplier changed together are each asked as one request to validate, written whole
//! once a person accepts it, and refused whole, now, on the path of their field when one of their
//! parts is. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{article_id, category_id, offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::accept_request_inner;
use comptoir_requests::{Asked, list_waiting_requests};
use mcp_example_support::{Station, client_on, example_folder};
use mcp_support::{CLIENT_NAME, Client, answered, called, closed, entries_journaled, refusal_of};
use serde_json::{Value, json};
use std::path::Path;
use uuid::Uuid;

/// The requests waiting in Activité.
async fn waiting(folder: &Path) -> Vec<comptoir_requests::Request> {
    let station = Station::opened(folder).await;
    let waiting = list_waiting_requests(station.purchasing.ports().await.unit)
        .await
        .expect("the requests");
    station.closed().await;
    waiting
}

/// The request of the identifier accepted in the application, by the person at the station.
async fn accepted(folder: &Path, request: &Value) {
    let station = Station::opened(folder).await;
    let journal = station.journal.ports().await.expect("the journal");
    let request = request.as_str().expect("an identifier");
    accept_request_inner(
        &station.purchasing.ports().await,
        &journal,
        request.parse().expect("a UUID"),
    )
    .await
    .expect("the request accepted");
    drop(journal);
    station.closed().await;
}

/// `Tarte amandine exemple` written whole: Pâte sucrée, the butter, the sugar, the eggs and two
/// new ingredients, four steps.
fn almond_tart() -> Value {
    let line = |content: Value, value: &str, unit: &str| json!({ "content": content, "quantity": { "value": value, "unit": unit } });
    let article = |id: Uuid| json!({ "kind": "article", "id": id });
    let new = |name: &str| json!({ "kind": "new_ingredient", "name": name, "unit": "gram" });
    json!({
        "name": "Tarte amandine exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts",
        "categoryId": category_id::TARTES_ET_FLANS,
        "lines": [
            line(json!({ "kind": "recipe", "id": recipe_id::PATE_SUCREE }), "250", "gram"),
            line(article(article_id::BEURRE), "100", "gram"),
            line(article(article_id::SUCRE), "80", "gram"),
            line(article(article_id::OEUFS), "100", "gram"),
            line(new("Poire au sirop exemple"), "300", "gram"),
            line(new("Amandes effil\u{E9}es exemple"), "30", "gram"),
        ],
        "steps": [
            { "text": "Foncer le cercle.", "workingTime": 10 },
            { "text": "Monter la cr\u{E8}me d'amande.", "workingTime": 10 },
            { "text": "Garnir et disposer les poires.", "workingTime": 5 },
            { "text": "Cuire \u{E0} 170 \u{B0}C.", "appliance": "Four exemple", "applianceTime": 35 },
        ],
    })
}

/// The object of the name in a list a tool answered under `key`.
fn named<'a>(listed: &'a Value, key: &str, name: &str) -> Option<&'a Value> {
    listed[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key}: {listed}"))
        .iter()
        .find(|object| object["name"] == name)
}

/// AC2: the almond tart sent whole creates nothing and leaves one request waiting; once accepted,
/// `read_recipe` answers its six components and its four steps, and the two new articles have no
/// offer.
#[tokio::test]
async fn ac2_a_recipe_sent_whole_waits_as_one_request_and_once_accepted_is_read_whole() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await.len();
    let client = client_on(folder.path()).await;

    let answer = answered(&client, "create_whole_recipe", almond_tart()).await;
    let recipes = answered(&client, "list_recipes", json!({})).await;
    let articles = answered(&client, "list_articles", json!({})).await;
    closed(client).await;

    assert!(named(&recipes, "recipes", "Tarte amandine exemple").is_none());
    assert!(named(&articles, "articles", "Poire au sirop exemple").is_none());
    let waiting = waiting(folder.path()).await;
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert_eq!(request.asked_by, CLIENT_NAME);
    assert!(matches!(request.asks, Asked::WholeRecipe { .. }));
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(answer["state"], "waiting");
    assert_eq!(
        answer["request"]["objectShown"], "Tarte amandine exemple",
        "{answer}"
    );
    let detail = answer["request"]["detailShown"]
        .as_str()
        .unwrap_or_default();
    assert!(
        detail.starts_with("6 composants dont 2 nouveaux articles, 4 \u{E9}tapes."),
        "{answer}"
    );
    let entries = entries_journaled(folder.path()).await;
    assert!(
        entries[journaled..]
            .iter()
            .all(|(kind, _)| kind == "request"),
        "{entries:?}"
    );

    accepted(folder.path(), &answer["requestId"]).await;
    let client = client_on(folder.path()).await;
    let recipes = answered(&client, "list_recipes", json!({})).await;
    let tart = named(&recipes, "recipes", "Tarte amandine exemple")
        .unwrap_or_else(|| panic!("the tart created: {recipes}"))
        .clone();
    let read = answered(&client, "read_recipe", json!({ "id": tart["id"] })).await;
    let articles = answered(&client, "list_articles", json!({})).await;
    closed(client).await;

    let recipe = &read["recipe"];
    assert_eq!(
        recipe["components"].as_array().map(Vec::len),
        Some(6),
        "{read}"
    );
    assert_eq!(recipe["steps"].as_array().map(Vec::len), Some(4), "{read}");
    assert_eq!(
        recipe["categoryId"],
        category_id::TARTES_ET_FLANS.to_string()
    );
    for name in ["Poire au sirop exemple", "Amandes effil\u{E9}es exemple"] {
        let article = named(&articles, "articles", name)
            .unwrap_or_else(|| panic!("{name} created: {articles}"));
        assert_eq!(article["offerCount"], 0, "{article}");
    }
}

/// A recipe written whole refused now on the path of its field: a quantity that is no number on
/// `lines.2.quantity.value`, nothing asked.
#[tokio::test]
async fn a_recipe_refused_is_refused_on_the_path_of_its_field_and_nothing_is_asked() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await;
    let mut recipe = almond_tart();
    recipe["lines"][2]["quantity"]["value"] = json!("beaucoup");
    let client = client_on(folder.path()).await;

    let answer = called(&client, "create_whole_recipe", recipe).await;
    closed(client).await;

    let (refusal, _) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(
        refusal["data"]["field"], "lines.2.quantity.value",
        "{refusal}"
    );
    assert!(waiting(folder.path()).await.is_empty());
    assert_eq!(entries_journaled(folder.path()).await, journaled);
}

/// The six prices of Grossiste exemple from 1 December 2026, none of an offer priced that day.
const SIX_PRICES: [(Uuid, &str); 6] = [
    (offer_id::SUCRE, "14,10"),
    (offer_id::OEUFS, "23,40"),
    (offer_id::THE_VERT, "31,00"),
    (offer_id::LIMONADE, "18,90"),
    (offer_id::CAFE, "27,50"),
    (offer_id::MATCHA, "42,00"),
];

/// The arguments of `add_supplier_prices` for Grossiste exemple on 1 December 2026.
fn prices_of_grossiste(prices: &[(Uuid, &str)]) -> Value {
    let prices: Vec<Value> = prices
        .iter()
        .map(|(offer, amount)| json!({ "offerId": offer, "amount": amount }))
        .collect();
    json!({ "supplierId": supplier_id::GROSSISTE, "date": "2026-12-01", "prices": prices })
}

/// The price of the offer dated 1 December 2026, as `list_purchase_prices_of_offer` answers it.
async fn price_of_the_day(client: &Client, offer: Uuid) -> Option<Value> {
    let listed = answered(
        client,
        "list_purchase_prices_of_offer",
        json!({ "offerId": offer }),
    )
    .await;
    listed["prices"]
        .as_array()
        .unwrap_or_else(|| panic!("the prices: {listed}"))
        .iter()
        .find(|price| price["date"] == "2026-12-01")
        .cloned()
}

/// AC3: the six prices of Grossiste exemple leave one request waiting and no price; once accepted,
/// each offer has its new price from that day.
#[tokio::test]
async fn ac3_six_prices_of_a_supplier_wait_as_one_request_and_once_accepted_apply_from_the_day() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let answer = answered(
        &client,
        "add_supplier_prices",
        prices_of_grossiste(&SIX_PRICES),
    )
    .await;
    let before = price_of_the_day(&client, offer_id::SUCRE).await;
    closed(client).await;

    assert_eq!(before, None);
    let waiting = waiting(folder.path()).await;
    let [request] = waiting.as_slice() else {
        panic!("one request waits: {waiting:?}");
    };
    assert!(matches!(request.asks, Asked::SupplierPrices { .. }));
    assert_eq!(answer["requestId"], request.id.to_string());
    assert_eq!(answer["state"], "waiting");

    accepted(folder.path(), &answer["requestId"]).await;
    let client = client_on(folder.path()).await;
    for (offer, amount) in SIX_PRICES {
        let price = price_of_the_day(&client, offer)
            .await
            .unwrap_or_else(|| panic!("the price of {offer}"));
        assert_eq!(price["amount"]["rounded"], amount, "{price}");
    }
    closed(client).await;
}

/// AC4: the carton of butter at Grossiste exemple added seventh, an offer priced on 1 December
/// 2026 already: refused `price_of_the_list_refused` on `prices.6.offerId`, the price of that day
/// taken, said by the window's sentence counting from 1, no request kept.
#[tokio::test]
async fn ac4_an_offer_priced_that_day_refuses_the_list_on_its_path_and_nothing_is_asked() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await;
    let mut prices = SIX_PRICES.to_vec();
    prices.push((offer_id::BEURRE_GROSSISTE, "92,00"));
    let client = client_on(folder.path()).await;

    let answer = called(&client, "add_supplier_prices", prices_of_grossiste(&prices)).await;
    closed(client).await;

    let (refusal, message) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "price_of_the_list_refused", "{refusal}");
    assert_eq!(refusal["data"]["field"], "prices.6.offerId", "{refusal}");
    assert_eq!(refusal["data"]["place"], 6, "{refusal}");
    assert_eq!(
        refusal["data"]["reason"], "date_already_priced",
        "{refusal}"
    );
    assert_eq!(
        refusal["data"]["offerId"],
        offer_id::BEURRE_GROSSISTE.to_string()
    );
    assert_eq!(
        refusal["data"]["said"],
        "Le prix 7 de la liste est refus\u{E9}\u{A0}: son offre a d\u{E9}j\u{E0} un prix ce jour-l\u{E0}."
    );
    assert!(
        message.contains("already has a purchase price dated 2026-12-01"),
        "{message}"
    );
    assert!(waiting(folder.path()).await.is_empty());
    assert_eq!(entries_journaled(folder.path()).await, journaled);
}

/// An offer given twice in the list is refused on the path of its second price, said as given
/// twice, not as a price of that day; a day that is none is refused on `date`, the field the tool
/// takes. Nothing is asked.
#[tokio::test]
async fn an_offer_given_twice_and_a_day_that_is_none_are_refused_on_their_fields() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await;
    let client = client_on(folder.path()).await;

    let twice = called(
        &client,
        "add_supplier_prices",
        prices_of_grossiste(&[
            (offer_id::SUCRE, "14,10"),
            (offer_id::OEUFS, "23,40"),
            (offer_id::SUCRE, "14,20"),
        ]),
    )
    .await;
    let mut no_day = prices_of_grossiste(&SIX_PRICES);
    no_day["date"] = json!("le jour de la livraison");
    let no_day = called(&client, "add_supplier_prices", no_day).await;
    closed(client).await;

    let (refusal, message) = refusal_of(&twice);
    assert_eq!(refusal["kind"], "price_of_the_list_refused", "{refusal}");
    assert_eq!(refusal["data"]["field"], "prices.2.offerId", "{refusal}");
    assert_eq!(refusal["data"]["reason"], "offer_given_twice", "{refusal}");
    assert_eq!(
        refusal["data"]["said"],
        "Le prix 3 de la liste est refus\u{E9}\u{A0}: son offre a d\u{E9}j\u{E0} un prix plus haut dans la liste."
    );
    assert!(message.contains("given twice"), "{message}");
    let (refusal, _) = refusal_of(&no_day);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "date", "{refusal}");
    assert!(waiting(folder.path()).await.is_empty());
    assert_eq!(entries_journaled(folder.path()).await, journaled);
}

/// AC5: an offer of another supplier in the list, the butter of Laiterie exemple third: refused
/// `invalid_input` on `prices.2.offerId`, no request kept.
#[tokio::test]
async fn ac5_an_offer_of_another_supplier_is_refused_invalid_input_on_its_path() {
    let folder = example_folder().await;
    let journaled = entries_journaled(folder.path()).await;
    let mut prices = SIX_PRICES.to_vec();
    prices.insert(2, (offer_id::BEURRE_LAITERIE, "9,60"));
    let client = client_on(folder.path()).await;

    let answer = called(&client, "add_supplier_prices", prices_of_grossiste(&prices)).await;
    let not_a_number = called(
        &client,
        "add_supplier_prices",
        prices_of_grossiste(&[(offer_id::SUCRE, "14,10"), (offer_id::OEUFS, "cher")]),
    )
    .await;
    closed(client).await;

    let (refusal, message) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "prices.2.offerId", "{refusal}");
    assert!(message.contains("another supplier"), "{message}");
    let (refusal, _) = refusal_of(&not_a_number);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "prices.1.amount", "{refusal}");
    assert!(waiting(folder.path()).await.is_empty());
    assert_eq!(entries_journaled(folder.path()).await, journaled);
}
