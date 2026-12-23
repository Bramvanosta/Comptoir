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

use super::a_loan;
use super::a_scenario;
use super::an_investment;
use super::{
    InMemoryForecast, InMemoryProducts, InMemoryVenue, a_channel_id, a_charge, a_forecast,
    a_forecast_id, a_sale, a_staff_member,
};
use crate::{
    AddChargeChangeRequest, AddChargeRequest, AddStaffMemberRequest, CHARGE_OBJECT_KIND,
    ChangeStaffMemberRequest, Charge, ChargeKind, ChargeReading, ChargeRepository, ChargeRequest,
    ChargeWritePorts, DatedChange, Estimate, FixedChargesOfTheVenue, NamedAddition,
    RemoveChargeChangeRequest, STAFF_MEMBER_OBJECT_KIND, SharedSales, StaffMember,
    StaffMemberChange, StaffMemberRequest, StaffReading, StaffRepository,
    TargetHourlyRateOfTheVenue, add_charge, add_charge_change, add_staff_member,
    change_staff_member, delete_charge, delete_staff_member, remove_charge_change,
};
use crate::{
    AddFinancingRequest, ChangeFinancingRequest, FINANCING_OBJECT_KIND, Financing, FinancingChange,
    FinancingKind, FinancingReading, FinancingRepository, FinancingRequest, add_financing,
    change_financing, delete_financing,
};
use crate::{
    AddInvestmentRequest, ChangeInvestmentRequest, INVESTMENT_OBJECT_KIND, Investment,
    InvestmentChange, InvestmentReading, InvestmentRepository, InvestmentRequest,
    InvestmentWritePorts, add_investment, change_investment, delete_investment,
};
use crate::{
    AddSalePorts, AddSaleRequest, AssumptionSource, BasketLine, ChangeForecastOutcome,
    ChangeForecastPorts, ChangeForecastRequest, ChangeSalePorts, ChangeSaleRequest,
    ContributionBase, FORECAST_OBJECT_KIND, Forecast, ForecastAddition, ForecastChange,
    ForecastChanging, ForecastField, ForecastId, ForecastReading, ForecastRepository, Helper,
    MarketAmount, MarketPieces, Month, PieceCost, Product, ProductForTheForecast,
    ProductsForTheForecast, RATE_MESSAGE, RecipeCost, RecipeId, SALE_OBJECT_KIND, Sale,
    SaleAddition, SaleChange, SaleId, SaleReading, SaleRepository, SaleRequest, SaleWay,
    SaleWritePorts, Season, StartForecastPorts, StartForecastRequest, add_sale, change_sale,
    delete_sale, start_forecast,
};
use crate::{
    AddScenarioChangeRequest, ChangeOfAScenario, CreateScenarioRequest,
    RemoveScenarioChangeRequest, RenameScenarioRequest, SCENARIO_OBJECT_KIND, SaleValue, Scenario,
    ScenarioChange, ScenarioReading, ScenarioRepository, ScenarioRequest, ScenarioWritePorts,
    add_scenario_change, create_scenario, delete_scenario, remove_scenario_change, rename_scenario,
};
use crate::{ProjectOfTheDossier, VatPeriod};
use comptoir_journal::testing::TheseIds;
use comptoir_kernel::CalendarDay;

/// What the contract needs of an adapter of the ports of the forecast.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ForecastHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ForecastRepository<Error = Self::Error>
        + SaleRepository<Error = Self::Error>
        + ChargeRepository<Error = Self::Error>
        + StaffRepository<Error = Self::Error>
        + InvestmentRepository<Error = Self::Error>
        + FinancingRepository<Error = Self::Error>
        + ScenarioRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ForecastReading<Error = Self::Error>
        + SaleReading<Error = Self::Error>
        + ChargeReading<Error = Self::Error>
        + StaffReading<Error = Self::Error>
        + InvestmentReading<Error = Self::Error>
        + FinancingReading<Error = Self::Error>
        + ScenarioReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
    /// The products of the forecast a case gives, as the adapter answers them.
    fn products(&self, given: InMemoryProducts)
    -> impl ProductsForTheForecast<Error = Self::Error>;
    /// The fixed charges and the target hourly rate of the venue a case gives, as the adapter
    /// answers them.
    fn venue(
        &self,
        given: InMemoryVenue,
    ) -> impl FixedChargesOfTheVenue<Error = Self::Error> + TargetHourlyRateOfTheVenue<Error = Self::Error>;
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

    fn products(
        &self,
        given: InMemoryProducts,
    ) -> impl ProductsForTheForecast<Error = InMemoryFailure> {
        given
    }

    fn venue(
        &self,
        given: InMemoryVenue,
    ) -> impl FixedChargesOfTheVenue<Error = InMemoryFailure>
    + TargetHourlyRateOfTheVenue<Error = InMemoryFailure> {
        given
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
/// year, an own contribution with its cents, and the presentation on two lines with the four facts
/// of the project, accented.
fn a_forecast_with_every_setting() -> Forecast {
    let hours =
        [230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241].map(|h| Ratio::of(h, 2));
    a_forecast()
        .from(month(2027, 3))
        .contributing(Ratio::of(2205, 100), ContributionBase::Result)
        .aiming_for(Amount::of_cents(180_050))
        .working(hours)
        .changing_the_years_by(Ratio::from(12), Ratio::of(-55, 10))
        .open(the_days_of_every_setting(), the_seasons_of_every_setting())
        .putting_in(Amount::of_cents(800_050))
        .paying_the_vat(Ratio::from(10), VatPeriod::Quarter)
        .presenting(the_project_of_every_setting())
        .build()
}

/// The presentation and the four facts of the project, fictional.
fn the_project_of_every_setting() -> ProjectOfTheDossier {
    ProjectOfTheDossier {
        presentation: Some(PRESENTATION.to_string()),
        activity: Some("salon de th\u{E9} et p\u{E2}tisserie, exemple".to_string()),
        place: Some("un local de 40 m\u{B2} en centre-ville, exemple".to_string()),
        opening: Some("f\u{E9}vrier 2027".to_string()),
        status: Some("entreprise individuelle, micro-entreprise".to_string()),
    }
}

/// The presentation of the project of every setting, on two lines, fictional.
const PRESENTATION: &str = "Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi.";

/// From March 2027: 22,5 days in March, April closed, then Monday to Friday of each month.
fn the_days_of_every_setting() -> [Ratio; 12] {
    let mut days = [23, 22, 21, 22, 22, 22, 22, 21, 22, 23, 21, 21].map(Ratio::from);
    days[0] = Ratio::of(45, 2);
    days[1] = Ratio::zero();
    days
}

/// From March 2027: March in winter, April closed, summer from May to September.
fn the_seasons_of_every_setting() -> [Option<Season>; 12] {
    let mut seasons = [Some(Season::Winter); 12];
    seasons[1] = None;
    for summer in &mut seasons[2..7] {
        *summer = Some(Season::Summer);
    }
    seasons
}

/// Days open as the journal keeps them.
fn days_value(days: &[Ratio]) -> Value {
    Value::Array(days.iter().map(|d| journaled_ratio(Some(d))).collect())
}

/// Seasons as the journal keeps them.
fn seasons_value(seasons: &[Option<Season>]) -> Value {
    Value::Array(
        (seasons.iter())
            .map(|season| season.map_or(Value::Null, |season| json!(season.key())))
            .collect(),
    )
}

/// The days a forecast started in January 2027 proposes open, Monday to Friday.
fn the_days_proposed_from_january_2027() -> [Ratio; 12] {
    [21, 20, 23, 22, 21, 22, 22, 22, 22, 21, 22, 23].map(Ratio::from)
}

/// The seasons a forecast started in January 2027 proposes.
fn the_seasons_proposed_from_january_2027() -> [Option<Season>; 12] {
    let mut seasons = [Some(Season::Winter); 12];
    for summer in &mut seasons[4..9] {
        *summer = Some(Season::Summer);
    }
    seasons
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
    started_at(harness, InMemoryVenue::default()).await
}

/// The forecast started at a venue of these fixed charges, the charges it proposes under the
/// identifiers 0xc1, 0xc2 and so on.
async fn started_at<H: ForecastHarness>(harness: &H, venue: InMemoryVenue) -> Forecast {
    let station_time = FixedStationTime::at(time(NOW), 1);
    let venue = harness.venue(venue);
    let ids = TheseIds::new((0xc1..0xc9).map(id));
    let ports = StartForecastPorts {
        writes: harness.unit(),
        station_time: &station_time,
        ids: &ids,
        venue: &venue,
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
                FieldChange::created(
                    "daysOpen",
                    days_value(&the_days_proposed_from_january_2027())
                ),
                FieldChange::created(
                    "seasons",
                    seasons_value(&the_seasons_proposed_from_january_2027())
                ),
                FieldChange::created("ownContribution", ratio("0", "1")),
                FieldChange::created("purchasesVatRate", ratio("11", "2")),
                FieldChange::created("vatPeriod", json!("month")),
                FieldChange::created("presentation", Value::Null),
                FieldChange::created("activity", Value::Null),
                FieldChange::created("place", Value::Null),
                FieldChange::created("opening", Value::Null),
                FieldChange::created("status", Value::Null),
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
        days_open: Some(every.days_open().clone()),
        seasons: Some(*every.seasons()),
        own_contribution: Some(every.own_contribution().clone()),
        purchases_vat_rate: Some(every.purchases_vat_rate().clone()),
        vat_period: Some(every.vat_period()),
        presentation: Some(every.project().presentation.clone()),
        activity: Some(every.project().activity.clone()),
        place: Some(every.project().place.clone()),
        opening: Some(every.project().opening.clone()),
        status: Some(every.project().status.clone()),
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
                FieldChange::changed(
                    "daysOpen",
                    days_value(&the_days_proposed_from_january_2027()),
                    days_value(&the_days_of_every_setting())
                ),
                FieldChange::changed(
                    "seasons",
                    seasons_value(&the_seasons_proposed_from_january_2027()),
                    seasons_value(&the_seasons_of_every_setting())
                ),
                FieldChange::changed("ownContribution", ratio("0", "1"), ratio("16001", "2")),
                FieldChange::changed("purchasesVatRate", ratio("11", "2"), ratio("10", "1")),
                FieldChange::changed("vatPeriod", json!("month"), json!("quarter")),
                FieldChange::changed("presentation", Value::Null, json!(PRESENTATION)),
                FieldChange::changed(
                    "activity",
                    Value::Null,
                    json!("salon de th\u{E9} et p\u{E2}tisserie, exemple")
                ),
                FieldChange::changed(
                    "place",
                    Value::Null,
                    json!("un local de 40 m\u{B2} en centre-ville, exemple")
                ),
                FieldChange::changed("opening", Value::Null, json!("f\u{E9}vrier 2027")),
                FieldChange::changed(
                    "status",
                    Value::Null,
                    json!("entreprise individuelle, micro-entreprise")
                ),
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

// The sales of the forecast.

fn id(count: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d00 + count)
}

fn the_tart() -> Product {
    Product::Recipe(id(0x31).into())
}

fn the_tea() -> Product {
    Product::Recipe(id(0x32).into())
}

fn the_formula() -> RecipeId {
    id(0x33).into()
}

/// Twelve months that differ from one to the next, so that an adapter that mixes them up fails.
fn months_from(first: i64) -> [Ratio; 12] {
    std::array::from_fn(|at| Ratio::from(first + i64::try_from(at).unwrap_or_default()))
}

/// A sale of each way, every value of its way given and each that may be none given too, so that
/// an adapter that loses one fails.
fn a_sale_of_each_way() -> Vec<Sale> {
    let visitors = a_sale()
        .with_id(id(1).into())
        .named("Salon exemple")
        .from(AssumptionSource::Survey)
        .noted("Sondage exemple\nsur deux lignes")
        .last_year(Amount::of_cents(1_234_567))
        .sold(SaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::of(25, 2),
            visitors_in_summer: Ratio::from(18),
            basket: vec![
                BasketLine {
                    id: id(0x11).into(),
                    product: the_tea(),
                    quantity: Ratio::one(),
                },
                BasketLine {
                    id: id(0x12).into(),
                    product: the_tart(),
                    quantity: Ratio::of(1, 2),
                },
            ],
        })
        .build();
    let market = a_sale()
        .with_id(id(2).into())
        .named("Marché exemple")
        .sold(SaleWay::ByMarket {
            pieces: vec![MarketPieces {
                id: id(0x21).into(),
                product: the_tart(),
                pieces: Ratio::from(24),
            }],
            placement: Amount::of_cents(3_050),
            one_amount: Some(MarketAmount {
                amount: Amount::of_cents(34_900),
                cost_rate: Ratio::of(864_402, 34_900),
            }),
            markets: months_from(1),
        })
        .build();
    let gathering = a_sale()
        .with_id(id(3).into())
        .named("Brunch exemple")
        .sold(SaleWay::Gathering {
            price_per_person: Amount::of_cents(2_550),
            people_in_winter: Ratio::from(14),
            people_in_summer: Ratio::from(26),
            formula: the_formula(),
            dates: months_from(20),
            hours_per_date: Ratio::of(11, 2),
            helper: Some(Box::new(Helper {
                name: "Extra exemple".to_string(),
                description: Some("une personne en salle".to_string()),
                cost_per_date: Amount::of_cents(7_050),
            })),
        })
        .build();
    let mut shares = months_from(0).map(|_| Ratio::of(25, 3));
    shares[0] = Ratio::zero();
    shares[1] = Ratio::of(50, 3);
    let amount = a_sale()
        .with_id(id(4).into())
        .named("Goûters exemple")
        .sold(SaleWay::AmountOverTheYear {
            amount: Amount::of_cents(400_050),
            shares: shares.clone(),
            hours_per_100_euros: Ratio::of(3, 2),
            last_year_shares: Some(Box::new(shares.map(|_| Ratio::of(25, 3)))),
        })
        .build();
    vec![visitors, market, gathering, amount]
}

async fn sales<H: ForecastHarness>(harness: &H) -> Vec<Sale> {
    harness
        .unit()
        .list_sales()
        .await
        .unwrap_or_else(|e| panic!("the sales: {e}"))
}

/// The forecast has no sale before one is added, read outside a unit as for a change.
pub async fn reads_no_sale_before_one_is_added<H: ForecastHarness>() {
    let harness = harness::<H>().await;

    assert!(sales(&harness).await.is_empty());
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_sales_for_change().await
    })
    .await;
    assert!(for_a_change.is_empty());
}

/// Keeps a sale of each way and reads each back as it was added, in the order they were added,
/// outside a unit and for a change.
pub async fn keeps_a_sale_of_each_way_as_it_was_added_in_their_order<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let each_way = a_sale_of_each_way();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let mut additions = Vec::new();
        for sale in each_way.iter().rev() {
            additions.push(stores.add_sale(sale).await?);
        }
        Ok(additions)
    })
    .await;
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_sales_for_change().await
    })
    .await;

    assert_eq!(additions, vec![SaleAddition::Added; 4]);
    let in_their_order: Vec<Sale> = each_way.into_iter().rev().collect();
    assert_eq!(sales(&harness).await, in_their_order);
    assert_eq!(for_a_change, in_their_order);
}

/// A sale whose name another has, whatever the case of its letters, is refused as a value, the
/// first kept.
pub async fn refuses_a_sale_whose_name_another_has<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let first = a_sale().build();
    let second = a_sale()
        .with_id(id(9).into())
        .named("PRIVATISATIONS exemple")
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let first = stores.add_sale(&first).await?;
        let second = stores.add_sale(&second).await?;
        Ok((first, second))
    })
    .await;

    assert_eq!(additions, (SaleAddition::Added, SaleAddition::NameTaken));
    assert_eq!(sales(&harness).await, [first]);
}

/// A replacement or a removal of a sale none has says so and changes nothing; one of a sale kept
/// replaces it in its place, its way changed too, or removes it alone.
pub async fn replaces_and_removes_only_the_sale_that_has_its_identifier<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let [visitors, market, ..] = <[Sale; 4]>::try_from(a_sale_of_each_way())
        .unwrap_or_else(|_| panic!("a sale of each way"));
    let changed = visitors
        .redefined(crate::SaleDescription {
            way: a_sale().build().way().clone(),
            ..visitors.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let none: SaleId = id(8).into();

    let (before, replaced) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let other = a_sale().with_id(none).build();
        let before = (
            stores.replace_sale(&other).await?,
            stores.remove_sale(none).await?,
        );
        stores.add_sale(&visitors).await?;
        stores.add_sale(&market).await?;
        let replaced = stores.replace_sale(&changed).await?;
        Ok((before, replaced))
    })
    .await;
    let kept = sales(&harness).await;
    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_sale(changed.id()).await
    })
    .await;

    assert_eq!((before, replaced), ((false, false), true));
    assert_eq!(kept, [changed, market.clone()]);
    assert!(removed);
    assert_eq!(sales(&harness).await, [market]);
}

/// The products of the example channel: the tart and the tea, and the formula.
fn the_products() -> InMemoryProducts {
    let euros = |cents: i64| Amount::of_cents(cents);
    let piece = |cents: i64| PieceCost {
        material: euros(cents),
        energy: euros(1),
        packaging: Amount::zero(),
        flat_amount: Amount::zero(),
        working_time: Ratio::one(),
        missing: Vec::new(),
    };
    InMemoryProducts::default()
        .selling(
            a_channel_id(),
            vec![
                ProductForTheForecast {
                    product: the_tart(),
                    name: "Tartelette exemple".to_string(),
                    price: euros(690),
                    vat_rate: Ratio::from(10),
                    cost: piece(80),
                },
                ProductForTheForecast {
                    product: the_tea(),
                    name: "Thé exemple".to_string(),
                    price: euros(450),
                    vat_rate: Ratio::from(10),
                    cost: piece(16),
                },
            ],
        )
        .costing(RecipeCost {
            recipe: the_formula(),
            name: "Formule exemple".to_string(),
            material: euros(168),
            energy: euros(10),
            missing: Vec::new(),
        })
}

/// Each entry kept of a sale: its action and the names of its fields, in the order of their
/// recording.
async fn journaled_sales<H: ForecastHarness>(harness: &H) -> Vec<(ChangeAction, Vec<String>)> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .filter(|r| r.entry.object_kind() == SALE_OBJECT_KIND)
        .map(|r| {
            assert_eq!(r.entry.object_id(), id(1).to_string());
            let names = r.entry.fields().iter().map(|f| f.name().to_string());
            (r.entry.action(), names.collect())
        })
        .collect()
}

/// A sale added, changed and deleted through its use cases is kept as each says, its entries
/// holding the fields of its way: every one when added and deleted, those that differ when changed.
pub async fn adds_changes_and_deletes_a_sale_journaled<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;
    let products = harness.products(the_products());
    let visitors = a_sale_of_each_way().remove(0);
    let description = visitors.description();
    let request = AddSaleRequest {
        id: description.id,
        name: description.name,
        channel_id: description.channel_id,
        way: description.way,
        source: description.source,
        note: description.note,
        last_year: description.last_year,
        actor: the_person(),
    };

    let added = add_sale(
        AddSalePorts {
            writes: harness.unit(),
            products: &products,
        },
        request,
    )
    .await
    .unwrap_or_else(|e| panic!("the addition: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let change = SaleChange {
        name: Some("Salon et terrasse exemple".to_string()),
        note: Some(None),
        ..SaleChange::default()
    };
    let changed = change_sale(
        ChangeSalePorts {
            writes: harness.unit(),
            sales: harness.unit(),
            products: &products,
        },
        ChangeSaleRequest {
            id: added.id(),
            change,
            actor: the_person(),
        },
    )
    .await
    .unwrap_or_else(|e| panic!("the change: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let kept = sales(&harness).await;
    let deleted = delete_sale(
        SaleWritePorts {
            writes: harness.unit(),
        },
        SaleRequest {
            id: added.id(),
            actor: the_person(),
        },
    )
    .await
    .unwrap_or_else(|e| panic!("the deletion: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(added, visitors);
    assert_eq!(kept, std::slice::from_ref(&changed.sale));
    assert_eq!(deleted, changed.sale);
    assert!(sales(&harness).await.is_empty());
    let every_field: Vec<String> = [
        "forecastId",
        "name",
        "channelId",
        "way",
        "source",
        "note",
        "lastYear",
        "visitorsInWinter",
        "visitorsInSummer",
        "basket",
    ]
    .map(str::to_string)
    .to_vec();
    assert_eq!(
        journaled_sales(&harness).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (
                ChangeAction::Changed,
                vec!["name".to_string(), "note".to_string()]
            ),
            (ChangeAction::Deleted, every_field),
        ]
    );
    let recorded = harness.recorded().await;
    let basket = recorded
        .iter()
        .find(|r| r.entry.object_kind() == SALE_OBJECT_KIND)
        .and_then(|r| r.entry.fields().iter().find(|f| f.name() == "basket"))
        .and_then(|f| f.after().cloned());
    assert_eq!(
        basket,
        Some(json!([
            {
                "id": id(0x11).to_string(),
                "productKind": "recipe",
                "productId": id(0x32).to_string(),
                "quantity": ratio("1", "1"),
            },
            {
                "id": id(0x12).to_string(),
                "productKind": "recipe",
                "productId": id(0x31).to_string(),
                "quantity": ratio("1", "2"),
            },
        ]))
    );
}

// The charges and the staff.

/// A charge of each kind, the rent with two dated changes, and two shares, on sales named and on
/// every sale.
fn a_charge_of_each_kind() -> Vec<Charge> {
    let estimate = |low: i64, kept: i64, high: i64| Estimate {
        low: euros(low),
        kept: euros(kept),
        high: euros(high),
    };
    let each_month = a_charge()
        .with_id(id(0x51).into())
        .of_kind(ChargeKind::EachMonth {
            estimate: estimate(380, 400, 420),
            changes: vec![
                DatedChange {
                    id: id(0x61).into(),
                    from: month(2028, 7),
                    amount: Amount::of_cents(42_550),
                },
                DatedChange {
                    id: id(0x62).into(),
                    from: month(2029, 1),
                    amount: euros(450),
                },
            ],
        })
        .noted("Bail exemple")
        .build();
    let each_year = a_charge()
        .with_id(id(0x52).into())
        .named("CFE exemple")
        .of_kind(ChargeKind::EachYear {
            estimate: estimate(550, 600, 650),
            month: 12,
            is_a_tax: true,
        })
        .build();
    let card = a_charge()
        .with_id(id(0x53).into())
        .named("Carte exemple")
        .of_kind(ChargeKind::ShareOfSales {
            rate: Ratio::of(175, 100),
            sales: SharedSales::Named(vec![id(2).into(), id(1).into()]),
        })
        .build();
    let upkeep = a_charge()
        .with_id(id(0x54).into())
        .named("Entretien exemple")
        .of_kind(ChargeKind::ShareOfSales {
            rate: Ratio::one(),
            sales: SharedSales::Every,
        })
        .build();
    let start = a_charge()
        .with_id(id(0x55).into())
        .named("Dépôt exemple")
        .of_kind(ChargeKind::Start {
            amount: euros(800),
            is_a_charge: false,
        })
        .build();
    vec![each_month, each_year, card, upkeep, start]
}

/// Two people of the staff, their hours different from a month to the next.
fn two_staff_members() -> Vec<StaffMember> {
    let hours: [Ratio; 12] =
        std::array::from_fn(|at| Ratio::of(i64::try_from(at).unwrap_or_default() * 5, 2));
    let summer = a_staff_member()
        .with_id(id(0x71).into())
        .described("un saisonnier exemple")
        .paid(Amount::of_cents(1_750))
        .working(hours)
        .build();
    let weekend = a_staff_member()
        .with_id(id(0x72).into())
        .named("Week-end exemple")
        .build();
    vec![summer, weekend]
}

async fn charges<H: ForecastHarness>(harness: &H) -> Vec<Charge> {
    harness
        .unit()
        .list_charges()
        .await
        .unwrap_or_else(|e| panic!("the charges: {e}"))
}

async fn staff<H: ForecastHarness>(harness: &H) -> Vec<StaffMember> {
    harness
        .unit()
        .list_staff()
        .await
        .unwrap_or_else(|e| panic!("the staff: {e}"))
}

/// Keeps a charge of each kind and two people of the staff and reads each back as it was added,
/// in the order they were added, outside a unit and for a change; one whose name another has,
/// whatever the case of its letters, is refused as a value, the first kept.
pub async fn keeps_the_charges_and_the_staff_as_they_were_added_in_their_order<
    H: ForecastHarness,
>() {
    let harness = harness::<H>().await;
    let each_kind = a_charge_of_each_kind();
    let people = two_staff_members();
    let twin = a_charge()
        .with_id(id(0x59).into())
        .named("LOYER exemple")
        .build();
    let twin_member = a_staff_member()
        .with_id(id(0x79).into())
        .named("renfort EXEMPLE")
        .build();
    assert!(charges(&harness).await.is_empty());
    assert!(staff(&harness).await.is_empty());

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let mut additions = Vec::new();
        for charge in each_kind.iter().chain([&twin]) {
            additions.push(stores.add_charge(charge).await?);
        }
        for member in people.iter().chain([&twin_member]) {
            additions.push(stores.add_staff_member(member).await?);
        }
        Ok(additions)
    })
    .await;
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let charges = stores.find_charges_for_change().await?;
        let staff = stores.find_staff_for_change().await?;
        Ok((charges, staff))
    })
    .await;

    let mut expected = vec![NamedAddition::Added; 5];
    expected.push(NamedAddition::NameTaken);
    expected.extend([
        NamedAddition::Added,
        NamedAddition::Added,
        NamedAddition::NameTaken,
    ]);
    assert_eq!(additions, expected);
    assert_eq!(charges(&harness).await, each_kind);
    assert_eq!(staff(&harness).await, people);
    assert_eq!(for_a_change, (each_kind, people));
}

/// A replacement or a removal of a charge or a person none has says so and changes nothing; one
/// of a charge or a person kept replaces it in its place, its kind changed too, or removes it
/// alone.
pub async fn replaces_and_removes_only_the_charge_and_the_person_that_have_their_identifier<
    H: ForecastHarness,
>() {
    let harness = harness::<H>().await;
    let [rent, tax, ..] = <[Charge; 5]>::try_from(a_charge_of_each_kind())
        .unwrap_or_else(|_| panic!("a charge of each kind"));
    let [summer, weekend] =
        <[StaffMember; 2]>::try_from(two_staff_members()).unwrap_or_else(|_| panic!("two people"));
    let rent_changed = rent
        .redefined(crate::ChargeDescription {
            kind: ChargeKind::Start {
                amount: euros(400),
                is_a_charge: true,
            },
            ..rent.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let summer_changed = summer
        .redefined(crate::StaffMemberDescription {
            hourly_cost: euros(18),
            ..summer.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let none = a_charge().with_id(id(0x58).into()).build();
    let nobody = a_staff_member().with_id(id(0x78).into()).build();

    let (before, replaced) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let before = (
            stores.replace_charge(&none).await?,
            stores.remove_charge(none.id()).await?,
            stores.replace_staff_member(&nobody).await?,
            stores.remove_staff_member(nobody.id()).await?,
        );
        stores.add_charge(&rent).await?;
        stores.add_charge(&tax).await?;
        stores.add_staff_member(&summer).await?;
        stores.add_staff_member(&weekend).await?;
        let replaced = (
            stores.replace_charge(&rent_changed).await?,
            stores.replace_staff_member(&summer_changed).await?,
        );
        Ok((before, replaced))
    })
    .await;
    let kept = (charges(&harness).await, staff(&harness).await);
    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let charge = stores.remove_charge(rent.id()).await?;
        let member = stores.remove_staff_member(summer.id()).await?;
        Ok((charge, member))
    })
    .await;

    assert_eq!(before, (false, false, false, false));
    assert_eq!(replaced, (true, true));
    assert_eq!(
        kept,
        (
            vec![rent_changed, tax.clone()],
            vec![summer_changed, weekend.clone()]
        )
    );
    assert_eq!(removed, (true, true));
    assert_eq!(charges(&harness).await, [tax]);
    assert_eq!(staff(&harness).await, [weekend]);
}

/// The entries kept of an object kind: the action and the names of the fields of each.
async fn journaled_of<H: ForecastHarness>(
    harness: &H,
    kind: &str,
) -> Vec<(ChangeAction, Vec<String>)> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .filter(|r| r.entry.object_kind() == kind)
        .map(|r| {
            let names = r.entry.fields().iter().map(|f| f.name().to_string());
            (r.entry.action(), names.collect())
        })
        .collect()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// A charge added, given a dated change, relieved of it and deleted, and a person of the staff
/// added, changed and deleted, through their use cases, are kept as each says, their entries
/// holding every field of the charge's kind or of the person when added and deleted, those that
/// differ when changed, the dated changes with their identifiers.
pub async fn adds_changes_and_deletes_a_charge_and_a_person_journaled<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;
    let ports = || ChargeWritePorts {
        writes: harness.unit(),
    };
    let rent = a_charge().build();
    let description = rent.description();

    let added = kept(
        "the addition",
        add_charge(
            ports(),
            AddChargeRequest {
                id: description.id,
                name: description.name,
                kind: description.kind,
                source: description.source,
                note: description.note,
                vat_rate: None,
                actor: the_person(),
            },
        )
        .await,
    );
    let rise = DatedChange {
        id: id(0x61).into(),
        from: month(2029, 1),
        amount: Amount::of_cents(45_050),
    };
    let given = add_charge_change(
        ports(),
        AddChargeChangeRequest {
            charge: added.id(),
            change: rise.clone(),
            actor: the_person(),
        },
    );
    let given = kept("the change", given.await);
    let relieved = remove_charge_change(
        ports(),
        RemoveChargeChangeRequest {
            charge: added.id(),
            change: rise.id,
            actor: the_person(),
        },
    );
    kept("the removal", relieved.await);
    let request = ChargeRequest {
        id: added.id(),
        actor: the_person(),
    };
    let deleted = kept("the deletion", delete_charge(ports(), request).await);

    assert_eq!(added, rent);
    assert_eq!(given.charge.changes(), [rise]);
    assert_eq!(deleted, rent);
    assert!(charges(&harness).await.is_empty());
    let every_field = names(&[
        "forecastId",
        "name",
        "kind",
        "source",
        "note",
        "vatRate",
        "low",
        "high",
        "kept",
        "changes",
    ]);
    assert_eq!(
        journaled_of(&harness, CHARGE_OBJECT_KIND).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (ChangeAction::Changed, names(&["changes"])),
            (ChangeAction::Changed, names(&["changes"])),
            (ChangeAction::Deleted, every_field),
        ]
    );
    let recorded = harness.recorded().await;
    let changes = recorded
        .iter()
        .filter(|r| r.entry.object_kind() == CHARGE_OBJECT_KIND)
        .nth(1)
        .and_then(|r| r.entry.fields().first())
        .and_then(|f| f.after().cloned());
    assert_eq!(
        changes,
        Some(json!([{
            "id": id(0x61).to_string(),
            "from": "2029-01",
            "amount": ratio("901", "2"),
        }]))
    );

    let member = a_staff_member().build().description();
    let added = add_staff_member(
        ports(),
        AddStaffMemberRequest {
            id: member.id,
            name: member.name,
            description: member.description,
            hourly_cost: member.hourly_cost,
            hours: member.hours,
            source: member.source,
            note: member.note,
            actor: the_person(),
        },
    );
    let added = kept("the addition", added.await);
    let mut hours = added.hours().clone();
    hours[6] = Ratio::from(65);
    let changed = change_staff_member(
        ports(),
        ChangeStaffMemberRequest {
            id: added.id(),
            change: StaffMemberChange {
                hours: Some(hours),
                ..StaffMemberChange::default()
            },
            actor: the_person(),
        },
    );
    let changed = kept("the change", changed.await);
    let request = StaffMemberRequest {
        id: added.id(),
        actor: the_person(),
    };
    let deleted = kept("the deletion", delete_staff_member(ports(), request).await);

    assert_eq!(changed.member.hours()[6], Ratio::from(65));
    assert_eq!(deleted, changed.member);
    assert!(staff(&harness).await.is_empty());
    let every_field = names(&[
        "forecastId",
        "name",
        "description",
        "hourlyCost",
        "hours",
        "source",
        "note",
    ]);
    assert_eq!(
        journaled_of(&harness, STAFF_MEMBER_OBJECT_KIND).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (ChangeAction::Changed, names(&["hours"])),
            (ChangeAction::Deleted, every_field),
        ]
    );
}

/// What a use case gives when it writes, or a panic.
fn kept<T, O, E: std::error::Error>(
    what: &str,
    done: Result<Result<T, Refusal<O>>, WriteFailure<E>>,
) -> T {
    done.unwrap_or_else(|e| panic!("{what}: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|_| panic!("{text} is a day"))
}

/// The forecast started proposes, in the same write, a charge of each month for each fixed charge
/// of the venue that has an amount on its first day, at that amount, estimated: the rent at 600 €
/// on 1 January 2027 rather than the 650 € of March, the insurance at 48 €, the subscription that
/// starts in June left out.
pub async fn starts_the_forecast_proposing_the_fixed_charges_of_the_venue<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let venue = InMemoryVenue::default()
        .charging(
            "Loyer exemple",
            vec![
                (day("2026-09-01"), euros(600)),
                (day("2027-03-01"), euros(650)),
            ],
        )
        .charging("Assurance exemple", vec![(day("2026-09-01"), euros(48))])
        .charging("Abonnement exemple", vec![(day("2027-06-01"), euros(35))]);

    started_at(&harness, venue).await;

    let proposed: Vec<(Uuid, String, Option<Estimate>, AssumptionSource)> = charges(&harness)
        .await
        .into_iter()
        .map(|charge| {
            let id = Uuid::from(charge.id());
            let name = charge.name().value().to_string();
            (id, name, charge.estimate().cloned(), charge.source())
        })
        .collect();
    assert_eq!(
        proposed,
        [
            (
                id(0xc1),
                "Loyer exemple".to_string(),
                Some(Estimate::exactly(euros(600))),
                AssumptionSource::Estimated,
            ),
            (
                id(0xc2),
                "Assurance exemple".to_string(),
                Some(Estimate::exactly(euros(48))),
                AssumptionSource::Estimated,
            ),
        ]
    );
    let recorded = harness.recorded().await;
    let told: Vec<(&str, ChangeAction)> = recorded
        .iter()
        .map(|r| (r.entry.object_kind(), r.entry.action()))
        .collect();
    assert_eq!(
        told,
        [
            (FORECAST_OBJECT_KIND, ChangeAction::Created),
            (CHARGE_OBJECT_KIND, ChangeAction::Created),
            (CHARGE_OBJECT_KIND, ChangeAction::Created),
        ]
    );
    let writes: Vec<_> = recorded.iter().map(|r| r.entry.write()).collect();
    assert!(writes.iter().all(|write| *write == writes[0]));
}

/// The target hourly rate of the venue on a day is the latest from that day or before: 18 € on
/// 1 October 2026, 20 € on 1 January 2027 rather than the 22 € of March, none before the first.
pub async fn reads_the_target_hourly_rate_of_the_venue_on_a_day<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let given = InMemoryVenue::default()
        .valuing_an_hour(day("2026-09-01"), euros(18))
        .valuing_an_hour(day("2026-11-01"), euros(20))
        .valuing_an_hour(day("2027-03-01"), euros(22));
    let venue = harness.venue(given);

    let mut read = Vec::new();
    for on in ["2026-08-31", "2026-10-01", "2027-01-01", "2027-03-01"] {
        read.push(
            venue
                .target_hourly_rate_on(day(on))
                .await
                .unwrap_or_else(|e| panic!("the rate: {e}")),
        );
    }

    assert_eq!(
        read,
        [None, Some(euros(18)), Some(euros(20)), Some(euros(22))]
    );
}

// The investments.

async fn investments<H: ForecastHarness>(harness: &H) -> Vec<Investment> {
    harness
        .unit()
        .list_investments()
        .await
        .unwrap_or_else(|e| panic!("the investments: {e}"))
}

/// Two investments, one not depreciated, with a note and a range.
fn two_investments() -> Vec<Investment> {
    let oven = an_investment()
        .with_id(id(0x81).into())
        .estimated(Estimate {
            low: euros(900),
            kept: Amount::of_cents(120_050),
            high: euros(1_500),
        })
        .noted("Devis exemple")
        .build();
    let cups = an_investment()
        .with_id(id(0x82).into())
        .named("Tasses exemple")
        .in_category("Vaisselle")
        .over(None)
        .build();
    vec![oven, cups]
}

/// Keeps two investments and reads each back as it was added, in their order, outside a unit and
/// for a change; one whose name another has, whatever the case of its letters, is refused as a
/// value. A replacement or a removal of one none has says so and changes nothing; one of an
/// investment kept replaces it in its place, or removes it alone.
pub async fn keeps_replaces_and_removes_the_investments_in_their_order<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let [oven, cups] = <[Investment; 2]>::try_from(two_investments())
        .unwrap_or_else(|_| panic!("two investments"));
    let twin = an_investment()
        .with_id(id(0x89).into())
        .named("FOUR exemple")
        .build();
    let none = an_investment().with_id(id(0x88).into()).build();
    let oven_changed = oven
        .redefined(crate::InvestmentDescription {
            depreciation_years: None,
            category: "Cuisine".to_string(),
            ..oven.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert!(investments(&harness).await.is_empty());

    let (additions, before, replaced) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let before = (
            stores.replace_investment(&none).await?,
            stores.remove_investment(none.id()).await?,
        );
        let mut additions = Vec::new();
        for investment in [&oven, &cups, &twin] {
            additions.push(stores.add_investment(investment).await?);
        }
        Ok((
            additions,
            before,
            stores.find_investments_for_change().await?,
        ))
    })
    .await;
    let kept = investments(&harness).await;
    let changed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let replaced = stores.replace_investment(&oven_changed).await?;
        Ok((replaced, stores.remove_investment(cups.id()).await?))
    })
    .await;

    assert_eq!(
        additions,
        [
            NamedAddition::Added,
            NamedAddition::Added,
            NamedAddition::NameTaken
        ]
    );
    assert_eq!(before, (false, false));
    assert_eq!(replaced, [oven.clone(), cups.clone()]);
    assert_eq!(kept, [oven, cups]);
    assert_eq!(changed, (true, true));
    assert_eq!(investments(&harness).await, [oven_changed]);
}

/// An investment added, changed and deleted through its use cases is kept as each says, its
/// entries holding every field when added and deleted, those that differ when changed.
pub async fn adds_changes_and_deletes_an_investment_journaled<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;
    let ports = || InvestmentWritePorts {
        writes: harness.unit(),
    };
    let oven = an_investment().build();
    let description = oven.description();

    let added = add_investment(
        ports(),
        AddInvestmentRequest {
            id: description.id,
            name: description.name,
            category: description.category,
            estimate: description.estimate,
            source: description.source,
            note: description.note,
            depreciation_years: description.depreciation_years,
            vat_rate: None,
            actor: the_person(),
        },
    );
    let added = kept("the addition", added.await);
    let changed = change_investment(
        ports(),
        ChangeInvestmentRequest {
            id: added.id(),
            change: InvestmentChange {
                depreciation_years: Some(Some(7)),
                vat_rate: Some(Ratio::of(11, 2)),
                ..InvestmentChange::default()
            },
            actor: the_person(),
        },
    );
    let changed = kept("the change", changed.await);
    let request = InvestmentRequest {
        id: added.id(),
        actor: the_person(),
    };
    let deleted = kept("the deletion", delete_investment(ports(), request).await);

    assert_eq!(added, oven);
    assert_eq!(changed.investment.depreciation_years(), Some(7));
    assert_eq!(changed.investment.vat_rate(), &Ratio::of(11, 2));
    assert_eq!(deleted, changed.investment);
    assert!(investments(&harness).await.is_empty());
    let every_field = names(&[
        "forecastId",
        "name",
        "category",
        "low",
        "high",
        "kept",
        "source",
        "note",
        "depreciationYears",
        "vatRate",
    ]);
    assert_eq!(
        journaled_of(&harness, INVESTMENT_OBJECT_KIND).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (
                ChangeAction::Changed,
                names(&["depreciationYears", "vatRate"])
            ),
            (ChangeAction::Deleted, every_field),
        ]
    );
}

// The loans and the aids.

async fn financing<H: ForecastHarness>(harness: &H) -> Vec<Financing> {
    harness
        .unit()
        .list_financing()
        .await
        .unwrap_or_else(|e| panic!("the loans and the aids: {e}"))
}

/// A loan with a deferral and a rate with its decimals, and an aid with a note.
fn a_loan_and_an_aid() -> Vec<Financing> {
    let loan = a_loan()
        .with_id(id(0x91).into())
        .of_kind(FinancingKind::Loan {
            amount: Amount::of_cents(1_000_050),
            yearly_rate: Ratio::of(415, 100),
            months: 84,
            deferral: 6,
        })
        .build();
    let aid = a_loan()
        .with_id(id(0xa1).into())
        .named("Aide exemple")
        .of_kind(FinancingKind::Aid {
            amount: euros(1_500),
            month: month(2027, 4),
        })
        .noted("Aide régionale exemple")
        .build();
    vec![loan, aid]
}

/// Keeps a loan and an aid and reads each back as it was added, in their order, outside a unit
/// and for a change; one whose name another has, whatever the case of its letters, is refused as a
/// value. A replacement or a removal of one none has says so and changes nothing; one of a loan
/// kept replaces it in its place, its kind changed too, or removes it alone.
pub async fn keeps_replaces_and_removes_the_loans_and_the_aids_in_their_order<
    H: ForecastHarness,
>() {
    let harness = harness::<H>().await;
    let [loan, aid] =
        <[Financing; 2]>::try_from(a_loan_and_an_aid()).unwrap_or_else(|_| panic!("two"));
    let twin = a_loan()
        .with_id(id(0x99).into())
        .named("AIDE exemple")
        .build();
    let none = a_loan().with_id(id(0x98).into()).build();
    let loan_changed = loan
        .redefined(crate::FinancingDescription {
            kind: FinancingKind::Aid {
                amount: euros(500),
                month: month(2029, 12),
            },
            ..loan.description()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert!(financing(&harness).await.is_empty());

    let (additions, before, for_a_change) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let before = (
            stores.replace_financing(&none).await?,
            stores.remove_financing(none.id()).await?,
        );
        let mut additions = Vec::new();
        for one in [&loan, &aid, &twin] {
            additions.push(stores.add_financing(one).await?);
        }
        Ok((additions, before, stores.find_financing_for_change().await?))
    })
    .await;
    let kept = financing(&harness).await;
    let changed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let replaced = stores.replace_financing(&loan_changed).await?;
        Ok((replaced, stores.remove_financing(aid.id()).await?))
    })
    .await;

    assert_eq!(
        additions,
        [
            NamedAddition::Added,
            NamedAddition::Added,
            NamedAddition::NameTaken
        ]
    );
    assert_eq!(before, (false, false));
    assert_eq!(for_a_change, [loan.clone(), aid.clone()]);
    assert_eq!(kept, [loan, aid]);
    assert_eq!(changed, (true, true));
    assert_eq!(financing(&harness).await, [loan_changed]);
}

/// A loan added, changed and deleted through its use cases is kept as each says, its entries
/// holding every field of a loan when added and deleted, those that differ when changed.
pub async fn adds_changes_and_deletes_a_loan_journaled<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;
    let ports = || InvestmentWritePorts {
        writes: harness.unit(),
    };
    let loan = a_loan().build();
    let description = loan.description();

    let added = add_financing(
        ports(),
        AddFinancingRequest {
            id: description.id,
            name: description.name,
            kind: description.kind,
            source: description.source,
            note: description.note,
            actor: the_person(),
        },
    );
    let added = kept("the addition", added.await);
    let changed = change_financing(
        ports(),
        ChangeFinancingRequest {
            id: added.id(),
            change: FinancingChange {
                kind: Some(FinancingKind::Loan {
                    amount: euros(6_000),
                    yearly_rate: Ratio::from(3),
                    months: 36,
                    deferral: 3,
                }),
                ..FinancingChange::default()
            },
            actor: the_person(),
        },
    );
    let changed = kept("the change", changed.await);
    let request = FinancingRequest {
        id: added.id(),
        actor: the_person(),
    };
    let deleted = kept("the deletion", delete_financing(ports(), request).await);

    assert_eq!(added, loan);
    assert_eq!(deleted, changed.financing);
    assert!(financing(&harness).await.is_empty());
    let every_field = names(&[
        "forecastId",
        "name",
        "kind",
        "source",
        "note",
        "amount",
        "yearlyRate",
        "months",
        "deferral",
    ]);
    assert_eq!(
        journaled_of(&harness, FINANCING_OBJECT_KIND).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (ChangeAction::Changed, names(&["deferral"])),
            (ChangeAction::Deleted, every_field),
        ]
    );
}

// The scenarios.

async fn scenarios<H: ForecastHarness>(harness: &H) -> Vec<Scenario> {
    harness
        .unit()
        .list_scenarios()
        .await
        .unwrap_or_else(|e| panic!("the scenarios: {e}"))
}

fn a_change(count: u128, change: ScenarioChange) -> ChangeOfAScenario {
    ChangeOfAScenario {
        id: id(count).into(),
        change,
    }
}

/// A change of every kind and of every value of a sale, each with a value of its own, so that an
/// adapter that loses one or mixes two up fails.
fn a_change_of_every_kind() -> Vec<ChangeOfAScenario> {
    let sale = |count: u128, value: SaleValue| ScenarioChange::OfASale {
        sale: id(count).into(),
        value,
    };
    vec![
        a_change(
            0xc1,
            ScenarioChange::EverySale {
                percentage: Ratio::of(175, 2),
            },
        ),
        a_change(0xc2, sale(1, SaleValue::VisitorsInWinter(Ratio::of(19, 2)))),
        a_change(0xc3, sale(1, SaleValue::VisitorsInSummer(Ratio::from(21)))),
        a_change(
            0xc4,
            sale(
                1,
                SaleValue::BasketLine {
                    line: id(0x11).into(),
                    quantity: Ratio::of(3, 4),
                },
            ),
        ),
        a_change(
            0xc5,
            sale(
                2,
                SaleValue::MarketPieces {
                    line: id(0x21).into(),
                    pieces: Ratio::from(18),
                },
            ),
        ),
        a_change(0xc6, sale(2, SaleValue::Markets(Box::new(months_from(2))))),
        a_change(0xc7, sale(3, SaleValue::PeopleInWinter(Ratio::from(11)))),
        a_change(0xc8, sale(3, SaleValue::PeopleInSummer(Ratio::from(23)))),
        a_change(0xc9, sale(3, SaleValue::Dates(Box::new(months_from(1))))),
        a_change(0xca, sale(4, SaleValue::Amount(Amount::of_cents(300_050)))),
        a_change(
            0xcb,
            ScenarioChange::ChargeKept {
                charge: id(0x51).into(),
                kept: euros(420),
            },
        ),
        a_change(
            0xcc,
            ScenarioChange::InvestmentKept {
                investment: id(0x81).into(),
                kept: euros(950),
            },
        ),
        a_change(
            0xcd,
            ScenarioChange::LoanAmount {
                loan: id(0x91).into(),
                amount: euros(8_000),
            },
        ),
        a_change(0xce, ScenarioChange::NetPayAimedFor { pay: euros(1_500) }),
    ]
}

/// Keeps two scenarios, one with a change of every kind, and reads each back as it was created,
/// in their order, outside a unit and for a change; one whose name another has, whatever the case
/// of its letters, is refused as a value. A replacement or a removal of one none has says so and
/// changes nothing; one of a scenario kept replaces it in its place with its changes, or removes it
/// alone.
pub async fn keeps_replaces_and_removes_the_scenarios_in_their_order<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    let prudent = a_scenario()
        .with_id(id(0xb1).into())
        .changing(a_change_of_every_kind())
        .build();
    let ambitious = a_scenario()
        .with_id(id(0xb2).into())
        .named("Ambitieux exemple")
        .build();
    let twin = a_scenario()
        .with_id(id(0xb9).into())
        .named("PRUDENT exemple")
        .build();
    let none = a_scenario().with_id(id(0xb8).into()).build();
    let prudent_changed = a_scenario()
        .with_id(id(0xb1).into())
        .named("Prudent revu exemple")
        .changing(a_change_of_every_kind().into_iter().rev().skip(1).collect())
        .build();
    assert!(scenarios(&harness).await.is_empty());

    let (additions, before, for_a_change) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_forecast(&a_forecast().build()).await?;
        let before = (
            stores.replace_scenario(&none).await?,
            stores.remove_scenario(none.id()).await?,
        );
        let mut additions = Vec::new();
        for scenario in [&prudent, &ambitious, &twin] {
            additions.push(stores.add_scenario(scenario).await?);
        }
        Ok((additions, before, stores.find_scenarios_for_change().await?))
    })
    .await;
    let kept = scenarios(&harness).await;
    let changed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let replaced = stores.replace_scenario(&prudent_changed).await?;
        Ok((replaced, stores.remove_scenario(ambitious.id()).await?))
    })
    .await;

    assert_eq!(
        additions,
        [
            NamedAddition::Added,
            NamedAddition::Added,
            NamedAddition::NameTaken
        ]
    );
    assert_eq!(before, (false, false));
    assert_eq!(for_a_change, [prudent.clone(), ambitious.clone()]);
    assert_eq!(kept, [prudent, ambitious]);
    assert_eq!(changed, (true, true));
    assert_eq!(scenarios(&harness).await, [prudent_changed]);
}

/// A scenario created, given two changes, renamed, relieved of a change and deleted through its
/// use cases is kept as each says, its entries holding every field when created and deleted, those
/// that differ when changed, the changes with their identifiers.
pub async fn creates_changes_and_deletes_a_scenario_journaled<H: ForecastHarness>() {
    let harness = harness::<H>().await;
    started(&harness).await;
    let ports = || ScenarioWritePorts {
        writes: harness.unit(),
    };
    let scenario = a_scenario().build();
    let at_80 = a_change(
        0xc1,
        ScenarioChange::EverySale {
            percentage: Ratio::from(80),
        },
    );
    let pay = a_change(0xc2, ScenarioChange::NetPayAimedFor { pay: euros(1_500) });
    let added_to = |change: ChangeOfAScenario| AddScenarioChangeRequest {
        scenario: scenario.id(),
        change,
        actor: the_person(),
    };

    let request = CreateScenarioRequest {
        id: scenario.id(),
        name: "Prudent exemple".to_string(),
        actor: the_person(),
    };
    let created = kept("the creation", create_scenario(ports(), request).await);
    kept(
        "a change",
        add_scenario_change(ports(), added_to(at_80.clone())).await,
    );
    kept(
        "another",
        add_scenario_change(ports(), added_to(pay.clone())).await,
    );
    let request = RenameScenarioRequest {
        id: scenario.id(),
        name: "Prudent revu exemple".to_string(),
        actor: the_person(),
    };
    kept("the new name", rename_scenario(ports(), request).await);
    let request = RemoveScenarioChangeRequest {
        scenario: scenario.id(),
        change: at_80.id,
        actor: the_person(),
    };
    let removed = kept(
        "the removal",
        remove_scenario_change(ports(), request).await,
    );
    let request = ScenarioRequest {
        id: scenario.id(),
        actor: the_person(),
    };
    let deleted = kept("the deletion", delete_scenario(ports(), request).await);

    assert_eq!(created, scenario);
    assert_eq!(removed.name().value(), "Prudent revu exemple");
    assert_eq!(removed.changes(), [pay]);
    assert_eq!(deleted, removed);
    assert!(scenarios(&harness).await.is_empty());
    let every_field = names(&["forecastId", "name", "changes"]);
    assert_eq!(
        journaled_of(&harness, SCENARIO_OBJECT_KIND).await,
        [
            (ChangeAction::Created, every_field.clone()),
            (ChangeAction::Changed, names(&["changes"])),
            (ChangeAction::Changed, names(&["changes"])),
            (ChangeAction::Changed, names(&["name"])),
            (ChangeAction::Changed, names(&["changes"])),
            (ChangeAction::Deleted, every_field),
        ]
    );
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
            reads_no_sale_before_one_is_added,
            keeps_a_sale_of_each_way_as_it_was_added_in_their_order,
            refuses_a_sale_whose_name_another_has,
            replaces_and_removes_only_the_sale_that_has_its_identifier,
            adds_changes_and_deletes_a_sale_journaled,
            keeps_the_charges_and_the_staff_as_they_were_added_in_their_order,
            replaces_and_removes_only_the_charge_and_the_person_that_have_their_identifier,
            adds_changes_and_deletes_a_charge_and_a_person_journaled,
            starts_the_forecast_proposing_the_fixed_charges_of_the_venue,
            reads_the_target_hourly_rate_of_the_venue_on_a_day,
            keeps_replaces_and_removes_the_investments_in_their_order,
            adds_changes_and_deletes_an_investment_journaled,
            keeps_replaces_and_removes_the_loans_and_the_aids_in_their_order,
            adds_changes_and_deletes_a_loan_journaled,
            keeps_replaces_and_removes_the_scenarios_in_their_order,
            creates_changes_and_deletes_a_scenario_journaled,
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
