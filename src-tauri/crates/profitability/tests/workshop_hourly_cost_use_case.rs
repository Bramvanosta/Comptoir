//! The use case of the hourly cost of the workshop in memory (CPT-12.3 AC1 to AC3): read through
//! the ports of the fixed charges and of the settings of the work, today at the venue or on the
//! day asked, with its two parts; the production hours missing named; no fixed charge giving zero
//! per hour. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{ChangeRecorder, testing::InMemoryFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_profitability::testing::{
    FixedChargeBuilder, InMemoryFixedCharges, InMemoryWorkSettings, a_fixed_charge,
    production_hours_from,
};
use comptoir_profitability::{
    ChargePeriod, Dated, FixedCharge, FixedChargeId, MissingWorkSetting, ProductionHours,
    ReadWorkshopHourlyCostPorts, WorkSetting, WorkshopHourlyCostOnADay, read_workshop_hourly_cost,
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

fn a_recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

/// The venue in Paris, one hour ahead of UTC in winter, on 5 December 2026.
fn in_paris_on_5_december() -> FixedStationTime {
    FixedStationTime::at(time("2026-12-05T10:00:00Z"), 1)
}

/// The charges of an example tea room, 1 035,00 € per month from 1 September 2026: a rent of
/// 680,00 € per month, an insurance of 576,00 € per year and subscriptions of 307,00 € per month.
fn the_charges_of_1035_euros() -> Vec<FixedCharge> {
    the_charges_with_a_rent_of(a_rent())
}

/// The same charges, the rent raised to 714,50 € from 1 November: 1 069,50 € per month from then.
fn the_charges_raised_from_1_november() -> Vec<FixedCharge> {
    the_charges_with_a_rent_of(a_rent().with_amount(4, "2026-11-01", 71450, ChargePeriod::Month))
}

fn a_rent() -> FixedChargeBuilder {
    a_fixed_charge()
        .with_id(charge_id(1))
        .named("Loyer exemple")
        .with_amount(1, "2026-09-01", 68000, ChargePeriod::Month)
}

fn the_charges_with_a_rent_of(rent: FixedChargeBuilder) -> Vec<FixedCharge> {
    vec![
        rent.build(),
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

/// 30 hours a week over 46 weeks worked a year from 1 September 2026: 115 hours a month.
fn thirty_hours_a_week() -> Vec<Dated<ProductionHours>> {
    vec![production_hours_from(1, "2026-09-01", hours(30), 46)]
}

struct Venue {
    charges: InMemoryWriteUnit<InMemoryFixedCharges>,
    settings: InMemoryWriteUnit<InMemoryWorkSettings>,
}

fn a_venue_holding(charges: &[FixedCharge], production_hours: &[Dated<ProductionHours>]) -> Venue {
    Venue {
        charges: InMemoryWriteUnit::new(InMemoryFixedCharges::holding(charges), a_recorder()),
        settings: InMemoryWriteUnit::new(
            InMemoryWorkSettings::holding(&[], production_hours),
            a_recorder(),
        ),
    }
}

fn cost_on(venue: &Venue, day: Option<CalendarDay>) -> WorkshopHourlyCostOnADay {
    let station_time = in_paris_on_5_december();
    let ports = ReadWorkshopHourlyCostPorts {
        charges: &venue.charges,
        settings: &venue.settings,
        station_time: &station_time,
    };
    at_once(read_workshop_hourly_cost(ports, day))
        .unwrap_or_else(|e: InMemoryFailure| panic!("the hourly cost: {e}"))
}

/// The cost per hour with its two parts, or the setting missing.
fn parts(read: &WorkshopHourlyCostOnADay) -> Result<(Amount, Amount, Ratio), MissingWorkSetting> {
    read.cost.clone().map(|cost| {
        (
            cost.per_hour().clone(),
            cost.fixed_charges_per_month().clone(),
            cost.production_hours_per_month().clone(),
        )
    })
}

#[test]
fn ac1_the_hourly_cost_today_at_the_venue_is_9_euros_with_its_two_parts() {
    let venue = a_venue_holding(&the_charges_of_1035_euros(), &thirty_hours_a_week());

    let today = cost_on(&venue, None);

    assert_eq!(today.day, day("2026-12-05"));
    assert_eq!(
        parts(&today),
        Ok((Amount::of_cents(900), Amount::of_cents(103_500), hours(115)))
    );
}

#[test]
fn ac2_the_hourly_cost_asked_for_31_october_and_1_november_uses_the_charges_of_each_day() {
    let venue = a_venue_holding(
        &the_charges_raised_from_1_november(),
        &thirty_hours_a_week(),
    );

    let on_31_october = cost_on(&venue, Some(day("2026-10-31")));
    let on_1_november = cost_on(&venue, Some(day("2026-11-01")));

    assert_eq!(on_31_october.day, day("2026-10-31"));
    assert_eq!(
        parts(&on_31_october),
        Ok((Amount::of_cents(900), Amount::of_cents(103_500), hours(115)))
    );
    assert_eq!(on_1_november.day, day("2026-11-01"));
    assert_eq!(
        parts(&on_1_november),
        Ok((Amount::of_cents(930), Amount::of_cents(106_950), hours(115)))
    );
}

#[test]
fn ac3_a_venue_without_production_hours_is_answered_with_the_setting_missing_today_or_on_the_day_asked()
 {
    let without_hours = a_venue_holding(&the_charges_raised_from_1_november(), &[]);
    let hours_from_september = a_venue_holding(
        &the_charges_raised_from_1_november(),
        &thirty_hours_a_week(),
    );

    let today = cost_on(&without_hours, None);
    let before_september = cost_on(&hours_from_september, Some(day("2026-08-31")));

    assert_eq!(
        today.cost,
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-12-05"),
        })
    );
    assert_eq!(
        before_september.cost,
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-08-31"),
        })
    );
}

#[test]
fn ac3_a_venue_without_a_fixed_charge_has_an_hourly_cost_of_zero() {
    let venue = a_venue_holding(&[], &thirty_hours_a_week());

    let today = cost_on(&venue, None);

    assert_eq!(
        parts(&today),
        Ok((Amount::zero(), Amount::zero(), hours(115)))
    );
}
