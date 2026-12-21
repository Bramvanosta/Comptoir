//! The contract suite of the ports of the forecast that a store answers, written once and run on
//! every adapter: the store in memory and, from CPT-27.20, that of the database. An adapter gives a
//! harness: an empty store, the unit that writes into it, composed with the clock, the identifiers
//! and the station of the case, a failure of its own, and the entries it kept, read back as it
//! stores them. Each case takes a harness of its own. The names of the cases are written once, in
//! `forecast_contract!`, which an adapter's test file calls with its harness and the form of its
//! tests: a case added to the suite runs on every adapter. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome,
    RecordedEntry, WriteFailure, WriteUnit, journaled_ratio,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{InMemoryForecast, a_forecast, a_forecast_id};
use crate::{
    ChangeForecastOutcome, ChangeForecastPorts, ChangeForecastRequest, ContributionBase,
    FORECAST_OBJECT_KIND, Forecast, ForecastAddition, ForecastChange, ForecastChanging,
    ForecastField, ForecastId, ForecastReading, ForecastRepository, Month, RATE_MESSAGE,
    StartForecastPorts, StartForecastRequest, start_forecast,
};

/// What the contract needs of an adapter of the ports of the forecast.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ForecastHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ForecastRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ForecastReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the forecast in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemory {
    unit: InMemoryWriteUnit<InMemoryForecast>,
}

impl ForecastHarness for InMemory {
    type Error = InMemoryFailure;
    type Stores = InMemoryForecast;
    type Unit = InMemoryWriteUnit<InMemoryForecast>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryForecast::default().unit(recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The time of the entries of these cases.
pub const NOW: &str = "2026-12-21T09:00:00.123Z";

/// A recorder at the time of these cases, on the example station, its entries under identifiers
/// in order.
pub fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

fn month(year: i32, month: u32) -> Month {
    Month::of(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

fn another_forecast_id() -> ForecastId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f02).into()
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// An example forecast with every setting given: hours that differ from a month to the next, so
/// that an adapter that mixes them up fails, a rate and a pay with their cents, a fall of the third
/// year.
fn a_forecast_with_every_setting() -> Forecast {
    let hours =
        [230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241].map(|h| Ratio::of(h, 2));
    a_forecast()
        .from(month(2027, 3))
        .contributing(Ratio::of(2205, 100), ContributionBase::Result)
        .aiming_for(Amount::of_cents(180_050))
        .working(hours)
        .changing_the_years_by(Ratio::from(12), Ratio::of(-55, 10))
        .build()
}

/// The person at the station.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: ForecastHarness>() -> H {
    H::new(recorder()).await
}

async fn read<H: ForecastHarness>(harness: &H) -> Option<Forecast> {
    harness
        .unit()
        .find_forecast()
        .await
        .unwrap_or_else(|e| panic!("the forecast: {e}"))
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: FORECAST_OBJECT_KIND.to_string(),
        object_id: a_forecast_id().to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: ForecastHarness, R>(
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

async fn started<H: ForecastHarness>(harness: &H) -> Forecast {
    let station_time = FixedStationTime::at(time(NOW), 1);
    let ports = StartForecastPorts {
        writes: harness.unit(),
        station_time: &station_time,
    };
    let request = StartForecastRequest {
        id: a_forecast_id(),
        first_month: None,
        actor: the_person(),
    };
    start_forecast(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the forecast started: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

async fn changed<H: ForecastHarness>(
    harness: &H,
    change: ForecastChange,
) -> Result<ForecastChanging, Refusal<ChangeForecastOutcome>> {
    let ports = ChangeForecastPorts {
        writes: harness.unit(),
    };
    let request = ChangeForecastRequest {
        change,
        actor: the_person(),
    };
    crate::change_forecast(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the forecast changed: {e}"))
}

/// Each entry kept: its action and its fields, in the order of their recording.
async fn journaled<H: ForecastHarness>(harness: &H) -> Vec<(ChangeAction, Vec<FieldChange>)> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .map(|r| {
            assert_eq!(r.entry.object_kind(), FORECAST_OBJECT_KIND);
            assert_eq!(r.entry.object_id(), a_forecast_id().to_string());
            (r.entry.action(), r.entry.fields().to_vec())
        })
        .collect()
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

// The repository of the forecast.

/// The station has no forecast before one is added, read outside a unit as for a change.
pub async fn reads_no_forecast_before_one_is_added<H: ForecastHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(read(&harness).await, None);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_forecast_for_change().await
    })
    .await;
    assert_eq!(for_a_change, None);
}

/// Keeps a forecast with every setting and reads it back as it was added, the hours of each month
/// in their order.
pub async fn keeps_a_forecast_with_every_setting_as_it_was_added<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let forecast = a_forecast_with_every_setting();

    let addition = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&forecast).await
    })
    .await;

    assert_eq!(addition, ForecastAddition::Added);
    assert_eq!(read(&harness).await, Some(forecast));
}

/// A station keeps one forecast: a second one added is refused as a value, the first kept.
pub async fn refuses_a_second_forecast_and_keeps_the_first<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let first = a_forecast().build();
    let second = a_forecast_with_every_setting().description();
    let second = Forecast::define(crate::ForecastDescription {
        id: another_forecast_id(),
        ..second
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let first = stores.add_forecast(&first).await?;
        let second = stores.add_forecast(&second).await?;
        Ok((first, second))
    })
    .await;

    assert_eq!(
        additions,
        (ForecastAddition::Added, ForecastAddition::AlreadyStarted)
    );
    assert_eq!(read(&harness).await, Some(first));
}

/// A replacement or a removal of a forecast the station does not have says so and changes nothing;
/// one of the forecast kept replaces it, every setting with it, or removes it.
pub async fn replaces_and_removes_only_the_forecast_that_has_its_identifier<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let forecast = a_forecast().build();
    let changed = a_forecast_with_every_setting();
    let other = a_forecast().with_id(another_forecast_id()).build();

    let before = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let replaced = stores.replace_forecast(&changed).await?;
        let removed = stores.remove_forecast(a_forecast_id()).await?;
        Ok((replaced, removed))
    })
    .await;
    let replaced = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&forecast).await?;
        let other = stores.replace_forecast(&other).await?;
        let changed = stores.replace_forecast(&changed).await?;
        Ok((other, changed))
    })
    .await;
    let kept = read(&harness).await;
    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let other = stores.remove_forecast(another_forecast_id()).await?;
        let removed = stores.remove_forecast(a_forecast_id()).await?;
        Ok((other, removed))
    })
    .await;

    assert_eq!(before, (false, false));
    assert_eq!(replaced, (false, true));
    assert_eq!(kept, Some(changed));
    assert_eq!(removed, (false, true));
    assert_eq!(read(&harness).await, None);
}

/// A unit that fails after it added the forecast and recorded its entry keeps neither.
pub async fn keeps_neither_the_forecast_nor_an_entry_when_the_work_fails_after_both<
    H: ForecastHarness,
>() {
    let harness = harness::<H>().await;
    let forecast = a_forecast().build();

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_forecast(&forecast).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(read(&harness).await, None);
    assert!(harness.recorded().await.is_empty());
}

// The forecast written through its use cases.

/// The forecast started is kept as it starts, its entry holding every setting.
pub async fn starts_the_forecast_journaled_with_every_setting<H: ForecastHarness>() {
    let harness = harness::<H>().await;

    let forecast = started(&harness).await;

    assert_eq!(read(&harness).await, Some(forecast));
    assert_eq!(
        journaled(&harness).await,
        [(
            ChangeAction::Created,
            vec![
                FieldChange::created("firstMonth", json!("2027-01")),
                FieldChange::created("contributionRate", Value::Null),
                FieldChange::created("contributionBase", json!("turnover")),
                FieldChange::created("netPayAimedFor", Value::Null),
                FieldChange::created("hours", Value::Null),
                FieldChange::created("changeOfTheSecondYear", ratio("0", "1")),
                FieldChange::created("changeOfTheThirdYear", ratio("0", "1")),
            ]
        )]
    );
}

/// Settings changed are kept, their entry holding each before and after; a change that changes
/// nothing records nothing, and a refused one writes nothing.
pub async fn changes_the_settings_journaled_before_and_after<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;

    let every = a_forecast_with_every_setting();
    let change = ForecastChange {
        first_month: Some(every.first_month()),
        contribution_rate: Some(every.contribution_rate().cloned()),
        contribution_base: Some(every.contribution_base()),
        net_pay_aimed_for: Some(every.net_pay_aimed_for().cloned()),
        hours: Some(every.hours().cloned()),
        change_of_the_second_year: Some(every.change_of_the_second_year().clone()),
        change_of_the_third_year: Some(every.change_of_the_third_year().clone()),
    };
    let first = changed(&harness, change.clone()).await;
    let again = changed(&harness, change).await;
    let refused = changed(
        &harness,
        ForecastChange {
            net_pay_aimed_for: Some(Some(euros(1_000))),
            contribution_rate: Some(Some(Ratio::from(100))),
            ..ForecastChange::default()
        },
    )
    .await;

    let fields_of = |changing: Result<ForecastChanging, _>| changing.map(|c| c.changed_fields).ok();
    assert_eq!(fields_of(first), Some(ForecastField::ALL.to_vec()));
    assert_eq!(fields_of(again), Some(Vec::new()));
    assert_eq!(
        refused.map_err(|refusal| (refusal.outcome, refusal.message)),
        Err((ChangeForecastOutcome::InvalidRate, RATE_MESSAGE.to_string()))
    );
    assert_eq!(read(&harness).await, Some(every));
    let entries = journaled(&harness).await;
    assert_eq!(entries.len(), 2);
    let hours: Vec<Value> = (230..242)
        .map(|h| journaled_ratio(Some(&Ratio::of(h, 2))))
        .collect();
    assert_eq!(
        entries
            .last()
            .map(|(action, fields)| (*action, fields.clone())),
        Some((
            ChangeAction::Changed,
            vec![
                FieldChange::changed("firstMonth", json!("2027-01"), json!("2027-03")),
                FieldChange::changed("contributionRate", Value::Null, ratio("441", "20")),
                FieldChange::changed("contributionBase", json!("turnover"), json!("result")),
                FieldChange::changed("netPayAimedFor", Value::Null, ratio("3601", "2")),
                FieldChange::changed("hours", Value::Null, Value::Array(hours)),
                FieldChange::changed("changeOfTheSecondYear", ratio("0", "1"), ratio("12", "1")),
                FieldChange::changed("changeOfTheThirdYear", ratio("0", "1"), ratio("-11", "2")),
            ]
        ))
    );
}

/// A change of a forecast the station has not started is refused, and nothing is written.
pub async fn refuses_a_change_before_the_forecast_is_started<H: ForecastHarness>() {
    let harness = harness::<H>().await;

    let refusal = changed(
        &harness,
        ForecastChange {
            net_pay_aimed_for: Some(Some(euros(1_800))),
            ..ForecastChange::default()
        },
    )
    .await
    .expect_err("no forecast");

    assert_eq!(refusal.outcome, ChangeForecastOutcome::NoForecast);
    assert_eq!(read(&harness).await, None);
    assert!(harness.recorded().await.is_empty());
}

/// The tests of every case of this suite for a harness: `forecast_contract!(Harness, #[test] with
/// at_once)` or `forecast_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! forecast_contract {
    ($($form:tt)*) => {
        $crate::__forecast_contract_tests!([$($form)*];
            reads_no_forecast_before_one_is_added,
            keeps_a_forecast_with_every_setting_as_it_was_added,
            refuses_a_second_forecast_and_keeps_the_first,
            replaces_and_removes_only_the_forecast_that_has_its_identifier,
            keeps_neither_the_forecast_nor_an_entry_when_the_work_fails_after_both,
            starts_the_forecast_journaled_with_every_setting,
            changes_the_settings_journaled_before_and_after,
            refuses_a_change_before_the_forecast_is_started,
        );
    };
}

/// The tests of the cases of the suite, for a harness, in one of two forms: `async` tests under an
/// attribute that runs them (`#[tokio::test] async`), or tests that run each case with a function
/// (`#[test] with at_once`).
#[doc(hidden)]
#[macro_export]
macro_rules! __forecast_contract_tests {
    ([$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::contract::$case::<$harness>().await;
            }
        )*
    };
    ([$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::contract::$case::<$harness>());
            }
        )*
    };
}
