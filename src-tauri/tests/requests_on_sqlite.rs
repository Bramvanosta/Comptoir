//! The requests to validate on SQLite as the wire carries them (CPT-16.11): a line of the list and
//! the refusals, as JSON, with what the database keeps after each. Examples of a fictional pastry
//! shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{article_id, channel_id, offer_id, recipe_id, supplier_id};
use comptoir_lib::commands::{
    accept_request_inner, add_component_inner, ask_request_inner, create_article_inner,
    create_recipe_inner, duplicate_recipe_inner, list_requests_inner, read_request_inner,
    refuse_request_inner, sell_product_inner,
};
use comptoir_lib::contract::CountedParts;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use serde_json::{Value, json};
use support::{arguments, id_of, json_of};
use undo_support::UndoOnSqlite;

async fn listed(set: &UndoOnSqlite, query: Value) -> Value {
    let journal = set.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    json_of(
        list_requests_inner(purchasing.unit, &journal, &costs, arguments(query))
            .await
            .expect("the requests"),
    )
}

async fn requests_kept(set: &UndoOnSqlite) -> Vec<(String, String)> {
    sqlx::query_as("SELECT id, state FROM request ORDER BY position")
        .fetch_all(set.database.pool())
        .await
        .expect("the requests kept")
}

/// CPT-16.11 AC1 and AC3: the line of a deletion asked, on the wire, then its refusal kept as
/// refused, listed among the refused and no longer among those waiting.
#[tokio::test]
async fn ac1_ac3_a_line_on_the_wire_and_its_refusal_kept() {
    let set = UndoOnSqlite::new().await;
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    let asks = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": copy });
    let request = ask_request_inner(&set.assistant.ports().await, arguments(asks))
        .await
        .expect("asked");

    let waiting = listed(&set, json!({})).await;
    refuse_request_inner(&set.purchasing.ports().await, id_of(&request))
        .await
        .expect("refused");
    let refused = listed(&set, json!({ "states": ["refused"] })).await;

    let line = &waiting["requests"][0];
    let time = line["time"].as_str().expect("its time");
    assert_eq!(
        *line,
        json!({
            "id": request,
            "state": "waiting",
            "asks": "deletion",
            "actor": line["actor"].clone(),
            "verbShown": "demande de supprimer la recette",
            "objectShown": "P\u{E2}te sucr\u{E9}e (copie)",
            "detailShown": line["detailShown"].clone(),
            "time": time,
            "askedAt": line["askedAt"].clone(),
        })
    );
    assert_eq!(line["actor"]["kind"], "assistant");
    assert_eq!(line["actor"]["nameShown"], "Assistant exemple");
    assert!(
        line["detailShown"]
            .as_str()
            .expect("a detail")
            .ends_with(&format!("Demand\u{E9} \u{E0} {time}.")),
        "{}",
        line["detailShown"]
    );
    assert_eq!(waiting["countShown"], "1 demande \u{E0} valider");
    assert_eq!(refused["requests"][0]["state"], "refused");
    assert_eq!(refused["countShown"], "Aucune demande \u{E0} valider");
    assert_eq!(
        requests_kept(&set).await,
        [(request, "refused".to_string())]
    );
}

/// CPT-16.11 AC2 and AC4: the prices accepted are kept with the request accepted; the carton of
/// Beurre doux 82 % among prices of that day refuses on its place, on the wire, and keeps neither a
/// price nor a request.
#[tokio::test]
async fn ac2_ac4_the_prices_accepted_are_kept_and_a_list_refused_keeps_nothing() {
    let set = UndoOnSqlite::new().await;
    let price = |offer: uuid::Uuid, amount: &str| json!({ "offerId": offer, "amount": amount });
    let prices = |carton: bool| {
        let mut prices = vec![
            price(offer_id::SUCRE, "14,10"),
            price(offer_id::OEUFS, "23,40"),
        ];
        if carton {
            prices.push(price(offer_id::BEURRE_GROSSISTE, "91,00"));
        }
        json!({
            "asks": "supplierPrices",
            "supplierId": supplier_id::GROSSISTE,
            "day": "2026-12-01",
            "prices": prices,
        })
    };
    let journal = set.journal.ports().await.expect("the journal");

    let refusal = ask_request_inner(&set.assistant.ports().await, arguments(prices(true)))
        .await
        .expect_err("refused");
    let request = ask_request_inner(&set.assistant.ports().await, arguments(prices(false)))
        .await
        .expect("asked");
    accept_request_inner(&set.purchasing.ports().await, &journal, id_of(&request))
        .await
        .expect("accepted");

    assert_eq!(
        json_of(&refusal),
        json!({
            "kind": "price_of_the_list_refused",
            "message": json_of(&refusal)["message"].clone(),
            "data": {
                "place": 2,
                "field": "prices.2.offerId",
                "offerId": offer_id::BEURRE_GROSSISTE.to_string(),
                "reason": "date_already_priced",
                "said": "Le prix 3 de la liste est refus\u{E9}\u{A0}: son offre a d\u{E9}j\u{E0} un prix ce jour-l\u{E0}.",
            },
        })
    );
    let kept: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT offer_id, amount_numerator, amount_denominator FROM purchase_price \
         WHERE date = '2026-12-01' AND offer_id IN (?, ?) ORDER BY offer_id",
    )
    .bind(offer_id::SUCRE.to_string())
    .bind(offer_id::OEUFS.to_string())
    .fetch_all(set.database.pool())
    .await
    .expect("the prices kept");
    let kept: Vec<(String, f64)> = kept
        .into_iter()
        .map(|(offer, numerator, denominator)| {
            let euros = numerator.parse::<f64>().expect("a numerator")
                / denominator.parse::<f64>().expect("a denominator");
            (offer, euros)
        })
        .collect();
    assert_eq!(
        kept,
        [
            (offer_id::SUCRE.to_string(), 14.1),
            (offer_id::OEUFS.to_string(), 23.4),
        ]
    );
    assert_eq!(
        requests_kept(&set).await,
        [(request, "accepted".to_string())]
    );
}

/// The request as its inspector shows it, on the wire, labour included.
async fn read(set: &UndoOnSqlite, id: &str) -> Value {
    let journal = set.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    json_of(
        read_request_inner(&purchasing, &journal, &costs, CountedParts::ALL, id_of(id))
            .await
            .expect("the request read"),
    )
}

/// CPT-16.17 AC1: the inspector of the deletion of the copy of Pâte sucrée on the wire, its
/// sections, its lines and its decision, the database keeping the copy and the request waiting.
#[tokio::test]
async fn cpt_16_17_ac1_the_inspector_of_a_deletion_on_the_wire() {
    let set = UndoOnSqlite::new().await;
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    let asks = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": copy });
    let request = ask_request_inner(&set.assistant.ports().await, arguments(asks))
        .await
        .expect("asked");

    let shown = read(&set, &request).await;

    let line = |label: &str, value: &str| json!({ "label": label, "detail": null, "before": null, "value": value, "icon": null, "warns": false });
    assert_eq!(
        shown,
        json!({
            "id": request,
            "state": "waiting",
            "asks": "deletion",
            "actor": shown["actor"].clone(),
            "icon": "pot-pate",
            "title": "P\u{E2}te sucr\u{E9}e (copie)",
            "subtitle": shown["subtitle"].clone(),
            "tags": [],
            "sections": [{
                "title": "Ce qui part avec elle",
                "meta": null,
                "lines": [
                    line("Composants", "4"),
                    line("\u{C9}tapes", "2"),
                    line("Prix sur les canaux", "aucun"),
                    line("Sert dans", "aucune recette"),
                ],
                "figure": null,
                "note": null,
            }],
            "footnote": "Valid\u{E9}e, la suppression s'annule ici.",
            "acceptShown": "Supprimer",
            "notAccepted": null,
            "opens": null,
        })
    );
    assert_eq!(
        requests_kept(&set).await,
        [(request, "waiting".to_string())]
    );
}

/// CPT-16.17 AC2 and AC3: the prices and the recipe written whole on the wire: a price before and
/// after, and the full cost a figure with its unit, incomplete, and its note.
#[tokio::test]
async fn cpt_16_17_ac2_ac3_prices_and_a_recipe_on_the_wire() {
    let set = UndoOnSqlite::new().await;
    let price = |offer: uuid::Uuid, amount: &str| json!({ "offerId": offer, "amount": amount });
    let prices = json!({
        "asks": "supplierPrices",
        "supplierId": supplier_id::GROSSISTE,
        "day": "2026-12-01",
        "prices": [price(offer_id::SUCRE, "14,10")],
    });
    let new = |name: &str| json!({ "content": { "kind": "new_ingredient", "name": name, "unit": "gram" }, "quantity": { "value": "300", "unit": "gram" } });
    let recipe = json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Compote exemple",
            "yield": { "value": "1", "unit": "kilogram" },
            "lines": [new("Poire au sirop")],
            "steps": [{ "text": "Cuire.", "workingTime": "10" }],
        },
    });
    let prices = ask_request_inner(&set.assistant.ports().await, arguments(prices))
        .await
        .expect("asked");
    let recipe = ask_request_inner(&set.assistant.ports().await, arguments(recipe))
        .await
        .expect("asked");

    let prices = read(&set, &prices).await;
    let recipe = read(&set, &recipe).await;

    assert_eq!(prices["title"], "1 prix de Grossiste exemple");
    assert_eq!(
        prices["sections"][0]["lines"][0],
        json!({
            "label": "Sucre semoule",
            "detail": "sac de 10 kg",
            "before": "1,35\u{A0}\u{20AC}",
            "value": "1,41\u{A0}\u{20AC}",
            "icon": "sucre",
            "warns": false,
        })
    );
    assert_eq!(prices["sections"][0]["meta"], "1, le kg");
    assert_eq!(prices["acceptShown"], "Valider le prix");
    let cost = &recipe["sections"][2];
    assert_eq!(cost["title"], "Co\u{FB}t de revient");
    assert_eq!(cost["meta"], "incomplet");
    assert_eq!(cost["figure"]["unit"], "par kg");
    assert_eq!(cost["note"], "Poire au sirop n'a pas de prix.");
    assert_eq!(recipe["sections"][0]["meta"], "1, dont 1 nouvel article");
}

/// CPT-16.17 AC5: the line of a merge on the wire says the recipes it repoints before the time it
/// was asked, and the line of the deletion of a recipe sold since on two channels its batch and
/// those channels.
#[tokio::test]
async fn cpt_16_17_ac5_the_lines_of_a_merge_and_a_deletion_on_the_wire() {
    let set = UndoOnSqlite::new().await;
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let butter = id_of(&created.expect("the article").id);
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    let component = json!({ "articleId": butter, "quantity": { "value": "10", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&copy), arguments(component))
        .await
        .expect("the component");
    let merge =
        json!({ "asks": "merge", "mergedArticleId": butter, "keptArticleId": article_id::BEURRE });
    ask_request_inner(&set.assistant.ports().await, arguments(merge))
        .await
        .expect("asked");

    let creation = json!({
        "name": "Tarte fine exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts",
    });
    let tart = create_recipe_inner(&set.recipes.ports(), arguments(creation))
        .await
        .expect("the recipe")
        .id;
    let deletion = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": tart });
    ask_request_inner(&set.assistant.ports().await, arguments(deletion))
        .await
        .expect("asked");
    for channel in [channel_id::SALON_DE_THE, channel_id::COMMANDE] {
        let sale = json!({
            "product": { "kind": "recipe", "id": tart },
            "price": "4,50",
            "vatRate": "",
            "packaging": [],
        });
        sell_product_inner(&set.venue.ports().await, channel, arguments(sale))
            .await
            .expect("the tart sold");
    }

    let listed = listed(&set, json!({})).await;

    // The earliest asked first: the merge, then the deletion.
    let line = &listed["requests"][1];
    assert_eq!(line["asks"], "deletion");
    assert_eq!(
        line["detailShown"],
        format!(
            "8 parts par fourn\u{E9}e, vendue sur 2 canaux. Demand\u{E9} \u{E0} {}.",
            line["time"].as_str().expect("its time")
        )
    );
    let line = &listed["requests"][0];
    assert_eq!(line["asks"], "merge");
    assert_eq!(
        line["detailShown"],
        format!(
            "dans Beurre doux 82 %, 1 recette repoint\u{E9}e. Demand\u{E9} \u{E0} {}.",
            line["time"].as_str().expect("its time")
        )
    );
}

/// CPT-16.17 AC4: on the wire, a deletion whose object changed since says why it can only be
/// refused, with the typed refusal and no acceptance; a merge says the offers it moves, the offer
/// kept and the cost of the recipe it repoints.
#[tokio::test]
async fn cpt_16_17_ac4_a_deletion_changed_since_and_a_merge_on_the_wire() {
    let set = UndoOnSqlite::new().await;
    let copy = duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id;
    let asks = json!({ "asks": "deletion", "objectKind": "recipe", "objectId": copy });
    let deletion = ask_request_inner(&set.assistant.ports().await, arguments(asks))
        .await
        .expect("asked");
    let flour =
        json!({ "articleId": article_id::FARINE, "quantity": { "value": "20", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&copy), arguments(flour))
        .await
        .expect("a component added to the copy");
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let butter = id_of(&created.expect("the article").id);
    let creation = json!({
        "name": "Sabl\u{E9} exemple",
        "yield": { "value": "10", "unit": "piece" },
        "yieldNoun": "pi\u{E8}ces",
    });
    let sable = create_recipe_inner(&set.recipes.ports(), arguments(creation))
        .await
        .expect("the recipe")
        .id;
    let component = json!({ "articleId": butter, "quantity": { "value": "100", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&sable), arguments(component))
        .await
        .expect("the component");
    let merge =
        json!({ "asks": "merge", "mergedArticleId": butter, "keptArticleId": article_id::BEURRE });
    let merge = ask_request_inner(&set.assistant.ports().await, arguments(merge))
        .await
        .expect("asked");

    let deletion = read(&set, &deletion).await;
    let merge = read(&set, &merge).await;

    assert_eq!(deletion["acceptShown"], Value::Null);
    assert_eq!(deletion["notAccepted"]["refused"]["kind"], "changed_since");
    assert_eq!(
        deletion["notAccepted"]["said"],
        deletion["notAccepted"]["refused"]["data"]["said"]
    );
    let line = |label: &str, detail: Value, value: &str| json!({ "label": label, "detail": detail, "before": null, "value": value, "icon": null, "warns": false });
    assert_eq!(
        merge["sections"][0],
        json!({
            "title": "Ce que la fusion change",
            "meta": null,
            "lines": [
                line("Devient", Value::Null, "Beurre doux 82 %"),
                line("Recettes repoint\u{E9}es", json!("Sabl\u{E9} exemple"), "1"),
                line("Offres reprises", Value::Null, "aucune"),
                line("Offre retenue", json!("celle de Beurre doux 82 %"), "Laiterie exemple"),
            ],
            "figure": null,
            "note": null,
        })
    );
    assert_eq!(
        merge["sections"][1]["lines"][0]["label"],
        "Sabl\u{E9} exemple"
    );
    assert_eq!(merge["sections"][1]["lines"][0]["detail"], "par pi\u{E8}ce");
    assert_eq!(merge["acceptShown"], "Fusionner");
}
