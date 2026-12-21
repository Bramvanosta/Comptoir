//! The change journal composed at the root of the application: its reading on the database of the
//! station, outside any write unit, and the time at the station each change is told at. The
//! operations of the journal (`commands`) take its ports, generic over the reading, so that their
//! tests run them on the journal in memory as well. It writes nothing, so it has no actor; it reads
//! the station the database keeps at each call, whose person a change is said to be by ("Ce
//! poste"), so that it follows the station an import gave the database (CPT-21.2).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use comptoir_journal::StationId;
use comptoir_kernel::{CalendarDay, StationTime, said_day_beside};
use comptoir_sqlite::{Database, ImportedStation, SqliteReadUnit};

use crate::assistant_names::{AssistantNames, AssistantNamesFile};
use crate::contract::ErrorDto;
use crate::venue::{MADE_AFTER_AN_IMPORT, MADE_AT_THE_OPENING};

/// The name of the system that writes the example data, which every entry of its load names.
pub const EXAMPLE_DATA_LOADER: &str = "example-data";

/// Each system that writes, by its name, as a change and its chip say it in French.
const SYSTEMS_SHOWN: [(&str, &str); 3] = [
    (MADE_AT_THE_OPENING, "Ouverture"),
    (MADE_AFTER_AN_IMPORT, "Import"),
    (EXAMPLE_DATA_LOADER, "Données d'exemple"),
];

/// The name of a system as a change says it: its French name, or its own for a system the core
/// does not know, one an earlier version wrote.
pub fn system_shown(name: &str) -> String {
    SYSTEMS_SHOWN
        .iter()
        .find(|(system, _)| *system == name)
        .map_or_else(|| name.to_string(), |(_, shown)| (*shown).to_string())
}

/// What the operations of the journal go through: its reading, the time at the station, which
/// today and the day and the time of each change are read from, and the station of the database,
/// which tells the person at this station from the person of another.
pub struct JournalPorts<'a, J> {
    pub journal: &'a J,
    pub station_time: &'a dyn StationTime,
    pub station: StationId,
    /// The names the person gave the assistants, which the screens say before their own.
    pub assistant_names: AssistantNames,
    /// The names of the stations the imports brought, by the day of their import.
    pub imported_stations: ImportedStationNames,
}

/// The person at this station, as a change and its chip say it.
const THIS_STATION: &str = "Ce poste";

/// A station brought by an import before its day was recorded (migration 0039), or never recorded.
const DATA_IMPORTED: &str = "Données importées";

/// The person of each station an import brought, as a change and its chip say it: by the day of its
/// import, `Import du 20 déc.`, the year written when it is not this year's, `Import du 20 déc.
/// 2025`; `Données importées` for a station whose day is known nowhere. Two stations of one name
/// are told apart by their place in the order they were brought, the second `Import du 20 déc.
/// (2)`.
#[derive(Debug, Clone, Default)]
pub struct ImportedStationNames {
    names: HashMap<StationId, String>,
}

impl ImportedStationNames {
    /// The names of the stations `imported` gives in the order they were brought, beside `today`,
    /// this station left out, which is never named by an import.
    pub fn of(imported: &[ImportedStation], this_station: StationId, today: CalendarDay) -> Self {
        let mut taken: HashMap<String, u32> = HashMap::new();
        let names = imported
            .iter()
            .filter(|brought| brought.station != this_station)
            .map(|brought| {
                let name = match brought.imported_on {
                    Some(day) => format!("Import du {}", said_day_beside(&day, &today)),
                    None => DATA_IMPORTED.to_string(),
                };
                let place = taken.entry(name.clone()).or_insert(0);
                *place += 1;
                let name = match *place {
                    1 => name,
                    place => format!("{name} ({place})"),
                };
                (brought.station, name)
            })
            .collect();
        Self { names }
    }

    /// The person of `station` as the screens say it: `Ce poste` on this station, the name of its
    /// import on a station an import brought, `Données importées` on any other.
    pub fn person_shown(&self, station: StationId, this_station: StationId) -> String {
        if station == this_station {
            return THIS_STATION.to_string();
        }
        self.names
            .get(&station)
            .cloned()
            .unwrap_or_else(|| DATA_IMPORTED.to_string())
    }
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
        let station = kept.unwrap_or(self.opened);
        let imported = self
            .reading
            .imported_stations()
            .await
            .map_err(ErrorDto::database)?;
        Ok(JournalPorts {
            journal: &self.reading,
            station_time: self.station_time.as_ref(),
            station,
            assistant_names: AssistantNamesFile::in_folder(&self.folder).read(),
            imported_stations: ImportedStationNames::of(
                &imported,
                station,
                self.station_time.today(),
            ),
        })
    }
}
