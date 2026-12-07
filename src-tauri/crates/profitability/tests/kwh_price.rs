//! The price of the kWh of the venue, dated (CPT-11.2 AC4): the price of a day, the latest dated
//! that day or before; its history, from the latest, with the days each price held; the price
//! missing on a day before the first, named; and its rules, refused on their field. Examples of a
//! fictional tea room.

use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use comptoir_profitability::testing::{a_kwh_price_id, kwh_price_from};
use comptoir_profitability::{
    History, KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE, KwhPrice, MissingWorkSetting, WorkSetting,
    WorkSettingField, WorkSettingOutcome, date_already_has_a_value_message,
    unknown_dated_value_message,
};

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// The field and the message of a refusal, which must be one.
fn refused<T: std::fmt::Debug>(
    result: Result<T, Refusal<WorkSettingOutcome>>,
) -> (Option<WorkSettingField>, String) {
    let refusal = result.expect_err("a refusal");
    (refusal.outcome.field(), refusal.message)
}

/// 0,22 € a kWh from 1 March 2026, and 0,25 € from 1 August 2026, given in that order or the
/// other.
fn march_then_august() -> History<KwhPrice> {
    let august = kwh_price_from(2, "2026-08-01", 25);
    let march = kwh_price_from(1, "2026-03-01", 22);
    History::of(vec![august, march]).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The amount of the price of a day, or the price missing.
fn price_on(prices: &History<KwhPrice>, on: &str) -> Result<Amount, MissingWorkSetting> {
    prices
        .on(&day(on))
        .map(|price| price.value().amount().clone())
}

#[test]
fn ac4_a_kwh_at_22_cents_from_1_march_then_25_from_1_august_is_22_on_31_july_and_25_on_1_august_and_the_history_lists_both_newest_first()
 {
    let prices = march_then_august();

    assert_eq!(price_on(&prices, "2026-07-31"), Ok(Amount::of_cents(22)));
    assert_eq!(price_on(&prices, "2026-08-01"), Ok(Amount::of_cents(25)));
    let listed: Vec<(CalendarDay, Amount)> = prices
        .values()
        .iter()
        .map(|price| (*price.date(), price.value().amount().clone()))
        .collect();
    assert_eq!(
        listed,
        [
            (day("2026-08-01"), Amount::of_cents(25)),
            (day("2026-03-01"), Amount::of_cents(22)),
        ]
    );
    let held: Vec<(CalendarDay, Option<CalendarDay>)> = prices
        .held_values()
        .iter()
        .map(|held| (held.from, held.until))
        .collect();
    assert_eq!(
        held,
        [
            (day("2026-08-01"), None),
            (day("2026-03-01"), Some(day("2026-07-31"))),
        ]
    );
}

#[test]
fn ac4_with_no_price_dated_on_or_before_the_day_the_answer_says_the_price_of_the_kwh_is_missing() {
    let prices = march_then_august();
    let none = History::<KwhPrice>::default();

    let before_the_first = price_on(&prices, "2026-02-28");
    let without_any = price_on(&none, "2026-12-05");

    let missing = |on: &str| MissingWorkSetting {
        setting: WorkSetting::KwhPrice,
        day: day(on),
    };
    assert_eq!(before_the_first, Err(missing("2026-02-28")));
    assert_eq!(without_any, Err(missing("2026-12-05")));
    assert_eq!(
        missing("2026-02-28").message(),
        "the venue has no price of the kWh on 2026-02-28: type one from that day or before"
    );
    assert_eq!(price_on(&prices, "2026-03-01"), Ok(Amount::of_cents(22)));
}

#[test]
fn a_price_of_the_kwh_is_exact_with_as_many_decimals_as_a_bill_gives() {
    let price = KwhPrice::of(Amount::of_euros(Ratio::of(2516, 10000))).expect("a valid price");

    assert_eq!(price.amount().euros(), &Ratio::of(629, 2500));
}

#[test]
fn refuses_a_price_not_above_zero_two_prices_on_one_day_and_a_price_none_has_each_on_its_field() {
    let prices = march_then_august();
    let march = day("2026-03-01");

    let zero = refused(KwhPrice::of(Amount::zero()));
    let below = refused(KwhPrice::of(Amount::of_cents(-1)));
    let same_day = refused(prices.with(kwh_price_from(3, "2026-03-01", 30)));
    let unknown = prices.without(a_kwh_price_id(9)).expect_err("a refusal");

    let on_the_amount = (
        Some(WorkSettingField::Amount),
        KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE.to_string(),
    );
    assert_eq!(zero, on_the_amount);
    assert_eq!(below, on_the_amount);
    assert_eq!(
        same_day,
        (
            Some(WorkSettingField::Date),
            date_already_has_a_value_message(WorkSetting::KwhPrice, &march)
        )
    );
    assert_eq!(
        same_day.1,
        "the venue already has a price of the kWh from 2026-03-01: correct that value, or remove it first"
    );
    assert_eq!(unknown.outcome.field(), None);
    assert_eq!(
        unknown.message,
        unknown_dated_value_message(WorkSetting::KwhPrice, a_kwh_price_id(9))
    );
}
