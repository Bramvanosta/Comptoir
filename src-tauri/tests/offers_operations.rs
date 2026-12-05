//! The operations of the offers, on Purchasing in memory: each case of the route tests of the
//! TypeScript (removed in CPT-06.20) that is not about HTTP, kept, its body the arguments of the
//! command, its answer the command's, and its refusal the typed error with the route's code as its
//! kind, compared as JSON. What the types of the bindings refuse (a property they do not name, an
//! identifier that is none, a `null` where none is taken) is refused as the arguments are read,
//! before any operation runs.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::{ActorKind, ChangeAction, FieldChange};
use comptoir_kernel::Unit;
use comptoir_lib::commands::{
    add_offer_inner, add_purchase_price_inner, change_offer_inner, choose_preferred_offer_inner,
    create_article_inner, create_supplier_inner, delete_offer_inner, list_offers_of_article_inner,
    list_shown_offers_of_article_inner, product_page_of_offer_inner, read_article_inner,
};
use comptoir_lib::contract::{ErrorDto, OfferAddition, OfferChange, PreferredOfferChoice};
use serde_json::{Value, json};
use support::{
    InMemory, Write, arguments, id_of, json_of, of, offer_added, price_added, unreadable,
};

const ARTICLE: &str = "00000000-0000-4000-8000-000000000001";
const WHOLESALER: &str = "00000000-0000-4000-8000-000000000002";
const MILL: &str = "00000000-0000-4000-8000-000000000003";
const FIRST_OFFER: &str = "00000000-0000-4000-8000-000000000004";
const SECOND_OFFER: &str = "00000000-0000-4000-8000-000000000005";
const UNKNOWN: &str = "00000000-0000-4000-8000-0000000000b9";

fn one_kilogram() -> Value {
    json!({ "value": { "numerator": "1", "denominator": "1" }, "unit": "kilogram" })
}

/// A quantity as a person types it.
fn typed(value: &str, unit: &str) -> Value {
    json!({ "value": value, "unit": unit })
}

fn plaque() -> Value {
    json!({ "supplierId": WHOLESALER, "packSize": typed("1", "kilogram"), "packName": "plaque" })
}

fn of_the_mill() -> Value {
    json!({ "supplierId": MILL, "packSize": typed("1", "kilogram") })
}

/// The unit price an offer without a current price gives its article, as the list answers it.
fn no_price() -> Value {
    json!({ "outcome": "not_priced", "reason": "no_price" })
}

/// A body with these fields besides, or in place of its own.
fn with(body: Value, fields: Value) -> Value {
    let mut body = body;
    if let (Some(body), Some(fields)) = (body.as_object_mut(), fields.as_object()) {
        body.extend(fields.clone());
    }
    body
}

/// A body without one of its fields.
fn without(body: Value, field: &str) -> Value {
    let mut body = body;
    if let Some(body) = body.as_object_mut() {
        body.remove(field);
    }
    body
}

/// Purchasing in memory that keeps the example flour, dosed in grams without the weight of a
/// piece, then the example wholesaler and the example mill: the offers added get the identifiers
/// 4, then 5.
async fn with_an_article_and_suppliers() -> InMemory {
    let station = InMemory::new();
    let ports = station.ports();
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    create_article_inner(&ports, arguments(flour))
        .await
        .expect("the flour");
    for name in ["Grossiste exemple", "Moulin exemple"] {
        create_supplier_inner(&ports, arguments(json!({ "name": name })))
            .await
            .expect("the supplier");
    }
    station
}

/// An answer, or its error, as they travel.
fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

async fn added(station: &InMemory, article: &str, body: Value) -> Result<Value, Value> {
    let addition: OfferAddition = arguments(body);
    as_json(add_offer_inner(&station.ports(), id_of(article), addition).await)
}

async fn listed(station: &InMemory, article: &str) -> Result<Value, Value> {
    as_json(list_offers_of_article_inner(&station.ports(), id_of(article)).await)
}

async fn chosen(station: &InMemory, article: &str, body: Value) -> Result<Value, Value> {
    let choice: PreferredOfferChoice = arguments(body);
    as_json(choose_preferred_offer_inner(&station.ports(), id_of(article), choice).await)
}

async fn changed(station: &InMemory, offer: &str, body: Value) -> Result<Value, Value> {
    let change: OfferChange = arguments(body);
    as_json(change_offer_inner(&station.ports(), id_of(offer), change).await)
}

async fn deleted(station: &InMemory, offer: &str) -> Result<Value, Value> {
    as_json(delete_offer_inner(&station.ports(), id_of(offer)).await)
}

/// The refusal of a text a person typed, about `field`, and why.
fn refused_as(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

fn unknown(what: &str) -> Value {
    json!({
        "kind": format!("unknown_{what}"),
        "message": format!("No {what} has the identifier {UNKNOWN}."),
    })
}

#[test]
fn refuses_before_any_operation_an_addition_the_types_of_the_bindings_refuse() {
    for (what, body) in [
        (
            "a property the route does not know",
            with(plaque(), json!({ "price": "12" })),
        ),
        ("no supplier", without(plaque(), "supplierId")),
        (
            "a supplier that is no identifier",
            with(plaque(), json!({ "supplierId": "moulin" })),
        ),
        ("no pack size", without(plaque(), "packSize")),
        (
            "a pack size written as a number",
            with(plaque(), json!({ "packSize": 1 })),
        ),
        (
            "a pack size in a unit that is not one",
            with(
                plaque(),
                json!({ "packSize": { "value": "1", "unit": "dozen" } }),
            ),
        ),
        (
            "a pack size given as a ratio, not as typed",
            with(
                plaque(),
                json!({ "packSize": { "value": { "numerator": "1", "denominator": "1" }, "unit": "kilogram" } }),
            ),
        ),
        (
            "a name of the pack given as null, which only a change removes",
            with(plaque(), json!({ "packName": null })),
        ),
        (
            "its preference, which the article decides",
            with(plaque(), json!({ "isPreferred": true })),
        ),
    ] {
        assert!(unreadable::<OfferAddition>(body), "{what}");
    }
    assert!(!unreadable::<OfferAddition>(plaque()));
    assert!(!unreadable::<OfferAddition>(without(plaque(), "packName")));
}

#[tokio::test]
async fn refuses_the_addition_of_an_offer_with_a_name_of_the_pack_among_more_spaces_than_the_text_read_and_keeps_nothing()
 {
    let station = with_an_article_and_suppliers().await;

    let addition = added(
        &station,
        ARTICLE,
        with(
            plaque(),
            json!({ "packName": format!("sac{}", " ".repeat(138)) }),
        ),
    )
    .await;

    assert_eq!(
        addition,
        Err(refused_as(
            "packName",
            "too_long",
            "Too big: expected string to have <=140 characters."
        ))
    );
    assert_eq!(listed(&station, ARTICLE).await, Ok(json!({ "offers": [] })));
    assert_eq!(station.entries().len(), 3);
}

#[tokio::test]
async fn reads_the_name_of_a_pack_among_as_many_spaces_as_the_text_read_holds_and_refuses_in_a_change_one_among_more()
 {
    let station = with_an_article_and_suppliers().await;

    let addition = added(
        &station,
        ARTICLE,
        with(
            plaque(),
            json!({ "packName": format!("sac{}", " ".repeat(137)) }),
        ),
    )
    .await;
    let change = changed(
        &station,
        FIRST_OFFER,
        json!({ "packName": format!("seau{}", " ".repeat(137)) }),
    )
    .await;

    assert_eq!(addition.expect("the offer")["packName"], json!("sac"));
    assert_eq!(
        change,
        Err(refused_as(
            "packName",
            "too_long",
            "Too big: expected string to have <=140 characters."
        ))
    );
    let offers = listed(&station, ARTICLE).await.expect("the offers");
    assert_eq!(offers["offers"][0]["packName"], json!("sac"));
}

#[tokio::test]
async fn cpt_23_6_ac2_refuses_a_pack_size_typed_0_or_abc_on_its_field_and_reads_2_5_as_two_and_a_half()
 {
    let station = with_an_article_and_suppliers().await;

    let nothing = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packSize": typed("0", "kilogram") })),
    )
    .await;
    let letters = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packSize": typed("abc", "kilogram") })),
    )
    .await;
    let ambiguous = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packSize": typed("1.250", "kilogram") })),
    )
    .await;
    let two_and_a_half = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packSize": typed(" 2,5 ", "kilogram") })),
    )
    .await;
    let change = changed(
        &station,
        FIRST_OFFER,
        json!({ "packSize": typed("abc", "kilogram") }),
    )
    .await;

    assert_eq!(
        nothing,
        Err(refused_as(
            "packSize",
            "not_above_zero",
            "The pack size of an offer is a quantity above zero, such as 1 kg."
        ))
    );
    assert_eq!(
        letters,
        Err(refused_as(
            "packSize.value",
            "not_a_number",
            "\"abc\" is not a decimal number: expected one such as 9,40 or 1 250,5."
        ))
    );
    assert_eq!(
        ambiguous,
        Err(refused_as(
            "packSize.value",
            "ambiguous",
            "\"1.250\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250."
        ))
    );
    assert_eq!(
        two_and_a_half.expect("the offer")["packSize"],
        json!({ "value": { "numerator": "5", "denominator": "2" }, "unit": "kilogram" })
    );
    assert_eq!(
        change,
        Err(refused_as(
            "packSize.value",
            "not_a_number",
            "\"abc\" is not a decimal number: expected one such as 9,40 or 1 250,5."
        ))
    );
    // The flour, the two suppliers and the one offer added.
    assert_eq!(station.entries().len(), 4);
}

#[tokio::test]
async fn answers_what_the_offer_refuses_as_an_invalid_input_with_the_field_it_is_about() {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");
    let nothing = typed("0", "kilogram");

    let sizeless = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packSize": nothing })),
    )
    .await;
    let named = changed(&station, FIRST_OFFER, json!({ "packName": "a".repeat(61) })).await;
    // Each refusal in the other operation too: a name the text read holds and the offer refuses,
    // and a pack size of zero.
    let named_addition = added(
        &station,
        ARTICLE,
        with(plaque(), json!({ "packName": "a".repeat(61) })),
    )
    .await;
    let sizeless_change = changed(&station, FIRST_OFFER, json!({ "packSize": nothing })).await;

    for (what, refused) in [("an addition", &sizeless), ("a change", &sizeless_change)] {
        assert_eq!(
            refused,
            &Err(refused_as(
                "packSize",
                "not_above_zero",
                "The pack size of an offer is a quantity above zero, such as 1 kg."
            )),
            "{what}"
        );
    }
    for (what, refused) in [("a change", &named), ("an addition", &named_addition)] {
        assert_eq!(
            refused,
            &Err(refused_as(
                "packName",
                "too_long",
                "The name of a pack has more than 60 characters."
            )),
            "{what}"
        );
    }
    assert_eq!(station.entries().len(), 4);
}

#[test]
fn refuses_before_any_operation_a_property_the_route_does_not_know_in_a_change_and_its_preference()
{
    for change in [
        json!({ "price": "12" }),
        json!({ "supplierId": MILL }),
        json!({ "articleId": ARTICLE }),
        json!({ "isPreferred": true }),
        json!({ "isPreferred": false }),
        json!({ "packSize": null }),
    ] {
        assert!(unreadable::<OfferChange>(change.clone()), "{change}");
    }
    assert!(!unreadable::<OfferChange>(json!({ "packName": null })));
}

#[test]
fn refuses_before_any_operation_a_choice_of_the_preferred_offer_the_types_of_the_bindings_refuse() {
    for (what, choice) in [
        ("no offer", json!({})),
        (
            "an offer that is no identifier",
            json!({ "offerId": "plaque" }),
        ),
        (
            "a property the route does not know",
            json!({ "offerId": SECOND_OFFER, "isPreferred": true }),
        ),
    ] {
        assert!(unreadable::<PreferredOfferChoice>(choice), "{what}");
    }
}

#[tokio::test]
async fn cpt_06_3_ac2_adds_to_an_article_without_an_offer_one_named_plaque_which_is_its_preferred_offer_lists_it_and_journals_it_by_the_person_at_the_station()
 {
    let station = with_an_article_and_suppliers().await;

    let addition = added(&station, ARTICLE, plaque()).await;
    let list = listed(&station, ARTICLE).await;

    let offer = json!({
        "id": FIRST_OFFER,
        "supplier": { "id": WHOLESALER, "name": "Grossiste exemple" },
        "packSize": one_kilogram(),
        "packName": "plaque",
        "isPreferred": true,
        "variantId": null,
        "isPreferredInVariant": false,
        "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
        "currentPrice": null,
    });
    assert_eq!(addition, Ok(offer.clone()));
    assert_eq!(
        list,
        Ok(json!({ "offers": [with(offer, json!({ "unitPrice": no_price() }))] }))
    );
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "offer".to_string(),
            object_id: FIRST_OFFER.to_string(),
            action: ChangeAction::Created,
            fields: vec![
                FieldChange::created("articleId", json!(ARTICLE)),
                FieldChange::created("supplierId", json!(WHOLESALER)),
                FieldChange::created("packSize", one_kilogram()),
                FieldChange::created("packName", json!("plaque")),
                FieldChange::created("isPreferred", json!(true)),
                FieldChange::created("brand", Value::Null),
                FieldChange::created("range", Value::Null),
                FieldChange::created("label", Value::Null),
                FieldChange::created("link", Value::Null),
                FieldChange::created("note", Value::Null),
            ],
        })
    );
}

#[tokio::test]
async fn cpt_06_3_ac3_chooses_the_second_of_two_offers_read_in_upper_case_answers_the_offers_the_chosen_first_and_journals_both_changes_chosen_again_it_answers_the_same_and_journals_nothing()
 {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");
    added(&station, ARTICLE, of_the_mill())
        .await
        .expect("the offer");

    let choice = chosen(
        &station,
        ARTICLE,
        json!({ "offerId": SECOND_OFFER.to_uppercase() }),
    )
    .await;
    let again = chosen(&station, ARTICLE, json!({ "offerId": SECOND_OFFER })).await;

    let offers = json!({ "offers": [
        {
            "id": SECOND_OFFER,
            "supplier": { "id": MILL, "name": "Moulin exemple" },
            "packSize": one_kilogram(),
            "packName": null,
            "isPreferred": true,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "currentPrice": null,
            "unitPrice": no_price(),
        },
        {
            "id": FIRST_OFFER,
            "supplier": { "id": WHOLESALER, "name": "Grossiste exemple" },
            "packSize": one_kilogram(),
            "packName": "plaque",
            "isPreferred": false,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "currentPrice": null,
            "unitPrice": no_price(),
        },
    ] });
    assert_eq!(choice, Ok(offers.clone()));
    assert_eq!(again, choice);
    assert_eq!(listed(&station, ARTICLE).await, Ok(offers));
    let preference = |offer: &str, before: bool| Write {
        actor: ActorKind::Person,
        object_kind: "offer".to_string(),
        object_id: offer.to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "isPreferred",
            json!(before),
            json!(!before),
        )],
    };
    assert_eq!(
        station.writes()[5..],
        [
            preference(FIRST_OFFER, true),
            preference(SECOND_OFFER, false)
        ]
    );
}

#[tokio::test]
async fn cpt_06_17_ac2_the_choice_of_the_other_of_two_offers_answers_both_the_new_preferred_first_each_with_its_current_price_and_its_unit_price()
 {
    let station = with_an_article_and_suppliers().await;
    let ten_kilograms =
        json!({ "value": { "numerator": "10", "denominator": "1" }, "unit": "kilogram" });
    added(&station, ARTICLE, plaque()).await.expect("the offer");
    added(
        &station,
        ARTICLE,
        with(
            of_the_mill(),
            json!({ "packSize": typed("10", "kilogram") }),
        ),
    )
    .await
    .expect("the offer");
    for (offer, amount) in [(FIRST_OFFER, "5"), (SECOND_OFFER, "89")] {
        let addition = arguments(json!({ "date": "2025-11-12", "amount": amount }));
        add_purchase_price_inner(&station.ports(), id_of(offer), addition)
            .await
            .expect("the price");
    }

    let choice = chosen(&station, ARTICLE, json!({ "offerId": SECOND_OFFER })).await;

    let priced = |offer: &str, amount: Value| {
        json!({
            "outcome": "priced", "amount": amount, "per": one_kilogram(),
            "offerId": offer, "priceDate": "2025-11-12",
        })
    };
    let current = |amount: &str| json!({ "date": "2025-11-12", "amount": { "numerator": amount, "denominator": "1" } });
    assert_eq!(
        choice,
        Ok(json!({ "offers": [
            {
                "id": SECOND_OFFER,
                "supplier": { "id": MILL, "name": "Moulin exemple" },
                "packSize": ten_kilograms,
                "packName": null,
                "isPreferred": true,
                "variantId": null,
                "isPreferredInVariant": false,
                "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
                "currentPrice": current("89"),
                "unitPrice": priced(SECOND_OFFER, json!({ "numerator": "89", "denominator": "10" })),
            },
            {
                "id": FIRST_OFFER,
                "supplier": { "id": WHOLESALER, "name": "Grossiste exemple" },
                "packSize": one_kilogram(),
                "packName": "plaque",
                "isPreferred": false,
                "variantId": null,
                "isPreferredInVariant": false,
                "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
                "currentPrice": current("5"),
                "unitPrice": priced(FIRST_OFFER, json!({ "numerator": "5", "denominator": "1" })),
            },
        ] }))
    );
}

#[tokio::test]
async fn cpt_06_3_ac4_accepts_a_pack_in_pieces_for_an_article_dosed_in_grams_without_the_weight_of_a_piece()
 {
    let station = with_an_article_and_suppliers().await;
    let twelve_pieces =
        json!({ "value": { "numerator": "12", "denominator": "1" }, "unit": "piece" });

    let article = as_json(read_article_inner(&station.ports(), id_of(ARTICLE)).await);
    let addition = added(
        &station,
        ARTICLE,
        json!({ "supplierId": WHOLESALER, "packSize": typed("12", "piece") }),
    )
    .await
    .expect("the offer");

    let article = article.expect("the article");
    assert_eq!(
        (&article["unit"], &article["pieceWeight"]),
        (&json!("gram"), &Value::Null)
    );
    assert_eq!(
        (
            &addition["packSize"],
            &addition["packName"],
            &addition["isPreferred"]
        ),
        (&twelve_pieces, &Value::Null, &json!(true))
    );
}

#[tokio::test]
async fn changes_the_pack_size_of_an_offer_removes_the_name_of_its_pack_given_as_null_answers_that_offer_alone_and_changes_nothing_with_nothing_given()
 {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");
    let half = json!({ "value": { "numerator": "1", "denominator": "2" }, "unit": "kilogram" });

    let change = changed(
        &station,
        FIRST_OFFER,
        json!({
            "packSize": typed("0,50", "kilogram"),
            "packName": null,
        }),
    )
    .await;
    let unchanged = changed(&station, FIRST_OFFER, json!({})).await;

    let offer = json!({
        "id": FIRST_OFFER,
        "supplier": { "id": WHOLESALER, "name": "Grossiste exemple" },
        "packSize": half,
        "packName": null,
        "isPreferred": true,
        "variantId": null,
        "isPreferredInVariant": false,
        "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
        "currentPrice": null,
    });
    assert_eq!(change, Ok(offer.clone()));
    assert_eq!(unchanged, Ok(offer));
    let writes = station.writes();
    assert_eq!(writes.len(), 5);
    assert_eq!(
        writes.last().map(|write| (write.actor, &write.fields)),
        Some((
            ActorKind::Person,
            &vec![
                FieldChange::changed("packSize", one_kilogram(), half),
                FieldChange::changed("packName", json!("plaque"), Value::Null),
            ]
        ))
    );
}

/// Acceptance of 0.1.0-rc.5, B: the details of an offer.
#[tokio::test]
async fn rc5_b_changes_the_details_of_an_offer_answers_them_and_refuses_a_link_that_is_not_a_page_and_a_brand_too_long()
 {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");

    let change = changed(
        &station,
        FIRST_OFFER,
        json!({
            "brand": " Marque exemple ",
            "range": "Inaya 65 %, pistoles",
            "label": "bio",
            "link": "https://epicerie-exemple.fr/inaya-65",
            "note": "Épuisé en décembre",
        }),
    )
    .await;
    let not_a_page = changed(
        &station,
        FIRST_OFFER,
        json!({ "link": "epicerie-exemple.fr" }),
    )
    .await;
    let too_long = changed(&station, FIRST_OFFER, json!({ "brand": "a".repeat(61) })).await;
    let page = as_json(product_page_of_offer_inner(&station.ports(), id_of(FIRST_OFFER)).await);
    let removed = changed(
        &station,
        FIRST_OFFER,
        json!({ "note": null, "label": "", "link": null }),
    )
    .await;
    let no_page = as_json(product_page_of_offer_inner(&station.ports(), id_of(FIRST_OFFER)).await);

    assert_eq!(
        change.map(|offer| offer["details"].clone()),
        Ok(json!({
            "brand": "Marque exemple",
            "range": "Inaya 65 %, pistoles",
            "label": "bio",
            "link": "https://epicerie-exemple.fr/inaya-65",
            "note": "Épuisé en décembre",
        }))
    );
    assert_eq!(
        not_a_page.map_err(|refusal| refusal["data"].clone()),
        Err(json!({ "field": "link", "reason": "not_a_link" }))
    );
    assert_eq!(
        too_long.map_err(|refusal| refusal["data"].clone()),
        Err(json!({ "field": "brand", "reason": "too_long" }))
    );
    assert_eq!(
        removed.map(|offer| offer["details"].clone()),
        Ok(json!({
            "brand": "Marque exemple",
            "range": "Inaya 65 %, pistoles",
            "label": null,
            "link": null,
            "note": null,
        }))
    );
    assert_eq!(page, Ok(json!("https://epicerie-exemple.fr/inaya-65")));
    assert_eq!(
        no_page.map_err(|refusal| refusal["data"].clone()),
        Err(json!({ "field": "link" }))
    );
}

#[tokio::test]
async fn cpt_06_3_ac5_deletes_an_offer_that_is_not_the_preferred_one_and_refuses_with_a_kind_of_its_own_the_deletion_of_the_preferred_one_while_the_article_has_another()
 {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");
    added(&station, ARTICLE, of_the_mill())
        .await
        .expect("the offer");

    let refused = deleted(&station, FIRST_OFFER).await;
    let deletion = deleted(&station, SECOND_OFFER).await;
    let the_only_one = deleted(&station, FIRST_OFFER).await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "offer_is_preferred",
            "message": "The offer is the preferred one of an article that has other offers: choose another offer of the article as the preferred one first.",
        }))
    );
    assert_eq!(deletion, Ok(Value::Null));
    assert_eq!(the_only_one, Ok(Value::Null));
    assert_eq!(listed(&station, ARTICLE).await, Ok(json!({ "offers": [] })));
    let deletions: Vec<_> = station
        .writes()
        .into_iter()
        .filter(|write| write.action == ChangeAction::Deleted)
        .map(|write| (write.actor, write.object_id))
        .collect();
    assert_eq!(
        deletions,
        [
            (ActorKind::Person, SECOND_OFFER.to_string()),
            (ActorKind::Person, FIRST_OFFER.to_string())
        ]
    );
}

#[tokio::test]
async fn answers_the_kind_of_what_is_unknown_the_article_the_supplier_read_in_upper_case_and_the_offer_also_one_chosen_for_an_article_that_is_not_its_own()
 {
    let station = with_an_article_and_suppliers().await;
    added(&station, ARTICLE, plaque()).await.expect("the offer");

    let choice_for_an_unknown_article =
        chosen(&station, UNKNOWN, json!({ "offerId": FIRST_OFFER })).await;
    let choice_of_an_unknown_offer = chosen(&station, ARTICLE, json!({ "offerId": UNKNOWN })).await;
    let answers = [
        listed(&station, UNKNOWN).await,
        added(&station, UNKNOWN, plaque()).await,
        added(
            &station,
            ARTICLE,
            with(plaque(), json!({ "supplierId": UNKNOWN.to_uppercase() })),
        )
        .await,
        changed(&station, UNKNOWN, json!({ "packName": "sac" })).await,
        deleted(&station, UNKNOWN).await,
    ];

    assert_eq!(choice_for_an_unknown_article, Err(unknown("article")));
    assert_eq!(
        choice_of_an_unknown_offer,
        Err(json!({
            "kind": "unknown_offer",
            "message": format!("The article has no offer with the identifier {UNKNOWN}."),
        }))
    );
    assert_eq!(
        answers,
        [
            Err(unknown("article")),
            Err(unknown("article")),
            Err(unknown("supplier")),
            Err(unknown("offer")),
            Err(unknown("offer")),
        ]
    );
}

/// The offers of the article as its page asks for them.
async fn shown(station: &InMemory, article: &str) -> Value {
    as_json(list_shown_offers_of_article_inner(&station.ports(), id_of(article)).await)
        .expect("the offers")
}

/// The offer of a list that has the identifier.
fn offer_in(list: &Value, id: &str) -> Value {
    list["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .find(|offer| offer["id"] == json!(id))
        .cloned()
        .expect("the offer")
}

/// A supplier created by the person at the station: its identifier.
async fn supplier_named(station: &InMemory, name: &str) -> String {
    let created = create_supplier_inner(&station.ports(), arguments(json!({ "name": name })))
        .await
        .expect("the supplier");
    json_of(created)["id"]
        .as_str()
        .expect("an identifier")
        .to_string()
}

/// An offer of the flour by the supplier in a pack, priced on 12 February 2026 unless it has no
/// price: its identifier.
async fn offer_of_the_flour(
    station: &InMemory,
    supplier: &str,
    pack: (i64, Unit, Option<&str>),
    euros: Option<&str>,
) -> String {
    let ports = station.ports();
    let offer = offer_added(&ports, ARTICLE, supplier, of(pack.0, pack.1), pack.2).await;
    if let Some(euros) = euros {
        price_added(&ports, &offer, "2026-02-12", euros).await;
    }
    offer
}

#[tokio::test]
async fn cpt_23_5_ac1_ac3_answers_each_offer_its_pack_its_price_and_unit_price_written_and_its_difference_to_the_preferred_one_as_its_way_and_its_percentage()
 {
    let station = with_an_article_and_suppliers().await;
    let dairy = supplier_named(&station, "Laiterie exemple").await;
    let creamery = supplier_named(&station, "Crémerie exemple").await;
    let grocer = supplier_named(&station, "Épicerie exemple").await;
    // The first offer of the article is its preferred one: a plaque of 1 kg at 9,40 €.
    let preferred = offer_of_the_flour(
        &station,
        &dairy,
        (1, Unit::Kilogram, Some("plaque")),
        Some("9.40"),
    )
    .await;
    let cheaper = offer_of_the_flour(
        &station,
        WHOLESALER,
        (10, Unit::Kilogram, Some("carton")),
        Some("89"),
    )
    .await;
    let dearer =
        offer_of_the_flour(&station, &creamery, (500, Unit::Gram, None), Some("4.94")).await;
    let unpriced =
        offer_of_the_flour(&station, &grocer, (2, Unit::Kilogram, Some("bloc")), None).await;

    let list = shown(&station, ARTICLE).await;

    assert_eq!(
        offer_in(&list, &preferred),
        json!({
            "id": preferred,
            "supplier": { "id": dairy, "name": "Laiterie exemple" },
            "isPreferred": true,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "pack": "plaque de 1 kg",
            "packSizeHeld": { "value": "1", "unit": "kilogram" },
            "packName": "plaque",
            "packStartingASentence": "Plaque de 1 kg",
            "currentPrice": "9,40\u{a0}€",
            "unitPrice": {
                "outcome": "priced",
                "shown": "9,40\u{a0}€ / kg",
                "since": "12 févr. 2026",
                "amountShown": "9,40\u{a0}€",
                "referenceUnitShown": "kg",
                "sinceBeside": "12 févr.",
                "daysOld": 18,
            },
            "difference": null,
        })
    );
    assert_eq!(
        offer_in(&list, &cheaper)["difference"],
        json!({ "way": "less", "percent": "5,3", "amount": "0,50\u{a0}€", "per": "par kg" })
    );
    assert_eq!(
        offer_in(&list, &cheaper)["packStartingASentence"],
        json!("Carton de 10 kg")
    );
    assert_eq!(
        offer_in(&list, &dearer),
        json!({
            "id": dearer,
            "supplier": { "id": creamery, "name": "Crémerie exemple" },
            "isPreferred": false,
            "variantId": null,
            "isPreferredInVariant": false,
            "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
            "pack": "500 g",
            "packSizeHeld": { "value": "500", "unit": "gram" },
            "packName": null,
            "packStartingASentence": "500 g",
            "currentPrice": "4,94\u{a0}€",
            "unitPrice": {
                "outcome": "priced",
                "shown": "9,88\u{a0}€ / kg",
                "since": "12 févr. 2026",
                "amountShown": "9,88\u{a0}€",
                "referenceUnitShown": "kg",
                "sinceBeside": "12 févr.",
                "daysOld": 18,
            },
            "difference": { "way": "more", "percent": "5,1", "amount": "0,48\u{a0}€", "per": "par kg" },
        })
    );
    assert_eq!(offer_in(&list, &unpriced)["currentPrice"], Value::Null);
    assert_eq!(
        offer_in(&list, &unpriced)["unitPrice"],
        json!({ "outcome": "not_priced", "reason": "no_price" })
    );
    assert_eq!(offer_in(&list, &unpriced)["difference"], Value::Null);
}

#[tokio::test]
async fn cpt_23_5_ac1_answers_no_difference_when_the_preferred_offer_costs_nothing_and_the_same_price_for_one_that_rounds_to_nothing()
 {
    let station = with_an_article_and_suppliers().await;
    let free = offer_of_the_flour(
        &station,
        WHOLESALER,
        (1, Unit::Kilogram, Some("plaque")),
        Some("0"),
    )
    .await;
    let other = offer_of_the_flour(
        &station,
        MILL,
        (10, Unit::Kilogram, Some("carton")),
        Some("89"),
    )
    .await;

    let list = shown(&station, ARTICLE).await;

    assert_eq!(
        offer_in(&list, &free)["unitPrice"]["shown"],
        json!("0,00\u{a0}€ / kg")
    );
    assert_eq!(offer_in(&list, &other)["difference"], Value::Null);

    let station = with_an_article_and_suppliers().await;
    offer_of_the_flour(
        &station,
        WHOLESALER,
        (1, Unit::Kilogram, Some("plaque")),
        Some("1000"),
    )
    .await;
    let a_cent_more = offer_of_the_flour(
        &station,
        MILL,
        (1, Unit::Kilogram, Some("plaque")),
        Some("1000.01"),
    )
    .await;

    let list = shown(&station, ARTICLE).await;

    assert_eq!(
        offer_in(&list, &a_cent_more)["difference"],
        json!({ "way": "same", "percent": "0,0", "amount": "0,01\u{a0}€", "per": "par kg" })
    );
    assert_eq!(
        offer_in(&list, &a_cent_more)["currentPrice"],
        json!("1\u{202f}000,01\u{a0}€")
    );
}
