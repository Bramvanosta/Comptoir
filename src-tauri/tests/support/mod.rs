//! The stations the operations of Purchasing are tested on: Purchasing in
//! memory, as the route tests of the TypeScript kept their ports, and Purchasing on SQLite, as the
//! application composes it; what writes their examples (an offer, a price), and the arguments of
//! a command read from the JSON a route took.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ActorKind, ChangeAction, ChangeRecorder, FieldChange, RecordedEntry,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, IdGenerator, Quantity, Ratio, TimeZone, Unit};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::purchasing::{
    Purchasing, PurchasingPorts, PurchasingUnit, WhatUsesAnArticle, WhereAnArticleIsUsed,
};
use comptoir_lib::venue::VenueMakingPorts;
use comptoir_profitability::{
    AddFixedChargeAmountRequest, ChargePeriod, CreateFixedChargeRequest, FixedCharge,
    FixedChargeReading, FixedChargeWithIdsPorts, History, ProductionHours,
    SetProductionHoursRequest, SetTargetHourlyRateRequest, TargetHourlyRate,
    TypedFixedChargeAmount, WorkSettingReading, WorkSettingWithIdsPorts, add_fixed_charge_amount,
    create_fixed_charge, set_production_hours, set_target_hourly_rate,
};
use comptoir_purchasing::testing::{
    InMemoryArticleUses, InMemoryArticleUsesReading, InMemoryPurchasing, day,
};
use comptoir_purchasing::{
    AddOfferPorts, AddOfferRequest, AddPurchasePricePorts, AddPurchasePriceRequest, OfferDetails,
    PurchasePriceRepository, add_offer, add_purchase_price,
};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteWriteUnit};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

/// The time of these tests: today is 2 March 2026 at the example venue, one hour ahead of UTC.
pub const NOW: &str = "2026-03-02T08:30:00Z";

/// The time zone of the system in the cases that make a venue: an example, Europe/Paris.
pub fn the_systems_zone() -> TimeZone {
    TimeZone::parse("Europe/Paris").expect("the tz database knows Europe/Paris")
}

/// What the core makes a venue with in these cases: their time, identifiers of the machine, and
/// `zone` as the system's.
pub fn venue_making(zone: &TimeZone) -> VenueMakingPorts<'_> {
    VenueMakingPorts {
        clock: Arc::new(FixedClock::at(time(NOW))),
        ids: Arc::new(UuidV7Generator),
        time_zone: zone,
    }
}

/// The identifier of an example object, as the route tests wrote them:
/// `00000000-0000-4000-8000-0000000000c1` is `example_id(0xc1)`.
pub fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// The identifiers the objects are given, in the order of their creations: 1, 2, 3, as the route
/// tests gave them.
#[derive(Default)]
pub struct ExampleIds(AtomicU64);

impl IdGenerator for ExampleIds {
    fn new_id(&self) -> Uuid {
        example_id(u128::from(self.0.fetch_add(1, Ordering::Relaxed) + 1))
    }
}

/// Purchasing in memory: its stores written through the in-memory write unit, its entries at the
/// time of these tests under identifiers of their own, what uses an article (its offers, and what
/// a test tells, standing for the recipes) inside the unit and outside any, the objects under
/// `ExampleIds`, every write by the person at the station.
pub struct InMemory {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub uses: InMemoryArticleUses,
    uses_reading: InMemoryArticleUsesReading,
    ids: ExampleIds,
    /// Today at the example venue, which a test moves with `set`.
    pub station_time: FixedStationTime,
    actor: Actor,
}

impl InMemory {
    pub fn new() -> Self {
        Self::used(InMemoryArticleUses::default())
    }

    /// Purchasing in memory where these uses are told besides the offers.
    pub fn used(uses: InMemoryArticleUses) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let unit = InMemoryWriteUnit::new(InMemoryPurchasing::default(), recorder);
        let uses_reading = InMemoryArticleUsesReading {
            unit: unit.clone(),
            uses: uses.clone(),
        };
        Self {
            unit,
            uses,
            uses_reading,
            ids: ExampleIds::default(),
            station_time: FixedStationTime::at(time(NOW), 1),
            actor: Actor::Person,
        }
    }

    pub fn ports(
        &self,
    ) -> PurchasingPorts<
        '_,
        InMemoryWriteUnit<InMemoryPurchasing>,
        InMemoryArticleUses,
        InMemoryArticleUsesReading,
    > {
        PurchasingPorts {
            unit: &self.unit,
            uses: &self.uses,
            uses_reading: &self.uses_reading,
            ids: &self.ids,
            station_time: &self.station_time,
            actor: &self.actor,
        }
    }

    /// The entries of the change journal, in the order of their recording.
    pub fn entries(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    /// What the change journal says of each write, in the order of their recording.
    pub fn writes(&self) -> Vec<Write> {
        self.entries()
            .into_iter()
            .map(|recorded| {
                let entry = recorded.entry;
                Write {
                    actor: entry.actor().kind(),
                    object_kind: entry.object_kind().to_string(),
                    object_id: entry.object_id().to_string(),
                    action: entry.action(),
                    fields: entry.fields().to_vec(),
                }
            })
            .collect()
    }
}

/// What an entry of the change journal in memory says: who wrote what, how, and its fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub actor: ActorKind,
    pub object_kind: String,
    pub object_id: String,
    pub action: ChangeAction,
    pub fields: Vec<FieldChange>,
}

/// Purchasing on the SQLite of a temporary folder, composed as the application composes it (the
/// person at the station its actor), its station made at the first opening, at the time of these
/// tests.
pub struct OnSqlite {
    pub purchasing: Purchasing,
    pub database: Database,
    _folder: TempDir,
}

/// What an entry of the change journal says, as SQLite keeps it: its actor's kind, its object and
/// its action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEntry {
    pub actor_kind: String,
    pub object_kind: String,
    pub object_id: String,
    pub action: String,
}

impl OnSqlite {
    pub async fn new() -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        Self {
            purchasing,
            database,
            _folder: folder,
        }
    }

    pub async fn ports(
        &self,
    ) -> PurchasingPorts<'_, SqliteWriteUnit, WhatUsesAnArticle, WhereAnArticleIsUsed> {
        self.purchasing.ports().await
    }

    /// The entries of the change journal of an object, in the order of their recording.
    pub async fn entries_of(&self, object_id: &str) -> Vec<KeptEntry> {
        let rows: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT actor_kind, object_kind, object_id, action FROM change_entry \
             WHERE object_id = ? ORDER BY recording_number",
        )
        .bind(object_id)
        .fetch_all(self.database.pool())
        .await
        .expect("the entries");
        rows.into_iter()
            .map(|(actor_kind, object_kind, object_id, action)| KeptEntry {
                actor_kind,
                object_kind,
                object_id,
                action,
            })
            .collect()
    }
}

/// The arguments of a command, read from the JSON its route took, as the shell reads them.
pub fn arguments<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("the arguments are unreadable: {e}"))
}

/// Whether the JSON is refused as the arguments of a command, before any operation runs.
pub fn unreadable<T: DeserializeOwned>(json: Value) -> bool {
    serde_json::from_value::<T>(json).is_err()
}

/// What a command answers, as JSON.
pub fn json_of<T: Serialize>(answer: T) -> Value {
    serde_json::to_value(answer).expect("a wire type is written as JSON")
}

/// An identifier as the bindings send it.
pub fn id_of(text: &str) -> Uuid {
    arguments(Value::String(text.to_string()))
}

/// An example of an offer of the article by the supplier, in a pack, added by the person at the
/// station: its identifier.
pub async fn offer_added<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    article: &str,
    supplier: &str,
    pack_size: Quantity,
    pack_name: Option<&str>,
) -> String
where
    U: PurchasingUnit<E>,
    E: std::fmt::Display,
{
    let request = AddOfferRequest {
        article_id: id_of(article).into(),
        supplier_id: id_of(supplier).into(),
        pack_size,
        pack_name: pack_name.map(str::to_string),
        actor: Actor::Person,
        details: OfferDetails::default(),
        variant_id: None,
    };
    let ports = AddOfferPorts {
        writes: ports.unit,
        ids: ports.ids,
    };
    match add_offer(ports, request).await {
        Ok(Ok(added)) => added.offer.id().to_string(),
        Ok(Err(refusal)) => panic!("the offer: {}", refusal.message),
        Err(e) => panic!("the offer: {e}"),
    }
}

/// An example of a price of the offer from a day, added by the person at the station.
pub async fn price_added<U, A, R, E>(
    ports: &PurchasingPorts<'_, U, A, R>,
    offer: &str,
    date: &str,
    euros: &str,
) where
    U: PurchasingUnit<E>,
    U::Stores: PurchasePriceRepository<Error = E>,
    E: std::fmt::Display,
{
    let request = AddPurchasePriceRequest {
        offer_id: id_of(offer).into(),
        date: day(date),
        amount: Amount::parse(euros).unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        actor: Actor::Person,
    };
    let ports = AddPurchasePricePorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    match add_purchase_price(ports, request).await {
        Ok(Ok(_)) => {}
        Ok(Err(refusal)) => panic!("the price: {}", refusal.message),
        Err(e) => panic!("the price: {e}"),
    }
}

/// A quantity of a whole number of a unit.
pub fn of(value: i64, unit: Unit) -> Quantity {
    Quantity::of(value, unit)
}

/// The settings of the venue a database holds, read back outside any unit: its fixed charges in
/// the order of their identifiers, each with its amounts, and the histories of its target hourly
/// rate and of its production hours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsOfTheVenue {
    pub fixed_charges: Vec<FixedCharge>,
    pub target_hourly_rate: History<TargetHourlyRate>,
    pub production_hours: History<ProductionHours>,
}

/// Writes the settings of an example venue into `database` through their use cases, by the person
/// at its station, at the time of these tests: a rent of 680,00 € a month from 1 September 2026
/// raised to 714,50 € from 1 November, an insurance of 576,00 € a year, a rate of 18,00 € an hour
/// then 20,00 € from 1 November, and 37,5 hours a week over 46 weeks.
pub async fn the_settings_of_a_venue(database: &Database) {
    let station = database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        station,
    );
    let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
    let ids = UuidV7Generator;
    let charges = || FixedChargeWithIdsPorts {
        writes: &unit,
        ids: &ids,
    };
    let typed = |date: &str, cents: i64, period: ChargePeriod| TypedFixedChargeAmount {
        date: day(date),
        amount: Amount::of_cents(cents),
        period,
    };
    let mut created = Vec::new();
    for (name, amount) in [
        (
            "Loyer exemple",
            typed("2026-09-01", 68000, ChargePeriod::Month),
        ),
        (
            "Assurance exemple",
            typed("2026-09-01", 57600, ChargePeriod::Year),
        ),
    ] {
        let request = CreateFixedChargeRequest {
            name: name.to_string(),
            first_amount: amount,
            actor: Actor::Person,
        };
        let charge = create_fixed_charge(charges(), request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the charge {name}: {}", refusal.message));
        created.push(charge);
    }
    let request = AddFixedChargeAmountRequest {
        charge_id: created[0].id(),
        amount: typed("2026-11-01", 71450, ChargePeriod::Month),
        actor: Actor::Person,
    };
    add_fixed_charge_amount(charges(), request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the raise: {}", refusal.message));
    let settings = || WorkSettingWithIdsPorts {
        writes: &unit,
        ids: &ids,
    };
    for (date, cents) in [("2026-09-01", 1800), ("2026-11-01", 2000)] {
        let request = SetTargetHourlyRateRequest {
            date: day(date),
            amount: Amount::of_cents(cents),
            actor: Actor::Person,
        };
        set_target_hourly_rate(settings(), request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the rate: {}", refusal.message));
    }
    let request = SetProductionHoursRequest {
        date: day("2026-09-01"),
        hours_per_week: Ratio::of(75, 2),
        weeks_per_year: 46,
        actor: Actor::Person,
    };
    set_production_hours(settings(), request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the hours: {}", refusal.message));
}

/// The settings of the venue `database` holds, read back outside any unit.
pub async fn settings_of_the_venue(database: &Database) -> SettingsOfTheVenue {
    let reading = SqliteReadUnit::new(database.pool().clone());
    let mut fixed_charges = reading
        .list_fixed_charges()
        .await
        .expect("the fixed charges");
    fixed_charges.sort_by_key(|charge| Uuid::from(charge.id()));
    SettingsOfTheVenue {
        fixed_charges,
        target_hourly_rate: reading
            .target_hourly_rate_history()
            .await
            .expect("the target hourly rate"),
        production_hours: reading
            .production_hours_history()
            .await
            .expect("the production hours"),
    }
}
