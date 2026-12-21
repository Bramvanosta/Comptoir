//! The import of an export onto a station that has data, on real SQLite files: the station holds
//! the export's data under its own identifier, the entries with the stations that wrote them, and a
//! copy of the database as it was is kept beside it, read back with what it held (AC2); an import
//! failing after the deletions began leaves the data and the triggers of the journal and of the
//! requests as they were
//! (AC3), the failure injected by a trigger of the example that refuses an article, which only the
//! insertions after every deletion meet.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use comptoir_journal::testing::contract::time;
use comptoir_journal::testing::{FixedClock, IdsInOrder, TheseIds};
use comptoir_journal::{Actor, ChangeRecorder, Entries, Outcome, StationId, WriteUnit};
use comptoir_kernel::CalendarDay;
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::testing::{a_supplier, an_article};
use comptoir_purchasing::{ArticleRepository, SupplierRepository};
use comptoir_recipes::RecipeRepository;
use comptoir_recipes::testing::a_recipe;
use comptoir_requests::testing::{a_request, a_request_id, a_write_id};
use comptoir_requests::{Request, RequestReading, RequestRepository, RequestState};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{
    CheckedExport, DATABASE_FILE, Database, HeldCounts, ImportError, MIGRATIONS, Replaced,
    SqliteStores, SqliteWriteUnit,
};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{AssertSqlSafe, Connection, SqliteConnection};
use tempfile::TempDir;
use uuid::Uuid;

/// The station of the exported database, an example.
const EXPORTED_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2301);

/// The station that has data, the import's destination, an example.
const OWN_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2302);

/// A third station, whose entry the export holds beside those of its own.
const OTHER_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2303);

/// A station written on after the others, its identifier below theirs, an example.
const LATER_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2300);

/// The day of the import at the station, an example.
const DAY: &str = "2026-03-02";

/// The message of the journal's triggers.
const NEVER_CHANGED: &str = "An entry of the change journal is never changed or removed.";

/// A write unit on `database` recording under `station`.
fn unit_on(
    database: &TestDatabase,
    station: Uuid,
    ids: Arc<dyn comptoir_kernel::IdGenerator>,
) -> SqliteWriteUnit {
    SqliteWriteUnit::new(
        database.pool().clone(),
        ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-02-20T08:00:00Z"))),
            ids,
            StationId::new(station),
        ),
    )
}

async fn written(
    unit: &SqliteWriteUnit,
    work: impl AsyncFnOnce(&mut SqliteStores) -> Result<(), sqlx::Error>,
) {
    unit.run(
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

/// The exported station: two articles and a recipe on its own station, a supplier written on
/// another, each with its entry, its station `EXPORTED_STATION`.
async fn the_exported_station() -> TestDatabase {
    let database = TestDatabase::new().await;
    let ids = Arc::new(IdsInOrder::default());
    let here = unit_on(&database, EXPORTED_STATION, ids.clone());
    let elsewhere = unit_on(&database, OTHER_STATION, ids);
    written(&here, async |stores: &mut SqliteStores| {
        let flour = an_article()
            .with_id(example_id(0x2301).into())
            .named("Farine exemple");
        stores.add_article(&flour.build()).await?;
        let honey = an_article()
            .with_id(example_id(0x2302).into())
            .named("Miel exemple");
        stores.add_article(&honey.build()).await.map(|_| ())
    })
    .await;
    written(&elsewhere, async |stores: &mut SqliteStores| {
        let supplier = a_supplier()
            .with_id(example_id(0x2303).into())
            .named("Grossiste exemple");
        stores.add_supplier(&supplier.build()).await.map(|_| ())
    })
    .await;
    written(&here, async |stores: &mut SqliteStores| {
        let tart = a_recipe()
            .with_id(example_id(0x2304).into())
            .named("Tarte exemple");
        stores.add_recipe(&tart.build()).await.map(|_| ())
    })
    .await;
    database
        .database()
        .station(&TheseIds::new([EXPORTED_STATION]))
        .await
        .expect("the station");
    database
}

/// The station that has data: an article, a recipe and two suppliers, each with its entry, its
/// station `OWN_STATION`.
async fn a_station_with_data() -> TestDatabase {
    let database = TestDatabase::new().await;
    database
        .database()
        .station(&TheseIds::new([OWN_STATION]))
        .await
        .expect("the station");
    let own = unit_on(&database, OWN_STATION, Arc::new(IdsInOrder::default()));
    written(&own, async |stores: &mut SqliteStores| {
        let sugar = an_article()
            .with_id(example_id(0x2311).into())
            .named("Sucre exemple");
        stores.add_article(&sugar.build()).await.map(|_| ())
    })
    .await;
    written(&own, async |stores: &mut SqliteStores| {
        let cake = a_recipe()
            .with_id(example_id(0x2312).into())
            .named("Gâteau exemple");
        stores.add_recipe(&cake.build()).await.map(|_| ())
    })
    .await;
    // More entries than the export holds, so that SQLite's numbering is seen to start again from
    // the file's.
    for (id, name) in [
        (0x2313, "Fournisseur exemple"),
        (0x2314, "Épicerie exemple"),
    ] {
        written(&own, async |stores: &mut SqliteStores| {
            let supplier = a_supplier().with_id(example_id(id).into()).named(name);
            stores.add_supplier(&supplier.build()).await.map(|_| ())
        })
        .await;
    }
    database
}

/// An export of the exported station, in a folder of its own.
struct Export {
    file: PathBuf,
    _folder: TempDir,
    _station: TestDatabase,
}

async fn an_export() -> Export {
    let station = the_exported_station().await;
    let folder = TempDir::new().expect("a folder");
    let file = folder.path().join("Comptoir 2026-02-21.comptoir");
    station
        .database()
        .export(
            &file,
            &FixedClock::at(time("2026-02-21T09:30:00Z")),
            "1.2.3-exemple",
        )
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));
    Export {
        file,
        _folder: folder,
        _station: station,
    }
}

fn day() -> CalendarDay {
    CalendarDay::parse(DAY).expect("a day")
}

/// What the station holds, counted as the person is asked about it.
async fn held(station: &TestDatabase) -> HeldCounts {
    station
        .database()
        .held_counts()
        .await
        .expect("what the station holds")
}

async fn replacing(station: &TestDatabase, file: &Path) -> Result<Replaced, ImportError> {
    let held = held(station).await;
    CheckedExport::of(file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"))
        .replacing(station.database(), &held, day())
        .await
}

/// A copy of the database as it is now, by `VACUUM INTO`, to compare it with later.
async fn snapshot(database: &Database, folder: &Path) -> PathBuf {
    let file = folder.join("snapshot.db");
    sqlx::query("VACUUM INTO ?")
        .bind(file.to_str().expect("a path in UTF-8"))
        .execute(database.pool())
        .await
        .expect("the snapshot");
    file
}

/// A connection reading `database`, `file` attached as `file`.
async fn beside(database: &Path, file: &Path) -> SqliteConnection {
    let options = SqliteConnectOptions::new()
        .filename(database)
        .read_only(true);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the database opens");
    sqlx::query("ATTACH DATABASE ? AS file")
        .bind(file.to_str().expect("a path in UTF-8"))
        .execute(&mut connection)
        .await
        .expect("the file attached");
    connection
}

/// What differs between the rows of the tables of `database` and those of `file`, row by row,
/// value by value, in both directions; the tables in `left_out` and those each database keeps for
/// itself left out. Empty when both hold the same rows.
async fn differences(database: &Path, file: &Path, left_out: &[&str]) -> Vec<String> {
    let mut connection = beside(database, file).await;
    let tables_of = async |connection: &mut SqliteConnection, schema: &str| -> Vec<String> {
        sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT name FROM {schema}.sqlite_schema WHERE type = 'table' AND name NOT IN \
             ('export', '_sqlx_migrations') ORDER BY name"
        )))
        .fetch_all(connection)
        .await
        .expect("the tables")
    };
    let tables = tables_of(&mut connection, "file").await;
    assert_eq!(tables_of(&mut connection, "main").await, tables);
    let mut found = Vec::new();
    for table in tables
        .iter()
        .filter(|table| !left_out.contains(&table.as_str()))
    {
        // The names of the tables come from the databases themselves.
        let (in_file, in_main, only_in_file, only_in_main): (i64, i64, i64, i64) =
            sqlx::query_as(AssertSqlSafe(format!(
                "SELECT (SELECT count(*) FROM file.\"{table}\"), \
                 (SELECT count(*) FROM main.\"{table}\"), \
                 (SELECT count(*) FROM (SELECT * FROM file.\"{table}\" EXCEPT \
                  SELECT * FROM main.\"{table}\")), \
                 (SELECT count(*) FROM (SELECT * FROM main.\"{table}\" EXCEPT \
                  SELECT * FROM file.\"{table}\"))"
            )))
            .fetch_one(&mut connection)
            .await
            .unwrap_or_else(|e| panic!("the table {table} compared: {e}"));
        if (in_main, only_in_file, only_in_main) != (in_file, 0, 0) {
            found.push(format!(
                "{table}: {in_file} rows in the file, {in_main} in the database, \
                 {only_in_file} only in the file, {only_in_main} only in the database"
            ));
        }
    }
    connection.close().await.expect("the connection closes");
    found
}

/// The objects of the schema of `database` and of `file` that differ, in both directions.
async fn schema_differences(database: &Path, file: &Path) -> Vec<(String, String)> {
    let mut connection = beside(database, file).await;
    let found = sqlx::query_as(
        "SELECT type, name FROM (\
         SELECT type, name, tbl_name, sql FROM main.sqlite_schema \
         EXCEPT SELECT type, name, tbl_name, sql FROM file.sqlite_schema) \
         UNION ALL SELECT type, name FROM (\
         SELECT type, name, tbl_name, sql FROM file.sqlite_schema \
         EXCEPT SELECT type, name, tbl_name, sql FROM main.sqlite_schema)",
    )
    .fetch_all(&mut connection)
    .await
    .expect("the schemas compared");
    connection.close().await.expect("the connection closes");
    found
}

/// The triggers of the tables kept for good, the journal and the requests, by name, with their
/// definitions.
async fn kept_triggers(station: &TestDatabase) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT name, sql FROM sqlite_schema WHERE type = 'trigger' \
         AND tbl_name IN ('change_entry', 'request') ORDER BY name",
    )
    .fetch_all(station.pool())
    .await
    .expect("the triggers")
}

/// The journal refuses that an entry is changed, removed, emptied or replaced.
async fn assert_the_journal_refuses_its_changes(station: &TestDatabase) {
    for statement in [
        "UPDATE change_entry SET action = 'deleted' WHERE recording_number = 1",
        "DELETE FROM change_entry WHERE recording_number = 1",
        "DELETE FROM change_entry",
        "INSERT OR REPLACE INTO change_entry SELECT * FROM change_entry WHERE recording_number = 1",
    ] {
        let refused = sqlx::query(statement)
            .execute(station.pool())
            .await
            .expect_err(statement);
        assert!(
            refused.to_string().contains(NEVER_CHANGED),
            "{statement}: {refused}"
        );
    }
}

/// The stations the imports brought, with the day of their import and their place, in their order.
async fn stations_brought(station: &TestDatabase) -> Vec<(String, Option<String>, i64)> {
    sqlx::query_as("SELECT id, imported_on, place FROM imported_station ORDER BY place")
        .fetch_all(station.pool())
        .await
        .expect("the stations brought")
}

/// The stations the entries name, in their order.
async fn stations_of_the_entries(pool: &sqlx::SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT station_id FROM change_entry ORDER BY recording_number")
        .fetch_all(pool)
        .await
        .expect("the stations of the entries")
}

#[tokio::test]
async fn ac2_the_station_holds_the_exports_data_under_its_own_station_and_keeps_a_copy_of_what_it_held()
 {
    let export = an_export().await;
    let station = a_station_with_data().await;
    let elsewhere = TempDir::new().expect("a folder");
    let before = snapshot(station.database(), elsewhere.path()).await;
    let triggers_before = kept_triggers(&station).await;
    assert_eq!(triggers_before.len(), 7);
    // A process that shares the database, as the MCP server does, opened before the import.
    let shared = Database::open_current(station.folder(), &MIGRATIONS)
        .await
        .unwrap_or_else(|e| panic!("the database opened beside: {e}"));
    let mut opened_before = shared.pool().acquire().await.expect("a connection");
    let names = "SELECT name FROM article ORDER BY name";
    let read_before: Vec<String> = sqlx::query_scalar(names)
        .fetch_all(&mut *opened_before)
        .await
        .expect("the articles before");
    let held = held(&station).await;
    assert!(!held.is_empty());
    assert_eq!(
        (held.articles, held.recipes, held.entries),
        (1, 1, 4),
        "what the person is asked about"
    );

    let replaced = CheckedExport::of(&export.file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"))
        .replacing(station.database(), &held, day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let copy = station
        .folder()
        .join(format!("{DATABASE_FILE}.bak-import-{DAY}"));
    assert_eq!(
        replaced,
        Replaced {
            copy: copy.clone(),
            station: Some(StationId::new(OWN_STATION)),
        }
    );
    assert_eq!(
        station
            .database()
            .kept_station()
            .await
            .expect("the station"),
        Some(StationId::new(OWN_STATION))
    );
    assert_eq!(
        differences(
            station.database().path(),
            &export.file,
            &["station", "imported_station"]
        )
        .await,
        Vec::<String>::new()
    );
    let other = OTHER_STATION.hyphenated().to_string();
    let exported = EXPORTED_STATION.hyphenated().to_string();
    assert_eq!(
        stations_of_the_entries(station.pool()).await,
        [exported.clone(), other.clone(), exported.clone()]
    );
    assert_eq!(
        stations_brought(&station).await,
        [
            (exported, Some(DAY.to_string()), 1),
            (other, Some(DAY.to_string()), 2)
        ]
    );
    assert_eq!(kept_triggers(&station).await, triggers_before);
    assert_the_journal_refuses_its_changes(&station).await;
    assert_eq!(read_before, ["Sucre exemple"]);
    let read_after: Vec<String> = sqlx::query_scalar(names)
        .fetch_all(&mut *opened_before)
        .await
        .expect("the articles after");
    assert_eq!(read_after, ["Farine exemple", "Miel exemple"]);
    drop(opened_before);
    shared.close().await;

    let mode = std::fs::metadata(&copy)
        .expect("the copy")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "the mode of the copy: {mode:o}");
    assert_eq!(differences(&copy, &before, &[]).await, Vec::<String>::new());
    assert_eq!(schema_differences(&copy, &before).await, Vec::new());
    let mut kept = beside(&copy, &before).await;
    let held_by_the_copy: Vec<String> = sqlx::query_scalar(names)
        .fetch_all(&mut kept)
        .await
        .expect("the articles of the copy");
    assert_eq!(held_by_the_copy, ["Sucre exemple"]);
    kept.close().await.expect("the copy closes");
    let partials: Vec<_> = std::fs::read_dir(station.folder())
        .expect("the folder")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".partial"))
        .collect();
    assert_eq!(partials, Vec::<String>::new());
}

/// An entry of the journal of `database` written on `station`, as a synchronisation would bring
/// it: a write unit records on the station the database keeps.
async fn an_entry_written_on(database: &TestDatabase, station: Uuid, id: Uuid) {
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, write_id) VALUES \
         (?1, '2026-02-20T08:00:00.000000000Z', ?2, 'person', NULL, 'recipe', \
         'recette-exemple', 'changed', '[]', ?1)",
    )
    .bind(id.hyphenated().to_string())
    .bind(station.hyphenated().to_string())
    .execute(database.pool())
    .await
    .expect("the entry");
}

/// An export of `station` into `folder`, under `name`.
async fn exported(station: &TestDatabase, folder: &Path, name: &str) -> PathBuf {
    let file = folder.join(name);
    station
        .database()
        .export(
            &file,
            &FixedClock::at(time("2026-02-21T09:30:00Z")),
            "1.2.3-exemple",
        )
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));
    file
}

/// CPT-33 of the acceptance of 0.3.0-rc.2: an import records each station its file brings but this
/// one, on the day of the import, those of one import in the order of their first entry, not of
/// their identifiers, into an empty station as onto one that has data; a file that holds an earlier
/// import keeps the day its stations had, the station it brings now placed after them, and this
/// station, which the file had brought, kept as the file had it.
#[tokio::test]
async fn an_import_records_the_stations_its_file_brings_and_a_file_keeps_those_an_earlier_import_brought()
 {
    let folder = TempDir::new().expect("a folder");
    let first = the_exported_station().await;
    an_entry_written_on(&first, LATER_STATION, Uuid::from_u128(0x9001)).await;
    let first_file = exported(&first, folder.path(), "Comptoir premier.comptoir").await;
    let [exported_station, other, later, own] =
        [EXPORTED_STATION, OTHER_STATION, LATER_STATION, OWN_STATION]
            .map(|station| station.hyphenated().to_string());
    let on = |day: &str| Some(day.to_string());

    let empty = TestDatabase::new().await;
    empty
        .database()
        .import_into_empty(&first_file, day())
        .await
        .unwrap_or_else(|e| panic!("the import into an empty station: {e}"));
    let middle = a_station_with_data().await;
    let held_by_the_middle = held(&middle).await;
    CheckedExport::of(&first_file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"))
        .replacing(
            middle.database(),
            &held_by_the_middle,
            CalendarDay::parse("2026-02-25").expect("a day"),
        )
        .await
        .unwrap_or_else(|e| panic!("the import onto the middle station: {e}"));
    let brought_to_the_middle = stations_brought(&middle).await;
    an_entry_written_on(&middle, OWN_STATION, Uuid::from_u128(0xa001)).await;
    let second_file = exported(&middle, folder.path(), "Comptoir second.comptoir").await;
    let last = the_exported_station().await;
    replacing(&last, &second_file)
        .await
        .unwrap_or_else(|e| panic!("the import onto the last station: {e}"));

    assert_eq!(
        stations_brought(&empty).await,
        [(other.clone(), on(DAY), 1), (later.clone(), on(DAY), 2)]
    );
    assert_eq!(
        brought_to_the_middle,
        [
            (exported_station.clone(), on("2026-02-25"), 1),
            (other.clone(), on("2026-02-25"), 2),
            (later.clone(), on("2026-02-25"), 3),
        ]
    );
    assert_eq!(
        stations_brought(&last).await,
        [
            (exported_station, on("2026-02-25"), 1),
            (other, on("2026-02-25"), 2),
            (later, on("2026-02-25"), 3),
            (own, on(DAY), 4),
        ]
    );
}

/// A copy is never replaced: a second import the same day keeps its copy under a name of its own.
#[tokio::test]
async fn a_second_import_the_same_day_keeps_a_copy_of_its_own() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    let first = replacing(&station, &export.file)
        .await
        .unwrap_or_else(|e| panic!("the first import: {e}"));
    let elsewhere = TempDir::new().expect("a folder");
    let between = snapshot(station.database(), elsewhere.path()).await;

    let second = replacing(&station, &export.file)
        .await
        .unwrap_or_else(|e| panic!("the second import: {e}"));

    let named = format!("{DATABASE_FILE}.bak-import-{DAY}");
    assert_eq!(first.copy, station.folder().join(&named));
    assert_eq!(second.copy, station.folder().join(format!("{named}-2")));
    let mut kept = beside(&first.copy, &between).await;
    let held_first: Vec<String> = sqlx::query_scalar("SELECT name FROM article ORDER BY name")
        .fetch_all(&mut kept)
        .await
        .expect("the articles of the first copy");
    assert_eq!(held_first, ["Sucre exemple"]);
    kept.close().await.expect("the copy closes");
    assert_eq!(
        differences(&second.copy, &between, &[]).await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn ac3_an_import_failing_after_the_deletions_leaves_the_data_and_the_triggers_as_they_were() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    // The injected failure, an example: an article refused as it is inserted, which happens once
    // every row of the station is deleted.
    sqlx::query(
        "CREATE TRIGGER example_refusing_an_article BEFORE INSERT ON article \
         BEGIN SELECT RAISE(ABORT, 'Example: an article refused.'); END",
    )
    .execute(station.pool())
    .await
    .expect("the trigger of the example");
    let elsewhere = TempDir::new().expect("a folder");
    let before = snapshot(station.database(), elsewhere.path()).await;
    let triggers_before = kept_triggers(&station).await;

    let answer = replacing(&station, &export.file).await;

    let Err(ImportError::Database(failure)) = &answer else {
        panic!("the import ended otherwise: {answer:?}");
    };
    assert!(
        failure.to_string().contains("Example: an article refused."),
        "{failure}"
    );
    assert_eq!(
        differences(station.database().path(), &before, &[]).await,
        Vec::<String>::new()
    );
    assert_eq!(
        schema_differences(station.database().path(), &before).await,
        Vec::new()
    );
    assert_eq!(kept_triggers(&station).await, triggers_before);
    assert_the_journal_refuses_its_changes(&station).await;
}

/// The person is asked about what the station held when it was counted: a write after it, here a
/// supplier with its entry, is never replaced by an import the person did not see coming.
#[tokio::test]
async fn an_import_is_refused_when_the_station_wrote_after_it_was_counted() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    let held = held(&station).await;
    let checked = CheckedExport::of(&export.file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"));
    let own = unit_on(
        &station,
        OWN_STATION,
        Arc::new(TheseIds::new([example_id(0x2320)])),
    );
    written(&own, async |stores: &mut SqliteStores| {
        let supplier = a_supplier()
            .with_id(example_id(0x2321).into())
            .named("Fournisseur exemple");
        stores.add_supplier(&supplier.build()).await.map(|_| ())
    })
    .await;
    let elsewhere = TempDir::new().expect("a folder");
    let before = snapshot(station.database(), elsewhere.path()).await;
    // No copy can be made in the folder: the import is refused before it tries.
    let locked = FolderLocked::of(station.folder());

    let answer = checked.replacing(station.database(), &held, day()).await;

    drop(locked);
    assert!(
        matches!(answer, Err(ImportError::ChangedMeanwhile)),
        "the import ended otherwise: {answer:?}"
    );
    assert_eq!(
        differences(station.database().path(), &before, &[]).await,
        Vec::<String>::new()
    );
    assert_eq!(copies_in(station.folder()), Vec::<String>::new());
}

/// A folder its owner may read but not write, as long as it is held: a copy cannot be made there.
struct FolderLocked(PathBuf);

impl FolderLocked {
    fn of(folder: &Path) -> Self {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o500))
            .expect("the folder read only");
        Self(folder.to_path_buf())
    }
}

impl Drop for FolderLocked {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
    }
}

/// The copies kept in a folder and their partial files, by name.
fn copies_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".bak-import-"))
        .collect();
    names.sort();
    names
}

/// A copy that cannot be made, in a folder the station may not write, stops the import before
/// anything is deleted.
#[tokio::test]
async fn a_copy_that_cannot_be_made_replaces_nothing() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    let elsewhere = TempDir::new().expect("a folder");
    let before = snapshot(station.database(), elsewhere.path()).await;
    let held = held(&station).await;
    let checked = CheckedExport::of(&export.file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"));
    let locked = FolderLocked::of(station.folder());

    let answer = checked.replacing(station.database(), &held, day()).await;

    drop(locked);
    assert!(
        matches!(answer, Err(ImportError::CopyNotKept(_))),
        "the import ended otherwise: {answer:?}"
    );
    assert_eq!(
        differences(station.database().path(), &before, &[]).await,
        Vec::<String>::new()
    );
    assert_eq!(copies_in(station.folder()), Vec::<String>::new());
}

/// A station that has data keeps its own row of `station`, never the file's: one that never made
/// it is refused, and nothing changes.
#[tokio::test]
async fn a_station_with_data_that_never_made_its_identifier_is_refused() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    sqlx::query("DELETE FROM station")
        .execute(station.pool())
        .await
        .expect("the station removed, as an example");
    let elsewhere = TempDir::new().expect("a folder");
    let before = snapshot(station.database(), elsewhere.path()).await;

    let answer = replacing(&station, &export.file).await;

    assert!(
        matches!(answer, Err(ImportError::NoStation)),
        "the import ended otherwise: {answer:?}"
    );
    assert_eq!(
        differences(station.database().path(), &before, &[]).await,
        Vec::<String>::new()
    );
    assert_eq!(station.database().kept_station().await.expect("read"), None);
}

/// The import drops and creates again the triggers of the tables kept for good, the journal and the
/// requests, alone: a migration that adds a trigger on another table fails here, so that the
/// import is taught it, rather than every import.
#[tokio::test]
async fn every_trigger_the_migrations_create_is_one_of_the_journal_or_of_the_requests() {
    let database = TestDatabase::new().await;
    let tables: Vec<(String, String)> = sqlx::query_as(
        "SELECT name, tbl_name FROM sqlite_schema WHERE type = 'trigger' ORDER BY name",
    )
    .fetch_all(database.pool())
    .await
    .expect("the triggers");
    let on = |table: &str, name: &str| (name.to_string(), table.to_string());
    assert_eq!(
        tables,
        [
            on("change_entry", "change_entry_never_changed"),
            on("change_entry", "change_entry_never_removed"),
            on("change_entry", "change_entry_never_replaced"),
            on("request", "request_asked_never_changed"),
            on("request", "request_decided_never_changed"),
            on("request", "request_never_removed"),
            on("request", "request_never_replaced"),
        ]
    );
}

/// Keeps a request in a unit of the station, journaled as asked.
async fn a_request_kept(unit: &SqliteWriteUnit, request: &Request) {
    unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, entries: &mut Entries| {
            entries.record(request.asked());
            stores.add_request(request).await?;
            Ok(Outcome::Commit(()))
        },
    )
    .await
    .unwrap_or_else(|e| panic!("the unit: {e}"));
}

/// CPT-16.10: a station holding a request accepted and a request refused, which the table never
/// lets change nor remove past the application, takes those of the export, one waiting and one
/// accepted, in their states: the import drops the triggers of the requests, deletes the station's
/// and inserts the file's, and creates the triggers again, which still refuse a removal after it.
#[tokio::test]
async fn a_station_with_decided_requests_takes_those_of_the_export() {
    let exported = the_exported_station().await;
    let entries = TheseIds::new([example_id(0x2391), example_id(0x2392)]);
    let here = unit_on(&exported, EXPORTED_STATION, Arc::new(entries));
    let accepted = RequestState::Accepted {
        at: time("2026-02-20T08:10:00Z"),
        write: a_write_id(7),
    };
    let of_the_export = [
        a_request().with_id(a_request_id(1)).build(),
        a_request()
            .with_id(a_request_id(2))
            .in_state(accepted.clone())
            .build(),
    ];
    for request in &of_the_export {
        a_request_kept(&here, request).await;
    }
    let folder = TempDir::new().expect("a folder");
    let file = folder.path().join("Comptoir 2026-02-21.comptoir");
    exported
        .database()
        .export(
            &file,
            &FixedClock::at(time("2026-02-21T09:30:00Z")),
            "1.2.3-exemple",
        )
        .await
        .unwrap_or_else(|e| panic!("the export: {e}"));
    let station = a_station_with_data().await;
    let entries = TheseIds::new([example_id(0x2393), example_id(0x2394)]);
    let own = unit_on(&station, OWN_STATION, Arc::new(entries));
    let refused = RequestState::Refused {
        at: time("2026-02-20T08:20:00Z"),
    };
    for (number, state) in [(1, accepted), (3, refused)] {
        let request = a_request().with_id(a_request_id(number)).in_state(state);
        a_request_kept(&own, &request.build()).await;
    }
    let removed = sqlx::query("DELETE FROM request")
        .execute(station.pool())
        .await
        .expect_err("a removal past the application");
    assert!(
        removed.to_string().contains("A request is never removed."),
        "{removed}"
    );

    let answer = replacing(&station, &file).await;

    assert!(answer.is_ok(), "the import ended otherwise: {answer:?}");
    let mut read = Vec::new();
    for number in 1..=3 {
        read.push(
            own.find_request(a_request_id(number))
                .await
                .expect("a request"),
        );
    }
    let [waiting, accepted] = of_the_export;
    assert_eq!(read, [Some(waiting.clone()), Some(accepted), None]);
    assert_eq!(
        own.waiting_requests().await.expect("the requests"),
        [waiting]
    );
    let removed = sqlx::query("DELETE FROM request")
        .execute(station.pool())
        .await
        .expect_err("a removal after the import");
    assert!(
        removed.to_string().contains("A request is never removed."),
        "{removed}"
    );
}

/// A station whose only row is its own holds no data: the import then adopts the file's station
/// (CPT-21.2) and asks nothing.
#[tokio::test]
async fn a_station_without_data_holds_none() {
    let station = TestDatabase::new().await;
    station
        .database()
        .station(&TheseIds::new([OWN_STATION]))
        .await
        .expect("the station");
    let empty = held(&station).await;
    assert!(empty.is_empty());
    assert_eq!((empty.articles, empty.recipes, empty.entries), (0, 0, 0));
    sqlx::query(
        "INSERT INTO supplier (id, name, folded_name) VALUES \
         ('00000000-0000-4000-8000-000000002399', 'Fournisseur exemple', 'fournisseur exemple')",
    )
    .execute(station.pool())
    .await
    .expect("a supplier");
    assert!(!held(&station).await.is_empty(), "a supplier is data");
}

/// The unit of the import takes the lock of writing as it begins: a unit of another connection
/// that writes an entry while the import keeps its copy is waited for and seen, so the import is
/// refused and its copy removed. A deferred `BEGIN` would read the journal as counted, then fail to
/// write on a snapshot gone stale. The commit waits for the copy, then half a second for the import
/// to reach its unit: on a machine slow enough to take longer, the import still refuses, by its
/// unit's own read, but the deferred `BEGIN` would no longer be told apart.
#[tokio::test]
async fn the_import_waits_for_a_unit_writing_beside_it_and_sees_its_entry() {
    let export = an_export().await;
    let station = a_station_with_data().await;
    let held = held(&station).await;
    let checked = CheckedExport::of(&export.file)
        .await
        .unwrap_or_else(|e| panic!("the file checked: {e}"));
    let mut beside = station.pool().acquire().await.expect("a connection");
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *beside)
        .await
        .expect("the lock of writing");
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, object_kind, \
         object_id, action, fields) VALUES ('00000000-0000-4000-8000-000000002398', \
         '2026-03-02T08:00:00.000000000Z', '01930000-0000-7000-8000-000000002302', 'person', \
         'supplier', '00000000-0000-4000-8000-000000002399', 'created', '[]')",
    )
    .execute(&mut *beside)
    .await
    .expect("an entry");
    let folder = station.folder().to_path_buf();
    let committed = tokio::spawn(async move {
        // Once the copy is kept, the import has only to attach the file and begin its unit, which
        // waits on the lock this connection holds: the commit comes a moment after, well under the
        // busy timeout of 5 s.
        // At most 200 looks, 20 ms apart: 4 s.
        let mut looks = 0;
        while copies_in(&folder)
            .iter()
            .all(|name| name.ends_with(".partial"))
        {
            looks += 1;
            assert!(looks < 200, "no copy kept");
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        sqlx::query("COMMIT")
            .execute(&mut *beside)
            .await
            .expect("the commit");
    });

    let answer = checked.replacing(station.database(), &held, day()).await;

    committed.await.expect("the unit beside");
    assert!(
        matches!(answer, Err(ImportError::ChangedMeanwhile)),
        "the import ended otherwise: {answer:?}"
    );
    // Refused before any deletion, the import removes the copy it made.
    assert_eq!(copies_in(station.folder()), Vec::<String>::new());
}
