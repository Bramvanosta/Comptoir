//! The operations of the offers, on Purchasing in memory: each case of the route tests of the
//! TypeScript (removed in CPT-06.20) that is not about HTTP, kept, its body the arguments of the
//! command, its answer the command's, and its refusal the typed error with the route's code as its
//! kind, compared as JSON. What the types of the bindings refuse (a property they do not name, an
//! identifier that is none, a `null` where none is taken) is refused as the arguments are read,
//! before any operation runs.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;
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
                "sinceShown": "depuis le 12 févr.",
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
                "sinceShown": "depuis le 12 févr.",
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

// CPT-15.11: the move of an offer to another article, and its preview, on SQLite as the
// application composes them, on the example data with "Beurre doux" made beside "Beurre doux 82 %".

/// The component of the tart that holds "Beurre doux 82 %", pinned on Grossiste exemple's carton.
async fn tart_pinned_on_the_carton(set: &moves_support::MovesOnSqlite) {
    use comptoir_example_data::{article_id, offer_id, recipe_id};
    use comptoir_recipes::RecipeReading;
    use uuid::Uuid;
    let tart = set
        .recipes
        .ports()
        .unit
        .find_recipe(recipe_id::TARTELETTE.into())
        .await
        .expect("the read")
        .expect("the tart");
    let of_the_butter = tart
        .components()
        .iter()
        .find(|component| component.article_id() == Some(article_id::BEURRE.into()))
        .expect("the butter of the tart");
    comptoir_lib::commands::change_component_inner(
        &set.recipes.ports(),
        recipe_id::TARTELETTE,
        Uuid::from(of_the_butter.id()),
        arguments(json!({ "offerId": offer_id::BEURRE_GROSSISTE })),
    )
    .await
    .expect("the component pinned on the carton");
}

/// CPT-15.11 AC1: Grossiste exemple's carton moved onto "Beurre doux" is read there with its
/// prices, its entry names the person at the station, and Activité says the offer, "Beurre doux
/// 82 %" before and "Beurre doux" after.
#[tokio::test]
async fn cpt_15_11_ac1_the_carton_moved_onto_beurre_doux_is_read_there_with_its_prices_and_activite_says_both_articles()
 {
    use comptoir_example_data::{article_id, offer_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;

    let moved = set.moved(offer_id::BEURRE_GROSSISTE, beurre_doux).await;

    let moved = json_of(moved.expect("the move"));
    assert_eq!(
        (
            &moved["id"],
            &moved["isPreferred"],
            &moved["supplier"]["name"],
            &moved["currentPrice"],
        ),
        (
            &json!(offer_id::BEURRE_GROSSISTE),
            &json!(true),
            &json!("Grossiste exemple"),
            &json!({ "amount": { "numerator": "89", "denominator": "1" }, "date": "2026-10-20" }),
        )
    );
    let offers = set.offers_of(beurre_doux).await;
    let read = &offers["offers"][0];
    assert_eq!(
        (&read["id"], &read["currentPrice"], &moved["unitPrice"]),
        (
            &json!(offer_id::BEURRE_GROSSISTE),
            &moved["currentPrice"],
            &read["unitPrice"]
        )
    );
    let left = set.offers_of(article_id::BEURRE).await;
    let left: Vec<&Value> = left["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .map(|offer| &offer["id"])
        .collect();
    assert_eq!(left, [&json!(offer_id::BEURRE_LAITERIE)]);
    let said = set.said().await;
    assert_eq!(
        moves_support::said_of(&said[0]),
        json!({
            "actor": "person",
            "said": "offer",
            "action": "changed",
            "names": {
                "article": "Beurre doux", "channel": "sans nom", "charge": "sans nom",
                "component": "Beurre doux", "name": "sans nom", "product": "sans nom",
                "recipe": "sans nom", "supplier": "Grossiste exemple",
            },
            "detail": "Article\u{202F}: Beurre doux 82 % devient Beurre doux, Retenue\u{202F}: non devient oui.",
        })
    );
}

/// CPT-15.11 AC6: the move of the carton onto "Beurre doux" previewed says that "Beurre doux"
/// retains it and "Beurre doux 82 %" keeps Laiterie exemple's, and writes nothing.
#[tokio::test]
async fn cpt_15_11_ac6_the_preview_of_the_move_says_beurre_doux_retains_the_carton_and_beurre_doux_82_keeps_laiterie_and_writes_nothing()
 {
    use comptoir_example_data::{article_id, offer_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let entries_before = set.entries().await;

    let previewed = set
        .move_previewed(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await;

    assert_eq!(
        json_of(previewed.expect("the preview")),
        json!({
            "offerId": offer_id::BEURRE_GROSSISTE,
            "articleId": beurre_doux,
            "title": "D\u{E9}placer l'offre de Grossiste exemple",
            "text": "Carton de 10 kg \u{E0} 89,00\u{A0}\u{20AC}. Elle part avec son prix vers l'article que tu choisis.",
            "note": "Un article qui se dose en grammes, comme le conditionnement de l'offre\u{202F}: carton de 10 kg.",
            "changes": [
                {
                    "label": "Beurre doux",
                    "detail": "sans offre jusqu'ici",
                    "value": "la retient, 8,90\u{A0}\u{20AC} / kg",
                },
                {
                    "label": "Beurre doux 82 %",
                    "detail": "garde son offre retenue",
                    "value": "9,40\u{A0}\u{20AC} / kg",
                },
            ],
            "becomesPreferred": true,
            "preferredKeptOfferId": offer_id::BEURRE_LAITERIE,
            "recipesCompleted": [],
        })
    );
    assert_eq!(set.entries().await, entries_before);
    let offers = set.offers_of(article_id::BEURRE).await;
    assert_eq!(offers["offers"].as_array().map(Vec::len), Some(2));
}

/// CPT-15.11: a recipe that holds "Beurre doux" alone has no cost until an offer prices it; the
/// preview of the move of the carton onto it names that recipe, whose cost becomes complete.
#[tokio::test]
async fn cpt_15_11_the_preview_of_a_move_names_the_recipe_of_the_article_that_gains_the_offer_whose_cost_becomes_complete()
 {
    use comptoir_example_data::offer_id;
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let recipe = set
        .recipe_holding("Sabl\u{E9} exemple", &[beurre_doux])
        .await;

    let previewed = set
        .move_previewed(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await;

    let previewed = json_of(previewed.expect("the preview"));
    assert_eq!(
        (&previewed["recipesCompleted"], &previewed["changes"][2]),
        (
            &json!([{ "id": recipe, "name": "Sabl\u{E9} exemple" }]),
            &json!({
                "label": "Sabl\u{E9} exemple",
                "detail": "Beurre doux",
                "value": "a maintenant un co\u{FB}t",
            }),
        )
    );
}

/// CPT-15.11 AC2 and AC6: each move the domain refuses, previewed then sent, is refused with its
/// kind, its whole message in French and the field of the form it is about, the recipe that pins
/// the offer named, and nothing is kept.
#[tokio::test]
async fn cpt_15_11_ac2_a_move_the_domain_refuses_is_refused_previewed_and_sent_with_its_kind_its_message_in_french_and_its_field_and_nothing_is_kept()
 {
    use comptoir_example_data::{article_id, offer_id, recipe_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let egg = set
        .article(json!({ "name": "\u{152}uf exemple", "type": "ingredient", "unit": "piece" }))
        .await;
    let sugar = set
        .article(json!({ "name": "Sucre exemple", "type": "ingredient", "unit": "gram" }))
        .await;
    comptoir_lib::commands::create_variants_inner(
        &set.purchasing.ports().await,
        sugar,
        arguments(json!({ "firstName": "Blanc", "name": "Roux" })),
    )
    .await
    .expect("the variants");
    let unknown = id_of(UNKNOWN);
    let cases = [
        (
            (offer_id::BEURRE_GROSSISTE, article_id::BEURRE, None),
            json!({
                "kind": "same_article",
                "message": "L'offre est d\u{E9}j\u{E0} sur cet article\u{202F}: choisis-en un autre.",
                "data": { "field": "articleId" },
            }),
        ),
        (
            (offer_id::BEURRE_LAITERIE, beurre_doux, None),
            json!({
                "kind": "preferred_offer_with_others",
                "message": "L'offre retenue ne peut pas \u{EA}tre d\u{E9}plac\u{E9}e tant que son article ou sa variante a d'autres offres\u{202F}: retiens-en d'abord une autre.",
                "data": { "field": "isPreferred" },
            }),
        ),
        (
            (offer_id::BEURRE_GROSSISTE, egg, None),
            json!({
                "kind": "pack_does_not_convert",
                "message": "Le conditionnement de l'offre ne se convertit pas dans l'unit\u{E9} de cet article\u{202F}: il lui manque le poids d'une pi\u{E8}ce.",
                "data": {
                    "field": "articleId",
                    "offerId": offer_id::BEURRE_GROSSISTE,
                    "from": "mass",
                    "to": "piece",
                },
            }),
        ),
        (
            (offer_id::BEURRE_GROSSISTE, sugar, None),
            json!({
                "kind": "invalid_input",
                "message": "L'article a des variantes\u{202F}: choisis-en une.",
                "data": { "field": "variantId" },
            }),
        ),
        (
            (offer_id::BEURRE_GROSSISTE, sugar, Some(unknown)),
            json!({
                "kind": "unknown_variant",
                "message": "Cette variante n'est pas une variante de l'article.",
            }),
        ),
        (
            (offer_id::BEURRE_GROSSISTE, unknown, None),
            json!({
                "kind": "unknown_article",
                "message": format!("Aucun article n'a l'identifiant {UNKNOWN}."),
            }),
        ),
        (
            (unknown, beurre_doux, None),
            json!({
                "kind": "unknown_offer",
                "message": format!("Aucune offre n'a l'identifiant {UNKNOWN}."),
            }),
        ),
    ];
    let entries_before = set.entries().await;

    for ((offer, article, variant), refusal) in cases {
        let previewed = set.move_previewed_to(offer, article, variant).await;
        let sent = set.moved_to(offer, article, variant).await;
        assert_eq!(
            (
                json_of(previewed.expect_err("refused")),
                json_of(sent.expect_err("refused"))
            ),
            (refusal.clone(), refusal),
        );
    }
    tart_pinned_on_the_carton(&set).await;
    let entries_pinned = set.entries().await;
    let pinned = json!({
        "kind": "offer_pinned",
        "message": "Cette offre ne peut pas \u{EA}tre d\u{E9}plac\u{E9}e tant qu'une recette est calcul\u{E9}e \u{E0} son prix\u{202F}: la recette \u{AB}\u{202F}Tartelette citron meringu\u{E9}e\u{202F}\u{BB}.",
        "data": {
            "uses": [{
                "kind": "recipe",
                "id": recipe_id::TARTELETTE,
                "name": "Tartelette citron meringu\u{E9}e",
            }],
            "usesShown": "la recette \u{AB}\u{202F}Tartelette citron meringu\u{E9}e\u{202F}\u{BB}",
        },
    });
    let previewed = set
        .move_previewed(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await;
    let sent = set.moved(offer_id::BEURRE_GROSSISTE, beurre_doux).await;
    assert_eq!(
        (
            json_of(previewed.expect_err("refused")),
            json_of(sent.expect_err("refused"))
        ),
        (pinned.clone(), pinned),
    );

    assert_eq!(entries_before + 1, entries_pinned);
    assert_eq!(set.entries().await, entries_pinned);
    let offers = set.offers_of(beurre_doux).await;
    assert_eq!(offers["offers"], json!([]));
}

/// CPT-15.11: the carton moved onto the variant of an article dosed in pieces whose variant has its
/// own weight of a piece is priced as that variant converts, by the piece; and a recipe holding the
/// article, without a price until then, is named among those it completes.
#[tokio::test]
async fn cpt_15_11_the_preview_of_a_move_onto_a_variant_prices_the_offer_as_its_variant_converts() {
    use comptoir_example_data::offer_id;
    let set = moves_support::MovesOnSqlite::new().await;
    let egg = set
        .article(json!({ "name": "\u{152}uf exemple", "type": "ingredient", "unit": "piece" }))
        .await;
    let page = comptoir_lib::commands::create_variants_inner(
        &set.purchasing.ports().await,
        egg,
        arguments(json!({
            "firstName": "Calibre M",
            "name": "Calibre L",
            "pieceWeight": { "value": "60", "unit": "gram" },
        })),
    )
    .await
    .expect("the variants");
    let page = json_of(page);
    let large = page["variants"]
        .as_array()
        .expect("the variants")
        .iter()
        .find(|variant| variant["name"] == "Calibre L")
        .map(|variant| id_of(variant["id"].as_str().expect("an id")))
        .expect("Calibre L");
    let recipe = set.recipe_holding("Flan exemple", &[]).await;
    comptoir_lib::commands::add_component_inner(
        &set.recipes.ports(),
        recipe,
        arguments(json!({ "articleId": egg, "quantity": { "value": "2", "unit": "piece" } })),
    )
    .await
    .expect("the component");

    let previewed = set
        .move_previewed_to(offer_id::BEURRE_GROSSISTE, egg, Some(large))
        .await;

    let previewed = json_of(previewed.expect("the preview"));
    assert_eq!(
        (&previewed["changes"][0], &previewed["recipesCompleted"]),
        (
            &json!({
                "label": "\u{152}uf exemple",
                "detail": "sans offre jusqu'ici",
                "value": "la retient, 0,53\u{A0}\u{20AC} / pi\u{E8}ce",
            }),
            &json!([{ "id": recipe, "name": "Flan exemple" }]),
        )
    );
}

/// CPT-15.11: an offer without a price, of an article dosed in kilograms, previewed onto "Beurre
/// doux 82 %": the text does not say it goes with its price, and the note under the article chosen
/// says how an article is dosed by its pack, in grams for a pack weighed, not by the article left.
#[tokio::test]
async fn cpt_15_11_the_preview_of_a_move_of_an_offer_without_a_price_says_it_goes_without_one() {
    use comptoir_example_data::article_id;
    let set = moves_support::MovesOnSqlite::new().await;
    let block = set
        .article(
            json!({ "name": "Beurre en bloc exemple", "type": "ingredient", "unit": "kilogram" }),
        )
        .await;
    let motte = set.motte_of(block).await;

    let previewed = set.move_previewed(motte, article_id::BEURRE).await;

    let previewed = json_of(previewed.expect("the preview"));
    assert_eq!(
        (&previewed["text"], &previewed["note"]),
        (
            &json!("Motte de 5 kg, sans prix. Elle part vers l'article que tu choisis."),
            &json!(
                "Un article qui se dose en grammes, comme le conditionnement de l'offre\u{202F}: motte de 5 kg."
            ),
        )
    );
}

/// The plaque of the wholesaler with a price typed in "Nouvelle offre": its amount and its day as
/// the person typed them.
fn plaque_at(amount: &str, date: &str) -> Value {
    with(
        plaque(),
        json!({ "price": { "amount": amount, "date": date } }),
    )
}

/// The kind of a refusal, the field it is about and why.
fn kind_field_and_reason(refused: &Result<Value, Value>) -> (Value, Value, Value) {
    let refusal = refused.as_ref().expect_err("refused");
    (
        refusal["kind"].clone(),
        refusal["data"]["field"].clone(),
        refusal["data"]["reason"].clone(),
    )
}

#[tokio::test]
async fn acceptance_0_2_0_adds_an_offer_with_its_first_price_in_one_write_named_by_the_offer_and_answers_it_priced()
 {
    let station = with_an_article_and_suppliers().await;
    let before = station.entries().len();

    let addition = added(&station, ARTICLE, plaque_at("9,40", "2 mars 2026"))
        .await
        .expect("the offer and its price");
    let shown = shown(&station, ARTICLE).await;

    assert_eq!(addition["id"], json!(FIRST_OFFER));
    assert_eq!(addition["isPreferred"], json!(true));
    assert_eq!(addition["currentPrice"]["date"], json!("2026-03-02"));
    assert_eq!(
        addition["currentPrice"]["amount"],
        json!({ "numerator": "47", "denominator": "5" })
    );
    assert_eq!(shown["offers"][0]["pack"], json!("plaque de 1 kg"));
    assert_eq!(shown["offers"][0]["currentPrice"], json!("9,40\u{a0}€"));
    let entries: Vec<_> = station.entries().into_iter().skip(before).collect();
    let kinds: Vec<(String, String)> = entries
        .iter()
        .map(|recorded| {
            (
                recorded.entry.object_kind().to_string(),
                recorded.entry.object_id().to_string(),
            )
        })
        .collect();
    assert_eq!(kinds.len(), 2);
    assert_eq!(kinds[0], ("offer".to_string(), FIRST_OFFER.to_string()));
    assert_eq!(kinds[1].0, "purchase-price");
    // One write, named by the entry of the offer: Activité tells it as the offer added.
    let write = entries[0].entry.write();
    assert_eq!(
        write.map(|id| id.to_string()),
        Some(entries[0].entry.id().to_string())
    );
    assert!(
        entries
            .iter()
            .all(|recorded| recorded.entry.write() == write)
    );
}

#[tokio::test]
async fn acceptance_0_2_0_an_offer_without_a_price_typed_is_added_alone_as_before() {
    let station = with_an_article_and_suppliers().await;
    let before = station.entries().len();

    let addition = added(&station, ARTICLE, plaque()).await.expect("the offer");

    assert_eq!(addition["currentPrice"], Value::Null);
    assert_eq!(station.entries().len(), before + 1);
}

#[tokio::test]
async fn acceptance_0_2_0_a_price_refused_with_its_offer_is_said_on_its_field_and_keeps_neither() {
    let station = with_an_article_and_suppliers().await;
    let before = station.entries().len();

    let below_zero = added(&station, ARTICLE, plaque_at("-1", "2 mars 2026")).await;
    let unread = added(&station, ARTICLE, plaque_at("abc", "2 mars 2026")).await;
    let after_tomorrow = added(&station, ARTICLE, plaque_at("9,40", "4 mars 2026")).await;
    let no_day = added(&station, ARTICLE, plaque_at("9,40", "demain")).await;
    let empty_day = added(&station, ARTICLE, plaque_at("9,40", "")).await;

    let invalid = json!("invalid_input");
    assert_eq!(
        (
            kind_field_and_reason(&below_zero).0,
            kind_field_and_reason(&below_zero).1
        ),
        (invalid.clone(), json!("amount"))
    );
    assert_eq!(kind_field_and_reason(&unread).1, json!("amount"));
    assert_eq!(kind_field_and_reason(&after_tomorrow).1, json!("date"));
    assert_eq!(kind_field_and_reason(&no_day).1, json!("date"));
    assert_eq!(
        kind_field_and_reason(&empty_day),
        (invalid, json!("date"), json!("empty"))
    );
    assert_eq!(listed(&station, ARTICLE).await, Ok(json!({ "offers": [] })));
    assert_eq!(station.entries().len(), before);
}

#[tokio::test]
async fn acceptance_0_2_0_the_offers_of_an_article_say_today_as_the_day_of_a_price_holds_it() {
    let station = with_an_article_and_suppliers().await;

    let shown = shown(&station, ARTICLE).await;

    assert_eq!(shown["todayShown"], json!("2 mars 2026"));
}

/// The example flour with two variants, "Blanche" then "Bise": the identifiers of both.
async fn with_two_variants(station: &InMemory) -> (Value, Value) {
    let article = comptoir_lib::commands::create_variants_inner(
        &station.ports(),
        id_of(ARTICLE),
        arguments(json!({ "firstName": "Blanche", "name": "Bise" })),
    )
    .await
    .map(json_of)
    .expect("the variants");
    (
        article["variants"][0]["id"].clone(),
        article["variants"][1]["id"].clone(),
    )
}

#[tokio::test]
async fn acceptance_0_2_0_an_offer_added_with_its_price_to_a_variant_lands_in_it_retained_and_priced()
 {
    let station = with_an_article_and_suppliers().await;
    let (_, bise) = with_two_variants(&station).await;

    let addition = added(
        &station,
        ARTICLE,
        with(
            plaque_at("9,40", "2 mars 2026"),
            json!({ "variantId": bise }),
        ),
    )
    .await
    .expect("the offer and its price");
    let shown = shown(&station, ARTICLE).await;

    assert_eq!(addition["variantId"], bise);
    // The first offer of its variant: the variant retains it.
    assert_eq!(addition["isPreferredInVariant"], json!(true));
    assert_eq!(addition["currentPrice"]["date"], json!("2026-03-02"));
    assert_eq!(
        addition["currentPrice"]["amount"],
        json!({ "numerator": "47", "denominator": "5" })
    );
    let offer = offer_in(&shown, addition["id"].as_str().expect("its identifier"));
    assert_eq!(offer["variantId"], bise);
    assert_eq!(offer["currentPrice"], json!("9,40\u{a0}€"));
}

#[tokio::test]
async fn acceptance_0_2_0_an_offer_refused_in_the_write_with_a_valid_price_keeps_neither() {
    let station = with_an_article_and_suppliers().await;
    with_two_variants(&station).await;
    let before = station.entries().len();

    let no_variant = added(&station, ARTICLE, plaque_at("9,40", "2 mars 2026")).await;
    let unknown_supplier = added(
        &station,
        ARTICLE,
        with(
            plaque_at("9,40", "2 mars 2026"),
            json!({ "supplierId": UNKNOWN }),
        ),
    )
    .await;

    let refusal = no_variant.expect_err("refused");
    assert_eq!(refusal["kind"], json!("invalid_input"));
    assert_eq!(refusal["data"]["field"], json!("variantId"));
    assert_eq!(unknown_supplier, Err(unknown("supplier")));
    assert_eq!(listed(&station, ARTICLE).await, Ok(json!({ "offers": [] })));
    assert_eq!(station.entries().len(), before);
}
