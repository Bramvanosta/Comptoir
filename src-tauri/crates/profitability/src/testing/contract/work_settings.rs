//! The contract of the settings of the work, the target hourly rate and the production hours:
//! their repository and their read, and their writes with their entries through the use cases
//! (CPT-12.2 AC4). Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};
use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{WorkSettingsHarness, recorder};
use crate::testing::{
    a_production_hours_id, a_target_hourly_rate_id, production_hours_from, target_hourly_rate_from,
};
use crate::{
    CorrectProductionHoursRequest, CorrectTargetHourlyRateRequest, Dated, DatedValueAddition,
    HOURS_PER_WEEK_MESSAGE, PRODUCTION_HOURS_OBJECT_KIND, ProductionHours,
    RATE_NOT_ABOVE_ZERO_MESSAGE, RemoveProductionHoursRequest, RemoveTargetHourlyRateRequest,
    SetProductionHoursRequest, SetTargetHourlyRateRequest, TARGET_HOURLY_RATE_OBJECT_KIND,
    TargetHourlyRate, WEEKS_PER_YEAR_MESSAGE, WorkSetting, WorkSettingField, WorkSettingOutcome,
    WorkSettingPorts, WorkSettingReading, WorkSettingRepository, WorkSettingWithIdsPorts,
    correct_production_hours, correct_target_hourly_rate, date_already_has_a_value_message,
    remove_production_hours, remove_target_hourly_rate, set_production_hours,
    set_target_hourly_rate,
};

type Written<T> = Result<T, Refusal<WorkSettingOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn hours(whole: i64) -> Ratio {
    Ratio::of(whole, 1)
}

/// A number as the change journal keeps a ratio, its exact fraction written in full.
fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The person at the station, who types the settings.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: WorkSettingsHarness>() -> H {
    H::new(recorder()).await
}

/// The dated rates kept, from the latest, read outside a unit.
async fn rates<H: WorkSettingsHarness>(harness: &H) -> Vec<Dated<TargetHourlyRate>> {
    let history = harness.unit().target_hourly_rate_history().await;
    history
        .unwrap_or_else(|e| panic!("the rates: {e}"))
        .values()
        .to_vec()
}

/// The dated production hours kept, from the latest, read outside a unit.
async fn production_hours<H: WorkSettingsHarness>(harness: &H) -> Vec<Dated<ProductionHours>> {
    let history = harness.unit().production_hours_history().await;
    history
        .unwrap_or_else(|e| panic!("the production hours: {e}"))
        .values()
        .to_vec()
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: TARGET_HOURLY_RATE_OBJECT_KIND.to_string(),
        object_id: a_target_hourly_rate_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: WorkSettingsHarness, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R {
    let actor = the_person();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Each entry kept: its kind, its object, its action and its fields, in the order of their
/// recording, each made by the person.
async fn journaled<H: WorkSettingsHarness>(harness: &H) -> Vec<Entry> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .map(|r| {
            assert_eq!(r.entry.actor(), &the_person());
            (
                r.entry.object_kind().to_string(),
                r.entry.object_id().to_string(),
                r.entry.action(),
                r.entry.fields().to_vec(),
            )
        })
        .collect()
}

fn rate_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = a_target_hourly_rate_id(number).to_string();
    (
        TARGET_HOURLY_RATE_OBJECT_KIND.to_string(),
        id,
        action,
        fields,
    )
}

fn hours_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = a_production_hours_id(number).to_string();
    (PRODUCTION_HOURS_OBJECT_KIND.to_string(), id, action, fields)
}

async fn rate_set<H: WorkSettingsHarness>(
    harness: &H,
    number: u16,
    date: &str,
    cents: i64,
) -> Written<Dated<TargetHourlyRate>> {
    let ids = TheseIds::new([Uuid::from(a_target_hourly_rate_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = SetTargetHourlyRateRequest {
        date: day(date),
        amount: Amount::of_cents(cents),
        actor: the_person(),
    };
    set_target_hourly_rate(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the rate set: {e}"))
}

async fn rate_corrected<H: WorkSettingsHarness>(
    harness: &H,
    number: u16,
    cents: i64,
) -> Written<Dated<TargetHourlyRate>> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = CorrectTargetHourlyRateRequest {
        id: a_target_hourly_rate_id(number),
        amount: Amount::of_cents(cents),
        actor: the_person(),
    };
    correct_target_hourly_rate(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the rate corrected: {e}"))
}

async fn rate_removed<H: WorkSettingsHarness>(harness: &H, number: u16) -> Written<()> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = RemoveTargetHourlyRateRequest {
        id: a_target_hourly_rate_id(number),
        actor: the_person(),
    };
    remove_target_hourly_rate(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the rate removed: {e}"))
}

async fn hours_set<H: WorkSettingsHarness>(
    harness: &H,
    number: u16,
    date: &str,
    (hours_per_week, weeks_per_year): (Ratio, u32),
) -> Written<Dated<ProductionHours>> {
    let ids = TheseIds::new([Uuid::from(a_production_hours_id(number))]);
    let ports = WorkSettingWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = SetProductionHoursRequest {
        date: day(date),
        hours_per_week,
        weeks_per_year,
        actor: the_person(),
    };
    set_production_hours(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the production hours set: {e}"))
}

async fn hours_corrected<H: WorkSettingsHarness>(
    harness: &H,
    number: u16,
    (hours_per_week, weeks_per_year): (Ratio, u32),
) -> Written<Dated<ProductionHours>> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = CorrectProductionHoursRequest {
        id: a_production_hours_id(number),
        hours_per_week,
        weeks_per_year,
        actor: the_person(),
    };
    correct_production_hours(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the production hours corrected: {e}"))
}

async fn hours_removed<H: WorkSettingsHarness>(harness: &H, number: u16) -> Written<()> {
    let ports = WorkSettingPorts {
        writes: harness.unit(),
    };
    let request = RemoveProductionHoursRequest {
        id: a_production_hours_id(number),
        actor: the_person(),
    };
    remove_production_hours(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the production hours removed: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository of the settings of the work.

/// No value of either setting is kept before one is added, read outside a unit as for a change.
pub async fn reads_no_work_setting_before_one_is_added<H: WorkSettingsHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(rates(&harness).await, []);
    assert_eq!(production_hours(&harness).await, []);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let rates = stores.find_target_hourly_rate_history_for_change().await?;
        let hours = stores.find_production_hours_history_for_change().await?;
        Ok((rates.values().len(), hours.values().len()))
    })
    .await;
    assert_eq!(for_a_change, (0, 0));
}

/// Keeps dated rates and production hours, a fraction of an hour exact, and reads them back as
/// they were added, from the latest, outside a unit as for a change.
pub async fn keeps_dated_rates_and_production_hours_from_the_latest_as_they_were_added<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    let september = target_hourly_rate_from(1, "2026-09-01", 1800);
    let november = target_hourly_rate_from(2, "2026-11-01", 2000);
    let thirty = production_hours_from(1, "2026-09-01", hours(30), 46);
    let half_hours = production_hours_from(2, "2027-01-04", Ratio::of(75, 2), 44);

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_target_hourly_rate(&september).await?,
            stores.add_target_hourly_rate(&november).await?,
            stores.add_production_hours(&half_hours).await?,
            stores.add_production_hours(&thirty).await?,
        ))
    })
    .await;

    let added = DatedValueAddition::Added;
    assert_eq!(additions, (added, added, added, added));
    let expected_rates = [november, september];
    let expected_hours = [half_hours, thirty];
    assert_eq!(rates(&harness).await, expected_rates);
    assert_eq!(production_hours(&harness).await, expected_hours);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let rates = stores.find_target_hourly_rate_history_for_change().await?;
        let hours = stores.find_production_hours_history_for_change().await?;
        Ok((rates.values().to_vec(), hours.values().to_vec()))
    })
    .await;
    assert_eq!(
        for_a_change,
        (expected_rates.to_vec(), expected_hours.to_vec())
    );
}

/// A setting has one value per day: a second one from a day that has one is refused as a value,
/// the first kept; one of the other setting on that day is kept.
pub async fn refuses_a_second_value_of_a_setting_on_a_day_that_has_one_and_keeps_the_first<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    let rate = target_hourly_rate_from(1, "2026-09-01", 1800);
    let same_day_rate = target_hourly_rate_from(2, "2026-09-01", 2000);
    let hours_that_day = production_hours_from(1, "2026-09-01", hours(30), 46);
    let same_day_hours = production_hours_from(2, "2026-09-01", hours(35), 46);

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_target_hourly_rate(&rate).await?,
            stores.add_target_hourly_rate(&same_day_rate).await?,
            stores.add_production_hours(&hours_that_day).await?,
            stores.add_production_hours(&same_day_hours).await?,
        ))
    })
    .await;

    let (added, refused) = (
        DatedValueAddition::Added,
        DatedValueAddition::DateAlreadyHasAValue,
    );
    assert_eq!(additions, (added, refused, added, refused));
    assert_eq!(rates(&harness).await, [rate]);
    assert_eq!(production_hours(&harness).await, [hours_that_day]);
}

/// A dated value replaced or removed says so; one with an identifier no value has says it was
/// not, and nothing changes.
pub async fn replaces_and_removes_a_dated_value_and_says_when_none_has_its_identifier<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    let september = target_hourly_rate_from(1, "2026-09-01", 1800);
    let november = target_hourly_rate_from(2, "2026-11-01", 2000);
    let november_corrected = target_hourly_rate_from(2, "2026-11-01", 2100);
    let unknown_rate = target_hourly_rate_from(9, "2026-12-01", 2200);
    let thirty = production_hours_from(1, "2026-09-01", hours(30), 46);
    let thirty_corrected = production_hours_from(1, "2026-09-01", hours(32), 45);
    let unknown_hours = production_hours_from(9, "2026-12-01", hours(20), 40);

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_target_hourly_rate(&september).await?;
        stores.add_target_hourly_rate(&november).await?;
        stores.add_production_hours(&thirty).await?;
        Ok([
            stores.replace_target_hourly_rate(&unknown_rate).await?,
            stores
                .replace_target_hourly_rate(&november_corrected)
                .await?,
            stores
                .remove_target_hourly_rate(a_target_hourly_rate_id(9))
                .await?,
            stores
                .remove_target_hourly_rate(a_target_hourly_rate_id(1))
                .await?,
            stores.replace_production_hours(&unknown_hours).await?,
            stores.replace_production_hours(&thirty_corrected).await?,
            stores
                .remove_production_hours(a_production_hours_id(9))
                .await?,
        ])
    })
    .await;

    assert_eq!(answers, [false, true, false, true, false, true, false]);
    assert_eq!(rates(&harness).await, [november_corrected]);
    assert_eq!(production_hours(&harness).await, [thirty_corrected]);
    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .remove_production_hours(a_production_hours_id(1))
            .await
    })
    .await;
    assert!(removed);
    assert_eq!(production_hours(&harness).await, []);
}

/// A unit that fails after it kept a value and recorded its entry keeps neither.
pub async fn keeps_neither_a_value_nor_an_entry_when_the_work_fails_after_both<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    let rate = target_hourly_rate_from(1, "2026-09-01", 1800);
    let thirty = production_hours_from(1, "2026-09-01", hours(30), 46);

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_target_hourly_rate(&rate).await?;
                stores.add_production_hours(&thirty).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(rates(&harness).await, []);
    assert_eq!(production_hours(&harness).await, []);
    assert!(harness.recorded().await.is_empty());
}

// The settings written through their use cases.

/// AC4: a rate and production hours set from a day are read again as they were typed, the
/// journal holding the creation of each with every field.
pub async fn sets_a_rate_and_production_hours_from_a_day_each_journaled_with_every_field<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;

    let rate = accepted(rate_set(&harness, 1, "2026-09-01", 1800).await);
    let thirty = accepted(hours_set(&harness, 1, "2026-09-01", (Ratio::of(61, 2), 46)).await);

    let expected_rate = target_hourly_rate_from(1, "2026-09-01", 1800);
    let expected_hours = production_hours_from(1, "2026-09-01", Ratio::of(61, 2), 46);
    assert_eq!(rate, expected_rate);
    assert_eq!(thirty, expected_hours);
    assert_eq!(rates(&harness).await, [expected_rate]);
    assert_eq!(production_hours(&harness).await, [expected_hours]);
    assert_eq!(
        journaled(&harness).await,
        [
            rate_entry(
                1,
                ChangeAction::Created,
                vec![
                    FieldChange::created("date", json!("2026-09-01")),
                    FieldChange::created("amount", ratio("18", "1")),
                ]
            ),
            hours_entry(
                1,
                ChangeAction::Created,
                vec![
                    FieldChange::created("date", json!("2026-09-01")),
                    FieldChange::created("hoursPerWeek", ratio("61", "2")),
                    FieldChange::created("weeksPerYear", json!(46)),
                ]
            ),
        ]
    );
}

/// AC4: a rate and production hours corrected are read again with the change, their date kept,
/// the journal holding each field that differs before and after; the value they had keeps and
/// records nothing.
pub async fn corrects_a_rate_and_production_hours_journaled_before_and_after_and_records_nothing_for_the_value_they_had<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(rate_set(&harness, 1, "2026-09-01", 1800).await);
    accepted(hours_set(&harness, 1, "2026-09-01", (hours(30), 46)).await);

    let rate = accepted(rate_corrected(&harness, 1, 1850).await);
    let same_rate = accepted(rate_corrected(&harness, 1, 1850).await);
    let weeks = accepted(hours_corrected(&harness, 1, (hours(30), 44)).await);
    let both = accepted(hours_corrected(&harness, 1, (hours(32), 45)).await);
    let same_hours = accepted(hours_corrected(&harness, 1, (Ratio::of(64, 2), 45)).await);

    let expected_rate = target_hourly_rate_from(1, "2026-09-01", 1850);
    let expected_hours = production_hours_from(1, "2026-09-01", hours(32), 45);
    assert_eq!((&rate, &same_rate), (&expected_rate, &expected_rate));
    assert_eq!(weeks, production_hours_from(1, "2026-09-01", hours(30), 44));
    assert_eq!((&both, &same_hours), (&expected_hours, &expected_hours));
    assert_eq!(rates(&harness).await, [expected_rate]);
    assert_eq!(production_hours(&harness).await, [expected_hours]);
    let entries = journaled(&harness).await;
    assert_eq!(
        entries[2..],
        [
            rate_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "amount",
                    ratio("18", "1"),
                    ratio("37", "2")
                )]
            ),
            hours_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed("weeksPerYear", json!(46), json!(44))]
            ),
            hours_entry(
                1,
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("hoursPerWeek", ratio("30", "1"), ratio("32", "1")),
                    FieldChange::changed("weeksPerYear", json!(44), json!(45)),
                ]
            ),
        ]
    );
}

/// AC4: a rate and production hours removed are gone from their history, the days they held
/// taking the value before or none, the journal holding each deletion with the value it had.
pub async fn removes_a_rate_and_production_hours_each_journaled_with_the_value_it_had<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(rate_set(&harness, 1, "2026-09-01", 1800).await);
    accepted(rate_set(&harness, 2, "2026-11-01", 2000).await);
    accepted(hours_set(&harness, 1, "2026-09-01", (hours(30), 46)).await);

    accepted(rate_removed(&harness, 2).await);
    accepted(hours_removed(&harness, 1).await);

    assert_eq!(
        rates(&harness).await,
        [target_hourly_rate_from(1, "2026-09-01", 1800)]
    );
    assert_eq!(production_hours(&harness).await, []);
    let entries = journaled(&harness).await;
    assert_eq!(
        entries[3..],
        [
            rate_entry(
                2,
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("date", json!("2026-11-01")),
                    FieldChange::deleted("amount", ratio("20", "1")),
                ]
            ),
            hours_entry(
                1,
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("date", json!("2026-09-01")),
                    FieldChange::deleted("hoursPerWeek", ratio("30", "1")),
                    FieldChange::deleted("weeksPerYear", json!(46)),
                ]
            ),
        ]
    );
}

/// AC4: a rate of zero or below, hours per week of zero or above 168, weeks outside 1 to 52, and
/// a second value on a day that has one are each refused on its field, naming the rule, set or
/// corrected, and nothing is written.
pub async fn refuses_a_rate_not_above_zero_hours_or_weeks_out_of_bounds_and_a_second_value_on_a_day_on_their_fields<
    H: WorkSettingsHarness,
>() {
    let harness = harness::<H>().await;
    accepted(rate_set(&harness, 1, "2026-09-01", 1800).await);
    accepted(hours_set(&harness, 1, "2026-09-01", (hours(30), 46)).await);
    let (kept_rates, kept_hours) = (rates(&harness).await, production_hours(&harness).await);
    let recorded = harness.recorded().await.len();
    let over_a_week = Ratio::of(16801, 100);

    let refusals: Vec<Written<()>> = vec![
        rate_set(&harness, 2, "2026-10-01", 0).await.map(|_| ()),
        rate_set(&harness, 3, "2026-10-01", -1).await.map(|_| ()),
        rate_corrected(&harness, 1, 0).await.map(|_| ()),
        rate_set(&harness, 4, "2026-09-01", 2000).await.map(|_| ()),
        hours_set(&harness, 2, "2026-10-01", (hours(0), 46))
            .await
            .map(|_| ()),
        hours_set(&harness, 3, "2026-10-01", (over_a_week, 46))
            .await
            .map(|_| ()),
        hours_corrected(&harness, 1, (Ratio::of(-1, 2), 46))
            .await
            .map(|_| ()),
        hours_set(&harness, 4, "2026-10-01", (hours(30), 0))
            .await
            .map(|_| ()),
        hours_corrected(&harness, 1, (hours(30), 53))
            .await
            .map(|_| ()),
        hours_set(&harness, 5, "2026-09-01", (hours(35), 46))
            .await
            .map(|_| ()),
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
    assert_eq!(rates(&harness).await, kept_rates);
    assert_eq!(production_hours(&harness).await, kept_hours);
    assert_eq!(harness.recorded().await.len(), recorded);
}

/// The tests of every case of this suite for a harness: `work_settings_contract!(Harness, #[test]
/// with at_once)` or `work_settings_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! work_settings_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(work_settings; [$($form)*];
            reads_no_work_setting_before_one_is_added,
            keeps_dated_rates_and_production_hours_from_the_latest_as_they_were_added,
            refuses_a_second_value_of_a_setting_on_a_day_that_has_one_and_keeps_the_first,
            replaces_and_removes_a_dated_value_and_says_when_none_has_its_identifier,
            keeps_neither_a_value_nor_an_entry_when_the_work_fails_after_both,
            sets_a_rate_and_production_hours_from_a_day_each_journaled_with_every_field,
            corrects_a_rate_and_production_hours_journaled_before_and_after_and_records_nothing_for_the_value_they_had,
            removes_a_rate_and_production_hours_each_journaled_with_the_value_it_had,
            refuses_a_rate_not_above_zero_hours_or_weeks_out_of_bounds_and_a_second_value_on_a_day_on_their_fields,
        );
    };
}
