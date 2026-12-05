//! The hourly cost of the workshop on a day (CPT-12.3 AC1 to AC3): the fixed charges per month of
//! that day divided by the production hours of the month of that day, exact, with its two parts;
//! the production hours missing named; no fixed charge giving zero per hour. Examples of a
//! fictional tea room.

use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_profitability::testing::{a_fixed_charge, production_hours_from};
use comptoir_profitability::{
    ChargePeriod, Dated, FixedCharge, FixedChargeId, History, MissingWorkSetting, ProductionHours,
    WorkSetting, WorkshopHourlyCost, workshop_hourly_cost_on,
};
use uuid::Uuid;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn hours(whole: i64) -> Ratio {
    Ratio::of(whole, 1)
}

fn charge_id(number: u16) -> FixedChargeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c00 + u128::from(number)).into()
}

fn history(values: Vec<Dated<ProductionHours>>) -> History<ProductionHours> {
    History::of(values).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// 30 hours a week over 46 weeks worked a year from 1 September 2026: 115 hours a month.
fn thirty_hours_a_week() -> History<ProductionHours> {
    history(vec![production_hours_from(1, "2026-09-01", hours(30), 46)])
}

/// The charges of an example tea room, 1 035,00 € per month from 1 September 2026: a rent of
/// 680,00 € per month, an insurance of 576,00 € per year and subscriptions of 307,00 € per month.
fn the_charges_of_1035_euros() -> Vec<FixedCharge> {
    vec![
        a_fixed_charge()
            .with_id(charge_id(1))
            .named("Loyer exemple")
            .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
            .build(),
        a_fixed_charge()
            .with_id(charge_id(2))
            .named("Assurance exemple")
            .with_amount(2, "2026-09-01", 57600, ChargePeriod::Year)
            .build(),
        a_fixed_charge()
            .with_id(charge_id(3))
            .named("Abonnements exemple")
            .with_amount(3, "2026-09-01", 30700, ChargePeriod::Month)
            .build(),
    ]
}

fn cost_on(
    charges: &[FixedCharge],
    production_hours: &History<ProductionHours>,
    on: &str,
) -> WorkshopHourlyCost {
    workshop_hourly_cost_on(charges, production_hours, &day(on))
        .unwrap_or_else(|missing| panic!("{}", missing.message()))
}

#[test]
fn ac1_1035_euros_of_fixed_charges_a_month_over_115_production_hours_are_9_euros_an_hour_with_its_two_parts()
 {
    let cost = cost_on(
        &the_charges_of_1035_euros(),
        &thirty_hours_a_week(),
        "2026-12-01",
    );

    assert_eq!(cost.per_hour(), &Amount::of_cents(900));
    assert_eq!(cost.fixed_charges_per_month(), &Amount::of_cents(103_500));
    assert_eq!(cost.production_hours_per_month(), &hours(115));
}

#[test]
fn the_hourly_cost_is_exact_and_never_rounded() {
    let rent = vec![
        a_fixed_charge()
            .with_amount(1, "2026-09-01", 100_000, ChargePeriod::Month)
            .build(),
    ];
    let half_hours = history(vec![production_hours_from(
        1,
        "2026-09-01",
        Ratio::of(75, 2),
        47,
    )]);

    let cost = cost_on(&rent, &half_hours, "2026-12-01");

    assert_eq!(cost.production_hours_per_month(), &Ratio::of(1175, 8));
    assert_eq!(cost.per_hour(), &Amount::of_euros(Ratio::of(8000, 1175)));
    assert_eq!(
        cost.per_hour().times(cost.production_hours_per_month()),
        Amount::of_cents(100_000)
    );
}

#[test]
fn ac2_a_charge_raised_from_1_november_counts_on_each_day_for_the_amount_of_that_day() {
    let mut charges = the_charges_of_1035_euros();
    charges[0] = a_fixed_charge()
        .with_id(charge_id(1))
        .named("Loyer exemple")
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
        .with_amount(4, "2026-11-01", 71450, ChargePeriod::Month)
        .build();

    let on_31_october = cost_on(&charges, &thirty_hours_a_week(), "2026-10-31");
    let on_1_november = cost_on(&charges, &thirty_hours_a_week(), "2026-11-01");

    assert_eq!(
        on_31_october.fixed_charges_per_month(),
        &Amount::of_cents(103_500)
    );
    assert_eq!(on_31_october.per_hour(), &Amount::of_cents(900));
    assert_eq!(
        on_1_november.fixed_charges_per_month(),
        &Amount::of_cents(106_950)
    );
    assert_eq!(on_1_november.per_hour(), &Amount::of_cents(930));
}

#[test]
fn production_hours_changed_from_a_day_count_on_each_day_for_the_hours_of_that_day() {
    let production_hours = history(vec![
        production_hours_from(2, "2026-11-01", hours(36), 46),
        production_hours_from(1, "2026-09-01", hours(30), 46),
    ]);
    let charges = the_charges_of_1035_euros();

    let on_31_october = cost_on(&charges, &production_hours, "2026-10-31");
    let on_1_november = cost_on(&charges, &production_hours, "2026-11-01");

    assert_eq!(on_31_october.production_hours_per_month(), &hours(115));
    assert_eq!(on_31_october.per_hour(), &Amount::of_cents(900));
    assert_eq!(on_1_november.production_hours_per_month(), &hours(138));
    assert_eq!(on_1_november.per_hour(), &Amount::of_cents(750));
}

#[test]
fn ac3_without_production_hours_on_the_day_the_answer_names_the_missing_setting() {
    let charges = the_charges_of_1035_euros();

    let none_typed = workshop_hourly_cost_on(&charges, &History::default(), &day("2026-12-01"));
    let not_yet = workshop_hourly_cost_on(&charges, &thirty_hours_a_week(), &day("2026-08-31"));

    let missing = MissingWorkSetting {
        setting: WorkSetting::ProductionHours,
        day: day("2026-12-01"),
    };
    assert_eq!(none_typed, Err(missing));
    assert_eq!(
        missing.message(),
        "the venue has no production hours on 2026-12-01: type one from that day or before"
    );
    assert_eq!(
        not_yet,
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-08-31"),
        })
    );
}

#[test]
fn ac3_without_a_fixed_charge_on_the_day_the_hourly_cost_is_zero() {
    let none = cost_on(&[], &thirty_hours_a_week(), "2026-12-01");
    let from_august = history(vec![production_hours_from(1, "2026-08-01", hours(30), 46)]);
    let not_yet = cost_on(&the_charges_of_1035_euros(), &from_august, "2026-08-31");

    assert_eq!(none.per_hour(), &Amount::zero());
    assert_eq!(none.fixed_charges_per_month(), &Amount::zero());
    assert_eq!(none.production_hours_per_month(), &hours(115));
    assert!(not_yet.per_hour().is_zero());
}
