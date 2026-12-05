//! The use cases of the settings of the work in memory (CPT-12.2 AC4): each value set from a day,
//! corrected and removed, read again through the read of its setting, today at the venue or on the
//! day asked, each journaled with its value before and after; and each refusal on its field,
//! naming the rule, writing nothing. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, WriteFailure};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use comptoir_profitability::testing::{
    InMemoryWorkSettings, a_production_hours_id, a_target_hourly_rate_id, production_hours_from,
    target_hourly_rate_from,
};
use comptoir_profitability::{
    CorrectProductionHoursRequest, CorrectTargetHourlyRateRequest, HOURS_PER_WEEK_MESSAGE,
    MissingWorkSetting, PRODUCTION_HOURS_OBJECT_KIND, ProductionHours, RATE_NOT_ABOVE_ZERO_MESSAGE,
    ReadWorkSettingPorts, RemoveProductionHoursRequest, RemoveTargetHourlyRateRequest,
    SetProductionHoursRequest, SetTargetHourlyRateRequest, TARGET_HOURLY_RATE_OBJECT_KIND,
    TargetHourlyRate, WEEKS_PER_YEAR_MESSAGE, WorkSetting, WorkSettingField, WorkSettingOnADay,
    WorkSettingOutcome, WorkSettingPorts, WorkSettingWithIdsPorts, correct_production_hours,
    correct_target_hourly_rate, date_already_has_a_value_message, read_production_hours,
    read_target_hourly_rate, remove_production_hours, remove_target_hourly_rate,
    set_production_hours, set_target_hourly_rate, unknown_dated_value_message,
};
use serde_json::{Value, json};
use uuid::Uuid;

type Unit = InMemoryWriteUnit<InMemoryWorkSettings>;
type Written<T> = Result<T, Refusal<WorkSettingOutcome>>;

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn hours(whole: i64) -> Ratio {
    Ratio::of(whole, 1)
}

fn a_unit() -> Unit {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(InMemoryWorkSettings::default(), recorder)
}

/// The venue in Paris, one hour ahead of UTC in winter, on 5 December 2026.
fn in_paris_on_5_december() -> FixedStationTime {
    FixedStationTime::at(time("2026-12-05T10:00:00Z"), 1)
}

fn rate_on(unit: &Unit, day: Option<CalendarDay>) -> WorkSettingOnADay<TargetHourlyRate> {
    let station_time = in_paris_on_5_december();
    let ports = ReadWorkSettingPorts {
        settings: unit,
        station_time: &station_time,
    };
    at_once(read_target_hourly_rate(ports, day)).unwrap_or_else(|e| panic!("the rate: {e}"))
}

fn hours_on(unit: &Unit, day: Option<CalendarDay>) -> WorkSettingOnADay<ProductionHours> {
    let station_time = in_paris_on_5_december();
    let ports = ReadWorkSettingPorts {
        settings: unit,
        station_time: &station_time,
    };
    at_once(read_production_hours(ports, day))
        .unwrap_or_else(|e| panic!("the production hours: {e}"))
}

/// The amount of the rate today at the venue, or the rate missing.
fn rate_today(unit: &Unit) -> Result<Amount, MissingWorkSetting> {
    rate_on(unit, None)
        .value
        .map(|rate| rate.value().amount().clone())
}

/// The hours of a month of the production hours today at the venue, or the hours missing.
fn hours_today(unit: &Unit) -> Result<Ratio, MissingWorkSetting> {
    hours_on(unit, None)
        .value
        .map(|hours| hours.value().hours_of_a_month())
}

fn written<T>(result: Result<Written<T>, WriteFailure<InMemoryFailure>>) -> Written<T> {
    result.unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn set_rate(unit: &Unit, number: u16, date: &str, cents: i64) -> Written<()> {
    let ids = TheseIds::new([Uuid::from(a_target_hourly_rate_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = SetTargetHourlyRateRequest {
        date: day(date),
        amount: Amount::of_cents(cents),
        actor: Actor::Person,
    };
    written(at_once(set_target_hourly_rate(ports, request))).map(|_| ())
}

fn correct_rate(unit: &Unit, number: u16, cents: i64) -> Written<()> {
    let request = CorrectTargetHourlyRateRequest {
        id: a_target_hourly_rate_id(number),
        amount: Amount::of_cents(cents),
        actor: Actor::Person,
    };
    let ports = WorkSettingPorts { writes: unit };
    written(at_once(correct_target_hourly_rate(ports, request))).map(|_| ())
}

fn remove_rate(unit: &Unit, number: u16) -> Written<()> {
    let request = RemoveTargetHourlyRateRequest {
        id: a_target_hourly_rate_id(number),
        actor: Actor::Person,
    };
    written(at_once(remove_target_hourly_rate(
        WorkSettingPorts { writes: unit },
        request,
    )))
}

fn set_hours(unit: &Unit, number: u16, date: &str, (per_week, weeks): (Ratio, u32)) -> Written<()> {
    let ids = TheseIds::new([Uuid::from(a_production_hours_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: unit,
        ids: &ids,
    };
    let request = SetProductionHoursRequest {
        date: day(date),
        hours_per_week: per_week,
        weeks_per_year: weeks,
        actor: Actor::Person,
    };
    written(at_once(set_production_hours(ports, request))).map(|_| ())
}

fn correct_hours(unit: &Unit, number: u16, (per_week, weeks): (Ratio, u32)) -> Written<()> {
    let request = CorrectProductionHoursRequest {
        id: a_production_hours_id(number),
        hours_per_week: per_week,
        weeks_per_year: weeks,
        actor: Actor::Person,
    };
    let ports = WorkSettingPorts { writes: unit };
    written(at_once(correct_production_hours(ports, request))).map(|_| ())
}

fn remove_hours(unit: &Unit, number: u16) -> Written<()> {
    let request = RemoveProductionHoursRequest {
        id: a_production_hours_id(number),
        actor: Actor::Person,
    };
    written(at_once(remove_production_hours(
        WorkSettingPorts { writes: unit },
        request,
    )))
}

/// The last entry kept: its kind, its object, its action and its fields.
fn last_entry(unit: &Unit) -> (String, String, ChangeAction, Vec<FieldChange>) {
    let recorded = unit.recorded();
    let last = recorded.last().expect("an entry");
    (
        last.entry.object_kind().to_string(),
        last.entry.object_id().to_string(),
        last.entry.action(),
        last.entry.fields().to_vec(),
    )
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn of_rate(number: u16) -> String {
    a_target_hourly_rate_id(number).to_string()
}

fn of_hours(number: u16) -> String {
    a_production_hours_id(number).to_string()
}

#[test]
fn ac4_a_rate_set_corrected_and_removed_through_its_use_case_is_read_again_and_journaled_before_and_after()
 {
    let unit = a_unit();
    let rate_kind = TARGET_HOURLY_RATE_OBJECT_KIND.to_string();

    accepted(set_rate(&unit, 1, "2026-09-01", 1800));
    let after_the_first = rate_today(&unit);
    let first_entry = last_entry(&unit);
    accepted(set_rate(&unit, 2, "2026-11-01", 2000));
    let after_the_second = rate_on(&unit, None);
    accepted(correct_rate(&unit, 2, 2150));
    let after_the_correction = rate_today(&unit);
    let correction_entry = last_entry(&unit);
    accepted(remove_rate(&unit, 2));
    let after_the_removal = rate_on(&unit, None);
    let removal_entry = last_entry(&unit);

    assert_eq!(after_the_first, Ok(Amount::of_cents(1800)));
    assert_eq!(
        first_entry,
        (
            rate_kind.clone(),
            of_rate(1),
            ChangeAction::Created,
            vec![
                FieldChange::created("date", json!("2026-09-01")),
                FieldChange::created("amount", ratio("18", "1")),
            ]
        )
    );
    assert_eq!(after_the_second.day, day("2026-12-05"));
    assert_eq!(
        after_the_second.value,
        Ok(target_hourly_rate_from(2, "2026-11-01", 2000))
    );
    let held: Vec<(CalendarDay, Option<CalendarDay>)> = after_the_second
        .history
        .iter()
        .map(|held| (held.from, held.until))
        .collect();
    assert_eq!(
        held,
        [
            (day("2026-11-01"), None),
            (day("2026-09-01"), Some(day("2026-10-31")))
        ]
    );
    assert_eq!(after_the_correction, Ok(Amount::of_cents(2150)));
    assert_eq!(
        correction_entry,
        (
            rate_kind.clone(),
            of_rate(2),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "amount",
                ratio("20", "1"),
                ratio("43", "2")
            )]
        )
    );
    assert_eq!(
        after_the_removal.value,
        Ok(target_hourly_rate_from(1, "2026-09-01", 1800))
    );
    assert_eq!(after_the_removal.history.len(), 1);
    assert_eq!(
        removal_entry,
        (
            rate_kind,
            of_rate(2),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("date", json!("2026-11-01")),
                FieldChange::deleted("amount", ratio("43", "2")),
            ]
        )
    );
}

#[test]
fn ac4_production_hours_set_corrected_and_removed_through_their_use_case_are_read_again_and_journaled_before_and_after()
 {
    let unit = a_unit();
    let hours_kind = PRODUCTION_HOURS_OBJECT_KIND.to_string();

    accepted(set_hours(&unit, 1, "2026-09-01", (hours(30), 46)));
    let after_the_first = hours_today(&unit);
    let first_entry = last_entry(&unit);
    accepted(correct_hours(&unit, 1, (Ratio::of(65, 2), 44)));
    let after_the_correction = hours_on(&unit, None);
    let correction_entry = last_entry(&unit);
    accepted(remove_hours(&unit, 1));
    let after_the_removal = hours_today(&unit);
    let removal_entry = last_entry(&unit);

    assert_eq!(after_the_first, Ok(hours(115)));
    assert_eq!(
        first_entry,
        (
            hours_kind.clone(),
            of_hours(1),
            ChangeAction::Created,
            vec![
                FieldChange::created("date", json!("2026-09-01")),
                FieldChange::created("hoursPerWeek", ratio("30", "1")),
                FieldChange::created("weeksPerYear", json!(46)),
            ]
        )
    );
    assert_eq!(
        after_the_correction.value,
        Ok(production_hours_from(1, "2026-09-01", Ratio::of(65, 2), 44))
    );
    assert_eq!(
        after_the_correction
            .value
            .map(|hours| hours.value().hours_of_a_month()),
        Ok(Ratio::of(715, 6))
    );
    assert_eq!(
        correction_entry,
        (
            hours_kind.clone(),
            of_hours(1),
            ChangeAction::Changed,
            vec![
                FieldChange::changed("hoursPerWeek", ratio("30", "1"), ratio("65", "2")),
                FieldChange::changed("weeksPerYear", json!(46), json!(44)),
            ]
        )
    );
    assert_eq!(
        after_the_removal,
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-12-05")
        })
    );
    assert_eq!(
        removal_entry,
        (
            hours_kind,
            of_hours(1),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("date", json!("2026-09-01")),
                FieldChange::deleted("hoursPerWeek", ratio("65", "2")),
                FieldChange::deleted("weeksPerYear", json!(44)),
            ]
        )
    );
}

#[test]
fn ac4_a_rate_not_above_zero_hours_or_weeks_out_of_bounds_and_a_second_value_on_a_day_are_refused_on_their_fields_and_write_nothing()
 {
    let unit = a_unit();
    accepted(set_rate(&unit, 1, "2026-09-01", 1800));
    accepted(set_hours(&unit, 1, "2026-09-01", (hours(30), 46)));
    let (rate_before, hours_before) = (rate_on(&unit, None), hours_on(&unit, None));
    let recorded = unit.recorded().len();

    let refusals = [
        set_rate(&unit, 2, "2026-10-01", 0),
        set_rate(&unit, 3, "2026-10-01", -1800),
        correct_rate(&unit, 1, 0),
        set_rate(&unit, 4, "2026-09-01", 2000),
        set_hours(&unit, 2, "2026-10-01", (hours(0), 46)),
        set_hours(&unit, 3, "2026-10-01", (hours(169), 46)),
        correct_hours(&unit, 1, (Ratio::of(-30, 1), 46)),
        set_hours(&unit, 4, "2026-10-01", (hours(30), 0)),
        correct_hours(&unit, 1, (hours(30), 53)),
        set_hours(&unit, 5, "2026-09-01", (hours(35), 46)),
    ];

    let said: Vec<(Option<WorkSettingField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    let september = day("2026-09-01");
    assert_eq!(
        said,
        [
            on(WorkSettingField::Amount, RATE_NOT_ABOVE_ZERO_MESSAGE),
            on(WorkSettingField::Amount, RATE_NOT_ABOVE_ZERO_MESSAGE),
            on(WorkSettingField::Amount, RATE_NOT_ABOVE_ZERO_MESSAGE),
            on(
                WorkSettingField::Date,
                &date_already_has_a_value_message(WorkSetting::TargetHourlyRate, &september)
            ),
            on(WorkSettingField::HoursPerWeek, HOURS_PER_WEEK_MESSAGE),
            on(WorkSettingField::HoursPerWeek, HOURS_PER_WEEK_MESSAGE),
            on(WorkSettingField::HoursPerWeek, HOURS_PER_WEEK_MESSAGE),
            on(WorkSettingField::WeeksPerYear, WEEKS_PER_YEAR_MESSAGE),
            on(WorkSettingField::WeeksPerYear, WEEKS_PER_YEAR_MESSAGE),
            on(
                WorkSettingField::Date,
                &date_already_has_a_value_message(WorkSetting::ProductionHours, &september)
            ),
        ]
    );
    assert_eq!(rate_on(&unit, None), rate_before);
    assert_eq!(hours_on(&unit, None), hours_before);
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn refuses_to_correct_or_remove_a_value_the_setting_does_not_have_and_writes_nothing() {
    let unit = a_unit();
    accepted(set_rate(&unit, 1, "2026-09-01", 1800));
    let recorded = unit.recorded().len();

    let refusals = [
        correct_rate(&unit, 9, 2000),
        remove_rate(&unit, 9),
        correct_hours(&unit, 9, (hours(30), 46)),
        remove_hours(&unit, 9),
    ];

    let said: Vec<(WorkSettingOutcome, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome, refusal.message)
        })
        .collect();
    let unknown = |setting, id: String| {
        (
            WorkSettingOutcome::UnknownDatedValue { setting },
            unknown_dated_value_message(setting, id),
        )
    };
    assert_eq!(
        said,
        [
            unknown(WorkSetting::TargetHourlyRate, of_rate(9)),
            unknown(WorkSetting::TargetHourlyRate, of_rate(9)),
            unknown(WorkSetting::ProductionHours, of_hours(9)),
            unknown(WorkSetting::ProductionHours, of_hours(9)),
        ]
    );
    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn a_correction_to_the_value_it_had_records_nothing() {
    let unit = a_unit();
    accepted(set_rate(&unit, 1, "2026-09-01", 1800));
    accepted(set_hours(&unit, 1, "2026-09-01", (hours(30), 46)));
    let recorded = unit.recorded().len();

    accepted(correct_rate(&unit, 1, 1800));
    accepted(correct_hours(&unit, 1, (Ratio::of(60, 2), 46)));

    assert_eq!(unit.recorded().len(), recorded);
}

#[test]
fn reads_each_setting_today_at_the_venue_or_on_the_day_asked_and_says_when_it_is_missing() {
    let unit = a_unit();

    let nothing_yet = (rate_on(&unit, None), hours_on(&unit, None));
    accepted(set_rate(&unit, 1, "2026-09-01", 1800));
    accepted(set_rate(&unit, 2, "2026-11-01", 2000));
    accepted(set_hours(&unit, 1, "2026-12-07", (hours(30), 46)));

    assert_eq!(nothing_yet.0.day, day("2026-12-05"));
    assert_eq!(
        (nothing_yet.0.value, nothing_yet.0.history),
        (
            Err(MissingWorkSetting {
                setting: WorkSetting::TargetHourlyRate,
                day: day("2026-12-05")
            }),
            vec![]
        )
    );
    assert_eq!(
        nothing_yet.1.value.map(|_| ()),
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-12-05")
        })
    );
    let rate_of = |on: &str| {
        rate_on(&unit, Some(day(on)))
            .value
            .map(|rate| rate.value().amount().clone())
    };
    assert_eq!(rate_of("2026-10-31"), Ok(Amount::of_cents(1800)));
    assert_eq!(rate_of("2026-11-01"), Ok(Amount::of_cents(2000)));
    assert_eq!(
        rate_of("2026-08-31"),
        Err(MissingWorkSetting {
            setting: WorkSetting::TargetHourlyRate,
            day: day("2026-08-31")
        })
    );
    let hours_today = hours_on(&unit, None);
    assert_eq!(
        hours_today.value.map(|_| ()),
        Err(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: day("2026-12-05")
        })
    );
    assert_eq!(hours_today.history.len(), 1);
    assert_eq!(
        hours_on(&unit, Some(day("2026-12-07")))
            .value
            .map(|hours| hours.value().hours_of_a_month()),
        Ok(hours(115))
    );
}
