//! The change journal composed at the root of the application: its reading on the database of the
//! station, outside any write unit, and the time at the station each change is told at. The
//! operations of the journal (`commands`) take its ports, generic over the reading, so that their
//! tests run them on the journal in memory as well. It writes nothing, so it has no actor; it reads
//! the station the database keeps at each call, whose person a change is said to be by ("Ce
//! poste"), so that it follows the station an import gave the database (CPT-21.2).

use std::path::PathBuf;
use std::sync::Arc;

use comptoir_journal::StationId;
use comptoir_kernel::StationTime;
use comptoir_sqlite::{Database, SqliteReadUnit};

use crate::assistant_names::{AssistantNames, AssistantNamesFile};
use crate::contract::ErrorDto;

/// What the operations of the journal go through: its reading, the time at the station, which
/// today and the day and the time of each change are read from, and the station of the database,
/// which tells the person at this station from the person of another.
pub struct JournalPorts<'a, J> {
    pub journal: &'a J,
    pub station_time: &'a dyn StationTime,
    pub station: StationId,
    /// The names the person gave the assistants, which the screens say before their own.
    pub assistant_names: AssistantNames,
}

/// The journal of the database of the station.
pub struct Journal {
    reading: SqliteReadUnit,
    station_time: Arc<dyn StationTime>,
    /// The station read at the opening: only the fallback of a database that keeps none.
    opened: StationId,
    /// The folder of the data, which keeps the names given to the assistants.
    folder: PathBuf,
}

impl Journal {
    /// The journal of `database`, opened on `station`, the fallback of a database that keeps no
    /// station.
    pub fn on(database: &Database, station: StationId, station_time: Arc<dyn StationTime>) -> Self {
        Self {
            reading: SqliteReadUnit::new(database.pool().clone()),
            station_time,
            opened: station,
            folder: crate::export::folder_of_the_data(database).to_path_buf(),
        }
    }

    /// The ports the operations take, with the station the database keeps now and the time zone of
    /// the venue, both read at each call.
    pub async fn ports(&self) -> Result<JournalPorts<'_, SqliteReadUnit>, ErrorDto> {
        self.station_time.read_again().await;
        let kept = self
            .reading
            .kept_station()
            .await
            .map_err(ErrorDto::database)?;
        Ok(JournalPorts {
            journal: &self.reading,
            station_time: self.station_time.as_ref(),
            station: kept.unwrap_or(self.opened),
            assistant_names: AssistantNamesFile::in_folder(&self.folder).read(),
        })
    }
}
