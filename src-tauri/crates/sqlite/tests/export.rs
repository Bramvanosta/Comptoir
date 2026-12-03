//! The export of the data on a real SQLite, the file read back with SQL: every row of every table
//! and the table `export` (AC1); a write unit of another connection running during the export
//! (AC2); a destination that cannot be written and an export that fails halfway (AC3).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{Actor, ChangeRecorder, Entries, Outcome, WriteUnit};
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::testing::{a_supplier, an_article};
use comptoir_purchasing::{ArticleRepository, SupplierRepository};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{DATABASE_FILE, EXPORT_FORMAT, ExportError, SqliteStores, SqliteWriteUnit};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{AssertSqlSafe, Connection, SqliteConnection};
use tempfile::TempDir;
use tokio::sync::oneshot;
use uuid::Uuid;

/// The time of the clock of the export, an example.
const EXPORTED_AT: &str = "2026-01-15T09:30:00.123456789Z";

/// The station the database holds, an example, other than the one its entries name.
const STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2100);

/// The version of the application that exports, an example.
const VERSION: &str = "1.2.3-exemple";

/// How long the unit holds the lock of writing once the export has begun.
const HELD: Duration = Duration::from_millis(300);

struct Station {
    database: TestDatabase,
    unit: Arc<SqliteWriteUnit>,
}

/// A database of its own, its entries at a fixed time on the example station.
async fn a_station() -> Station {
    let database = TestDatabase::new().await;
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-01-14T08:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = Arc::new(SqliteWriteUnit::new(database.pool().clone(), recorder));
    Station { database, unit }
}

/// Adds two articles and a supplier, each in a unit of its own with its entry.
async fn with_articles_and_a_supplier(station: &Station) {
    let articles = [
        an_article()
            .with_id(example_id(0x2101).into())
            .named("Farine exemple")
            .build(),
        an_article()
            .with_id(example_id(0x2102).into())
            .named("Miel exemple")
            .build(),
    ];
    for article in &articles {
        written(station, async |stores: &mut SqliteStores| {
            stores.add_article(article).await.map(|_| ())
        })
        .await;
    }
    let supplier = a_supplier()
        .with_id(example_id(0x2103).into())
        .named("Fournisseur exemple")
        .build();
    written(station, async |stores: &mut SqliteStores| {
        stores.add_supplier(&supplier).await.map(|_| ())
    })
    .await;
    station
        .database
        .database()
        .station(&TheseIds::new([STATION]))
        .await
        .expect("the station");
}

async fn written(
    station: &Station,
    work: impl AsyncFnOnce(&mut SqliteStores) -> Result<(), sqlx::Error>,
) {
    station
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                work(stores).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
}

async fn exported(station: &Station, destination: &Path) -> Result<(), ExportError> {
    station
        .database
        .database()
        .export(destination, &FixedClock::at(time(EXPORTED_AT)), VERSION)
        .await
}

/// The names in a folder, sorted.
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

/// A connection on the exported file alone, which it only reads.
async fn reading(file: &Path) -> SqliteConnection {
    let options = SqliteConnectOptions::new().filename(file).read_only(true);
    SqliteConnection::connect_with(&options)
        .await
        .expect("the exported file opens")
}

/// What is wrong between the tables of the exported file and those of the database: a table
/// missing on one side, a definition that differs, or rows that one holds and the other does not,
/// compared value by value, their types included. Empty when the file holds the database as it is.
async fn differences(file: &Path, database: &Path) -> Vec<String> {
    let mut connection = reading(file).await;
    sqlx::query("ATTACH DATABASE ? AS source")
        .bind(database.to_str().expect("a path in UTF-8"))
        .execute(&mut connection)
        .await
        .expect("the database attached");
    let mut found = Vec::new();
    let schema = |side: &str| {
        format!(
            "SELECT type, name, tbl_name, sql FROM {side}.sqlite_schema WHERE name <> 'export' \
             AND type IN ('table', 'index', 'trigger', 'view')"
        )
    };
    for (one, other) in [("main", "source"), ("source", "main")] {
        let extra: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT type, name FROM ({} EXCEPT {})",
            schema(one),
            schema(other)
        )))
        .fetch_all(&mut connection)
        .await
        .expect("the schemas compared");
        found.extend(
            extra
                .into_iter()
                .map(|(kind, name)| format!("the {kind} {name} of {one} differs in {other}")),
        );
    }
    let tables: Vec<String> =
        sqlx::query_scalar("SELECT name FROM source.sqlite_schema WHERE type = 'table'")
            .fetch_all(&mut connection)
            .await
            .expect("the tables");
    for table in tables {
        let (in_file, in_database, only_in_file, only_in_database): (i64, i64, i64, i64) =
            // The names of the tables come from the database itself.
            sqlx::query_as(AssertSqlSafe(format!(
                "SELECT (SELECT count(*) FROM main.\"{table}\"), \
                 (SELECT count(*) FROM source.\"{table}\"), \
                 (SELECT count(*) FROM (SELECT * FROM main.\"{table}\" EXCEPT \
                  SELECT * FROM source.\"{table}\")), \
                 (SELECT count(*) FROM (SELECT * FROM source.\"{table}\" EXCEPT \
                  SELECT * FROM main.\"{table}\"))"
            )))
            .fetch_one(&mut connection)
            .await
            .unwrap_or_else(|e| panic!("the table {table} compared: {e}"));
        if (in_file, only_in_file, only_in_database) != (in_database, 0, 0) {
            found.push(format!(
                "{table}: {in_file} rows in the file, {in_database} in the database, \
                 {only_in_file} only in the file, {only_in_database} only in the database"
            ));
        }
    }
    connection.close().await.expect("the connection closes");
    found
}

/// The rows of a table of the exported file.
async fn count_in(file: &Path, table: &'static str) -> i64 {
    let mut connection = reading(file).await;
    let count = sqlx::query_scalar(match table {
        "article" => "SELECT count(*) FROM article",
        "change_entry" => "SELECT count(*) FROM change_entry",
        other => panic!("no count of {other}"),
    })
    .fetch_one(&mut connection)
    .await
    .expect("the count");
    connection.close().await.expect("the connection closes");
    count
}

fn destination_in(folder: &TempDir) -> PathBuf {
    folder.path().join("Comptoir 2026-01-15.comptoir")
}

#[tokio::test]
async fn ac1_the_file_holds_every_row_of_every_table_and_the_table_export() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    let folder = TempDir::new().expect("a folder");
    let destination = destination_in(&folder);

    exported(&station, &destination)
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));

    assert_eq!(names_in(folder.path()), ["Comptoir 2026-01-15.comptoir"]);
    let database = station.database.folder().join(DATABASE_FILE);
    assert_eq!(
        differences(&destination, &database).await,
        Vec::<String>::new()
    );
    assert_eq!(count_in(&destination, "article").await, 2);
    assert_eq!(count_in(&destination, "change_entry").await, 3);
    let mut connection = reading(&destination).await;
    let export: Vec<(i64, i64, String, String, Option<String>)> = sqlx::query_as(
        "SELECT only_row, format, application_version, exported_at, station_id FROM export",
    )
    .fetch_all(&mut connection)
    .await
    .expect("the table export");
    connection.close().await.expect("the connection closes");
    assert_eq!(
        export,
        [(
            1,
            EXPORT_FORMAT,
            VERSION.to_string(),
            EXPORTED_AT.to_string(),
            Some(STATION.hyphenated().to_string()),
        )]
    );
    assert_eq!(EXPORT_FORMAT, 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&destination)
            .expect("the file")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the mode of the file is {mode:o}");
    }
}

#[tokio::test]
async fn a_file_at_the_destination_is_replaced_by_the_export() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    let folder = TempDir::new().expect("a folder");
    let destination = destination_in(&folder);
    std::fs::write(&destination, "an older file, an example").expect("the older file");

    exported(&station, &destination)
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));

    assert_eq!(names_in(folder.path()), ["Comptoir 2026-01-15.comptoir"]);
    assert_eq!(count_in(&destination, "article").await, 2);
}

/// AC2, in the way of the lock tests of CPT-06.14: a unit writes an article, then, while it holds
/// the lock of writing, the export runs on another connection; the unit writes a second article
/// once the export has begun and a while more, and commits. The file holds the database before the
/// unit (no article of it, no entry) or after it (both articles, both entries), never a part.
#[tokio::test]
async fn ac2_a_unit_of_another_connection_during_the_export_is_in_the_file_whole_or_not_at_all() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    let (before_articles, before_entries) = (2, 3);
    let (has_written, first_has_written) = oneshot::channel();
    let (begins, export_begins) = oneshot::channel::<()>();
    let unit = Arc::clone(&station.unit);
    let first = tokio::spawn(async move {
        unit.run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                let syrup = an_article()
                    .with_id(example_id(0x2111).into())
                    .named("Sirop exemple")
                    .build();
                stores.add_article(&syrup).await?;
                entries.record(an_example_write());
                let _ = has_written.send(());
                let _ = export_begins.await;
                tokio::time::sleep(HELD).await;
                let jam = an_article()
                    .with_id(example_id(0x2112).into())
                    .named("Confiture exemple")
                    .build();
                stores.add_article(&jam).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
    });
    first_has_written
        .await
        .expect("the unit wrote its first article");
    let folder = TempDir::new().expect("a folder");
    let destination = destination_in(&folder);
    let _ = begins.send(());

    let export = exported(&station, &destination).await;
    first
        .await
        .expect("the unit ends")
        .unwrap_or_else(|e| panic!("the unit: {e}"));

    export.unwrap_or_else(|e| panic!("the export: {e}"));
    let in_file = (
        count_in(&destination, "article").await,
        count_in(&destination, "change_entry").await,
    );
    assert!(
        in_file == (before_articles, before_entries)
            || in_file == (before_articles + 2, before_entries + 2),
        "the file holds {in_file:?} articles and entries, a part of the unit"
    );
}

#[tokio::test]
async fn ac3_a_folder_missing_leaves_nothing_and_says_why() {
    let station = a_station().await;
    let folder = TempDir::new().expect("a folder");
    let missing = folder.path().join("missing");
    let destination = missing.join("Comptoir 2026-01-15.comptoir");

    let failure = exported(&station, &destination).await;

    match failure {
        Err(ExportError::Folder {
            folder: named,
            source,
        }) => {
            assert_eq!(named, missing);
            assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
        }
        other => panic!("the export ended otherwise: {other:?}"),
    }
    assert_eq!(names_in(folder.path()), Vec::<String>::new());
}

#[cfg(unix)]
#[tokio::test]
async fn ac3_a_folder_the_system_refuses_to_write_leaves_nothing_and_says_why() {
    use std::os::unix::fs::PermissionsExt;
    let station = a_station().await;
    let folder = TempDir::new().expect("a folder");
    let set_mode = |mode| {
        std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(mode))
            .expect("the mode of the folder");
    };
    set_mode(0o500);

    let failure = exported(&station, &destination_in(&folder)).await;

    set_mode(0o700);
    match failure {
        Err(ExportError::Folder { source, .. }) => {
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
        }
        other => panic!("the export ended otherwise: {other:?}"),
    }
    assert_eq!(names_in(folder.path()), Vec::<String>::new());
}

/// Halfway, once the copy is written: a table `export` already in the database, which the copy
/// cannot then create.
#[tokio::test]
async fn ac3_an_export_that_fails_once_copied_leaves_nothing_and_says_why() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    sqlx::query("CREATE TABLE export (example TEXT) STRICT")
        .execute(station.database.pool())
        .await
        .expect("a table export in the database");
    let folder = TempDir::new().expect("a folder");

    let failure = exported(&station, &destination_in(&folder)).await;

    match failure {
        Err(ExportError::Stamp(e)) => assert!(
            e.to_string().contains("table export already exists"),
            "the failure says otherwise: {e}"
        ),
        other => panic!("the export ended otherwise: {other:?}"),
    }
    assert_eq!(names_in(folder.path()), Vec::<String>::new());
}

/// Halfway, at the last step: the destination is a folder holding a file, which the complete copy
/// cannot replace.
#[tokio::test]
async fn ac3_an_export_that_fails_at_its_rename_leaves_nothing_and_says_why() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    let folder = TempDir::new().expect("a folder");
    let destination = destination_in(&folder);
    std::fs::create_dir(&destination).expect("a folder at the destination");
    std::fs::write(destination.join("example.txt"), "an example").expect("a file in it");

    let failure = exported(&station, &destination).await;

    match failure {
        Err(ExportError::Rename {
            destination: named, ..
        }) => assert_eq!(named, destination),
        other => panic!("the export ended otherwise: {other:?}"),
    }
    assert_eq!(names_in(folder.path()), ["Comptoir 2026-01-15.comptoir"]);
    assert_eq!(names_in(&destination), ["example.txt"]);
}

/// The station is made at the first reading of `about`: a database exported before it holds none,
/// and its export says so rather than name a station the copy does not hold.
#[tokio::test]
async fn a_database_that_never_made_its_station_is_exported_without_one() {
    let station = a_station().await;
    let folder = TempDir::new().expect("a folder");
    let destination = destination_in(&folder);

    exported(&station, &destination)
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));

    let mut connection = reading(&destination).await;
    let stations: (i64, Option<String>) =
        sqlx::query_as("SELECT (SELECT count(*) FROM station), (SELECT station_id FROM export)")
            .fetch_one(&mut connection)
            .await
            .expect("the stations");
    connection.close().await.expect("the connection closes");
    assert_eq!(stations, (0, None));
}

/// The database file and its journal, however the folder and the name are spelt, are refused
/// before anything is written: the export would replace the data in use.
#[tokio::test]
async fn the_files_of_the_database_in_use_are_refused_as_a_destination() {
    let station = a_station().await;
    with_articles_and_a_supplier(&station).await;
    let data = station.database.folder().to_path_buf();
    let before = names_in(&data);
    let roundabout = data
        .join("..")
        .join(data.file_name().expect("the name of the data folder"));
    let destinations = [
        data.join(DATABASE_FILE),
        data.join(format!("{DATABASE_FILE}-wal")),
        data.join(format!("{DATABASE_FILE}-shm")),
        data.join(DATABASE_FILE.to_uppercase()),
        roundabout.join(DATABASE_FILE),
    ];
    for destination in destinations {
        match exported(&station, &destination).await {
            Err(ExportError::DatabaseFile { destination: named }) => {
                assert_eq!(named, destination);
            }
            other => panic!("{} ended otherwise: {other:?}", destination.display()),
        }
    }
    assert_eq!(names_in(&data), before);
    let (articles,): (i64,) = sqlx::query_as("SELECT count(*) FROM article")
        .fetch_one(station.database.pool())
        .await
        .expect("the database still reads");
    assert_eq!(articles, 2);
}
