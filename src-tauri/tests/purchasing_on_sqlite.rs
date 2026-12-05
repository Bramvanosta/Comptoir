//! The operations of Purchasing on SQLite, composed as the application composes them: each case of
//! the contract tests of the routes of the TypeScript of the articles, the suppliers, the offers,
//! the purchase prices and the unit price (removed in CPT-06.20) that is not about HTTP, its answer
//! and its refusal compared as JSON. No case here keeps a recipe, so an article is used by its
//! offers alone; the recipes among its uses are proven in `recipes_and_purchasing_on_sqlite.rs`.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::time::Duration;

use comptoir_journal::Actor;
use comptoir_kernel::Unit;
use comptoir_lib::commands::{
    add_offer_inner, add_purchase_price_inner, change_offer_inner, choose_preferred_offer_inner,
    correct_purchase_price_inner, delete_offer_inner, list_offers_of_article_inner,
    list_purchase_prices_of_offer_inner, read_unit_price_of_article_inner,
    remove_purchase_price_inner,
};
use comptoir_lib::commands::{
    change_article_inner, change_supplier_inner, create_article_inner, create_supplier_inner,
    delete_article_inner, delete_supplier_inner, list_articles_inner, list_suppliers_inner,
    read_article_inner, read_article_uses_inner, read_supplier_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_purchasing::{DeleteOfferPorts, DeleteOfferRequest, delete_offer};
use serde_json::{Value, json};
use support::{KeptEntry, OnSqlite, arguments, id_of, json_of, of, offer_added, price_added};

const NO_OBJECT: &str = "00000000-0000-4000-8000-0000000000c9";

fn sixty_grams() -> Value {
    json!({ "value": { "numerator": "60", "denominator": "1" }, "unit": "gram" })
}

/// A quantity as a person types it: a decimal text and its unit.
fn typed(value: &str, unit: &str) -> Value {
    json!({ "value": value, "unit": unit })
}

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

fn id_in(answer: &Result<Value, Value>) -> String {
    match answer {
        Ok(answer) => answer["id"].as_str().expect("an identifier").to_string(),
        Err(refusal) => panic!("refused: {refusal}"),
    }
}

async fn article_created(station: &OnSqlite, body: Value) -> Result<Value, Value> {
    let creation = arguments(body);
    as_json(create_article_inner(&station.ports().await, creation).await)
}

/// Creates an example ingredient dosed in grams under a name: its identifier.
async fn ingredient(station: &OnSqlite, name: &str) -> String {
    id_in(
        &article_created(
            station,
            json!({ "name": name, "type": "ingredient", "unit": "gram" }),
        )
        .await,
    )
}

async fn article_changed(station: &OnSqlite, id: &str, body: Value) -> Result<Value, Value> {
    let change = arguments(body);
    as_json(change_article_inner(&station.ports().await, id_of(id), change).await)
}

async fn article_deleted(station: &OnSqlite, id: &str) -> Result<Value, Value> {
    as_json(delete_article_inner(&station.ports().await, id_of(id)).await)
}

async fn article_read(station: &OnSqlite, id: &str) -> Result<Value, Value> {
    as_json(read_article_inner(&station.ports().await, id_of(id)).await)
}

async fn uses_read(station: &OnSqlite, id: &str) -> Result<Value, Value> {
    as_json(read_article_uses_inner(&station.ports().await, id_of(id)).await)
}

async fn supplier_created(station: &OnSqlite, body: Value) -> Result<Value, Value> {
    let creation = arguments(body);
    as_json(create_supplier_inner(&station.ports().await, creation).await)
}

/// Creates an example supplier under a name: its identifier.
async fn supplier(station: &OnSqlite, name: &str) -> String {
    id_in(&supplier_created(station, json!({ "name": name })).await)
}

async fn supplier_changed(station: &OnSqlite, id: &str, body: Value) -> Result<Value, Value> {
    let change = arguments(body);
    as_json(change_supplier_inner(&station.ports().await, id_of(id), change).await)
}

async fn supplier_deleted(station: &OnSqlite, id: &str) -> Result<Value, Value> {
    as_json(delete_supplier_inner(&station.ports().await, id_of(id)).await)
}

/// Deletes an offer as the person at the station.
async fn offer_deleted(station: &OnSqlite, offer: &str) {
    let station_ports = station.ports().await;
    let ports = DeleteOfferPorts {
        writes: station_ports.unit,
        uses: station_ports.uses,
    };
    let request = DeleteOfferRequest {
        id: id_of(offer).into(),
        actor: Actor::Person,
    };
    match delete_offer(ports, request).await {
        Ok(Ok(())) => {}
        Ok(Err(refusal)) => panic!("the deletion of the offer: {}", refusal.message),
        Err(e) => panic!("the deletion of the offer: {e}"),
    }
}

/// The names in an answer, in their order.
fn names_in(list: &Value, key: &str) -> Vec<String> {
    list[key]
        .as_array()
        .expect("a list")
        .iter()
        .map(|object| object["name"].as_str().expect("a name").to_string())
        .collect()
}

/// The object of a list that has the identifier.
fn the_one(list: &Value, key: &str, id: &str) -> Value {
    list[key]
        .as_array()
        .expect("a list")
        .iter()
        .find(|object| object["id"] == json!(id))
        .cloned()
        .unwrap_or_else(|| panic!("no object has the identifier {id}"))
}

/// What the change journal keeps of each write about the object, as the person at the station.
fn by_the_person(object_kind: &str, object_id: &str, actions: &[&str]) -> Vec<KeptEntry> {
    actions
        .iter()
        .map(|action| KeptEntry {
            actor_kind: "person".to_string(),
            object_kind: object_kind.to_string(),
            object_id: object_id.to_string(),
            action: (*action).to_string(),
        })
        .collect()
}

#[tokio::test]
async fn cpt_06_2_ac5_creates_an_article_and_refuses_a_name_in_another_letter_case_naming_the_article()
 {
    let station = OnSqlite::new().await;
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });

    let creation = article_created(
        &station,
        json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram", "pieceWeight": typed("60", "gram") }),
    )
    .await;
    let same_name = article_created(
        &station,
        json!({ "name": "FARINE exemple t55", "type": "ingredient", "unit": "gram" }),
    )
    .await;

    let id = id_in(&creation);
    let mut article = flour;
    article["id"] = json!(id);
    article["pieceWeight"] = sixty_grams();
    article["litreWeight"] = Value::Null;
    article["icon"] = json!("farine");
    assert_eq!(creation, Ok(article));
    assert_eq!(
        same_name,
        Err(json!({
            "kind": "article_name_already_used",
            "message": "The name is already used by the article \"Farine exemple T55\".",
            "data": { "article": { "id": id, "name": "Farine exemple T55" } },
        }))
    );
}

#[tokio::test]
async fn cpt_06_5_ac1_lists_the_articles_sorted_by_name_each_with_its_preferred_offer_and_its_unit_price_or_the_reason_it_has_none()
 {
    let station = OnSqlite::new().await;
    let zest = ingredient(&station, "Zeste exemple").await;
    let apricot = ingredient(&station, "abricot exemple").await;
    let greengrocer = supplier(&station, "Primeur exemple liste").await;
    let ports = station.ports().await;
    let offer = offer_added(&ports, &zest, &greengrocer, of(1, Unit::Kilogram), None).await;
    price_added(&ports, &offer, "2025-11-12", "12").await;

    let list = as_json(list_articles_inner(&station.ports().await).await).expect("the articles");

    assert_eq!(
        names_in(&list, "articles"),
        ["abricot exemple", "Zeste exemple"]
    );
    let listed_zest = the_one(&list, "articles", &zest);
    assert_eq!(listed_zest["offerCount"], json!(1));
    assert_eq!(listed_zest["preferredOffer"]["id"], json!(offer));
    assert_eq!(listed_zest["unitPrice"]["outcome"], json!("priced"));
    assert_eq!(listed_zest["unitPrice"]["priceDate"], json!("2025-11-12"));
    let listed_apricot = the_one(&list, "articles", &apricot);
    assert_eq!(listed_apricot["offerCount"], json!(0));
    assert_eq!(listed_apricot["preferredOffer"], Value::Null);
    assert_eq!(
        listed_apricot["unitPrice"],
        json!({ "outcome": "not_priced", "reason": "no_offer" })
    );
}

#[tokio::test]
async fn cpt_06_2_ac5_reads_an_article_and_answers_the_code_of_an_unknown_article() {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Cannelle exemple").await;

    let read = article_read(&station, &id).await.expect("the article");
    let unknown = article_read(&station, NO_OBJECT).await;

    assert_eq!(
        (&read["id"], &read["name"]),
        (&json!(id), &json!("Cannelle exemple"))
    );
    assert_eq!(
        unknown,
        Err(json!({
            "kind": "unknown_article",
            "message": format!("No article has the identifier {NO_OBJECT}."),
        }))
    );
}

#[tokio::test]
async fn cpt_07_2_ac4_reads_the_uses_of_an_article_with_its_offer_none_for_an_unused_one_and_the_code_of_an_unknown_article()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Beurre exemple usages").await;
    let unused = ingredient(&station, "Sucre exemple usages").await;
    let dairy = supplier(&station, "Laiterie exemple usages").await;
    let plaquette = offer_added(
        &station.ports().await,
        &id,
        &dairy,
        of(250, Unit::Gram),
        Some("plaquette"),
    )
    .await;

    let uses = uses_read(&station, &id.to_uppercase()).await;
    let of_the_unused = uses_read(&station, &unused).await;
    let unknown = uses_read(&station, NO_OBJECT).await;

    assert_eq!(
        uses,
        Ok(json!({ "uses": [{
            "kind": "offer",
            "id": plaquette,
            "name": "Laiterie exemple usages, plaquette, 250 g",
        }], "recipesShown": "0 recette" }))
    );
    assert_eq!(
        of_the_unused,
        Ok(json!({ "uses": [], "recipesShown": "0 recette" }))
    );
    assert_eq!(
        unknown,
        Err(json!({
            "kind": "unknown_article",
            "message": format!("No article has the identifier {NO_OBJECT}."),
        }))
    );
}

#[tokio::test]
async fn cpt_06_2_ac5_changes_an_article_keeping_the_weight_of_a_piece_refuses_a_name_taken_and_lets_an_article_with_offers_become_packaging()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Noix exemple").await;
    ingredient(&station, "Noisette exemple").await;
    let mill = supplier(&station, "Moulin exemple").await;
    offer_added(
        &station.ports().await,
        &id,
        &mill,
        of(1, Unit::Kilogram),
        None,
    )
    .await;

    let changed =
        article_changed(&station, &id, json!({ "pieceWeight": typed("60", "gram") })).await;
    let same_name = article_changed(&station, &id, json!({ "name": "NOISETTE exemple" })).await;
    let became_packaging = article_changed(&station, &id, json!({ "type": "packaging" })).await;

    let changed = changed.expect("the change");
    assert_eq!(
        (&changed["id"], &changed["pieceWeight"]),
        (&json!(id), &sixty_grams())
    );
    let refused = same_name.expect_err("a name taken");
    assert_eq!(refused["kind"], json!("article_name_already_used"));
    assert_eq!(
        refused["data"]["article"]["name"],
        json!("Noisette exemple")
    );
    let became_packaging = became_packaging.expect("the change");
    assert_eq!(became_packaging["type"], json!("packaging"));
    assert_eq!(
        article_read(&station, &id).await.expect("the article")["pieceWeight"],
        sixty_grams()
    );
}

#[tokio::test]
async fn cpt_06_2_ac5_refuses_the_deletion_of_an_article_with_an_offer_naming_it_by_its_supplier_and_its_pack_and_deletes_it_once_nothing_uses_it()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Levure exemple").await;
    let mill = supplier(&station, "Moulin exemple").await;
    let offer = offer_added(
        &station.ports().await,
        &id,
        &mill,
        of(500, Unit::Gram),
        Some("sachet"),
    )
    .await;

    let in_use = article_deleted(&station, &id).await;
    let unknown = article_deleted(&station, NO_OBJECT).await;
    offer_deleted(&station, &offer).await;
    let deleted = article_deleted(&station, &id).await;

    assert_eq!(
        in_use,
        Err(json!({
            "kind": "article_in_use",
            "message": "The article \"Levure exemple\" cannot be deleted: it is used by the offer \"Moulin exemple, sachet, 500 g\".",
            "data": {
                "uses": [{ "kind": "offer", "id": offer, "name": "Moulin exemple, sachet, 500 g" }],
                "usesShown": "l'offre «\u{202f}Moulin exemple, sachet de 500 g\u{202f}»",
            },
        }))
    );
    assert_eq!(
        unknown.expect_err("no article")["kind"],
        json!("unknown_article")
    );
    assert_eq!(deleted, Ok(Value::Null));
    assert_eq!(
        article_read(&station, &id).await.expect_err("deleted")["kind"],
        json!("unknown_article")
    );
    assert_eq!(
        uses_read(&station, &id).await.expect_err("deleted")["kind"],
        json!("unknown_article")
    );
}

#[tokio::test]
async fn reads_where_an_article_is_used_while_a_write_holds_the_lock_of_writing_as_it_was_committed()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Levure exemple").await;
    let mill = supplier(&station, "Moulin exemple").await;
    let offer = offer_added(
        &station.ports().await,
        &id,
        &mill,
        of(500, Unit::Gram),
        Some("sachet"),
    )
    .await;
    let mut writing = station
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await
        .expect("the lock of writing");
    sqlx::query("DELETE FROM offer")
        .execute(&mut *writing)
        .await
        .expect("the offer deleted, not committed");

    // Far shorter than the busy timeout: a read that waited for the lock would outlast it.
    let read = tokio::time::timeout(Duration::from_secs(1), uses_read(&station, &id)).await;

    writing.rollback().await.expect("the rollback");
    assert_eq!(
        read.expect("a read that does not wait for the lock"),
        Ok(json!({
            "uses": [{ "kind": "offer", "id": offer, "name": "Moulin exemple, sachet, 500 g" }],
            "recipesShown": "0 recette",
        }))
    );
}

#[tokio::test]
async fn cpt_06_16_ac2_refuses_the_deletion_of_an_article_used_by_more_than_three_objects_with_every_use_naming_the_first_three_and_how_many_more()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Farine exemple usages").await;
    let mut offers = Vec::new();
    for name in ["Atelier", "Brasserie", "Cave", "Dépôt", "Entrepôt"] {
        let seller = supplier(&station, &format!("{name} exemple")).await;
        let offer = offer_added(
            &station.ports().await,
            &id,
            &seller,
            of(1, Unit::Kilogram),
            None,
        )
        .await;
        offers
            .push(json!({ "kind": "offer", "id": offer, "name": format!("{name} exemple, 1 kg") }));
    }

    let refused = article_deleted(&station, &id).await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "article_in_use",
            "message": "The article \"Farine exemple usages\" cannot be deleted: it is used by the offer \"Atelier exemple, 1 kg\", the offer \"Brasserie exemple, 1 kg\", the offer \"Cave exemple, 1 kg\" and 2 more.",
            "data": {
                "uses": offers,
                "usesShown": "l'offre «\u{202f}Atelier exemple, 1 kg\u{202f}», l'offre «\u{202f}Brasserie exemple, 1 kg\u{202f}», l'offre «\u{202f}Cave exemple, 1 kg\u{202f}», l'offre «\u{202f}Dépôt exemple, 1 kg\u{202f}» et l'offre «\u{202f}Entrepôt exemple, 1 kg\u{202f}»",
            },
        }))
    );
}

#[tokio::test]
async fn cpt_06_2_ac5_and_cpt_06_16_ac4_journals_each_write_of_an_article_by_the_person_at_the_station_and_none_for_a_write_that_was_refused()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Cacao exemple").await;
    let other = ingredient(&station, "Café exemple").await;

    article_changed(&station, &id, json!({ "pieceWeight": typed("60", "gram") }))
        .await
        .expect("the change");
    article_changed(&station, &other, json!({ "name": "CACAO exemple" }))
        .await
        .expect_err("a name taken");
    article_deleted(&station, &id).await.expect("the deletion");

    assert_eq!(
        station.entries_of(&id).await,
        by_the_person("article", &id, &["created", "changed", "deleted"])
    );
    assert_eq!(
        station.entries_of(&other).await,
        by_the_person("article", &other, &["created"])
    );
}

#[tokio::test]
async fn cpt_06_3_ac1_creates_a_supplier_keeping_its_name_and_its_note_and_refuses_a_name_in_another_letter_case_naming_the_supplier()
 {
    let station = OnSqlite::new().await;
    let wholesaler =
        json!({ "name": "Grossiste exemple", "note": "Livre le mardi.\nCommande avant midi." });

    let creation = supplier_created(&station, wholesaler.clone()).await;
    let same_name = supplier_created(&station, json!({ "name": "GROSSISTE exemple" })).await;

    let id = id_in(&creation);
    let mut kept = wholesaler;
    kept["id"] = json!(id);
    assert_eq!(creation, Ok(kept));
    assert_eq!(
        same_name,
        Err(json!({
            "kind": "supplier_name_already_used",
            "message": "The name is already used by the supplier \"Grossiste exemple\".",
            "data": { "supplier": { "id": id, "name": "Grossiste exemple" } },
        }))
    );
}

#[tokio::test]
async fn cpt_06_3_ac1_lists_the_suppliers_sorted_by_name_one_without_a_note() {
    let station = OnSqlite::new().await;
    let last = supplier(&station, "Zone exemple").await;
    supplier(&station, "atelier exemple").await;

    let list = as_json(list_suppliers_inner(&station.ports().await).await).expect("the suppliers");

    assert_eq!(
        names_in(&list, "suppliers"),
        ["atelier exemple", "Zone exemple"]
    );
    assert_eq!(
        the_one(&list, "suppliers", &last),
        json!({ "id": last, "name": "Zone exemple", "note": null, "offerCount": 0 })
    );
}

#[tokio::test]
async fn cpt_06_6_ac1_lists_each_supplier_with_the_number_of_its_offers_across_its_articles() {
    let station = OnSqlite::new().await;
    let dairy = supplier(&station, "Laiterie comptée exemple").await;
    let mill = supplier(&station, "Minoterie comptée exemple").await;
    let greengrocer = supplier(&station, "Primeur compté exemple").await;
    let butter = ingredient(&station, "Beurre compté").await;
    let cream = ingredient(&station, "Crème comptée").await;
    let ports = station.ports().await;
    for (article, seller, pack) in [
        (&butter, &dairy, "plaque"),
        (&butter, &dairy, "motte"),
        (&cream, &dairy, "seau"),
        (&cream, &mill, "sac"),
    ] {
        offer_added(&ports, article, seller, of(25, Unit::Kilogram), Some(pack)).await;
    }

    let list = as_json(list_suppliers_inner(&station.ports().await).await).expect("the suppliers");

    let count = |id: &str| the_one(&list, "suppliers", id)["offerCount"].clone();
    assert_eq!(
        [count(&dairy), count(&mill), count(&greengrocer)],
        [json!(3), json!(1), json!(0)]
    );
}

#[tokio::test]
async fn reads_a_supplier_and_answers_the_code_of_an_unknown_supplier() {
    let station = OnSqlite::new().await;
    let id = supplier(&station, "Cave exemple").await;

    let read = as_json(read_supplier_inner(&station.ports().await, id_of(&id)).await);
    let unknown = as_json(read_supplier_inner(&station.ports().await, id_of(NO_OBJECT)).await);

    assert_eq!(
        read,
        Ok(json!({ "id": id, "name": "Cave exemple", "note": null }))
    );
    assert_eq!(
        unknown,
        Err(json!({
            "kind": "unknown_supplier",
            "message": format!("No supplier has the identifier {NO_OBJECT}."),
        }))
    );
}

#[tokio::test]
async fn changes_a_supplier_keeping_its_note_and_refuses_a_name_taken() {
    let station = OnSqlite::new().await;
    let id = supplier(&station, "Rucher exemple").await;
    supplier(&station, "Verger exemple").await;

    let changed = supplier_changed(&station, &id, json!({ "note": "Livre le jeudi." })).await;
    let same_name = supplier_changed(&station, &id, json!({ "name": "VERGER exemple" })).await;
    let unknown = supplier_changed(&station, NO_OBJECT, json!({ "note": "Livre le jeudi." })).await;

    assert_eq!(
        changed,
        Ok(json!({ "id": id, "name": "Rucher exemple", "note": "Livre le jeudi." }))
    );
    let refused = same_name.expect_err("a name taken");
    assert_eq!(refused["kind"], json!("supplier_name_already_used"));
    assert_eq!(refused["data"]["supplier"]["name"], json!("Verger exemple"));
    assert_eq!(
        unknown.expect_err("no supplier")["kind"],
        json!("unknown_supplier")
    );
}

#[tokio::test]
async fn cpt_06_3_ac5_refuses_the_deletion_of_a_supplier_with_an_offer_naming_the_offer_and_deletes_it_once_it_has_none()
 {
    let station = OnSqlite::new().await;
    let id = supplier(&station, "Minoterie exemple").await;
    let article = ingredient(&station, "Farine exemple T55").await;
    let offer = offer_added(
        &station.ports().await,
        &article,
        &id,
        of(25, Unit::Kilogram),
        Some("sac"),
    )
    .await;

    let in_use = supplier_deleted(&station, &id).await;
    let unknown = supplier_deleted(&station, NO_OBJECT).await;
    offer_deleted(&station, &offer).await;
    let deleted = supplier_deleted(&station, &id).await;

    assert_eq!(
        in_use,
        Err(json!({
            "kind": "supplier_in_use",
            "message": "The supplier \"Minoterie exemple\" cannot be deleted: it is used by the offer \"Farine exemple T55, sac, 25 kg\".",
            "data": { "offers": [{
                "offerId": offer,
                "articleId": article,
                "articleName": "Farine exemple T55",
                "pack": "sac, 25 kg",
                "packShown": "sac de 25 kg",
                "packSize": { "value": { "numerator": "25", "denominator": "1" }, "unit": "kilogram" },
                "packName": "sac",
            }],
            "offersShown": "1 offre",
            "removalShown": "Supprime-la d'abord depuis la page de son article" },
        }))
    );
    assert_eq!(
        unknown.expect_err("no supplier")["kind"],
        json!("unknown_supplier")
    );
    assert_eq!(deleted, Ok(Value::Null));
    let read = as_json(read_supplier_inner(&station.ports().await, id_of(&id)).await);
    assert_eq!(
        read.expect_err("deleted")["kind"],
        json!("unknown_supplier")
    );
}

#[tokio::test]
async fn journals_each_write_of_a_supplier_by_the_person_at_the_station_and_none_for_a_write_that_was_refused()
 {
    let station = OnSqlite::new().await;
    let id = supplier(&station, "Saline exemple").await;
    let other = supplier(&station, "Sucrerie exemple").await;

    supplier_changed(&station, &id, json!({ "note": "Livre le lundi." }))
        .await
        .expect("the change");
    supplier_changed(&station, &other, json!({ "name": "SALINE exemple" }))
        .await
        .expect_err("a name taken");
    supplier_deleted(&station, &id).await.expect("the deletion");

    assert_eq!(
        station.entries_of(&id).await,
        by_the_person("supplier", &id, &["created", "changed", "deleted"])
    );
    assert_eq!(
        station.entries_of(&other).await,
        by_the_person("supplier", &other, &["created"])
    );
}

// The offers.

fn one_kilogram() -> Value {
    json!({ "value": { "numerator": "1", "denominator": "1" }, "unit": "kilogram" })
}

fn twelve_pieces() -> Value {
    json!({ "value": { "numerator": "12", "denominator": "1" }, "unit": "piece" })
}

/// An example purchase price of a pack, dated before today, as typed: 9,40 €.
fn november_price() -> Value {
    json!({ "date": "2025-11-12", "amount": "9,40" })
}

/// The same price as the core holds it.
fn november_price_held() -> Value {
    json!({ "date": "2025-11-12", "amount": { "numerator": "47", "denominator": "5" } })
}

/// The article and the two suppliers of a test: "Farine exemple <test>", an ingredient dosed in
/// grams without the weight of a piece, "Grossiste exemple <test>" and "Moulin exemple <test>".
struct ArticleAndSuppliers {
    article: String,
    wholesaler: String,
    mill: String,
}

async fn article_and_suppliers_of(station: &OnSqlite, test: &str) -> ArticleAndSuppliers {
    ArticleAndSuppliers {
        article: ingredient(station, &format!("Farine exemple {test}")).await,
        wholesaler: supplier(station, &format!("Grossiste exemple {test}")).await,
        mill: supplier(station, &format!("Moulin exemple {test}")).await,
    }
}

async fn offer_of(station: &OnSqlite, article: &str, body: Value) -> Result<Value, Value> {
    as_json(add_offer_inner(&station.ports().await, id_of(article), arguments(body)).await)
}

/// Adds an offer of a pack of 1 kg from the supplier, named when a name is given: its identifier.
async fn offer_in_a_kilogram(
    station: &OnSqlite,
    article: &str,
    supplier: &str,
    pack_name: Option<&str>,
) -> String {
    let mut body = json!({ "supplierId": supplier, "packSize": typed("1", "kilogram") });
    if let Some(pack_name) = pack_name {
        body["packName"] = json!(pack_name);
    }
    id_in(&offer_of(station, article, body).await)
}

async fn offers_listed(station: &OnSqlite, article: &str) -> Result<Value, Value> {
    as_json(list_offers_of_article_inner(&station.ports().await, id_of(article)).await)
}

async fn chosen(station: &OnSqlite, article: &str, offer: &str) -> Result<Value, Value> {
    let choice = arguments(json!({ "offerId": offer }));
    as_json(choose_preferred_offer_inner(&station.ports().await, id_of(article), choice).await)
}

async fn offer_removed(station: &OnSqlite, offer: &str) -> Result<Value, Value> {
    as_json(delete_offer_inner(&station.ports().await, id_of(offer)).await)
}

async fn price_of(station: &OnSqlite, offer: &str, body: Value) -> Result<Value, Value> {
    as_json(add_purchase_price_inner(&station.ports().await, id_of(offer), arguments(body)).await)
}

async fn prices_listed(station: &OnSqlite, offer: &str) -> Result<Value, Value> {
    as_json(list_purchase_prices_of_offer_inner(&station.ports().await, id_of(offer)).await)
}

async fn price_corrected(station: &OnSqlite, id: &str, body: Value) -> Result<Value, Value> {
    as_json(correct_purchase_price_inner(&station.ports().await, id_of(id), arguments(body)).await)
}

async fn price_removed(station: &OnSqlite, id: &str) -> Result<Value, Value> {
    as_json(remove_purchase_price_inner(&station.ports().await, id_of(id)).await)
}

async fn unit_price_read(station: &OnSqlite, article: &str) -> Result<Value, Value> {
    as_json(read_unit_price_of_article_inner(&station.ports().await, id_of(article)).await)
}

fn kind_of(answer: &Result<Value, Value>) -> Value {
    match answer {
        Ok(answer) => panic!("not refused: {answer}"),
        Err(refusal) => refusal["kind"].clone(),
    }
}

#[tokio::test]
async fn cpt_06_3_ac2_ac4_adds_a_first_offer_named_plaque_which_is_the_preferred_one_accepts_a_pack_in_pieces_for_an_article_dosed_in_grams_and_answers_the_kind_of_an_unknown_article_or_supplier()
 {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "ajout").await;
    let plaque = json!({ "supplierId": wholesaler, "packSize": typed("1", "kilogram"), "packName": "plaque" });

    let first = offer_of(&station, &article, plaque.clone()).await;
    let in_pieces = offer_of(
        &station,
        &article,
        json!({ "supplierId": mill, "packSize": typed("12", "piece") }),
    )
    .await;
    let unknown_article = offer_of(&station, NO_OBJECT, plaque.clone()).await;
    let mut of_no_supplier = plaque;
    of_no_supplier["supplierId"] = json!(NO_OBJECT);
    let unknown_supplier = offer_of(&station, &article, of_no_supplier).await;

    assert_eq!(
        first,
        Ok(json!({
            "id": id_in(&first),
            "supplier": { "id": wholesaler, "name": "Grossiste exemple ajout" },
            "packSize": one_kilogram(),
            "packName": "plaque",
            "isPreferred": true,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "currentPrice": null,
        }))
    );
    let in_pieces = in_pieces.expect("the offer in pieces");
    assert_eq!(
        (
            &in_pieces["packSize"],
            &in_pieces["packName"],
            &in_pieces["isPreferred"]
        ),
        (&twelve_pieces(), &Value::Null, &json!(false))
    );
    assert_eq!(kind_of(&unknown_article), json!("unknown_article"));
    assert_eq!(kind_of(&unknown_supplier), json!("unknown_supplier"));
}

#[tokio::test]
async fn lists_the_offers_of_an_article_the_preferred_first_then_by_the_name_of_the_supplier_then_by_the_pack_each_with_its_unit_price_and_answers_the_kind_of_an_unknown_article()
 {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "liste").await;
    let preferred = offer_in_a_kilogram(&station, &article, &mill, Some("sac")).await;
    let second = offer_in_a_kilogram(&station, &article, &wholesaler, Some("seau")).await;
    let third = offer_in_a_kilogram(&station, &article, &wholesaler, Some("plaque")).await;
    let in_pieces = id_in(
        &offer_of(
            &station,
            &article,
            json!({ "supplierId": mill, "packSize": typed("12", "piece") }),
        )
        .await,
    );
    for offer in [&preferred, &in_pieces] {
        price_of(&station, offer, november_price())
            .await
            .expect("the price");
    }

    let list = offers_listed(&station, &article).await;
    let unknown = offers_listed(&station, NO_OBJECT).await;

    let the_wholesaler = json!({ "id": wholesaler, "name": "Grossiste exemple liste" });
    let the_mill = json!({ "id": mill, "name": "Moulin exemple liste" });
    let offer = |id: &str, supplier: &Value, pack_name: &str| {
        json!({
            "id": id, "supplier": supplier, "packSize": one_kilogram(), "packName": pack_name,
            "isPreferred": false,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null }, "currentPrice": null,
            "unitPrice": { "outcome": "not_priced", "reason": "no_price" },
        })
    };
    let mut first = offer(&preferred, &the_mill, "sac");
    first["isPreferred"] = json!(true);
    first["currentPrice"] = november_price_held();
    first["unitPrice"] = json!({
        "outcome": "priced", "amount": november_price_held()["amount"], "per": one_kilogram(),
        "offerId": preferred, "priceDate": "2025-11-12",
    });
    let mut last = offer(&in_pieces, &the_mill, "sac");
    last["packSize"] = twelve_pieces();
    last["packName"] = Value::Null;
    last["currentPrice"] = november_price_held();
    last["unitPrice"] = json!({
        "outcome": "not_priced", "reason": "pack_does_not_convert",
        "missingConversion": { "from": "piece", "to": "mass" },
    });
    assert_eq!(
        list,
        Ok(json!({ "offers": [
            first,
            offer(&third, &the_wholesaler, "plaque"),
            offer(&second, &the_wholesaler, "seau"),
            last,
        ] }))
    );
    assert_eq!(kind_of(&unknown), json!("unknown_article"));
}

#[tokio::test]
async fn cpt_06_3_ac3_and_cpt_06_17_ac2_chooses_the_second_of_two_offers_answers_both_the_chosen_first_each_with_its_unit_price_chosen_again_the_same_and_answers_the_kind_of_an_unknown_article_and_of_an_offer_of_another_article()
 {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "choix").await;
    let first = offer_in_a_kilogram(&station, &article, &wholesaler, None).await;
    let second = offer_in_a_kilogram(&station, &article, &mill, None).await;
    let other = article_and_suppliers_of(&station, "autre choix").await;
    let of_another_article = offer_in_a_kilogram(&station, &other.article, &other.mill, None).await;
    price_of(&station, &second, november_price())
        .await
        .expect("the price");

    let choice = chosen(&station, &article, &second).await;
    let again = chosen(&station, &article, &second).await;
    let unknown_article = chosen(&station, NO_OBJECT, &second).await;
    let not_of_the_article = chosen(&station, &article, &of_another_article).await;

    let offers = choice.clone().expect("the offers");
    let preferences: Vec<_> = offers["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .map(|offer| (offer["id"].clone(), offer["isPreferred"].clone()))
        .collect();
    assert_eq!(
        preferences,
        [(json!(second), json!(true)), (json!(first), json!(false))]
    );
    assert_eq!(
        offers["offers"][0]["unitPrice"],
        json!({
            "outcome": "priced", "amount": november_price_held()["amount"], "per": one_kilogram(),
            "offerId": second, "priceDate": "2025-11-12",
        })
    );
    assert_eq!(
        offers["offers"][1]["unitPrice"],
        json!({ "outcome": "not_priced", "reason": "no_price" })
    );
    assert_eq!(again, choice);
    assert_eq!(kind_of(&unknown_article), json!("unknown_article"));
    assert_eq!(kind_of(&not_of_the_article), json!("unknown_offer"));
    // The list answers the offers as the choice does.
    assert_eq!(offers_listed(&station, &article).await, choice);
    assert_eq!(station.entries_of(&second).await.len(), 2);
}

#[tokio::test]
async fn changes_the_pack_of_an_offer_and_answers_that_offer_alone_its_preference_as_it_was() {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "changement").await;
    let first = offer_in_a_kilogram(&station, &article, &wholesaler, None).await;
    let id = offer_in_a_kilogram(&station, &article, &mill, None).await;

    let repacked = as_json(
        change_offer_inner(
            &station.ports().await,
            id_of(&id),
            arguments(json!({ "packName": "sac" })),
        )
        .await,
    );
    let unknown = as_json(
        change_offer_inner(
            &station.ports().await,
            id_of(NO_OBJECT),
            arguments(json!({ "packName": "sac" })),
        )
        .await,
    );

    let repacked = repacked.expect("the offer");
    assert_eq!(
        repacked,
        json!({
            "id": id,
            "supplier": { "id": mill, "name": "Moulin exemple changement" },
            "packSize": one_kilogram(),
            "packName": "sac",
            "isPreferred": false,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "currentPrice": null,
        })
    );
    assert_eq!(kind_of(&unknown), json!("unknown_offer"));
    let list = offers_listed(&station, &article).await.expect("the offers");
    assert_eq!(
        (&list["offers"][0]["id"], &list["offers"][0]["isPreferred"]),
        (&json!(first), &json!(true))
    );
    let mut second = list["offers"][1].clone();
    second
        .as_object_mut()
        .expect("an offer")
        .remove("unitPrice");
    assert_eq!(second, repacked);
}

#[tokio::test]
async fn cpt_06_3_ac5_refuses_the_deletion_of_the_preferred_offer_of_an_article_that_has_another_deletes_one_that_is_not_then_the_only_one()
 {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "suppression").await;
    let preferred = offer_in_a_kilogram(&station, &article, &wholesaler, None).await;
    let other = offer_in_a_kilogram(&station, &article, &mill, None).await;

    let refused = offer_removed(&station, &preferred).await;
    let unknown = offer_removed(&station, NO_OBJECT).await;
    let deleted = offer_removed(&station, &other).await;
    let the_only_one = offer_removed(&station, &preferred).await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "offer_is_preferred",
            "message": "The offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first.",
        }))
    );
    assert_eq!(kind_of(&unknown), json!("unknown_offer"));
    assert_eq!((deleted, the_only_one), (Ok(Value::Null), Ok(Value::Null)));
    assert_eq!(
        offers_listed(&station, &article).await,
        Ok(json!({ "offers": [] }))
    );
}

#[tokio::test]
async fn journals_each_write_of_an_offer_by_the_person_at_the_station_and_none_for_a_write_that_was_refused()
 {
    let station = OnSqlite::new().await;
    let ArticleAndSuppliers {
        article,
        wholesaler,
        mill,
    } = article_and_suppliers_of(&station, "journal").await;
    let first = offer_in_a_kilogram(&station, &article, &wholesaler, None).await;
    let second = offer_in_a_kilogram(&station, &article, &mill, None).await;

    offer_removed(&station, &first)
        .await
        .expect_err("the preferred offer is kept");
    chosen(&station, &article, &second)
        .await
        .expect("the choice");
    offer_removed(&station, &first).await.expect("the deletion");

    assert_eq!(
        station.entries_of(&first).await,
        by_the_person("offer", &first, &["created", "changed", "deleted"])
    );
    assert_eq!(
        station.entries_of(&second).await,
        by_the_person("offer", &second, &["created", "changed"])
    );
}

// The purchase prices. Today is 2 March 2026 at the example venue.

const TODAY: &str = "2026-03-02";

fn eighty_nine_euros() -> Value {
    json!({ "numerator": "89", "denominator": "1" })
}

/// 84,50 €: an amount whose denominator is not one, so that its two columns are told apart.
fn eighty_four_fifty() -> Value {
    json!({ "numerator": "169", "denominator": "2" })
}

fn of_november() -> Value {
    json!({ "date": "2025-11-12", "amount": "89" })
}

fn of_october() -> Value {
    json!({ "date": "2025-10-02", "amount": "84,50" })
}

fn of_december_2024() -> Value {
    json!({ "date": "2024-12-25", "amount": "89" })
}

/// A dated price the cases type, its amount as the core holds it.
fn as_held(dated: &Value) -> Value {
    let amount = match dated["amount"].as_str() {
        Some("89") => eighty_nine_euros(),
        Some("84,50") => eighty_four_fifty(),
        other => panic!("no amount held for {other:?}"),
    };
    json!({ "date": dated["date"], "amount": amount })
}

/// The article, the supplier and the two offers of a test: "Farine exemple <test>" from
/// "Grossiste exemple <test>", the first offer the preferred one, the second in a pack named "sac".
struct Offers {
    article: String,
    offer: String,
    other_offer: String,
}

async fn offers_of(station: &OnSqlite, test: &str) -> Offers {
    let article = ingredient(station, &format!("Farine exemple {test}")).await;
    let supplier = supplier(station, &format!("Grossiste exemple {test}")).await;
    Offers {
        offer: offer_in_a_kilogram(station, &article, &supplier, None).await,
        other_offer: offer_in_a_kilogram(station, &article, &supplier, Some("sac")).await,
        article,
    }
}

/// A price as it is answered.
fn price(id: &str, offer: &str, dated: &Value) -> Value {
    json!({ "id": id, "offerId": offer, "date": dated["date"], "amount": as_held(dated)["amount"] })
}

#[tokio::test]
async fn cpt_06_4_ac1_ac3_adds_a_price_of_12_november_then_one_of_2_october_refuses_a_second_price_for_a_date_naming_the_date_and_a_date_that_is_no_day_or_too_late()
 {
    let station = OnSqlite::new().await;
    let Offers { offer, .. } = offers_of(&station, "ajout de prix").await;

    let november = price_of(&station, &offer, of_november()).await;
    let october = price_of(&station, &offer, of_october()).await;
    let mut twice = of_november();
    twice["amount"] = json!("84,50");
    let again = price_of(&station, &offer, twice).await;
    let unknown = price_of(&station, NO_OBJECT, of_november()).await;
    let not_a_day = price_of(
        &station,
        &offer,
        json!({ "date": "2025-02-30", "amount": "89" }),
    )
    .await;
    let too_late = price_of(
        &station,
        &offer,
        json!({ "date": "9999-12-31", "amount": "89" }),
    )
    .await;

    assert_eq!(
        november,
        Ok(price(&id_in(&november), &offer, &of_november()))
    );
    assert_eq!(october, Ok(price(&id_in(&october), &offer, &of_october())));
    assert_eq!(
        again,
        Err(json!({
            "kind": "date_already_priced",
            "message": "The offer already has a purchase price dated 2025-11-12: correct that price, or remove it first.",
            "data": { "date": "2025-11-12", "day": "12 nov. 2025" },
        }))
    );
    assert_eq!(kind_of(&unknown), json!("unknown_offer"));
    // A text no day is read from says why (CPT-25.12); a day read but too late keeps no reason.
    for (refused, data) in [
        (not_a_day, json!({ "field": "date", "reason": "not_a_day" })),
        (too_late, json!({ "field": "date" })),
    ] {
        let refused = refused.expect_err("an invalid date");
        assert_eq!(
            (&refused["kind"], &refused["data"]),
            (&json!("invalid_input"), &data)
        );
    }
}

#[tokio::test]
async fn cpt_06_4_ac1_lists_the_prices_of_an_offer_the_latest_first_the_current_one_of_12_november_none_for_an_offer_without_and_the_offers_of_the_article_carry_it()
 {
    let station = OnSqlite::new().await;
    let Offers {
        article,
        offer,
        other_offer,
    } = offers_of(&station, "liste de prix").await;
    let november = id_in(&price_of(&station, &offer, of_november()).await);
    let october = id_in(&price_of(&station, &offer, of_october()).await);
    let of_december = json!({ "date": "2025-12-01", "amount": "84,50" });
    let of_the_other = id_in(&price_of(&station, &other_offer, of_december.clone()).await);

    let list = prices_listed(&station, &offer).await;
    let without = prices_listed(
        &station,
        &offers_of(&station, "liste sans prix").await.offer,
    )
    .await;
    let unknown = prices_listed(&station, NO_OBJECT).await;

    assert_eq!(
        list,
        Ok(json!({
            "prices": [
                price(&november, &offer, &of_november()),
                price(&october, &offer, &of_october()),
            ],
            "currentPriceId": november,
            "today": TODAY,
        }))
    );
    assert_eq!(
        without,
        Ok(json!({ "prices": [], "currentPriceId": null, "today": TODAY }))
    );
    assert_eq!(kind_of(&unknown), json!("unknown_offer"));
    let of_the_other_offer = prices_listed(&station, &other_offer)
        .await
        .expect("the prices");
    assert_eq!(of_the_other_offer["currentPriceId"], json!(of_the_other));
    let offers = offers_listed(&station, &article).await.expect("the offers");
    assert_eq!(
        [
            (
                &offers["offers"][0]["id"],
                &offers["offers"][0]["currentPrice"]
            ),
            (
                &offers["offers"][1]["id"],
                &offers["offers"][1]["currentPrice"]
            ),
        ],
        [
            (&json!(offer), &as_held(&of_november())),
            (&json!(other_offer), &as_held(&of_december))
        ]
    );
}

#[tokio::test]
async fn cpt_06_4_ac1_lists_the_prices_from_the_latest_to_the_earliest_the_first_of_them_the_current_price_and_the_offers_of_the_article_carry_it()
 {
    // No row adds the latest first, and the second adds it neither first nor last.
    for (what, test, added, from_the_latest) in [
        (
            "the later price is added last",
            "prix le dernier",
            vec![of_october(), of_november()],
            vec![1, 0],
        ),
        (
            "the dates are added in an order that is neither theirs nor its reverse",
            "prix dans le désordre",
            vec![of_october(), of_november(), of_december_2024()],
            vec![1, 0, 2],
        ),
    ] {
        let station = OnSqlite::new().await;
        let Offers { article, offer, .. } = offers_of(&station, test).await;
        let mut prices = Vec::new();
        for body in &added {
            let id = id_in(&price_of(&station, &offer, body.clone()).await);
            prices.push(price(&id, &offer, body));
        }

        let list = prices_listed(&station, &offer).await;

        assert_eq!(
            list,
            Ok(json!({
                "prices": from_the_latest.iter().map(|place| prices[*place].clone()).collect::<Vec<_>>(),
                "currentPriceId": prices[1]["id"],
                "today": TODAY,
            })),
            "{what}"
        );
        let offers = offers_listed(&station, &article).await.expect("the offers");
        assert_eq!(
            (
                &offers["offers"][0]["currentPrice"],
                &offers["offers"][1]["currentPrice"]
            ),
            (&as_held(&of_november()), &Value::Null),
            "{what}"
        );
    }
}

#[tokio::test]
async fn cpt_06_4_ac3_corrects_the_amount_of_a_price_its_date_and_its_offer_as_they_were_refuses_an_amount_below_zero_and_answers_the_kind_of_an_unknown_price()
 {
    let station = OnSqlite::new().await;
    let Offers { offer, .. } = offers_of(&station, "correction de prix").await;
    let id = id_in(&price_of(&station, &offer, of_november()).await);
    let correction = json!({ "amount": "84,50" });

    let corrected = price_corrected(&station, &id, correction.clone()).await;
    let negative = price_corrected(&station, &id, json!({ "amount": "-0,5" })).await;
    let unknown = price_corrected(&station, NO_OBJECT, correction).await;

    let corrected_price = json!({
        "id": id, "offerId": offer, "date": "2025-11-12", "amount": eighty_four_fifty(),
    });
    assert_eq!(corrected, Ok(corrected_price.clone()));
    let negative = negative.expect_err("an amount below zero");
    assert_eq!(
        (&negative["kind"], &negative["data"]),
        (
            &json!("invalid_input"),
            &json!({ "field": "amount", "reason": "below_zero" })
        )
    );
    assert_eq!(kind_of(&unknown), json!("unknown_purchase_price"));
    assert_eq!(
        prices_listed(&station, &offer).await,
        Ok(json!({ "prices": [corrected_price], "currentPriceId": id, "today": TODAY }))
    );
}

#[tokio::test]
async fn cpt_06_4_ac3_removes_the_current_price_of_an_offer_the_list_follows_with_the_earlier_one_and_a_price_removed_is_unknown()
 {
    let station = OnSqlite::new().await;
    let Offers { offer, .. } = offers_of(&station, "retrait de prix").await;
    let id = id_in(&price_of(&station, &offer, of_november()).await);
    let october = id_in(&price_of(&station, &offer, of_october()).await);

    let unknown = price_removed(&station, NO_OBJECT).await;
    let removed = price_removed(&station, &id).await;
    let again = price_removed(&station, &id).await;

    assert_eq!(kind_of(&unknown), json!("unknown_purchase_price"));
    assert_eq!(removed, Ok(Value::Null));
    assert_eq!(kind_of(&again), json!("unknown_purchase_price"));
    assert_eq!(
        prices_listed(&station, &offer).await,
        Ok(json!({
            "prices": [price(&october, &offer, &of_october())],
            "currentPriceId": october,
            "today": TODAY,
        }))
    );
}

#[tokio::test]
async fn cpt_06_4_ac3_journals_each_write_of_a_price_by_the_person_at_the_station_none_for_a_write_that_was_refused_and_an_offer_deleted_with_its_prices()
 {
    let station = OnSqlite::new().await;
    let Offers {
        offer, other_offer, ..
    } = offers_of(&station, "journal de prix").await;
    let first = id_in(&price_of(&station, &offer, of_november()).await);
    let of_the_other = id_in(&price_of(&station, &other_offer, of_october()).await);
    let correction = json!({ "amount": "84,50" });

    price_of(&station, &offer, of_november())
        .await
        .expect_err("the date has a price");
    price_corrected(&station, &first, correction.clone())
        .await
        .expect("the correction");
    price_corrected(&station, &first, correction)
        .await
        .expect("the same amount");
    price_removed(&station, &first).await.expect("the removal");
    price_removed(&station, &first)
        .await
        .expect_err("the price is gone");
    let offer_deleted = offer_removed(&station, &other_offer).await;

    assert_eq!(
        station.entries_of(&first).await,
        by_the_person("purchase-price", &first, &["created", "changed", "deleted"])
    );
    assert_eq!(offer_deleted, Ok(Value::Null));
    assert_eq!(
        station.entries_of(&of_the_other).await,
        by_the_person("purchase-price", &of_the_other, &["created", "deleted"])
    );
    assert_eq!(
        kind_of(&prices_listed(&station, &other_offer).await),
        json!("unknown_offer")
    );
}

// The unit price of an article.

fn quantity(value: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": unit })
}

/// An example egg dosed in grams, with the weight of a piece when one is given, and its preferred
/// offer from a supplier of its own: a tray of 30 pieces at 6,60 € since 12 November 2025, at
/// 5,00 € before and at 4,00 € before that, the current price added neither first nor last. The
/// article and the offer.
async fn eggs_of(station: &OnSqlite, test: &str, piece_weight: Option<Value>) -> (String, String) {
    let mut egg =
        json!({ "name": format!("Oeuf exemple {test}"), "type": "ingredient", "unit": "gram" });
    if let Some(piece_weight) = piece_weight {
        egg["pieceWeight"] = piece_weight;
    }
    let article = id_in(&article_created(station, egg).await);
    let farm = supplier(station, &format!("Ferme exemple {test}")).await;
    let offer = id_in(
        &offer_of(
            station,
            &article,
            json!({ "supplierId": farm, "packSize": typed("30", "piece"), "packName": "plateau" }),
        )
        .await,
    );
    for (date, amount) in [
        ("2025-10-02", "5"),
        ("2025-11-12", "6,60"),
        ("2024-12-25", "4"),
    ] {
        price_of(station, &offer, json!({ "date": date, "amount": amount }))
            .await
            .expect("the price");
    }
    (article, offer)
}

#[tokio::test]
async fn cpt_06_4_ac2_ac4_a_tray_of_30_pieces_at_6_60_euros_for_an_article_of_60_g_a_piece_is_11_3_euros_per_kg_without_the_weight_of_a_piece_the_conversion_is_missing_without_an_offer_there_is_none()
 {
    let station = OnSqlite::new().await;
    let (weighed, offer) = eggs_of(&station, "prix unitaire", Some(typed("60", "gram"))).await;
    let (not_weighed, _) = eggs_of(&station, "sans prix unitaire", None).await;
    let without_offer = ingredient(&station, "Sel exemple sans offre").await;

    let priced = unit_price_read(&station, &weighed).await;
    let not_priced = unit_price_read(&station, &not_weighed).await;
    let not_offered = unit_price_read(&station, &without_offer).await;
    let unknown = unit_price_read(&station, NO_OBJECT).await;

    assert_eq!(
        priced,
        Ok(json!({
            "outcome": "priced",
            "amount": { "numerator": "11", "denominator": "3" },
            "per": quantity("1", "kilogram"),
            "offerId": offer,
            "priceDate": "2025-11-12",
        }))
    );
    assert_eq!(
        not_priced,
        Ok(json!({
            "outcome": "not_priced",
            "reason": "pack_does_not_convert",
            "missingConversion": { "from": "piece", "to": "mass" },
        }))
    );
    assert_eq!(
        not_offered,
        Ok(json!({ "outcome": "not_priced", "reason": "no_offer" }))
    );
    assert_eq!(kind_of(&unknown), json!("unknown_article"));
}

#[tokio::test]
async fn answers_the_amount_of_a_unit_price_without_the_forty_digits_of_what_is_read_and_stored_forty_five_digits_per_kg()
 {
    let station = OnSqlite::new().await;
    let article = ingredient(&station, "Safran exemple au prix long").await;
    let seller = supplier(&station, "Comptoir exemple au prix long").await;
    let offer = id_in(
        &offer_of(
            &station,
            &article,
            json!({
                "supplierId": seller,
                "packSize": typed("0,01", "gram"),
            }),
        )
        .await,
    );
    let forty_nines = "9".repeat(40);
    price_of(
        &station,
        &offer,
        json!({ "date": "2025-11-12", "amount": forty_nines }),
    )
    .await
    .expect("the price");

    let priced = unit_price_read(&station, &article)
        .await
        .expect("the unit price");

    // A hundredth of a gram is a hundred-thousandth of a kilogram: the amount times 100 000.
    assert_eq!(
        priced["amount"],
        json!({ "numerator": format!("{forty_nines}00000"), "denominator": "1" })
    );
}

#[tokio::test]
async fn cpt_06_4_ac2_answers_the_unit_price_of_the_preferred_offer_whatever_the_other_offers_cheaper_cost_89_euros_for_10_kg_is_8_90_euros_per_kg()
 {
    // The offers that are not the preferred one are cheaper, 5,00 € for 1 kg: the two rows hold
    // that the preferred offer is neither the first nor the last the article was given.
    for (place, test, count, preferred) in [
        ("the first of two", "offre retenue la première", 2, 0),
        (
            "chosen among three, neither the first nor the last added",
            "offre retenue au milieu",
            3,
            1,
        ),
    ] {
        let station = OnSqlite::new().await;
        let article = ingredient(&station, &format!("Farine exemple {test}")).await;
        let mill = supplier(&station, &format!("Moulin exemple {test}")).await;
        let mut offers = Vec::new();
        for added in 0..count {
            let (size, amount) = if added == preferred {
                ("10", "89")
            } else {
                ("1", "5")
            };
            let offer = id_in(
                &offer_of(
                    &station,
                    &article,
                    json!({
                        "supplierId": mill,
                        "packSize": typed(size, "kilogram"),
                        "packName": format!("sac {added}"),
                    }),
                )
                .await,
            );
            price_of(
                &station,
                &offer,
                json!({ "date": "2025-11-12", "amount": amount }),
            )
            .await
            .expect("the price");
            offers.push(offer);
        }
        chosen(&station, &article, &offers[preferred])
            .await
            .expect("the choice");

        assert_eq!(
            unit_price_read(&station, &article).await,
            Ok(json!({
                "outcome": "priced",
                "amount": { "numerator": "89", "denominator": "10" },
                "per": quantity("1", "kilogram"),
                "offerId": offers[preferred],
                "priceDate": "2025-11-12",
            })),
            "{place}"
        );
    }
}

#[tokio::test]
async fn cpt_25_7_ac2_and_ac3_an_article_keeps_the_icon_its_name_suggests_then_the_one_it_is_changed_to_and_refuses_another_key()
 {
    let station = OnSqlite::new().await;
    let id = ingredient(&station, "Crème fraîche exemple").await;
    let unnamed = id_in(
        &article_created(
            &station,
            json!({ "name": "Exemple 42", "type": "resold_as_it_is", "unit": "piece" }),
        )
        .await,
    );

    let suggested = article_read(&station, &id).await;
    let changed = article_changed(&station, &id, json!({ "icon": "beurre" })).await;
    let refused = article_changed(&station, &id, json!({ "icon": "exemple" })).await;

    assert_eq!(suggested.expect("the article")["icon"], json!("creme"));
    assert_eq!(changed.expect("the change")["icon"], json!("beurre"));
    assert_eq!(
        refused.expect_err("a key outside the catalogue")["data"]["field"],
        json!("icon")
    );
    assert_eq!(
        article_read(&station, &id).await.expect("the article")["icon"],
        json!("beurre")
    );
    let listed = json_of(
        list_articles_inner(&station.ports().await)
            .await
            .expect("the list"),
    );
    assert_eq!(the_one(&listed, "articles", &id)["icon"], json!("beurre"));
    assert_eq!(the_one(&listed, "articles", &unnamed)["icon"], json!("the"));
}

/// The number of entries of the change journal on SQLite.
async fn journal_length(station: &OnSqlite) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM change_entry")
        .fetch_one(station.database.pool())
        .await
        .expect("the count")
}

/// An example article and its first offer, a sack of 25 kg at 23,50 € before tax.
fn an_article_with_its_first_offer(supplier: &str) -> Value {
    json!({
        "name": "Farine exemple T55",
        "type": "ingredient",
        "unit": "gram",
        "firstOffer": {
            "supplierId": supplier,
            "packSize": { "value": "25", "unit": "kilogram" },
            "packName": "sac",
            "amount": "23,50",
        },
    })
}

#[tokio::test]
async fn cpt_25_13_ac1_creates_an_article_its_first_offer_retained_and_its_price_in_one_unit_on_sqlite()
 {
    let station = OnSqlite::new().await;
    let supplier = supplier(&station, "Minoterie exemple").await;

    let article =
        id_in(&article_created(&station, an_article_with_its_first_offer(&supplier)).await);

    let offers =
        as_json(list_offers_of_article_inner(&station.ports().await, id_of(&article)).await)
            .expect("the offers");
    let offer = &offers["offers"][0];
    assert_eq!(
        (
            &offer["isPreferred"],
            &offer["currentPrice"]["amount"],
            offers["offers"].as_array().map(Vec::len)
        ),
        (
            &json!(true),
            &json!({ "numerator": "47", "denominator": "2" }),
            Some(1)
        ),
        "{offers}"
    );
    let offer_id = offer["id"].as_str().expect("an id");
    let kinds = |entries: Vec<KeptEntry>| -> Vec<(String, String)> {
        entries
            .into_iter()
            .map(|entry| (entry.object_kind, entry.action))
            .collect()
    };
    assert_eq!(
        kinds(station.entries_of(&article).await),
        [("article".to_string(), "created".to_string())]
    );
    assert_eq!(
        kinds(station.entries_of(offer_id).await),
        [("offer".to_string(), "created".to_string())]
    );
    assert_eq!(journal_length(&station).await, 4);
}

#[tokio::test]
async fn cpt_25_13_ac2_writes_nothing_on_sqlite_when_the_supplier_or_the_name_is_refused_in_the_unit()
 {
    let station = OnSqlite::new().await;
    let supplier = supplier(&station, "Minoterie exemple").await;
    let before = journal_length(&station).await;

    let unknown = article_created(
        &station,
        an_article_with_its_first_offer("00000000-0000-4000-8000-00000000005f"),
    )
    .await;
    ingredient(&station, "Farine exemple T55").await;
    let taken = article_created(&station, an_article_with_its_first_offer(&supplier)).await;

    assert_eq!(
        unknown.expect_err("an unknown supplier")["kind"],
        json!("unknown_supplier")
    );
    assert_eq!(
        taken.expect_err("a name taken")["kind"],
        json!("article_name_already_used")
    );
    let articles =
        as_json(list_articles_inner(&station.ports().await).await).expect("the articles");
    assert_eq!(
        articles["articles"].as_array().map(Vec::len),
        Some(1),
        "{articles}"
    );
    assert_eq!(
        articles["articles"][0]["offerCount"],
        json!(0),
        "{articles}"
    );
    assert_eq!(journal_length(&station).await, before + 1);
}
