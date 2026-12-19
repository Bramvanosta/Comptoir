//! The operations of the purchase prices and of the unit price of an article, on Purchasing in
//! memory: each case of the route tests of the TypeScript of the purchase prices and of the unit
//! price (removed in CPT-06.20) that is not about HTTP, kept, its body the arguments of the
//! command, its answer the command's, and its refusal the typed error with the route's code as its
//! kind, compared as JSON. Today is 2 March 2026 at the example venue, one hour ahead of UTC,
//! unless a test moves the time at the station.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::contract::time;
use comptoir_journal::{ActorKind, ChangeAction, FieldChange};
use comptoir_lib::commands::{
    add_offer_inner, add_purchase_price_inner, change_offer_inner, choose_preferred_offer_inner,
    correct_purchase_price_inner, create_article_inner, create_supplier_inner, delete_offer_inner,
    list_offers_of_article_inner, list_purchase_prices_of_offer_inner,
    list_shown_purchase_prices_of_offer_inner, read_unit_price_of_article_inner,
    remove_purchase_price_inner,
};
use comptoir_lib::contract::{ErrorDto, PurchasePriceAddition, PurchasePriceCorrection};
use serde_json::{Value, json};
use support::{InMemory, Write, arguments, id_of, json_of, unreadable};

const ARTICLE: &str = "00000000-0000-4000-8000-000000000001";
const WHOLESALER: &str = "00000000-0000-4000-8000-000000000002";
const OFFER: &str = "00000000-0000-4000-8000-000000000003";
const OTHER_OFFER: &str = "00000000-0000-4000-8000-000000000004";
const FIRST_PRICE: &str = "00000000-0000-4000-8000-000000000005";
const SECOND_PRICE: &str = "00000000-0000-4000-8000-000000000006";
const THIRD_PRICE: &str = "00000000-0000-4000-8000-000000000007";
const UNKNOWN: &str = "00000000-0000-4000-8000-0000000000b9";
/// Today at the example venue, which the list of the prices of an offer answers.
const TODAY: &str = "2026-03-02";
/// What the journal holds once the offers are arranged: the article, the supplier, two offers.
const ENTRIES_OF_WHAT_IS_ARRANGED: usize = 4;

fn quantity(value: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": unit })
}

fn euros(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn eighty_nine_euros() -> Value {
    euros("89", "1")
}

/// 84,50 €: an amount whose denominator is not one, so that its two parts are told apart.
fn eighty_four_fifty() -> Value {
    euros("169", "2")
}

/// A quantity of a whole number of a unit, as a person types it.
fn typed_quantity(value: &str, unit: &str) -> Value {
    json!({ "value": value, "unit": unit })
}

/// A price of 89 € of 12 November 2025, as a person types it.
fn of_november() -> Value {
    json!({ "date": "2025-11-12", "amount": "89" })
}

/// A price of 84,50 € of 2 October 2025, as a person types it.
fn of_october() -> Value {
    json!({ "date": "2025-10-02", "amount": "84,50" })
}

/// A price of 89 € of 25 December 2024, as a person types it.
fn of_december_2024() -> Value {
    json!({ "date": "2024-12-25", "amount": "89" })
}

/// An amount the cases type, as the core holds it.
fn held(typed: &str) -> Value {
    match typed {
        "0" => euros("0", "1"),
        "5" => euros("5", "1"),
        "84,50" => eighty_four_fifty(),
        "89" => eighty_nine_euros(),
        "500,50" => euros("1001", "2"),
        other => panic!("no amount held for {other}"),
    }
}

/// A dated price the cases type, its amount as the core holds it.
fn as_held(dated: Value) -> Value {
    let amount = held(dated["amount"].as_str().expect("an amount typed"));
    with(dated, json!({ "amount": amount }))
}

/// A body with these fields besides, or in place of its own.
fn with(body: Value, fields: Value) -> Value {
    let mut body = body;
    if let (Some(body), Some(fields)) = (body.as_object_mut(), fields.as_object()) {
        body.extend(fields.clone());
    }
    body
}

/// A price as it is answered: its identifier, its offer, its date and its amount.
fn price(id: &str, offer: &str, dated: Value) -> Value {
    with(json!({ "id": id, "offerId": offer }), as_held(dated))
}

/// Purchasing in memory that keeps the example flour, dosed in grams, and the example wholesaler:
/// the next objects get the identifiers 3, 4, 5.
async fn with_an_article() -> InMemory {
    let station = InMemory::new();
    let ports = station.ports();
    let flour = json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" });
    create_article_inner(&ports, arguments(flour))
        .await
        .expect("the flour");
    create_supplier_inner(&ports, arguments(json!({ "name": "Grossiste exemple" })))
        .await
        .expect("the supplier");
    station
}

/// Purchasing in memory that keeps the example flour with two offers from the example wholesaler,
/// the first the preferred one, without a price: the prices added get the identifiers 5, 6, 7.
async fn with_offers() -> InMemory {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("1", "kilogram") }),
    )
    .await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("1", "kilogram"), "packName": "sac" }),
    )
    .await;
    station
}

async fn offer_added(station: &InMemory, body: Value) {
    add_offer_inner(&station.ports(), id_of(ARTICLE), arguments(body))
        .await
        .expect("the offer");
}

/// An answer, or its error, as they travel.
fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

async fn added(station: &InMemory, offer: &str, body: Value) -> Result<Value, Value> {
    let addition: PurchasePriceAddition = arguments(body);
    as_json(add_purchase_price_inner(&station.ports(), id_of(offer), addition).await)
}

async fn listed(station: &InMemory, offer: &str) -> Result<Value, Value> {
    as_json(list_purchase_prices_of_offer_inner(&station.ports(), id_of(offer)).await)
}

async fn corrected(station: &InMemory, id: &str, body: Value) -> Result<Value, Value> {
    let correction: PurchasePriceCorrection = arguments(body);
    as_json(correct_purchase_price_inner(&station.ports(), id_of(id), correction).await)
}

async fn removed(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(remove_purchase_price_inner(&station.ports(), id_of(id)).await)
}

async fn offers(station: &InMemory) -> Value {
    as_json(list_offers_of_article_inner(&station.ports(), id_of(ARTICLE)).await)
        .expect("the offers")
}

async fn unit_price(station: &InMemory, article: &str) -> Result<Value, Value> {
    as_json(read_unit_price_of_article_inner(&station.ports(), id_of(article)).await)
}

fn invalid(field: &str, message: &str) -> Value {
    json!({ "kind": "invalid_input", "message": message, "data": { "field": field } })
}

/// The refusal of a text a person typed, about `field`, and why.
fn refused_as(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

fn no_prices(today: &str) -> Value {
    json!({ "prices": [], "currentPriceId": null, "today": today })
}

#[test]
fn refuses_before_any_operation_an_addition_of_a_price_the_types_of_the_bindings_refuse() {
    for (what, body) in [
        (
            "a property the route does not know",
            with(of_november(), json!({ "offerId": OFFER })),
        ),
        ("no date", json!({ "amount": "89" })),
        (
            "a date that is a number",
            with(of_november(), json!({ "date": 20_251_112 })),
        ),
        ("no amount", json!({ "date": "2025-11-12" })),
        (
            "an amount written as a number",
            with(of_november(), json!({ "amount": 89 })),
        ),
        (
            "an amount given as a ratio, not as typed",
            with(
                of_november(),
                json!({ "amount": { "numerator": "89", "denominator": "1" } }),
            ),
        ),
    ] {
        assert!(unreadable::<PurchasePriceAddition>(body), "{what}");
    }
    assert!(!unreadable::<PurchasePriceAddition>(of_november()));
}

#[tokio::test]
async fn cpt_23_6_ac1_adds_a_price_typed_9_40_or_9_point_40_as_9_40_euros_and_refuses_on_its_amount_one_typed_1_point_234_as_ambiguous_one_below_zero_and_one_empty()
 {
    let station = with_offers().await;
    let typed = |date: &str, amount: &str| json!({ "date": date, "amount": amount });

    let with_a_comma = added(&station, OFFER, typed("2025-11-12", "9,40")).await;
    let with_a_point = added(&station, OFFER, typed("2025-10-02", " 9.40 ")).await;
    let ambiguous = added(&station, OFFER, typed("2025-09-01", "1.234")).await;
    let below_zero = added(&station, OFFER, typed("2025-09-01", "-9,40")).await;
    let empty = added(&station, OFFER, typed("2025-09-01", "")).await;

    let nine_forty = json!({ "numerator": "47", "denominator": "5" });
    assert_eq!(with_a_comma.expect("the price")["amount"], nine_forty);
    assert_eq!(with_a_point.expect("the price")["amount"], nine_forty);
    assert_eq!(
        ambiguous,
        Err(refused_as(
            "amount",
            "ambiguous",
            "\"1.234\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250."
        ))
    );
    assert_eq!(
        below_zero,
        Err(refused_as(
            "amount",
            "below_zero",
            "The amount of a purchase price is zero or more, such as 89,00 €."
        ))
    );
    assert_eq!(
        empty,
        Err(refused_as(
            "amount",
            "empty",
            "\"\" is not an amount: expected one such as 9,40 or 1 250,5."
        ))
    );
    let written: Vec<Value> = shown(&station, OFFER).await["prices"]
        .as_array()
        .expect("the prices")
        .iter()
        .map(|price| price["amount"].clone())
        .collect();
    assert_eq!(written, [json!("9,40\u{a0}€"), json!("9,40\u{a0}€")]);
    assert_eq!(station.entries().len(), ENTRIES_OF_WHAT_IS_ARRANGED + 2);
}

#[tokio::test]
async fn cpt_23_6_refuses_a_day_left_empty_as_empty_on_the_date() {
    let station = with_offers().await;

    let addition = added(&station, OFFER, json!({ "date": "", "amount": "9,40" })).await;

    assert_eq!(
        addition,
        Err(refused_as(
            "date",
            "empty",
            "A day is written as French writes it, such as 30 nov. 2026, 30 novembre 2026, 30/11/2026 or 30/11, or as the year, the month and the day, such as 2026-11-30."
        ))
    );
}

#[tokio::test]
async fn answers_the_addition_of_a_price_the_domain_refuses_as_an_invalid_input_with_the_field_it_is_about_and_keeps_nothing()
 {
    for (what, body, field, message) in [
        (
            "a date before 2000",
            with(of_november(), json!({ "date": "1999-12-31" })),
            "date",
            "The date of a purchase price is 2000-01-01 or later.",
        ),
        (
            "a date later than the day after today",
            with(of_november(), json!({ "date": "2026-03-04" })),
            "date",
            "The date of a purchase price is 2026-03-03 at the latest: a price is entered once it applies.",
        ),
    ] {
        let station = with_offers().await;

        let addition = added(&station, OFFER, body).await;

        assert_eq!(addition, Err(invalid(field, message)), "{what}");
        assert_eq!(
            listed(&station, OFFER).await,
            Ok(no_prices(TODAY)),
            "{what}"
        );
        assert_eq!(
            station.entries().len(),
            ENTRIES_OF_WHAT_IS_ARRANGED,
            "{what}"
        );
    }
}

/// CPT-25.12 AC1: each form of a day typed in French saves the price on the day meant, which its
/// point on the curve shows; without a year, this year at the venue (2026).
#[tokio::test]
async fn cpt_25_12_ac1_a_day_typed_in_french_saves_the_price_on_the_day_meant() {
    for (typed, meant, day) in [
        ("12 nov. 2025", "2025-11-12", "12 nov. 2025"),
        ("12 novembre 2025", "2025-11-12", "12 nov. 2025"),
        ("12/11/2025", "2025-11-12", "12 nov. 2025"),
        ("1/3", "2026-03-01", "1 mars 2026"),
        ("1er mars", "2026-03-01", "1 mars 2026"),
        ("3 mars", "2026-03-03", "3 mars 2026"),
        ("2025-11-12", "2025-11-12", "12 nov. 2025"),
    ] {
        let station = with_offers().await;

        let price = added(&station, OFFER, json!({ "date": typed, "amount": "9,40" }))
            .await
            .unwrap_or_else(|refusal| panic!("{typed}: {refusal}"));

        assert_eq!(price["date"], json!(meant), "{typed}");
        let shown = as_json(
            list_shown_purchase_prices_of_offer_inner(
                &station.ports(),
                &station.journal(),
                id_of(OFFER),
            )
            .await,
        )
        .expect("the prices shown");
        assert_eq!(shown["prices"][0]["day"], json!(day), "{typed}");
        assert_eq!(shown["todayShown"], json!("2 mars 2026"), "{typed}");
    }
}

/// CPT-25.12 AC2: a text no day is read from is refused on the field of the day, as a text that
/// is not a day, and nothing is written.
#[tokio::test]
async fn cpt_25_12_ac2_a_text_no_day_is_read_from_is_refused_on_the_day_and_nothing_is_written() {
    for typed in [
        "31 nov.",
        "demain",
        "2026-02-30",
        "2025-11-12T00:00:00Z",
        "12/11/25",
    ] {
        let station = with_offers().await;

        let addition = added(&station, OFFER, json!({ "date": typed, "amount": "9,40" })).await;

        assert_eq!(
            addition,
            Err(refused_as(
                "date",
                "not_a_day",
                "A day is written as French writes it, such as 30 nov. 2026, 30 novembre 2026, 30/11/2026 or 30/11, or as the year, the month and the day, such as 2026-11-30."
            )),
            "{typed}"
        );
        assert_eq!(
            listed(&station, OFFER).await,
            Ok(no_prices(TODAY)),
            "{typed}"
        );
        assert_eq!(
            station.entries().len(),
            ENTRIES_OF_WHAT_IS_ARRANGED,
            "{typed}"
        );
    }
}

#[tokio::test]
async fn takes_a_price_dated_the_day_after_today_and_a_price_of_zero() {
    let station = with_offers().await;
    let of_tomorrow = added(
        &station,
        OFFER,
        json!({ "date": "2026-03-03", "amount": "0" }),
    )
    .await;

    assert_eq!(
        of_tomorrow,
        Ok(price(
            FIRST_PRICE,
            OFFER,
            json!({ "date": "2026-03-03", "amount": "0" })
        ))
    );
}

#[tokio::test]
async fn reads_today_at_the_venue_at_midnight_in_paris_still_2_march_in_utc_it_takes_a_price_dated_4_march()
 {
    let station = with_offers().await;
    station.station_time.set(time("2026-03-02T23:00:00Z"));

    let of_the_day_after = added(
        &station,
        OFFER,
        with(of_november(), json!({ "date": "2026-03-04" })),
    )
    .await;

    assert_eq!(
        of_the_day_after.expect("the price")["date"],
        json!("2026-03-04")
    );
}

#[test]
fn refuses_before_any_operation_a_correction_the_types_of_the_bindings_refuse() {
    for (what, body) in [
        (
            "the date, which does not change",
            json!({ "date": "2025-10-02", "amount": "84,50" }),
        ),
        (
            "the offer, which does not change",
            json!({ "amount": "84,50", "offerId": OTHER_OFFER }),
        ),
        (
            "an amount given as a ratio, not as typed",
            json!({ "amount": eighty_four_fifty() }),
        ),
        ("no amount", json!({})),
        ("an amount written as a number", json!({ "amount": 84.5 })),
    ] {
        assert!(unreadable::<PurchasePriceCorrection>(body), "{what}");
    }
}

#[tokio::test]
async fn corrects_a_price_to_zero_the_price_of_a_free_sample_and_the_journal_holds_the_value_before_and_after()
 {
    let station = with_offers().await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");
    let nothing = euros("0", "1");

    let correction = corrected(&station, FIRST_PRICE, json!({ "amount": "0" })).await;

    assert_eq!(
        correction,
        Ok(price(
            FIRST_PRICE,
            OFFER,
            json!({ "date": "2025-11-12", "amount": "0" })
        ))
    );
    let list = listed(&station, OFFER).await.expect("the prices");
    assert_eq!(list["prices"][0]["amount"], nothing);
    assert_eq!(
        station.writes().last().map(|write| &write.fields),
        Some(&vec![FieldChange::changed(
            "amount",
            eighty_nine_euros(),
            nothing
        )])
    );
}

#[tokio::test]
async fn cpt_23_6_ac1_refuses_the_correction_of_a_price_to_an_amount_below_zero_ambiguous_or_empty_on_its_amount()
 {
    let station = with_offers().await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");

    let below_zero = corrected(&station, FIRST_PRICE, json!({ "amount": "-89" })).await;
    let ambiguous = corrected(&station, FIRST_PRICE, json!({ "amount": "1.234" })).await;
    let empty = corrected(&station, FIRST_PRICE, json!({ "amount": " " })).await;

    assert_eq!(
        below_zero,
        Err(refused_as(
            "amount",
            "below_zero",
            "The amount of a purchase price is zero or more, such as 89,00 €."
        ))
    );
    assert_eq!(
        ambiguous,
        Err(refused_as(
            "amount",
            "ambiguous",
            "\"1.234\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250."
        ))
    );
    assert_eq!(
        empty,
        Err(refused_as(
            "amount",
            "empty",
            "\"\" is not an amount: expected one such as 9,40 or 1 250,5."
        ))
    );
    assert_eq!(station.entries().len(), ENTRIES_OF_WHAT_IS_ARRANGED + 1);
}

#[tokio::test]
async fn cpt_06_4_ac1_adds_to_an_offer_with_a_price_of_12_november_one_of_2_october_both_listed_the_latest_first_the_current_still_of_12_november_each_creation_journaled_by_the_person_at_the_station()
 {
    let station = with_offers().await;

    let november = added(&station, OFFER, of_november()).await;
    let october = added(&station, OFFER, of_october()).await;
    let list = listed(&station, OFFER).await;

    let of_november = price(FIRST_PRICE, OFFER, of_november());
    let of_october = price(SECOND_PRICE, OFFER, of_october());
    assert_eq!(november, Ok(of_november.clone()));
    assert_eq!(october, Ok(of_october.clone()));
    assert_eq!(
        list,
        Ok(json!({
            "prices": [of_november, of_october], "currentPriceId": FIRST_PRICE, "today": TODAY,
        }))
    );
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "purchase-price".to_string(),
            object_id: SECOND_PRICE.to_string(),
            action: ChangeAction::Created,
            fields: vec![
                FieldChange::created("offerId", json!(OFFER)),
                FieldChange::created("date", json!("2025-10-02")),
                FieldChange::created("amount", eighty_four_fifty()),
            ],
        })
    );
}

#[tokio::test]
async fn cpt_06_4_ac1_lists_the_prices_from_the_latest_to_the_earliest_the_first_of_them_the_current_price()
 {
    for (what, prices, from_the_latest) in [
        (
            "the later price is added last",
            vec![of_october(), of_november()],
            vec![
                price(SECOND_PRICE, OFFER, of_november()),
                price(FIRST_PRICE, OFFER, of_october()),
            ],
        ),
        (
            "the dates are added in an order that is neither theirs nor its reverse",
            vec![of_october(), of_november(), of_december_2024()],
            vec![
                price(SECOND_PRICE, OFFER, of_november()),
                price(FIRST_PRICE, OFFER, of_october()),
                price(THIRD_PRICE, OFFER, of_december_2024()),
            ],
        ),
    ] {
        let station = with_offers().await;
        for body in prices {
            added(&station, OFFER, body).await.expect("the price");
        }

        assert_eq!(
            listed(&station, OFFER).await,
            Ok(json!({
                "prices": from_the_latest, "currentPriceId": SECOND_PRICE, "today": TODAY,
            })),
            "{what}"
        );
    }
}

#[tokio::test]
async fn cpt_06_4_ac1_answers_the_offers_of_an_article_each_with_its_current_price_the_latest_added_neither_first_nor_last_and_null_for_an_offer_without_a_price()
 {
    let station = with_offers().await;
    for body in [of_october(), of_november(), of_december_2024()] {
        added(&station, OFFER, body).await.expect("the price");
    }

    let list = offers(&station).await;
    let changed = as_json(
        change_offer_inner(
            &station.ports(),
            id_of(OFFER),
            arguments(json!({ "packName": "plaque" })),
        )
        .await,
    );

    let with_its_price = json!({
        "id": OFFER,
        "supplier": { "id": WHOLESALER, "name": "Grossiste exemple" },
        "packSize": quantity("1", "kilogram"),
        "packName": null,
        "isPreferred": true,
        "variantId": null,
        "isPreferredInVariant": false,
        "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
        "currentPrice": as_held(of_november()),
    });
    assert_eq!(
        list,
        json!({ "offers": [
            with(with_its_price.clone(), json!({ "unitPrice": {
                "outcome": "priced",
                "amount": eighty_nine_euros(),
                "per": quantity("1", "kilogram"),
                "offerId": OFFER,
                "priceDate": "2025-11-12",
            } })),
            with(with_its_price.clone(), json!({
                "id": OTHER_OFFER,
                "packName": "sac",
                "isPreferred": false,
                "variantId": null,
                "isPreferredInVariant": false,
                "details": { "brand": null, "range": null, "label": null, "link": null, "note": null },
                "currentPrice": null,
                "unitPrice": { "outcome": "not_priced", "reason": "no_price" },
            })),
        ] })
    );
    assert_eq!(
        changed,
        Ok(with(with_its_price, json!({ "packName": "plaque" })))
    );
}

#[tokio::test]
async fn q_908_answers_a_price_dated_tomorrow_among_the_prices_of_its_offer_first_but_not_as_the_current_price_until_midnight_at_the_venue_when_it_is()
 {
    let station = with_offers().await;
    station.station_time.set(time("2026-03-02T22:59:59.999Z"));
    let of_tomorrow = json!({ "date": "2026-03-03", "amount": "84,50" });
    for body in [of_november(), of_tomorrow.clone(), of_october()] {
        added(&station, OFFER, body).await.expect("the price");
    }
    let prices_from_the_latest = json!([
        price(SECOND_PRICE, OFFER, of_tomorrow.clone()),
        price(FIRST_PRICE, OFFER, of_november()),
        price(THIRD_PRICE, OFFER, of_october()),
    ]);

    let today = (listed(&station, OFFER).await, offers(&station).await);
    station.station_time.set(time("2026-03-02T23:00:00Z"));
    let at_midnight = (listed(&station, OFFER).await, offers(&station).await);

    assert_eq!(
        today.0,
        Ok(json!({
            "prices": prices_from_the_latest, "currentPriceId": FIRST_PRICE, "today": TODAY,
        }))
    );
    assert_eq!(today.1["offers"][0]["currentPrice"], as_held(of_november()));
    assert_eq!(
        at_midnight.0,
        Ok(json!({
            "prices": prices_from_the_latest, "currentPriceId": SECOND_PRICE, "today": "2026-03-03",
        }))
    );
    assert_eq!(
        at_midnight.1["offers"][0]["currentPrice"],
        as_held(of_tomorrow)
    );
    assert_eq!(at_midnight.1["offers"][1]["id"], json!(OTHER_OFFER));
}

#[tokio::test]
async fn cpt_06_17_ac3_the_prices_of_an_offer_carry_as_today_the_day_at_the_station_the_clock_gives()
 {
    let station = with_offers().await;

    // Late on 14 June in UTC, already 15 June at the example venue, one hour ahead.
    station.station_time.set(time("2026-06-14T23:30:00Z"));
    let in_june = listed(&station, OFFER).await;
    station.station_time.set(time("2026-12-31T12:00:00Z"));
    let in_december = listed(&station, OFFER).await;

    assert_eq!(in_june, Ok(no_prices("2026-06-15")));
    assert_eq!(in_december, Ok(no_prices("2026-12-31")));
}

#[tokio::test]
async fn cpt_06_4_ac3_corrects_the_amount_of_a_price_written_in_any_terms_and_answered_in_the_lowest_the_list_follows_the_journal_holds_before_and_after_and_the_same_amount_again_records_nothing()
 {
    let station = with_offers().await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");

    let correction = corrected(
        &station,
        &FIRST_PRICE.to_uppercase(),
        json!({ "amount": "84,500" }),
    )
    .await;
    let again = corrected(&station, FIRST_PRICE, json!({ "amount": "84,5" })).await;

    let corrected_price = price(
        FIRST_PRICE,
        OFFER,
        json!({ "date": "2025-11-12", "amount": "84,50" }),
    );
    assert_eq!(correction, Ok(corrected_price.clone()));
    assert_eq!(again, Ok(corrected_price.clone()));
    assert_eq!(
        listed(&station, OFFER).await,
        Ok(json!({
            "prices": [corrected_price], "currentPriceId": FIRST_PRICE, "today": TODAY,
        }))
    );
    let writes = station.writes();
    assert_eq!(writes.len(), ENTRIES_OF_WHAT_IS_ARRANGED + 2);
    assert_eq!(
        writes
            .last()
            .map(|write| (write.actor, write.action, &write.fields)),
        Some((
            ActorKind::Person,
            ChangeAction::Changed,
            &vec![FieldChange::changed(
                "amount",
                eighty_nine_euros(),
                eighty_four_fifty()
            )]
        ))
    );
}

#[tokio::test]
async fn cpt_06_4_ac3_removes_a_price_the_list_follows_with_the_earlier_price_as_the_current_one_and_the_journal_holds_the_value_every_field_had()
 {
    let station = with_offers().await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");
    added(&station, OFFER, of_october())
        .await
        .expect("the price");

    let removal = removed(&station, FIRST_PRICE).await;

    assert_eq!(removal, Ok(Value::Null));
    assert_eq!(
        listed(&station, OFFER).await,
        Ok(json!({
            "prices": [price(SECOND_PRICE, OFFER, of_october())],
            "currentPriceId": SECOND_PRICE,
            "today": TODAY,
        }))
    );
    let list = offers(&station).await;
    assert_eq!(
        (&list["offers"][0]["id"], &list["offers"][0]["currentPrice"]),
        (&json!(OFFER), &as_held(of_october()))
    );
    assert_eq!(list["offers"][1]["id"], json!(OTHER_OFFER));
    assert_eq!(
        station.writes().last(),
        Some(&Write {
            actor: ActorKind::Person,
            object_kind: "purchase-price".to_string(),
            object_id: FIRST_PRICE.to_string(),
            action: ChangeAction::Deleted,
            fields: vec![
                FieldChange::deleted("offerId", json!(OFFER)),
                FieldChange::deleted("date", json!("2025-11-12")),
                FieldChange::deleted("amount", eighty_nine_euros()),
            ],
        })
    );
}

#[tokio::test]
async fn cpt_06_4_ac3_refuses_with_a_kind_of_its_own_the_date_in_its_message_and_as_data_a_second_price_of_an_offer_for_a_date_that_has_one_and_keeps_the_first()
 {
    let station = with_offers().await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");

    let second = added(
        &station,
        OFFER,
        with(of_november(), json!({ "amount": "84,50" })),
    )
    .await;
    let of_the_other_offer = added(&station, OTHER_OFFER, of_november()).await;

    assert_eq!(
        second,
        Err(json!({
            "kind": "date_already_priced",
            "message": "The offer already has a purchase price dated 2025-11-12: correct that price, or remove it first.",
            "data": { "date": "2025-11-12", "day": "12 nov. 2025" },
        }))
    );
    assert!(of_the_other_offer.is_ok(), "{of_the_other_offer:?}");
    assert_eq!(
        listed(&station, OFFER).await,
        Ok(json!({
            "prices": [price(FIRST_PRICE, OFFER, of_november())],
            "currentPriceId": FIRST_PRICE,
            "today": TODAY,
        }))
    );
}

#[tokio::test]
async fn deletes_an_offer_with_its_prices_each_journaled_from_the_latest_to_the_earliest_before_the_offer_by_the_person_at_the_station()
 {
    let station = with_offers().await;
    // Added in an order that is neither the one of their dates nor its reverse.
    for body in [of_october(), of_november(), of_december_2024()] {
        added(&station, OTHER_OFFER, body).await.expect("the price");
    }

    let deletion = as_json(delete_offer_inner(&station.ports(), id_of(OTHER_OFFER)).await);

    assert_eq!(deletion, Ok(Value::Null));
    assert_eq!(
        listed(&station, OTHER_OFFER)
            .await
            .map_err(|e| e["kind"].clone()),
        Err(json!("unknown_offer"))
    );
    let writes: Vec<_> = station
        .writes()
        .into_iter()
        .rev()
        .take(4)
        .rev()
        .map(|write| {
            (
                write.actor,
                write.object_kind,
                write.object_id,
                write.action,
            )
        })
        .collect();
    let deleted = |kind: &str, id: &str| {
        (
            ActorKind::Person,
            kind.to_string(),
            id.to_string(),
            ChangeAction::Deleted,
        )
    };
    assert_eq!(
        writes,
        [
            deleted("purchase-price", SECOND_PRICE),
            deleted("purchase-price", FIRST_PRICE),
            deleted("purchase-price", THIRD_PRICE),
            deleted("offer", OTHER_OFFER),
        ]
    );
}

#[tokio::test]
async fn answers_the_kind_of_what_is_unknown_the_offer_read_in_upper_case_and_the_purchase_price() {
    let station = with_offers().await;

    let answers = [
        listed(&station, &UNKNOWN.to_uppercase()).await,
        added(&station, UNKNOWN, of_november()).await,
        corrected(&station, UNKNOWN, json!({ "amount": "84,50" })).await,
        removed(&station, UNKNOWN).await,
    ];

    let unknown = |kind: &str, what: &str| {
        Err(json!({ "kind": kind, "message": format!("No {what} has the identifier {UNKNOWN}.") }))
    };
    assert_eq!(
        answers,
        [
            unknown("unknown_offer", "offer"),
            unknown("unknown_offer", "offer"),
            unknown("unknown_purchase_price", "purchase price"),
            unknown("unknown_purchase_price", "purchase price"),
        ]
    );
}

// The unit price of an article (its route tests, removed in CPT-06.20): the offers added to the
// example flour get the identifiers 3, 4, 5.
const SECOND_OFFER: &str = OTHER_OFFER;
const THIRD_OFFER: &str = "00000000-0000-4000-8000-000000000005";

fn priced(offer: &str, amount: Value, date: &str) -> Value {
    json!({
        "outcome": "priced", "amount": amount, "per": quantity("1", "kilogram"),
        "offerId": offer, "priceDate": date,
    })
}

#[tokio::test]
async fn q_908_answers_no_price_for_an_article_whose_preferred_offer_has_only_a_price_dated_tomorrow_and_the_unit_price_of_that_price_from_midnight_at_the_venue()
 {
    let station = with_an_article().await;
    station.station_time.set(time("2026-03-02T22:59:59.999Z"));
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("10", "kilogram") }),
    )
    .await;
    added(
        &station,
        OFFER,
        json!({ "date": "2026-03-03", "amount": "89" }),
    )
    .await
    .expect("the price");

    let today = unit_price(&station, ARTICLE).await;
    station.station_time.set(time("2026-03-02T23:00:00Z"));
    let at_midnight = unit_price(&station, ARTICLE).await;

    assert_eq!(
        today,
        Ok(json!({ "outcome": "not_priced", "reason": "no_price" }))
    );
    assert_eq!(
        at_midnight,
        Ok(priced(OFFER, euros("89", "10"), "2026-03-03"))
    );
}

#[tokio::test]
async fn cpt_06_4_ac2_answers_8_90_euros_per_kg_for_an_article_dosed_in_grams_whose_preferred_offer_is_a_pack_of_10_kg_at_89_euros_with_the_offer_and_the_date_of_its_price()
 {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("10", "kilogram") }),
    )
    .await;
    // The current price is added neither first nor last.
    for (date, amount) in [
        ("2025-10-02", "70"),
        ("2025-11-12", "89"),
        ("2024-12-25", "60"),
    ] {
        added(&station, OFFER, json!({ "date": date, "amount": amount }))
            .await
            .expect("the price");
    }

    assert_eq!(
        unit_price(&station, ARTICLE).await,
        Ok(priced(OFFER, euros("89", "10"), "2025-11-12"))
    );
}

#[tokio::test]
async fn cpt_06_4_ac2_answers_the_unit_price_of_the_preferred_offer_whatever_the_other_offers_cheaper_cost()
 {
    // The offers that are not the preferred one are cheaper, 5,00 € for 1 kg.
    for (place, offers, preferred) in [
        ("the first of two", vec![OFFER, SECOND_OFFER], OFFER),
        (
            "the one in the middle of three",
            vec![OFFER, SECOND_OFFER, THIRD_OFFER],
            SECOND_OFFER,
        ),
    ] {
        let station = with_an_article().await;
        for (index, offer) in offers.iter().enumerate() {
            let size = if *offer == preferred { "10" } else { "1" };
            offer_added(
                &station,
                json!({
                    "supplierId": WHOLESALER,
                    "packSize": typed_quantity(size, "kilogram"),
                    "packName": format!("sac {index}"),
                }),
            )
            .await;
        }
        for offer in &offers {
            let amount = if *offer == preferred { "89" } else { "5" };
            added(
                &station,
                offer,
                json!({ "date": "2025-11-12", "amount": amount }),
            )
            .await
            .expect("the price");
        }
        choose_preferred_offer_inner(
            &station.ports(),
            id_of(ARTICLE),
            arguments(json!({ "offerId": preferred })),
        )
        .await
        .expect("the choice");

        assert_eq!(
            unit_price(&station, ARTICLE).await,
            Ok(priced(preferred, euros("89", "10"), "2025-11-12")),
            "{place}"
        );
    }
}

#[tokio::test]
async fn cpt_06_4_ac4_answers_that_an_article_without_an_offer_has_no_unit_price_because_it_has_no_offer()
 {
    let station = with_an_article().await;

    assert_eq!(
        unit_price(&station, ARTICLE).await,
        Ok(json!({ "outcome": "not_priced", "reason": "no_offer" }))
    );
}

#[tokio::test]
async fn cpt_06_4_ac4_answers_that_an_article_whose_preferred_offer_has_no_price_has_no_unit_price_because_it_has_no_price()
 {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("10", "kilogram") }),
    )
    .await;

    assert_eq!(
        unit_price(&station, ARTICLE).await,
        Ok(json!({ "outcome": "not_priced", "reason": "no_price" }))
    );
}

#[tokio::test]
async fn cpt_06_4_ac4_answers_that_an_article_dosed_in_grams_whose_pack_is_in_pieces_has_no_unit_price_and_the_conversion_that_is_missing()
 {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("30", "piece") }),
    )
    .await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");

    assert_eq!(
        unit_price(&station, ARTICLE).await,
        Ok(json!({
            "outcome": "not_priced",
            "reason": "pack_does_not_convert",
            "missingConversion": { "from": "piece", "to": "mass" },
        }))
    );
}

#[tokio::test]
async fn answers_the_kind_of_an_unknown_article_to_its_unit_price() {
    let station = with_an_article().await;

    assert_eq!(
        unit_price(&station, UNKNOWN).await,
        Err(json!({
            "kind": "unknown_article",
            "message": "No article has the identifier 00000000-0000-4000-8000-0000000000b9.",
        }))
    );
}

/// The prices of the offer as the panel of the prices asks for them.
async fn shown(station: &InMemory, offer: &str) -> Value {
    as_json(
        list_shown_purchase_prices_of_offer_inner(
            &station.ports(),
            &station.journal(),
            id_of(offer),
        )
        .await,
    )
    .expect("the prices")
}

/// A price as the panel shows it, where it stands, written and drawn, its amount in the unit of
/// the figure that of its pack (a pack of 1 kg) and its change given.
fn shown_price(
    id: &str,
    standing: &str,
    written: (&str, &str, &str, &str, &str),
    change: &Value,
    drawn: (i32, i32),
) -> Value {
    let (amount, value, day, day_of_the_year, day_beside) = written;
    json!({
        "id": id,
        "standing": standing,
        "amount": amount,
        "value": value,
        "day": day,
        "dayOfTheYear": day_of_the_year,
        "dayBeside": day_beside,
        "shown": amount,
        "change": change,
        "drawnDay": drawn.0,
        "drawnShown": drawn.1,
        "source": null,
    })
}

#[tokio::test]
async fn cpt_23_5_ac2_answers_each_price_from_the_earliest_with_its_standing_its_amount_and_its_day_written_its_value_in_a_field_and_the_numbers_its_point_is_drawn_with()
 {
    let station = with_offers().await;
    for dated in [
        of_october(),
        of_november(),
        json!({ "date": "2026-03-03", "amount": "500,50" }),
    ] {
        added(&station, OFFER, dated).await.expect("the price");
    }

    let prices = shown(&station, OFFER).await;

    assert_eq!(
        prices["prices"],
        json!([
            shown_price(
                FIRST_PRICE,
                "past",
                (
                    "84,50\u{a0}€",
                    "84,50",
                    "2 oct. 2025",
                    "2 oct.",
                    "2 oct. 2025"
                ),
                &Value::Null,
                (20_363, 845_000),
            ),
            shown_price(
                SECOND_PRICE,
                "current",
                (
                    "89,00\u{a0}€",
                    "89,00",
                    "12 nov. 2025",
                    "12 nov.",
                    "12 nov. 2025"
                ),
                &json!({ "way": "more", "amount": "+4,50\u{a0}€", "percent": "+5,3\u{a0}%" }),
                (20_404, 890_000),
            ),
            shown_price(
                THIRD_PRICE,
                "waiting",
                ("500,50\u{a0}€", "500,50", "3 mars 2026", "3 mars", "3 mars"),
                &json!({ "way": "more", "amount": "+411,50\u{a0}€", "percent": "+462,4\u{a0}%" }),
                (20_515, 5_005_000),
            ),
        ])
    );
    assert_eq!(prices["countShown"], json!("3"));
    assert_eq!(prices["per"], json!("kg"));
    assert_eq!(prices["today"], json!(TODAY));
    assert_eq!(prices["drawnToday"], json!(20_514));
    assert_eq!(prices["todayShown"], json!("2 mars 2026"));
}

/// Recette rc.5, entry 32: each price is said in the unit of the figure, the unit price it gives
/// the article (a plaque of 250 g at 2,23 € is 8,92 € / kg), with its change from the one before
/// it, a fall as a rise, in euros and in percent of the one before.
#[tokio::test]
async fn recette_rc5_entry_32_each_price_is_said_in_the_unit_of_the_figure_with_its_change() {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("250", "gram"), "packName": "plaquette" }),
    )
    .await;
    for dated in [
        json!({ "date": "2025-10-02", "amount": "2,23" }),
        json!({ "date": "2025-11-12", "amount": "2,18" }),
        json!({ "date": "2026-02-02", "amount": "2,18" }),
    ] {
        added(&station, OFFER, dated).await.expect("the price");
    }

    let prices = shown(&station, OFFER).await;

    assert_eq!(prices["per"], json!("kg"));
    let in_the_unit: Vec<(Value, Value, Value)> = prices["prices"]
        .as_array()
        .expect("the prices")
        .iter()
        .map(|price| {
            (
                price["shown"].clone(),
                price["change"].clone(),
                price["drawnShown"].clone(),
            )
        })
        .collect();
    assert_eq!(
        in_the_unit,
        vec![
            (json!("8,92\u{a0}€"), Value::Null, json!(89_200)),
            (
                json!("8,72\u{a0}€"),
                json!({ "way": "less", "amount": "-0,20\u{a0}€", "percent": "-2,2\u{a0}%" }),
                json!(87_200),
            ),
            (
                json!("8,72\u{a0}€"),
                json!({ "way": "same", "amount": "0,00\u{a0}€", "percent": "0,0\u{a0}%" }),
                json!(87_200),
            ),
        ]
    );
    assert_eq!(prices["prices"][0]["amount"], json!("2,23\u{a0}€"));
    assert_eq!(prices["prices"][2]["dayBeside"], json!("2 févr."));
}

/// Recette rc.5, entry 32: a pack that does not convert to the unit of the article leaves the
/// prices in the amounts of the pack, and says no unit.
#[tokio::test]
async fn recette_rc5_entry_32_a_pack_that_does_not_convert_leaves_the_prices_in_the_amounts_of_the_pack()
 {
    let station = with_an_article().await;
    offer_added(
        &station,
        json!({ "supplierId": WHOLESALER, "packSize": typed_quantity("30", "piece") }),
    )
    .await;
    added(&station, OFFER, of_november())
        .await
        .expect("the price");

    let prices = shown(&station, OFFER).await;

    assert_eq!(prices["per"], Value::Null);
    assert_eq!(prices["prices"][0]["shown"], json!("89,00\u{a0}€"));
}

/// Recette rc.5, entry 32: the axis may mark the first and the fifteenth of each month after the
/// first price and up to today, each with its day, its month alone and with its year.
#[tokio::test]
async fn recette_rc5_entry_32_the_marks_of_the_axis_are_the_first_and_the_fifteenth_of_each_month_after_the_first_price()
 {
    let station = with_offers().await;
    added(
        &station,
        OFFER,
        json!({ "date": "2026-01-15", "amount": "89" }),
    )
    .await
    .expect("the price");

    let prices = shown(&station, OFFER).await;

    assert_eq!(
        prices["marks"],
        json!([
            { "drawnDay": 20_485, "day": "1 févr.", "month": "févr.", "monthOfTheYear": "févr. 2026", "isFirstOfAMonth": true, "drawnYear": 2026 },
            { "drawnDay": 20_499, "day": "15 févr.", "month": "févr.", "monthOfTheYear": "févr. 2026", "isFirstOfAMonth": false, "drawnYear": 2026 },
            { "drawnDay": 20_513, "day": "1 mars", "month": "mars", "monthOfTheYear": "mars 2026", "isFirstOfAMonth": true, "drawnYear": 2026 },
        ])
    );
}

#[tokio::test]
async fn cpt_23_5_ac2_answers_every_price_waiting_when_none_is_current_and_draws_an_amount_in_hundredths_of_a_cent_rounded_half_away_from_zero()
 {
    let station = with_offers().await;
    added(
        &station,
        OFFER,
        json!({ "date": "2026-03-03", "amount": "0,005" }),
    )
    .await
    .expect("the price");
    added(
        &station,
        OTHER_OFFER,
        json!({ "date": "2025-11-12", "amount": "1,001" }),
    )
    .await
    .expect("the price");

    let waiting = shown(&station, OFFER).await;
    let below_half = shown(&station, OTHER_OFFER).await;

    assert_eq!(waiting["prices"][0]["standing"], json!("waiting"));
    assert_eq!(waiting["prices"][0]["amount"], json!("0,01\u{a0}€"));
    assert_eq!(waiting["prices"][0]["drawnShown"], json!(50));
    assert_eq!(below_half["prices"][0]["standing"], json!("current"));
    assert_eq!(below_half["prices"][0]["drawnShown"], json!(10_010));
    assert_eq!(below_half["prices"][0]["value"], json!("1,00"));
}
