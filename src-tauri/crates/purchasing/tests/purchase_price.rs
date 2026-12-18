//! The cases of the TypeScript that judge a purchase price (removed in CPT-06.20), each kept.

use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use comptoir_purchasing::testing::{a_purchase_price, day};
use comptoir_purchasing::{
    PurchasePrice, PurchasePriceCorrection, PurchasePriceCorrectionOutcome,
    PurchasePriceDefinitionOutcome, PurchasePriceDescription, PurchasePriceField, PurchasePriceId,
    current_price_among, from_the_latest,
};
use uuid::Uuid;

fn id_of(last: u128) -> PurchasePriceId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).into()
}

fn eighty_nine_euros() -> Amount {
    Amount::of_cents(8900)
}

/// An example price of 89,00 €, dated 12 November 2025.
fn described() -> PurchasePriceDescription {
    PurchasePriceDescription {
        id: id_of(0xd1),
        offer_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into(),
        date: day("2025-11-12"),
        amount: eighty_nine_euros(),
        invoice_id: None,
    }
}

fn dated(date: &str) -> PurchasePriceDescription {
    PurchasePriceDescription {
        date: day(date),
        ..described()
    }
}

fn of(amount: Amount) -> PurchasePriceDescription {
    PurchasePriceDescription {
        amount,
        ..described()
    }
}

fn today() -> CalendarDay {
    day("2025-11-12")
}

fn refused(
    outcome: PurchasePriceDefinitionOutcome,
    message: &str,
) -> Result<PurchasePrice, Refusal<PurchasePriceDefinitionOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

#[test]
fn is_the_amount_of_the_pack_of_an_offer_from_a_day_on() {
    let price = PurchasePrice::define(described()).expect("a purchase price");

    assert_eq!(price.id(), described().id);
    assert_eq!(price.offer_id(), described().offer_id);
    assert_eq!(price.date(), &today());
    assert_eq!(price.amount(), &eighty_nine_euros());
}

#[test]
fn takes_zero_the_price_of_a_free_sample_and_an_amount_no_cent_writes_a_third_of_a_euro() {
    for (what, amount) in [
        ("zero, the price of a free sample", Amount::zero()),
        (
            "an amount no cent writes, a third of a euro",
            Amount::of_euros(Ratio::of(1, 3)),
        ),
    ] {
        let price = PurchasePrice::define(of(amount.clone()))
            .unwrap_or_else(|refusal| panic!("{what}: {}", refusal.message));

        assert_eq!(price.amount(), &amount, "{what}");
    }
}

#[test]
fn refuses_an_amount_below_zero_and_a_date_before_2000_with_the_field_it_is_about() {
    for (what, wrong, outcome, message, field) in [
        (
            "an amount below zero",
            of(Amount::of_cents(-1)),
            PurchasePriceDefinitionOutcome::InvalidAmount,
            "the amount of a purchase price is zero or more, such as 89,00 €",
            PurchasePriceField::Amount,
        ),
        (
            "a date before 2000",
            dated("1999-12-31"),
            PurchasePriceDefinitionOutcome::InvalidDate,
            "the date of a purchase price is 2000-01-01 or later",
            PurchasePriceField::Date,
        ),
    ] {
        assert_eq!(
            PurchasePrice::define(wrong.clone()),
            refused(outcome, message),
            "{what}"
        );
        assert_eq!(
            PurchasePrice::entered_on(&today(), wrong),
            refused(outcome, message),
            "{what}"
        );
        assert_eq!(outcome.field(), field, "{what}");
    }
}

#[test]
fn is_entered_for_the_first_day_of_2000_an_earlier_day_today_and_the_day_after_today() {
    for (what, date) in [
        ("the first day of 2000", "2000-01-01"),
        ("an earlier day", "2025-10-02"),
        ("today", "2025-11-12"),
        (
            "the day after today, which is today for a venue ahead",
            "2025-11-13",
        ),
    ] {
        assert!(
            PurchasePrice::entered_on(&today(), dated(date)).is_ok(),
            "{what}"
        );
    }
}

#[test]
fn is_not_entered_for_a_day_later_than_the_day_after_today_a_price_is_entered_once_it_applies() {
    assert_eq!(
        PurchasePrice::entered_on(&today(), dated("2025-11-14")),
        refused(
            PurchasePriceDefinitionOutcome::InvalidDate,
            "the date of a purchase price is 2025-11-13 at the latest: a price is entered once it applies"
        )
    );
}

#[test]
fn is_refused_its_date_before_its_amount_when_it_is_dated_too_late_and_below_zero() {
    let wrong = PurchasePriceDescription {
        amount: Amount::of_cents(-1),
        ..dated("2025-11-14")
    };

    assert_eq!(
        PurchasePrice::entered_on(&today(), wrong),
        refused(
            PurchasePriceDefinitionOutcome::InvalidDate,
            "the date of a purchase price is 2025-11-13 at the latest: a price is entered once it applies"
        )
    );
}

#[test]
fn is_corrected_to_another_amount_its_date_and_its_offer_as_they_were_and_says_that_its_amount_differs()
 {
    let price = a_purchase_price().build();

    let correction = price.corrected_to(Amount::of_cents(8450));

    assert_eq!(
        correction,
        Ok(PurchasePriceCorrection {
            price: a_purchase_price().of(Amount::of_cents(8450)).build(),
            changed_fields: vec![PurchasePriceField::Amount],
        })
    );
}

#[test]
fn is_itself_with_no_field_that_differs_once_corrected_to_the_amount_it_has_however_it_is_written()
{
    let price = a_purchase_price().build();

    let correction = price.corrected_to(Amount::of_euros(Ratio::of(178, 2)));

    assert_eq!(
        correction,
        Ok(PurchasePriceCorrection {
            price,
            changed_fields: Vec::new(),
        })
    );
}

#[test]
fn is_corrected_to_zero_the_price_of_a_free_sample() {
    assert_eq!(
        a_purchase_price().build().corrected_to(Amount::zero()),
        Ok(PurchasePriceCorrection {
            price: a_purchase_price().of(Amount::zero()).build(),
            changed_fields: vec![PurchasePriceField::Amount],
        })
    );
}

#[test]
fn is_not_corrected_to_an_amount_below_zero() {
    assert_eq!(
        a_purchase_price()
            .build()
            .corrected_to(Amount::of_cents(-8900)),
        Err(Refusal {
            outcome: PurchasePriceCorrectionOutcome::InvalidAmount,
            message: "the amount of a purchase price is zero or more, such as 89,00 €".to_string(),
        })
    );
}

fn of_november() -> PurchasePrice {
    a_purchase_price()
        .with_id(id_of(0xd1))
        .dated("2025-11-12")
        .build()
}

fn of_october() -> PurchasePrice {
    a_purchase_price()
        .with_id(id_of(0xd2))
        .dated("2025-10-02")
        .build()
}

fn of_december_2024() -> PurchasePrice {
    a_purchase_price()
        .with_id(id_of(0xd3))
        .dated("2024-12-25")
        .build()
}

#[test]
fn the_current_price_is_the_one_with_the_latest_date_whatever_the_order_the_prices_were_added_in_and_they_are_listed_from_the_latest_to_the_earliest()
 {
    // The price of 2 October is added after the one of 12 November.
    let added = [of_december_2024(), of_november(), of_october()];

    assert_eq!(
        current_price_among(&added, &day("2026-03-02")),
        Some(&of_november())
    );
    assert_eq!(
        from_the_latest(&added),
        vec![&of_november(), &of_october(), &of_december_2024()]
    );
}

#[test]
fn an_offer_without_a_price_has_no_current_price() {
    assert_eq!(current_price_among(&[], &day("2026-03-02")), None);
}

#[test]
fn counts_a_price_from_its_date_only_the_current_price_is_the_latest_dated_today_or_before_a_price_dated_tomorrow_waits_and_an_offer_whose_prices_all_wait_has_none()
 {
    let today = day("2026-03-02");
    let of_today = a_purchase_price()
        .with_id(id_of(0xd4))
        .dated("2026-03-02")
        .build();
    let of_tomorrow = a_purchase_price()
        .with_id(id_of(0xd5))
        .dated("2026-03-03")
        .build();

    assert_eq!(
        current_price_among(
            &[
                of_november(),
                of_tomorrow.clone(),
                of_today.clone(),
                of_october()
            ],
            &today
        ),
        Some(&of_today)
    );
    assert_eq!(
        current_price_among(&[of_november(), of_tomorrow.clone(), of_october()], &today),
        Some(&of_november())
    );
    assert_eq!(current_price_among(&[of_tomorrow], &today), None);
}
