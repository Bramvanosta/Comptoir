//! The venue made by the core (CPT-12.5): a station has no configuration, so the application makes
//! the venue itself when it opens a database that has none, and after an import of a file that has
//! none (an export of M1), in the time zone of the system, subject to VAT and without a name, its
//! entry naming the system that made it. A database that has a venue keeps it as it is, whatever
//! the zone of the system then.
//!
//! The venue and its settings composed at the root of the application (CPT-12.8): their use cases
//! on the stores of SQLite, with the identifiers, the time at the venue and the actor of every
//! write. The operations of the venue, of the settings of the work, of the fixed charges, of the
//! appliances and of the price of the kWh (CPT-11.8), and of the channels and the sales on them
//! (CPT-13.8) (`commands`) take their ports, generic over the write unit, so that their tests run
//! them on the stores in memory as well. An appliance created or renamed links the steps of its
//! name in its unit (CPT-11.9), through the steps of the recipes the ports carry
//! (`StepsNamingAnAppliance`); a product sold and an article given as packaging are read in the
//! unit that sells or packs them, through the products to sell the same ports carry
//! (`ProductsToSell`). The actor is composed, never given by a command.

use std::sync::Arc;

use comptoir_journal::{Actor, ChangeRecorder, Entries, StationId, WriteFailure, WriteUnit};
use comptoir_kernel::{Clock, IdGenerator, StationTime, TimeZone};
use comptoir_profitability::{
    Appliance, ApplianceReading, ApplianceRepository, ChannelReading, ChannelRepository,
    FixedChargeReading, FixedChargeRepository, KwhPriceReading, KwhPriceRepository, MakeVenuePorts,
    MakeVenueRequest, SaleReading, SaleRepository, VenueMaking, VenueReading, VenueRepository,
    WorkSettingReading, WorkSettingRepository, make_the_venue,
};
use comptoir_sqlite::{Database, SqliteWriteUnit};

use crate::purchasing::SqliteFailure;
use crate::recipes::RecipesAndPurchasing;

/// The system that makes the venue as the application opens a database that has none.
pub const MADE_AT_THE_OPENING: &str = "opening";

/// The system that makes the venue after an import of a file that has none.
pub const MADE_AFTER_AN_IMPORT: &str = "import";

/// The stores of a unit, as the operations of the venue, its settings and its channels write
/// through them.
pub trait VenueSettingsStores<E>:
    VenueRepository<Error = E>
    + FixedChargeRepository<Error = E>
    + WorkSettingRepository<Error = E>
    + ApplianceRepository<Error = E>
    + KwhPriceRepository<Error = E>
    + ChannelRepository<Error = E>
    + SaleRepository<Error = E>
{
}

impl<E, S> VenueSettingsStores<E> for S where
    S: VenueRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + WorkSettingRepository<Error = E>
        + ApplianceRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>
{
}

/// The write unit of the venue and its settings, which also reads outside any unit, its failures
/// of one type `E`.
pub trait VenueSettingsUnit<E>:
    WriteUnit<Error = E, Stores: VenueSettingsStores<E>>
    + VenueReading<Error = E>
    + FixedChargeReading<Error = E>
    + WorkSettingReading<Error = E>
    + ApplianceReading<Error = E>
    + KwhPriceReading<Error = E>
    + ChannelReading<Error = E>
    + SaleReading<Error = E>
{
}

impl<E, U> VenueSettingsUnit<E> for U where
    U: WriteUnit<Error = E, Stores: VenueSettingsStores<E>>
        + VenueReading<Error = E>
        + FixedChargeReading<Error = E>
        + WorkSettingReading<Error = E>
        + ApplianceReading<Error = E>
        + KwhPriceReading<Error = E>
        + ChannelReading<Error = E>
        + SaleReading<Error = E>
{
}

/// The steps of the recipes that name an appliance, linked to it inside the unit that creates or
/// renames it (CPT-11.9), so that the appliance and its steps are kept all or nothing. The one
/// place where the operations of the appliances meet Recipes, which they never name: the app crate
/// composes Recipes behind it on SQLite (`RecipesAndPurchasing`).
pub trait StepsNamingAnAppliance<S> {
    type Error;

    /// Links every step whose name without an appliance is the name of the appliance, without
    /// regard to its accents or the case of its letters, to the appliance, which the unit holds
    /// already, each step journaled in the unit.
    fn link_steps_named_as(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        appliance: &Appliance,
    ) -> impl Future<Output = Result<(), Self::Error>>;
}

/// What the operations of the venue and its settings go through: the write unit; Recipes and
/// Purchasing as they are asked inside it, the steps of the recipes that name an appliance and the
/// products to sell (`contexts`); what gives an identifier, the time at the venue, which today is
/// read from, and the actor every write is journaled with.
pub struct VenueSettingsPorts<'a, U, L> {
    pub unit: &'a U,
    pub contexts: &'a L,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
    pub actor: &'a Actor,
}

/// The venue and its settings on the database of the station: its write unit, which journals each
/// change with the station, the clock, the identifiers it is given and its actor, and Recipes and
/// Purchasing as its operations ask them inside that unit.
pub struct VenueSettings {
    unit: SqliteWriteUnit,
    contexts: RecipesAndPurchasing,
    ids: Arc<dyn IdGenerator>,
    station_time: Arc<dyn StationTime>,
    actor: Actor,
}

impl VenueSettings {
    /// The venue and its settings written by the person at the station: the ones the application
    /// composes, and the journeys' shell with it.
    pub fn of_the_person_at_the_station(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
    ) -> Self {
        Self::on(database, station, clock, ids, station_time, Actor::Person)
    }

    /// The venue and its settings on the database, each of their writes journaled with `actor`.
    pub fn on(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
        actor: Actor,
    ) -> Self {
        let recorder = ChangeRecorder::new(clock, Arc::clone(&ids), station);
        Self {
            unit: SqliteWriteUnit::new(database.pool().clone(), recorder),
            contexts: RecipesAndPurchasing,
            ids,
            station_time,
            actor,
        }
    }

    /// The ports the operations take, the time at the venue read again first (`read_again`), so
    /// that the operation reads the venue's zone as it is now.
    pub async fn ports(&self) -> VenueSettingsPorts<'_, SqliteWriteUnit, RecipesAndPurchasing> {
        self.station_time.read_again().await;
        VenueSettingsPorts {
            unit: &self.unit,
            contexts: &self.contexts,
            ids: self.ids.as_ref(),
            station_time: self.station_time.as_ref(),
            actor: &self.actor,
        }
    }
}

/// What the venue is made with: the time, the identifiers, and the zone of the system.
pub struct VenueMakingPorts<'a> {
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGenerator>,
    pub time_zone: &'a TimeZone,
}

/// Makes the venue of `database` when it has none, in the zone given, journaled by the system
/// named `made_by` on `station`, the fallback of a database that keeps no station; a database that
/// has a venue is left as it is.
pub async fn venue_made_when_none(
    database: &Database,
    station: StationId,
    made_by: &str,
    ports: VenueMakingPorts<'_>,
) -> Result<VenueMaking, WriteFailure<SqliteFailure>> {
    let id = ports.ids.new_id().into();
    let recorder = ChangeRecorder::new(ports.clock, ports.ids, station);
    let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
    let request = MakeVenueRequest {
        id,
        time_zone: ports.time_zone.clone(),
        actor: Actor::System {
            name: made_by.to_string(),
        },
    };
    make_the_venue(MakeVenuePorts { writes: &unit }, request).await
}

/// Whether the venue is subject to VAT, as Purchasing asks it of Profitability to read and record
/// an invoice and to read the spending (`VenueVat`, CPT-29.12): read from the venue Profitability
/// keeps, through the reads outside any unit; a station without a venue yet is subject to VAT, as
/// the venue the core makes for it (`Venue::made`).
#[derive(Debug, Clone, Copy)]
pub struct VatOfTheVenue<'a, R>(pub &'a R);

impl<R: VenueReading> comptoir_purchasing::VenueVat for VatOfTheVenue<'_, R> {
    type Error = R::Error;

    async fn venue_is_subject_to_vat(&self) -> Result<bool, R::Error> {
        let venue = self.0.find_venue().await?;
        Ok(venue.is_none_or(|venue| venue.is_subject_to_vat()))
    }
}
