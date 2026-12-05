//! The venue made by the core (CPT-12.5): a station has no configuration, so the application makes
//! the venue itself when it opens a database that has none, and after an import of a file that has
//! none (an export of M1), in the time zone of the system, subject to VAT and without a name, its
//! entry naming the system that made it. A database that has a venue keeps it as it is, whatever
//! the zone of the system then.

use std::sync::Arc;

use comptoir_journal::{Actor, ChangeRecorder, StationId, WriteFailure};
use comptoir_kernel::{Clock, IdGenerator, TimeZone};
use comptoir_profitability::{MakeVenuePorts, MakeVenueRequest, VenueMaking, make_the_venue};
use comptoir_sqlite::{Database, SqliteWriteUnit};

use crate::purchasing::SqliteFailure;

/// The system that makes the venue as the application opens a database that has none.
pub const MADE_AT_THE_OPENING: &str = "opening";

/// The system that makes the venue after an import of a file that has none.
pub const MADE_AFTER_AN_IMPORT: &str = "import";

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
