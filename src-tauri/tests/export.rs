//! The export chosen in the application's menu, without a window: a stand-in of the dialogs
//! answers the save dialog and records what the application asks and says; the file is read back
//! with SQL. The native menu and dialogs are checked once by a person (`evidence/21.1.md`, AC4).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{DateTime, FixedOffset, Utc};
use comptoir_kernel::{CalendarDay, Clock, IdGenerator, StationTime, TimeAtTheStation};
use comptoir_lib::commands::read_last_export_inner;
use comptoir_lib::contract::LastExportShown;
use comptoir_lib::export::{
    DONE_TITLE, ExportDialogs, ExportPorts, ExportSaid, FAILED_TITLE, SavedFile, THE_DATA,
    export_from_the_menu, folder_of_the_data, suggested_file_name,
};
use comptoir_sqlite::Database;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{Connection, SqliteConnection};
use tempfile::TempDir;
use uuid::Uuid;

/// The instant of the examples: late on 2026-12-01 in UTC, already 2026-12-02 at the station.
const NOW: &str = "2026-12-01T23:30:00Z";

fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(NOW)
        .expect("an instant in RFC 3339")
        .to_utc()
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

struct At(DateTime<Utc>);

impl Clock for At {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

/// A station one hour ahead of UTC, at the clock's instant.
struct OneHourAhead(DateTime<Utc>);

impl StationTime for OneHourAhead {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        let offset = FixedOffset::east_opt(3600).expect("an offset");
        TimeAtTheStation::of(instant.with_timezone(&offset).naive_local())
    }

    fn today(&self) -> CalendarDay {
        self.at_the_station(self.0).day
    }
}

/// The station's identifier of the examples, made as `about` makes it.
struct ExampleStation;

impl IdGenerator for ExampleStation {
    fn new_id(&self) -> Uuid {
        Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2101)
    }
}

/// The dialogs as a person would answer them: the save dialog gives `answer`.
struct DialogsStandIn {
    answer: Option<PathBuf>,
    suggested: Mutex<Vec<String>>,
    said: Mutex<Vec<ExportSaid>>,
}

impl DialogsStandIn {
    fn answering(answer: Option<PathBuf>) -> Self {
        Self {
            answer,
            suggested: Mutex::new(Vec::new()),
            said: Mutex::new(Vec::new()),
        }
    }

    fn suggested(&self) -> Vec<String> {
        self.suggested.lock().expect("the suggestions").clone()
    }

    fn said(&self) -> Vec<ExportSaid> {
        self.said.lock().expect("what was said").clone()
    }
}

impl ExportDialogs for DialogsStandIn {
    async fn ask_destination(&self, _file: &SavedFile, suggested: &str) -> Option<PathBuf> {
        self.suggested
            .lock()
            .expect("the suggestions")
            .push(suggested.to_string());
        self.answer.clone()
    }

    fn say(&self, _file: &SavedFile, said: &ExportSaid) {
        self.said.lock().expect("what was said").push(said.clone());
    }
}

async fn chosen_in_the_menu(database: &Database, dialogs: &DialogsStandIn) {
    let instant = now();
    export_from_the_menu(
        database,
        dialogs,
        ExportPorts {
            clock: &At(instant),
            station_time: &OneHourAhead(instant),
        },
    )
    .await;
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("an entry of the folder")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn the_name_offered_is_the_product_and_the_day() {
    assert_eq!(
        suggested_file_name(day("2026-12-02")),
        "Comptoir 2026-12-02.comptoir"
    );
}

#[tokio::test]
async fn a_place_given_gets_the_file_and_a_dialog_says_it_is_done() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-02.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(dialogs.suggested(), ["Comptoir 2026-12-02.comptoir"]);
    assert_eq!(
        dialogs.said(),
        [ExportSaid::Done {
            destination: destination.clone()
        }]
    );
    assert_eq!(dialogs.said()[0].title(&THE_DATA), DONE_TITLE);
    assert!(
        dialogs.said()[0]
            .message()
            .contains(&destination.display().to_string()),
        "the dialog does not name the file"
    );
    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let export: (i64, String, String, Option<String>) =
        sqlx::query_as("SELECT format, application_version, exported_at, station_id FROM export")
            .fetch_one(&mut file)
            .await
            .expect("the table export");
    file.close().await.expect("the file closes");
    assert_eq!(
        export,
        (
            1,
            env!("CARGO_PKG_VERSION").to_string(),
            "2026-12-01T23:30:00.000000000Z".to_string(),
            Some(ExampleStation.new_id().hyphenated().to_string()),
        )
    );
}

#[tokio::test]
async fn a_save_dialog_cancelled_writes_and_says_nothing() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    let before = names_in(data.path());
    let dialogs = DialogsStandIn::answering(None);

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(dialogs.said(), []);
    assert_eq!(names_in(data.path()), before);
}

/// What the application says of a destination it could not write, the only dialog it showed.
async fn said_of(destination: PathBuf) -> String {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    let dialogs = DialogsStandIn::answering(Some(destination));

    chosen_in_the_menu(&database, &dialogs).await;

    match dialogs.said().as_slice() {
        [failed @ ExportSaid::Failed { .. }] => {
            assert_eq!(failed.title(&THE_DATA), FAILED_TITLE);
            failed.message()
        }
        other => panic!("the application said {other:?}"),
    }
}

#[tokio::test]
async fn a_folder_missing_is_said_to_exist_no_more_and_nothing_is_written() {
    let elsewhere = TempDir::new().expect("a folder for the export");
    let missing = elsewhere.path().join("missing");

    let said = said_of(missing.join("Comptoir 2026-12-02.comptoir")).await;

    assert_eq!(
        said,
        format!(
            "Le dossier {} n'existe plus.\n\nAucun fichier n'a été écrit.",
            missing.display()
        )
    );
    assert_eq!(names_in(elsewhere.path()), Vec::<String>::new());
}

#[cfg(unix)]
#[tokio::test]
async fn a_folder_the_system_refuses_is_said_refused_and_nothing_is_written() {
    use std::os::unix::fs::PermissionsExt;
    let elsewhere = TempDir::new().expect("a folder for the export");
    let set_mode = |mode| {
        std::fs::set_permissions(elsewhere.path(), std::fs::Permissions::from_mode(mode))
            .expect("the mode of the folder");
    };
    set_mode(0o500);

    let said = said_of(elsewhere.path().join("Comptoir 2026-12-02.comptoir")).await;

    set_mode(0o700);
    assert_eq!(
        said,
        format!(
            "Le système refuse d'écrire dans le dossier {}.\n\nAucun fichier n'a été écrit.",
            elsewhere.path().display()
        )
    );
    assert_eq!(names_in(elsewhere.path()), Vec::<String>::new());
}

#[tokio::test]
async fn cpt_25_14_ac1_an_export_written_is_read_back_with_its_day_written_and_its_file() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    let folder = folder_of_the_data(&database);
    assert_eq!(
        read_last_export_inner(folder).expect("the read"),
        None,
        "no export before the first"
    );
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-02.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(
        read_last_export_inner(folder).expect("the read"),
        Some(LastExportShown {
            day_shown: "2 déc. 2026".to_string(),
            file: destination.display().to_string(),
            file_name: "Comptoir 2026-12-02.comptoir".to_string(),
        })
    );
}

#[tokio::test]
async fn cpt_25_14_ac1_an_export_cancelled_or_refused_keeps_the_last_one() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    let folder = folder_of_the_data(&database);
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-02.comptoir");
    chosen_in_the_menu(
        &database,
        &DialogsStandIn::answering(Some(destination.clone())),
    )
    .await;
    let first = read_last_export_inner(folder).expect("the read");

    chosen_in_the_menu(&database, &DialogsStandIn::answering(None)).await;
    let gone = elsewhere.path().join("parti").join("Comptoir.comptoir");
    chosen_in_the_menu(&database, &DialogsStandIn::answering(Some(gone))).await;

    assert_eq!(read_last_export_inner(folder).expect("the read"), first);
}

/// CPT-12.7 AC4: the fixed charges with their amounts, the target hourly rates and the production
/// hours travel in the export, each row of their tables in the file as it is in the database; the
/// appliances and the prices of the kWh too (CPT-11.8).
#[tokio::test]
async fn cpt_12_7_ac4_the_file_holds_the_charges_their_amounts_the_rates_and_the_production_hours()
{
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    support::the_settings_of_a_venue(&database).await;
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-02.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(
        dialogs.said(),
        [ExportSaid::Done {
            destination: destination.clone()
        }]
    );
    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let tables = [
        "fixed_charge",
        "fixed_charge_amount",
        "target_hourly_rate",
        "production_hours",
        "appliance",
        "kwh_price",
    ];
    for table in tables {
        let statement = format!("SELECT * FROM {table} ORDER BY id");
        let in_the_file = rows_of(&mut file, &statement).await;
        let mut in_the_database = database.pool().acquire().await.expect("a connection");
        let in_the_database = rows_of(&mut in_the_database, &statement).await;
        assert!(!in_the_file.is_empty(), "{table} is empty in the file");
        assert_eq!(in_the_file, in_the_database, "{table}");
    }
    file.close().await.expect("the file closes");
}

/// CPT-13.7 AC4: the channels, the sales and their packaging travel in the export, each row of
/// their tables in the file as it is in the database, the position of each channel and of each
/// packaging with it.
#[tokio::test]
async fn cpt_13_7_ac4_the_file_holds_the_channels_the_sales_and_their_packaging() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    support::the_channels_and_sales_of_a_venue(&database).await;
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-05.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(
        dialogs.said(),
        [ExportSaid::Done {
            destination: destination.clone()
        }]
    );
    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    for (table, rows) in [("channel", 2), ("sale", 3), ("sale_packaging", 1)] {
        let statement = format!("SELECT * FROM {table} ORDER BY id");
        let in_the_file = rows_of(&mut file, &statement).await;
        let mut in_the_database = database.pool().acquire().await.expect("a connection");
        let in_the_database = rows_of(&mut in_the_database, &statement).await;
        assert_eq!(in_the_file.len(), rows, "{table}");
        assert_eq!(in_the_file, in_the_database, "{table}");
    }
    file.close().await.expect("the file closes");
}

/// CPT-16.6 AC5: the entries of the change journal travel in the export with their write and the
/// write they undo, those written before writes were kept holding none, each row of the journal
/// in the file as it is in the database.
#[tokio::test]
async fn cpt_16_6_ac5_the_file_holds_each_entry_with_its_write_and_what_it_undoes() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    let writes = support::entries_before_and_after_writes_were_kept(&database).await;
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-13.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(
        dialogs.said(),
        [ExportSaid::Done {
            destination: destination.clone()
        }]
    );
    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let statement = "SELECT * FROM change_entry ORDER BY recording_number";
    let in_the_file = rows_of(&mut file, statement).await;
    let mut in_the_database = database.pool().acquire().await.expect("a connection");
    let in_the_database = rows_of(&mut in_the_database, statement).await;
    assert_eq!(in_the_file, in_the_database);
    let in_the_file = rows_of(
        &mut file,
        "SELECT id, write_id, undoes_write_id FROM change_entry ORDER BY recording_number",
    )
    .await;
    let kept: Vec<Vec<Option<String>>> = writes
        .into_iter()
        .map(|(id, write, undoes)| vec![Some(id), write, undoes])
        .collect();
    assert_eq!(in_the_file, kept);
    assert!(kept[0][1].is_none() && kept[2][1].is_some() && kept[3][2].is_some());
    file.close().await.expect("the file closes");
}

/// CPT-16.10 AC4: the requests travel in the export, waiting, accepted and refused, each row of
/// their table in the file as it is in the database.
#[tokio::test]
async fn cpt_16_10_ac4_the_file_holds_the_requests_in_their_states() {
    let data = TempDir::new().expect("a data folder");
    let database = Database::open(data.path()).await.expect("the database");
    database
        .station(&ExampleStation)
        .await
        .expect("the station");
    support::the_requests_of_a_station(&database).await;
    let elsewhere = TempDir::new().expect("a folder for the export");
    let destination = elsewhere.path().join("Comptoir 2026-12-14.comptoir");
    let dialogs = DialogsStandIn::answering(Some(destination.clone()));

    chosen_in_the_menu(&database, &dialogs).await;

    assert_eq!(
        dialogs.said(),
        [ExportSaid::Done {
            destination: destination.clone()
        }]
    );
    let options = SqliteConnectOptions::new()
        .filename(&destination)
        .read_only(true);
    let mut file = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let statement = "SELECT * FROM request ORDER BY position";
    let in_the_file = rows_of(&mut file, statement).await;
    let mut in_the_database = database.pool().acquire().await.expect("a connection");
    let in_the_database = rows_of(&mut in_the_database, statement).await;
    assert_eq!(in_the_file.len(), 3);
    assert_eq!(in_the_file, in_the_database);
    let states = rows_of(&mut file, "SELECT state FROM request ORDER BY position").await;
    let states: Vec<Option<String>> = states.into_iter().flatten().collect();
    assert_eq!(
        states,
        [Some("waiting"), Some("accepted"), Some("refused")].map(|s| s.map(String::from))
    );
    file.close().await.expect("the file closes");
}

/// Every row a statement reads, each column read as its text.
async fn rows_of(connection: &mut SqliteConnection, statement: &str) -> Vec<Vec<Option<String>>> {
    use sqlx::Row;
    let rows = sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
        .fetch_all(&mut *connection)
        .await
        .expect("the rows");
    rows.iter()
        .map(|row| {
            (0..row.columns().len())
                .map(|at| {
                    row.try_get::<Option<String>, _>(at)
                        .or_else(|_| {
                            row.try_get::<Option<i64>, _>(at)
                                .map(|number| number.map(|n| n.to_string()))
                        })
                        .expect("a text or a whole number")
                })
                .collect()
        })
        .collect()
}
