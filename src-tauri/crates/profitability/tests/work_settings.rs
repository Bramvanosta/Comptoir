//! The settings of the work of the venue, dated (CPT-12.2 AC1 to AC3): the production hours of a
//! month, exact; the target hourly rate of a day, the latest dated that day or before, and its
//! history with the days each value held; a setting missing on a day, named; and the rules of
//! each value, refused on their field. Examples of a fictional tea room.

use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use comptoir_profitability::testing::{
    a_production_hours_id, a_target_hourly_rate_id, production_hours_from, target_hourly_rate_from,
};
use comptoir_profitability::{
    Dated, HOURS_PER_WEEK_MESSAGE, History, MissingWorkSetting, ProductionHours,
    RATE_NOT_ABOVE_ZERO_MESSAGE, TargetHourlyRate, WEEKS_PER_YEAR_MESSAGE, WorkSetting,
    WorkSettingField, WorkSettingOutcome, date_already_has_a_value_message,
    unknown_dated_value_message,
};

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn hours(whole: i64) -> Ratio {
    Ratio::of(whole, 1)
}

fn history<V: comptoir_profitability::WorkSettingValue>(values: Vec<Dated<V>>) -> History<V> {
    History::of(values).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The field and the message of a refusal, which must be one.
fn refused<T: std::fmt::Debug>(
    result: Result<T, Refusal<WorkSettingOutcome>>,
) -> (Option<WorkSettingField>, String) {
    let refusal = result.expect_err("a refusal");
    (refusal.outcome.field(), refusal.message)
}

/// The amount of the rate of a day, or the setting missing.
fn rate_on(rates: &History<TargetHourlyRate>, on: &str) -> Result<Amount, MissingWorkSetting> {
    rates.on(&day(on)).map(|rate| rate.value().amount().clone())
}

#[test]
fn ac1_30_hours_per_week_and_46_weeks_worked_per_year_make_115_production_hours_a_month() {
    let thirty = ProductionHours::of(hours(30), 46).expect("valid production hours");

    assert_eq!(thirty.hours_of_a_month(), hours(115));
}

#[test]
fn the_production_hours_of_a_month_are_exact_and_never_rounded() {
    let half_hours = ProductionHours::of(Ratio::of(75, 2), 47).expect("valid production hours");
    let a_whole_week = ProductionHours::of(hours(168), 52).expect("valid production hours");

    assert_eq!(half_hours.hours_of_a_month(), Ratio::of(3525, 24));
    assert_eq!(a_whole_week.hours_of_a_month(), hours(728));
}

#[test]
fn ac2_a_rate_of_18_euros_then_20_from_1_november_is_18_on_31_october_and_20_on_1_november_and_the_history_holds_both()
 {
    let rates = history(vec![
        target_hourly_rate_from(2, "2026-11-01", 2000),
        target_hourly_rate_from(1, "2026-09-01", 1800),
    ]);

    assert_eq!(rate_on(&rates, "2026-10-31"), Ok(Amount::of_cents(1800)));
    assert_eq!(rate_on(&rates, "2026-11-01"), Ok(Amount::of_cents(2000)));
    let held: Vec<(Amount, CalendarDay, Option<CalendarDay>)> = rates
        .held_values()
        .into_iter()
        .map(|held| (held.value.value().amount().clone(), held.from, held.until))
        .collect();
    assert_eq!(
        held,
        [
            (Amount::of_cents(2000), day("2026-11-01"), None),
            (
                Amount::of_cents(1800),
                day("2026-09-01"),
                Some(day("2026-10-31"))
            ),
        ]
    );
}

#[test]
fn a_value_holds_from_its_own_day_and_the_values_given_in_any_order_are_listed_from_the_latest() {
    let thirty = production_hours_from(1, "2026-09-01", hours(30), 46);
    let thirty_five = production_hours_from(2, "2027-03-01", hours(35), 46);
    let twenty = production_hours_from(3, "2026-12-14", hours(20), 46);
    let production = history(vec![thirty.clone(), thirty_five.clone(), twenty.clone()]);

    assert_eq!(production.values(), [thirty_five, twenty.clone(), thirty]);
    let on = |text: &str| production.on(&day(text)).map(Dated::id);
    assert_eq!(on("2026-12-13"), Ok(a_production_hours_id(1)));
    assert_eq!(on("2026-12-14"), Ok(a_production_hours_id(3)));
    assert_eq!(on("2027-02-28"), Ok(a_production_hours_id(3)));
    assert_eq!(on("2030-01-01"), Ok(a_production_hours_id(2)));
    let until: Vec<Option<CalendarDay>> = production
        .held_values()
        .into_iter()
        .map(|held| held.until)
        .collect();
    assert_eq!(
        until,
        [None, Some(day("2027-02-28")), Some(day("2026-12-13"))]
    );
}

#[test]
fn ac3_a_venue_without_a_rate_or_without_production_hours_on_a_day_says_which_setting_is_missing() {
    let no_rate: History<TargetHourlyRate> = History::default();
    let hours_from_september = history(vec![production_hours_from(1, "2026-09-01", hours(30), 46)]);
    let rate_from_september = history(vec![target_hourly_rate_from(1, "2026-09-01", 1800)]);

    let rate_missing = no_rate.on(&day("2026-12-05")).expect_err("no rate");
    let hours_missing = hours_from_september
        .on(&day("2026-08-31"))
        .expect_err("no production hours before their first day");
    let rate_before_its_first = rate_from_september
        .on(&day("2026-08-31"))
        .expect_err("no rate before its first day");

    assert_eq!(
        rate_missing,
        MissingWorkSetting {
            setting: WorkSetting::TargetHourlyRate,
            day: day("2026-12-05")
        }
    );
    assert_eq!(
        rate_missing.message(),
        "the venue has no target hourly rate on 2026-12-05: type one from that day or before"
    );
    assert_eq!(hours_missing.setting, WorkSetting::ProductionHours);
    assert_eq!(
        hours_missing.message(),
        "the venue has no production hours on 2026-08-31: type one from that day or before"
    );
    assert_eq!(rate_before_its_first.setting, WorkSetting::TargetHourlyRate);
    assert_eq!(
        (
            WorkSetting::TargetHourlyRate.name(),
            WorkSetting::ProductionHours.name()
        ),
        ("targetHourlyRate", "productionHours")
    );
    assert!(hours_from_september.on(&day("2026-09-01")).is_ok());
}

#[test]
fn refuses_a_rate_not_above_zero_hours_out_of_a_week_and_weeks_outside_1_to_52_each_on_its_field() {
    let rate = |cents: i64| TargetHourlyRate::of(Amount::of_cents(cents));
    let production = ProductionHours::of;
    let on = |field, message: &str| (Some(field), message.to_string());
    let rate_rule = on(WorkSettingField::Amount, RATE_NOT_ABOVE_ZERO_MESSAGE);
    let hours_rule = on(WorkSettingField::HoursPerWeek, HOURS_PER_WEEK_MESSAGE);
    let weeks_rule = on(WorkSettingField::WeeksPerYear, WEEKS_PER_YEAR_MESSAGE);

    assert_eq!(refused(rate(0)), rate_rule);
    assert_eq!(refused(rate(-2000)), rate_rule);
    assert!(rate(1).is_ok());
    assert_eq!(refused(production(hours(0), 46)), hours_rule);
    assert_eq!(refused(production(Ratio::of(-1, 2), 46)), hours_rule);
    assert_eq!(refused(production(Ratio::of(16801, 100), 46)), hours_rule);
    assert!(production(hours(168), 46).is_ok());
    assert!(production(Ratio::of(1, 60), 46).is_ok());
    assert_eq!(refused(production(hours(30), 0)), weeks_rule);
    assert_eq!(refused(production(hours(30), 53)), weeks_rule);
    assert!(production(hours(30), 1).is_ok());
    assert!(production(hours(30), 52).is_ok());
    assert_eq!(
        refused(production(hours(0), 0)),
        hours_rule,
        "the hours are said before the weeks"
    );
}

#[test]
fn refuses_a_second_value_on_a_day_that_has_one_on_the_date_naming_it() {
    let rates = history(vec![target_hourly_rate_from(1, "2026-09-01", 1800)]);
    let same_day = target_hourly_rate_from(2, "2026-09-01", 2000);

    let refusal = rates
        .with(same_day.clone())
        .expect_err("a second value that day");

    assert_eq!(
        refusal.outcome,
        WorkSettingOutcome::DateAlreadyHasAValue {
            date: day("2026-09-01")
        }
    );
    assert_eq!(refusal.outcome.field(), Some(WorkSettingField::Date));
    assert_eq!(
        refusal.message,
        date_already_has_a_value_message(WorkSetting::TargetHourlyRate, &day("2026-09-01"))
    );
    assert!(refusal.message.contains("2026-09-01"));
    let given_together = History::of(vec![
        target_hourly_rate_from(1, "2026-09-01", 1800),
        same_day,
    ]);
    assert_eq!(
        given_together
            .map(|_| ())
            .map_err(|refusal| refusal.outcome),
        Err(WorkSettingOutcome::DateAlreadyHasAValue {
            date: day("2026-09-01")
        })
    );
}

#[test]
fn corrects_a_value_its_date_kept_and_removes_one_the_days_it_held_taking_the_value_before() {
    let rates = history(vec![
        target_hourly_rate_from(1, "2026-09-01", 1800),
        target_hourly_rate_from(2, "2026-11-01", 2000),
    ]);
    let twenty_one = TargetHourlyRate::of(Amount::of_cents(2100)).expect("a rate");

    let correction = rates
        .with_corrected(a_target_hourly_rate_id(2), twenty_one.clone())
        .expect("a correction");
    let unchanged = rates
        .with_corrected(
            a_target_hourly_rate_id(2),
            correction.before.value().clone(),
        )
        .expect("a correction");
    let (without_november, removed) = rates
        .without(a_target_hourly_rate_id(2))
        .expect("a removal");
    let (without_any, _) = history(vec![target_hourly_rate_from(1, "2026-09-01", 1800)])
        .without(a_target_hourly_rate_id(1))
        .expect("the only value removed");

    assert_eq!(
        correction.after,
        target_hourly_rate_from(2, "2026-11-01", 2100)
    );
    assert_eq!(correction.changed_fields, [WorkSettingField::Amount]);
    assert_eq!(unchanged.changed_fields, []);
    assert_eq!(removed, target_hourly_rate_from(2, "2026-11-01", 2000));
    assert_eq!(
        rate_on(&without_november, "2026-12-05"),
        Ok(Amount::of_cents(1800))
    );
    assert_eq!(
        without_any.on(&day("2026-12-05")).map(|_| ()),
        Err(MissingWorkSetting {
            setting: WorkSetting::TargetHourlyRate,
            day: day("2026-12-05")
        })
    );
    let unknown = rates
        .without(a_target_hourly_rate_id(9))
        .map(|_| ())
        .expect_err("no such value");
    assert_eq!(
        (unknown.outcome.field(), unknown.message),
        (
            None,
            unknown_dated_value_message(WorkSetting::TargetHourlyRate, a_target_hourly_rate_id(9))
        )
    );
}

#[test]
fn production_hours_corrected_name_the_fields_that_differ() {
    let production = history(vec![production_hours_from(1, "2026-09-01", hours(30), 46)]);
    let corrected = |hours_per_week: Ratio, weeks: u32| {
        let value = ProductionHours::of(hours_per_week, weeks).expect("valid production hours");
        production
            .with_corrected(a_production_hours_id(1), value)
            .expect("a correction")
            .changed_fields
    };

    assert_eq!(corrected(hours(30), 46), []);
    assert_eq!(corrected(Ratio::of(60, 2), 46), []);
    assert_eq!(corrected(hours(32), 46), [WorkSettingField::HoursPerWeek]);
    assert_eq!(corrected(hours(30), 44), [WorkSettingField::WeeksPerYear]);
    assert_eq!(
        corrected(hours(32), 44),
        [
            WorkSettingField::HoursPerWeek,
            WorkSettingField::WeeksPerYear
        ]
    );
}
