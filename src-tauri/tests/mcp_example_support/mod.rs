//! What the tests of the tools of M2 share: a throwaway data folder holding the example data set,
//! the venue made by the core in Paris, the binary started on it on the set's today, and the three
//! contexts composed on its database as the person at the station reads and writes them, to write
//! the data of a test and to read the operations of the commands the tools are compared to.

use std::path::Path;
use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::StationId;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::example_data::{LoadOptions, load_example_data_with};
use comptoir_lib::forecast::ForecastOfTheStation;
use comptoir_lib::journal::Journal;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::Database;
use serde_json::Value;
use tempfile::TempDir;

use crate::mcp_support::{CLIENT_NAME, Client, client_on_the_day};

/// The set's today, the day the binary is started on.
pub fn today() -> String {
    example_data().today.to_string()
}

/// The database of a folder with the three contexts composed on it as the person at the station
/// reads and writes them, and its journal, on the set's today: what the data of a test is written
/// with, and what the operations of the commands are read with, to compare the tools to them.
pub struct Station {
    pub database: Database,
    pub purchasing: Purchasing,
    pub recipes: Recipes,
    pub venue: VenueSettings,
    pub forecast: ForecastOfTheStation,
    pub journal: Journal,
}

impl Station {
    pub async fn opened(folder: &Path) -> Self {
        let database = Database::open(folder).await.expect("the database opens");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(example_data().today), SystemClock, &database)
            .await
            .expect("a noon");
        let ids = || Arc::new(UuidV7Generator);
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            ids(),
            Arc::clone(&station_time),
        );
        let recipes =
            Recipes::of_the_person_at_the_station(&database, station, Arc::clone(&clock), ids());
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            ids(),
            Arc::clone(&station_time),
        );
        let forecast = ForecastOfTheStation::of_the_person_at_the_station(
            &database,
            station,
            clock,
            ids(),
            Arc::clone(&station_time),
        );
        let journal = Journal::on(&database, station, station_time);
        Self {
            database,
            purchasing,
            recipes,
            venue,
            forecast,
            journal,
        }
    }

    pub async fn closed(self) {
        drop((
            self.purchasing,
            self.recipes,
            self.venue,
            self.forecast,
            self.journal,
        ));
        self.database.close().await;
    }
}

/// A throwaway data folder as the application leaves it, the example data set loaded into it and
/// the venue made by the core in Paris.
pub async fn example_folder() -> TempDir {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, station) = opened(folder.path()).await;
    load_example_data_with(&database, station, &example_data(), LoadOptions::default())
        .await
        .expect("the set loaded");
    venue_made_in_paris(&database, station).await;
    database.close().await;
    folder
}

/// A throwaway data folder, the venue made by the core in Paris first, then the example data set
/// loaded with `options`, which names the venue and makes it not subject to VAT when they ask, as
/// the application loads the set into a folder it opened: with its forecast or without.
pub async fn example_folder_with(options: LoadOptions) -> TempDir {
    let folder = TempDir::new().expect("a temporary folder");
    let (database, station) = opened(folder.path()).await;
    venue_made_in_paris(&database, station).await;
    load_example_data_with(&database, station, &example_data(), options)
        .await
        .expect("the set loaded");
    database.close().await;
    folder
}

/// The database of `folder` opened, with its station.
async fn opened(folder: &Path) -> (Database, StationId) {
    let database = Database::open(folder).await.expect("the database opens");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    (database, station)
}

/// The venue made by the core in Paris, when the database has none.
async fn venue_made_in_paris(database: &Database, station: StationId) {
    let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
    venue_made_when_none(
        database,
        station,
        MADE_AT_THE_OPENING,
        VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &paris,
        },
    )
    .await
    .expect("the venue made");
}

/// The binary started on the folder on the set's today.
pub async fn client_on(folder: &Path) -> Client {
    let (client, _stderr) = client_on_the_day(folder, CLIENT_NAME, &today()).await;
    client
}

/// An answer without the exact values a tool gives beside the figures: what the operation of the
/// commands answers.
pub fn without_exact(mut value: Value) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(object) => {
                object.remove("exact");
                object.values_mut().for_each(strip);
            }
            Value::Array(values) => values.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut value);
    value
}

/// The decimal text a tool gives beside an exact value.
pub fn rounded(exact: &Value) -> &str {
    exact["rounded"]
        .as_str()
        .unwrap_or_else(|| panic!("an exact value: {exact}"))
}
