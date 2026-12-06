//! A fixed charge, its dated amounts and the total per month on a day (CPT-12.1 AC1 and AC2): a
//! yearly amount counted for a twelfth of it, exact; the amount of a day, that of the day or
//! before; and the rules of the charge, each refused on its field. Examples of a fictional tea
//! room.

use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_profitability::testing::{a_fixed_charge, an_amount_id};
use comptoir_profitability::{
    ChargePeriod, FixedCharge, FixedChargeAmountDescription, FixedChargeDescription,
    FixedChargeField, FixedChargeOutcome, NEGATIVE_AMOUNT_MESSAGE, WITHOUT_AMOUNT_MESSAGE,
    date_already_has_an_amount_message, total_per_month_on, unknown_fixed_charge_amount_message,
};
use uuid::Uuid;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn charge_number(number: u16) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c00 + u128::from(number))
}

fn amount(
    number: u16,
    date: &str,
    cents: i64,
    period: ChargePeriod,
) -> FixedChargeAmountDescription {
    FixedChargeAmountDescription {
        id: an_amount_id(number),
        date: day(date),
        amount: Amount::of_cents(cents),
        period,
    }
}

/// The field and the message of the refusal of a charge, which must be refused.
fn refused(
    defined: Result<FixedCharge, comptoir_kernel::Refusal<FixedChargeOutcome>>,
) -> (Option<FixedChargeField>, String) {
    let refusal = defined.expect_err("a refused charge");
    (refusal.outcome.field(), refusal.message)
}

#[test]
fn ac1_a_charge_of_576_euros_per_year_and_one_of_680_euros_per_month_make_728_euros_per_month() {
    let insurance = a_fixed_charge()
        .with_id(charge_number(1).into())
        .named("Assurance exemple")
        .with_amount(1, "2026-09-01", 57600, ChargePeriod::Year)
        .build();
    let rent = a_fixed_charge()
        .with_id(charge_number(2).into())
        .named("Loyer du laboratoire exemple")
        .with_amount(2, "2026-09-01", 68000, ChargePeriod::Month)
        .build();
    let on = day("2026-12-01");

    let total = total_per_month_on(&[insurance.clone(), rent], &on);

    assert_eq!(total, Amount::of_cents(72800));
    assert_eq!(insurance.per_month_on(&on), Some(Amount::of_cents(4800)));
}

#[test]
fn ac2_a_charge_at_90_euros_then_100_from_1_november_counts_90_on_15_october_and_100_on_15_november_and_lists_both()
 {
    let bank = a_fixed_charge()
        .named("Banque et terminal exemple")
        .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
        .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
        .build();
    let charges = [bank.clone()];

    assert_eq!(
        total_per_month_on(&charges, &day("2026-10-15")),
        Amount::of_cents(9000)
    );
    assert_eq!(
        total_per_month_on(&charges, &day("2026-11-15")),
        Amount::of_cents(10000)
    );
    let listed: Vec<(String, Amount)> = bank
        .amounts()
        .iter()
        .map(|amount| (amount.date().to_string(), amount.amount().clone()))
        .collect();
    assert_eq!(
        listed,
        [
            ("2026-11-01".to_string(), Amount::of_cents(10000)),
            ("2026-09-01".to_string(), Amount::of_cents(9000)),
        ]
    );
}

#[test]
fn a_yearly_amount_counts_for_a_twelfth_of_it_exact_and_never_rounded() {
    let accountant = a_fixed_charge()
        .named("Expert-comptable exemple")
        .with_amount(1, "2026-09-01", 10000, ChargePeriod::Year)
        .build();
    let rent = a_fixed_charge()
        .with_id(charge_number(2).into())
        .with_amount(2, "2026-09-01", 1, ChargePeriod::Month)
        .build();
    let on = day("2026-09-01");

    let per_month = accountant
        .per_month_on(&on)
        .map(|amount| amount.euros().clone());
    let total = total_per_month_on(&[accountant, rent], &on);

    assert_eq!(per_month, Some(Ratio::of(25, 3)));
    assert_eq!(total.euros(), &Ratio::of(2503, 300));
}

#[test]
fn an_amount_counts_from_its_own_day_and_a_charge_counts_for_nothing_before_its_first_nor_after_it_stops()
 {
    let water = a_fixed_charge()
        .named("Eau exemple")
        .with_amount(1, "2026-09-01", 2200, ChargePeriod::Month)
        .with_amount(2, "2027-03-01", 0, ChargePeriod::Month)
        .build();
    let per_month_on = |date: &str| water.per_month_on(&day(date));

    assert_eq!(per_month_on("2026-08-31"), None);
    assert_eq!(per_month_on("2026-09-01"), Some(Amount::of_cents(2200)));
    assert_eq!(per_month_on("2027-02-28"), Some(Amount::of_cents(2200)));
    assert_eq!(per_month_on("2027-03-01"), Some(Amount::zero()));
    assert_eq!(
        total_per_month_on(std::slice::from_ref(&water), &day("2026-08-31")),
        Amount::zero()
    );
    assert_eq!(
        water.amount_on(&day("2027-03-01")).map(|kept| kept.id()),
        Some(an_amount_id(2))
    );
}

#[test]
fn refuses_a_name_not_of_one_line_an_amount_below_zero_two_amounts_on_one_day_and_no_amount_each_on_its_field()
 {
    let described = |name: &str, amounts: Vec<FixedChargeAmountDescription>| {
        FixedCharge::define(FixedChargeDescription {
            id: charge_number(1).into(),
            name: name.to_string(),
            amounts,
        })
    };
    let one = || vec![amount(1, "2026-09-01", 68000, ChargePeriod::Month)];

    assert_eq!(
        refused(described("   ", one())),
        (
            Some(FixedChargeField::Name),
            "the name of a fixed charge is empty: expected 1 to 120 characters".to_string()
        )
    );
    assert_eq!(
        refused(described("Loyer\nexemple", one())).0,
        Some(FixedChargeField::Name)
    );
    assert_eq!(
        refused(described(
            "Loyer exemple",
            vec![amount(1, "2026-09-01", -1, ChargePeriod::Year)]
        )),
        (
            Some(FixedChargeField::Amount),
            NEGATIVE_AMOUNT_MESSAGE.to_string()
        )
    );
    assert_eq!(
        refused(described(
            "Loyer exemple",
            vec![
                amount(1, "2026-09-01", 68000, ChargePeriod::Month),
                amount(2, "2026-09-01", 816_000, ChargePeriod::Year),
            ]
        )),
        (
            Some(FixedChargeField::Date),
            date_already_has_an_amount_message(&day("2026-09-01"))
        )
    );
    assert_eq!(
        refused(described("Loyer exemple", Vec::new())),
        (
            Some(FixedChargeField::Amount),
            WITHOUT_AMOUNT_MESSAGE.to_string()
        )
    );
}

#[test]
fn tells_two_names_apart_whatever_their_accents_their_ligatures_and_the_case_of_their_letters() {
    let named = |name: &str| a_fixed_charge().named(name).build();

    assert!(named("Électricité exemple").has_the_name_of(&named("ELECTRICITE exemple")));
    assert!(named("Œuvres exemple").has_the_name_of(&named("oeuvres EXEMPLE")));
    assert!(!named("Eau exemple").has_the_name_of(&named("Eaux exemple")));
    assert_eq!(
        named("  Électricité   exemple ").name().value(),
        "Électricité exemple"
    );
}

#[test]
fn removes_an_amount_but_never_the_only_one_and_corrects_an_amount_and_its_period_its_date_kept() {
    let bank = a_fixed_charge()
        .with_amount(1, "2026-09-01", 9000, ChargePeriod::Month)
        .with_amount(2, "2026-11-01", 10000, ChargePeriod::Month)
        .build();

    let removal = bank
        .without_amount(an_amount_id(1))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let only = removal
        .charge
        .without_amount(an_amount_id(2))
        .expect_err("the only amount");
    let unknown = bank
        .without_amount(an_amount_id(9))
        .expect_err("an amount the charge does not have");
    let correction = bank
        .with_amount_corrected(
            an_amount_id(2),
            Amount::of_cents(120_000),
            ChargePeriod::Year,
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let unchanged = bank
        .with_amount_corrected(
            an_amount_id(2),
            Amount::of_cents(10000),
            ChargePeriod::Month,
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(removal.removed.date(), &day("2026-09-01"));
    assert_eq!(removal.charge.amounts().len(), 1);
    assert_eq!(
        (only.outcome.field(), only.message.as_str()),
        (Some(FixedChargeField::Amount), WITHOUT_AMOUNT_MESSAGE)
    );
    assert_eq!(
        (unknown.outcome, unknown.message),
        (
            FixedChargeOutcome::UnknownFixedChargeAmount,
            unknown_fixed_charge_amount_message(an_amount_id(9))
        )
    );
    assert_eq!(
        correction.changed_fields,
        [FixedChargeField::Amount, FixedChargeField::Period]
    );
    assert_eq!(correction.after.date(), &day("2026-11-01"));
    assert_eq!(
        correction.charge.per_month_on(&day("2026-11-15")),
        Some(Amount::of_cents(10000))
    );
    assert_eq!(unchanged.changed_fields, []);
    assert_eq!(unchanged.charge, bank);
}
