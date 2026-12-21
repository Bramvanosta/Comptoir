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

use super::{InMemoryForecast, InMemoryProducts, a_channel_id, a_forecast, a_forecast_id, a_sale};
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

/// What the contract needs of an adapter of the ports of the forecast.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ForecastHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ForecastRepository<Error = Self::Error> + SaleRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ForecastReading<Error = Self::Error>
        + SaleReading<Error = Self::Error>;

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
        .open(the_days_of_every_setting(), the_seasons_of_every_setting())
        .build()
}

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
                FieldChange::created(
                    "daysOpen",
                    days_value(&the_days_proposed_from_january_2027())
                ),
                FieldChange::created(
                    "seasons",
                    seasons_value(&the_seasons_proposed_from_january_2027())
                ),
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
