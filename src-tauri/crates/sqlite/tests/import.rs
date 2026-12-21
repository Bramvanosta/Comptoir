//! The import of an export into a station without data, on real SQLite files: every row of the
//! export, the file's station and the stations of the entries, read by a connection opened before
//! (AC1); a file that is no SQLite, of a newer format or schema, of other migrations, or holding
//! what the migrations did not create, refused with what it is (AC3); a row the current schema
//! refuses, refused naming its table (AC4). After every refusal the station is as it was. The
//! hostile files are exports changed by the statements of `fixtures/import/`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use comptoir_assistant::ReadingLedger;
use comptoir_assistant::testing::contract::a_reading;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{Actor, ChangeRecorder, Entries, Outcome, StationId, WriteUnit};
use comptoir_kernel::{Amount, Quantity, Unit};
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, a_variant, an_article, an_offer};
use comptoir_purchasing::{
    ArticleRepository, OfferRepository, PurchasePriceRepository, SupplierRepository,
};
use comptoir_recipes::testing::{a_category, a_component, a_recipe, a_step};
use comptoir_recipes::{CategoryRepository, RecipeRepository};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{
    DATABASE_FILE, Database, ImportError, MIGRATIONS, SchemaObject, SqliteStores, SqliteWriteUnit,
};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{AssertSqlSafe, Connection, SqliteConnection};
use tempfile::TempDir;
use uuid::Uuid;

/// The station of the exported database, an example.
const EXPORTED_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2201);

/// The station of the empty database the export is imported into, an example.
const EMPTY_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2202);

/// A second station whose entries the export holds besides those of the example station.
const OTHER_STATION: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_2203);

/// The folder of the hostile statements.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/import")
        .join(name)
}

/// A database with data: two articles, a supplier, an offer and its price, a category, a recipe in
/// it with an ingredient, a step and a nested recipe, each written in a unit with its entry, most
/// on the example station and one on another; a reading by AI, which has no entry; its own station
/// `EXPORTED_STATION`, made unless `without_station`.
async fn a_station_with_data(without_station: bool) -> TestDatabase {
    let database = TestDatabase::new().await;
    // One generator for both units, so that their entries never share an identifier.
    let ids = Arc::new(IdsInOrder::default());
    let unit_of = |station: StationId| {
        SqliteWriteUnit::new(
            database.pool().clone(),
            ChangeRecorder::new(
                Arc::new(FixedClock::at(time("2026-01-14T08:00:00Z"))),
                ids.clone(),
                station,
            ),
        )
    };
    let here = unit_of(example_station());
    let elsewhere = unit_of(StationId::new(OTHER_STATION));
    let flour = example_id(0x2201);
    let supplier = example_id(0x2202);
    let offer = example_id(0x2203);
    let category = example_id(0x2204);
    let base = example_id(0x2205);
    let tart = example_id(0x2206);
    written(&here, async |stores: &mut SqliteStores| {
        let article = an_article().with_id(flour.into()).named("Farine exemple");
        stores.add_article(&article.build()).await?;
        let honey = an_article()
            .with_id(example_id(0x2207).into())
            .named("Miel exemple");
        stores.add_article(&honey.build()).await.map(|_| ())
    })
    .await;
    written(&elsewhere, async |stores: &mut SqliteStores| {
        let built = a_supplier()
            .with_id(supplier.into())
            .named("Grossiste exemple");
        stores.add_supplier(&built.build()).await.map(|_| ())
    })
    .await;
    written(&here, async |stores: &mut SqliteStores| {
        let built = an_offer()
            .with_id(offer.into())
            .of_article(flour.into())
            .from_supplier(supplier.into())
            .preferred();
        stores.add_offer(&built.build()).await?;
        let price = a_purchase_price()
            .with_id(example_id(0x2208).into())
            .of_offer(offer.into())
            .of(Amount::of_cents(1250));
        stores.add_purchase_price(&price.build()).await?;
        // The honey has two variants: its offer is the preferred one of the first, which is the
        // variant for the article; a line of the base asks for the second.
        let honey = example_id(0x2207);
        for (id, name) in [(0x220c, "Acacia exemple"), (0x220d, "Lavande exemple")] {
            let variant = a_variant()
                .with_id(example_id(id).into())
                .of_article(honey.into())
                .named(name);
            stores.add_variant(&variant.build()).await?;
        }
        let of_honey = an_offer()
            .with_id(example_id(0x220e).into())
            .of_article(honey.into())
            .from_supplier(supplier.into())
            .preferred()
            .of_variant(example_id(0x220c).into(), true);
        stores.add_offer(&of_honey.build()).await
    })
    .await;
    written(&here, async |stores: &mut SqliteStores| {
        stores
            .add_category(&a_category().with_id(category.into()).build())
            .await?;
        let base_recipe = a_recipe()
            .with_id(base.into())
            .named("Pâte exemple")
            .yielding(Quantity::of(1, Unit::Kilogram), None)
            .build();
        stores.add_recipe(&base_recipe).await?;
        let tart_recipe = a_recipe()
            .with_id(tart.into())
            .in_category(category.into())
            .build();
        stores.add_recipe(&tart_recipe).await?;
        let ingredient = a_component()
            .with_id(example_id(0x2209).into())
            .of(flour.into())
            .build();
        stores.add_component(base.into(), &ingredient).await?;
        let of_a_variant = a_component()
            .with_id(example_id(0x220f).into())
            .of(example_id(0x2207).into())
            .asking_for(example_id(0x220d).into())
            .at(2)
            .build();
        stores.add_component(base.into(), &of_a_variant).await?;
        let nested = a_component()
            .with_id(example_id(0x220a).into())
            .nesting(base.into())
            .measuring(Quantity::of(400, Unit::Gram))
            .build();
        stores.add_component(tart.into(), &nested).await?;
        let step = a_step().with_id(example_id(0x220b).into()).build();
        stores.add_step(tart.into(), &step).await
    })
    .await;
    // A reading by AI, which no entry of the journal goes with.
    comptoir_sqlite::SqliteReadingLedger::on(database.database())
        .keep_reading(&a_reading(0x2210, "2026-01-14T08:30:00.123456789Z"))
        .await
        .expect("the reading");
    if !without_station {
        database
            .database()
            .station(&TheseIds::new([EXPORTED_STATION]))
            .await
            .expect("the station");
    }
    database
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

/// An export of a station with data, in a folder of its own.
struct Export {
    file: PathBuf,
    _folder: TempDir,
    _station: TestDatabase,
}

async fn an_export() -> Export {
    exported(a_station_with_data(false).await).await
}

async fn exported(station: TestDatabase) -> Export {
    let folder = TempDir::new().expect("a folder");
    let file = folder.path().join("Comptoir 2026-01-15.comptoir");
    station
        .database()
        .export(
            &file,
            &FixedClock::at(time("2026-01-15T09:30:00Z")),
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

/// An empty station: a database whose only row is its station, `EMPTY_STATION`.
async fn an_empty_station() -> TestDatabase {
    let database = TestDatabase::new().await;
    database
        .database()
        .station(&TheseIds::new([EMPTY_STATION]))
        .await
        .expect("the station");
    database
}

/// Runs statements on the file, as a tool that ignores the application would.
async fn changed(file: &Path, statements: &str) {
    let options = SqliteConnectOptions::new().filename(file);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    sqlx::raw_sql(AssertSqlSafe(statements.to_string()))
        .execute(&mut connection)
        .await
        .unwrap_or_else(|e| panic!("the statements {statements}: {e}"));
    connection.close().await.expect("the connection closes");
}

/// The tables of the data of a database, by the names of its schema.
async fn tables_of(connection: &mut SqliteConnection, schema: &str) -> Vec<String> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT name FROM {schema}.sqlite_schema WHERE type = 'table' AND name NOT IN \
         ('export', '_sqlx_migrations') ORDER BY name"
    )))
    .fetch_all(connection)
    .await
    .expect("the tables")
}

/// What differs between the tables of the station's database and those of the file, compared
/// row by row, value by value, in both directions; the migrations each database keeps for itself,
/// the table `export` and the stations the import brought, which it records beside the file's,
/// left out. Empty when the station holds the file's rows.
async fn differences(station: &Database, file: &Path) -> Vec<String> {
    let options = SqliteConnectOptions::new()
        .filename(station.path())
        .read_only(true);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the database opens");
    sqlx::query("ATTACH DATABASE ? AS file")
        .bind(file.to_str().expect("a path in UTF-8"))
        .execute(&mut connection)
        .await
        .expect("the file attached");
    let mut found = Vec::new();
    let tables = tables_of(&mut connection, "file").await;
    assert_eq!(tables_of(&mut connection, "main").await, tables);
    for table in tables
        .into_iter()
        .filter(|table| table != "imported_station")
    {
        // The names of the tables come from the databases themselves.
        let (in_file, in_station, only_in_file, only_in_station): (i64, i64, i64, i64) =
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
        if (in_station, only_in_file, only_in_station) != (in_file, 0, 0) {
            found.push(format!(
                "{table}: {in_file} rows in the file, {in_station} in the station, \
                 {only_in_file} only in the file, {only_in_station} only in the station"
            ));
        }
    }
    connection.close().await.expect("the connection closes");
    found
}

/// The rows of every table of the data but `station`, by table: none in an empty station.
async fn rows_of(database: &Database) -> Vec<(String, i64)> {
    let mut connection = database.pool().acquire().await.expect("a connection");
    let mut rows = Vec::new();
    for table in tables_of(&mut connection, "main").await {
        if table == "station" || table == "sqlite_sequence" {
            continue;
        }
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT count(*) FROM main.\"{table}\""
        )))
        .fetch_one(&mut *connection)
        .await
        .expect("the count");
        rows.push((table, count));
    }
    rows
}

/// The station as it was before a refused import: its own identifier and no row in any table.
async fn assert_as_it_was(station: &TestDatabase) {
    let rows = rows_of(station.database()).await;
    assert!(
        rows.iter().all(|(_, count)| *count == 0),
        "the station holds rows: {rows:?}"
    );
    assert_eq!(
        station
            .database()
            .kept_station()
            .await
            .expect("the station read"),
        Some(StationId::new(EMPTY_STATION))
    );
}

async fn refused(file: &Path) -> (ImportError, TestDatabase) {
    let station = an_empty_station().await;
    let answer = station
        .database()
        .import_into_empty(file, import_day())
        .await;
    let Err(refusal) = answer else {
        panic!("the import was not refused: {answer:?}");
    };
    assert_as_it_was(&station).await;
    (refusal, station)
}

#[tokio::test]
async fn ac1_the_station_holds_every_row_of_the_export_its_station_and_the_stations_of_its_entries()
{
    let export = an_export().await;
    let station = an_empty_station().await;
    // A process that shares the database, as the MCP server does, opened before the import.
    let beside = Database::open_current(station.folder(), &MIGRATIONS)
        .await
        .unwrap_or_else(|e| panic!("the database opened beside: {e}"));
    let mut opened_before = beside.pool().acquire().await.expect("a connection");
    let articles = "SELECT count(*) FROM article";
    let before: i64 = sqlx::query_scalar(articles)
        .fetch_one(&mut *opened_before)
        .await
        .expect("the articles before");

    let imported = station
        .database()
        .import_into_empty(&export.file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    assert_eq!(imported, Some(StationId::new(EXPORTED_STATION)));
    assert_eq!(
        differences(station.database(), &export.file).await,
        Vec::<String>::new()
    );
    let mut counts = rows_of(station.database()).await;
    counts.retain(|(_, count)| *count > 0);
    assert_eq!(
        counts,
        [
            ("ai_reading", 1),
            ("article", 2),
            ("article_variant", 2),
            ("category", 1),
            ("change_entry", 4),
            ("imported_station", 2),
            ("offer", 2),
            ("purchase_price", 1),
            ("recipe", 2),
            ("recipe_component", 3),
            ("recipe_step", 1),
            ("supplier", 1),
        ]
        .map(|(table, count)| (table.to_string(), count))
    );
    let stations: Vec<String> =
        sqlx::query_scalar("SELECT station_id FROM change_entry ORDER BY recording_number")
            .fetch_all(station.pool())
            .await
            .expect("the stations of the entries");
    let here = example_station().uuid().hyphenated().to_string();
    let elsewhere = OTHER_STATION.hyphenated().to_string();
    assert_eq!(
        stations,
        [here.clone(), elsewhere.clone(), here.clone(), here.clone()]
    );
    // The entries of the file are not of the station it names: each is brought.
    let brought: Vec<(String, Option<String>, i64)> =
        sqlx::query_as("SELECT id, imported_on, place FROM imported_station ORDER BY place")
            .fetch_all(station.pool())
            .await
            .expect("the stations brought");
    let on_the_day = Some("2026-03-02".to_string());
    assert_eq!(
        brought,
        [(here, on_the_day.clone(), 1), (elsewhere, on_the_day, 2)]
    );
    assert_eq!(
        station
            .database()
            .kept_station()
            .await
            .expect("the station"),
        Some(StationId::new(EXPORTED_STATION))
    );
    assert_eq!(before, 0);
    let after: i64 = sqlx::query_scalar(articles)
        .fetch_one(&mut *opened_before)
        .await
        .expect("the articles after");
    assert_eq!(after, 2);
    let entries_beside: i64 = sqlx::query_scalar("SELECT count(*) FROM change_entry")
        .fetch_one(&mut *opened_before)
        .await
        .expect("the entries after");
    assert_eq!(entries_beside, 4);
    drop(opened_before);
    beside.close().await;
}

/// The known follow-up of CPT-21.1: a database exported before it made its station holds none,
/// and its row of `export` holds null. The import takes its rows and the station keeps its own.
#[tokio::test]
async fn an_export_without_a_station_is_imported_and_the_station_keeps_its_own() {
    let export = exported(a_station_with_data(true).await).await;
    let mut file = SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(&export.file)
            .read_only(true),
    )
    .await
    .expect("the file opens");
    let named: Option<String> = sqlx::query_scalar("SELECT station_id FROM export")
        .fetch_one(&mut file)
        .await
        .expect("the row of export");
    file.close().await.expect("the file closes");
    assert_eq!(named, None);
    let station = an_empty_station().await;

    let imported = station
        .database()
        .import_into_empty(&export.file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    assert_eq!(imported, Some(StationId::new(EMPTY_STATION)));
    assert_eq!(
        station
            .database()
            .kept_station()
            .await
            .expect("the station"),
        Some(StationId::new(EMPTY_STATION))
    );
    let articles = rows_of(station.database())
        .await
        .into_iter()
        .find(|(table, _)| table == "article");
    assert_eq!(articles, Some(("article".to_string(), 2)));
}

/// An import into an empty station never replaces data: onto a station that has some it is refused,
/// and nothing changes (the import replacing it is `CheckedExport::replacing`).
#[tokio::test]
async fn a_station_that_has_data_is_refused_and_left_as_it_was() {
    let export = an_export().await;
    let station = an_empty_station().await;
    sqlx::query(
        "INSERT INTO supplier (id, name, folded_name) VALUES \
         ('00000000-0000-4000-8000-000000002299', 'Fournisseur exemple', 'fournisseur exemple')",
    )
    .execute(station.pool())
    .await
    .expect("a supplier");

    let answer = station
        .database()
        .import_into_empty(&export.file, import_day())
        .await;

    assert!(
        matches!(answer, Err(ImportError::StationHasData)),
        "the import ended otherwise: {answer:?}"
    );
    let rows: Vec<(String, i64)> = rows_of(station.database())
        .await
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .collect();
    assert_eq!(rows, [("supplier".to_string(), 1)]);
    assert_eq!(
        station
            .database()
            .kept_station()
            .await
            .expect("the station"),
        Some(StationId::new(EMPTY_STATION))
    );
}

#[tokio::test]
async fn ac3_a_file_that_is_no_sqlite_is_refused() {
    let (refusal, _station) = refused(&fixture("not-sqlite.comptoir")).await;
    assert!(
        matches!(refusal, ImportError::NotSqlite),
        "refused otherwise: {refusal:?}"
    );
}

/// A file that begins as SQLite does and holds nothing SQLite can read after.
#[tokio::test]
async fn ac3_a_file_sqlite_cannot_read_is_refused_as_no_sqlite() {
    let folder = TempDir::new().expect("a folder");
    let file = folder.path().join("Abîmé exemple.comptoir");
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.extend(std::iter::repeat_n(0xA5_u8, 4096));
    std::fs::write(&file, bytes).expect("the file");

    let (refusal, _station) = refused(&file).await;

    assert!(
        matches!(refusal, ImportError::NotSqlite),
        "refused otherwise: {refusal:?}"
    );
}

/// A database of Comptoir that is no export: a copy without the table `export`.
#[tokio::test]
async fn ac3_a_database_without_its_table_export_is_refused_as_no_export() {
    let export = an_export().await;
    changed(&export.file, "DROP TABLE export").await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::NotAnExport),
        "refused otherwise: {refusal:?}"
    );
}

/// An empty file, which SQLite would open as an empty database.
#[tokio::test]
async fn ac3_an_empty_file_is_refused_as_no_sqlite() {
    let folder = TempDir::new().expect("a folder");
    let file = folder.path().join("Vide exemple.comptoir");
    std::fs::write(&file, b"").expect("the file");

    let (refusal, _station) = refused(&file).await;

    assert!(
        matches!(refusal, ImportError::NotSqlite),
        "refused otherwise: {refusal:?}"
    );
}

/// A table `export` of format 1 whose definition is not the one format 1 writes.
#[tokio::test]
async fn ac3_a_table_export_defined_otherwise_is_refused_as_no_export() {
    let refusal = refused_with("a-table-export-redefined.sql").await;
    assert!(
        matches!(refusal, ImportError::NotAnExport),
        "refused otherwise: {refusal:?}"
    );
}

#[tokio::test]
async fn ac3_an_export_of_a_newer_format_is_refused() {
    let export = an_export().await;
    changed(&export.file, "UPDATE export SET format = 2").await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::NewerFormat { found: 2, known: 1 }),
        "refused otherwise: {refusal:?}"
    );
}

#[tokio::test]
async fn ac3_an_export_of_a_newer_schema_is_refused() {
    let export = an_export().await;
    changed(
        &export.file,
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
         VALUES (9999, 'example of a later migration', 1, X'00', 0)",
    )
    .await;
    let known = MIGRATIONS
        .iter()
        .map(|m| m.version)
        .max()
        .expect("a migration");

    let (refusal, _station) = refused(&export.file).await;

    match refusal {
        ImportError::NewerSchema {
            found: 9999,
            known: said,
        } => assert_eq!(said, known),
        other => panic!("refused otherwise: {other:?}"),
    }
}

#[tokio::test]
async fn ac3_an_export_whose_migration_has_another_checksum_is_refused_naming_it() {
    let export = an_export().await;
    changed(
        &export.file,
        "UPDATE _sqlx_migrations SET checksum = X'00' WHERE version = 3",
    )
    .await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::OtherMigration { version: 3 }),
        "refused otherwise: {refusal:?}"
    );
}

/// Migrations that are not a prefix of the application's: the third missing.
#[tokio::test]
async fn ac3_an_export_missing_a_migration_is_refused_naming_the_one_out_of_place() {
    let export = an_export().await;
    changed(
        &export.file,
        "DELETE FROM _sqlx_migrations WHERE version = 3",
    )
    .await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::OtherMigration { version: 4 }),
        "refused otherwise: {refusal:?}"
    );
}

/// The statements of a fixture, applied to an export, and what the import says of the file.
async fn refused_with(statements: &str) -> ImportError {
    let export = an_export().await;
    let text = std::fs::read_to_string(fixture(statements)).expect("the fixture");
    changed(&export.file, &text).await;
    refused(&export.file).await.0
}

fn assert_not_created(refusal: &ImportError, kind: SchemaObject, name: &str) {
    match refusal {
        ImportError::NotCreatedByTheMigrations {
            kind: said,
            name: named,
        } => assert_eq!((*said, named.as_str()), (kind, name)),
        other => panic!("refused otherwise: {other:?}"),
    }
}

#[tokio::test]
async fn ac3_an_export_holding_a_trigger_the_migrations_did_not_create_is_refused() {
    let refusal = refused_with("a-trigger.sql").await;
    assert_not_created(&refusal, SchemaObject::Trigger, "example_suppliers_emptied");
}

#[tokio::test]
async fn ac3_an_export_holding_a_view_the_migrations_did_not_create_is_refused() {
    let refusal = refused_with("a-view.sql").await;
    assert_not_created(&refusal, SchemaObject::View, "example_article_names");
}

#[tokio::test]
async fn ac3_an_export_holding_a_table_the_migrations_did_not_create_is_refused() {
    let refusal = refused_with("a-table.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "example_note");
}

#[tokio::test]
async fn ac3_an_export_holding_an_index_the_migrations_did_not_create_is_refused() {
    let refusal = refused_with("an-index.sql").await;
    assert_not_created(&refusal, SchemaObject::Index, "example_supplier_by_note");
}

/// A trigger on the table of the migrations, which bringing the copy to the current schema would
/// run, is refused before.
#[tokio::test]
async fn ac3_a_trigger_on_the_table_of_the_migrations_is_refused() {
    let refusal = refused_with("a-trigger-on-the-migrations.sql").await;
    assert_not_created(&refusal, SchemaObject::Trigger, "example_on_migrating");
}

/// A table whose definition is not the one its migrations create: a constraint taken away.
#[tokio::test]
async fn ac3_a_table_defined_otherwise_than_by_its_migrations_is_refused() {
    let refusal = refused_with("a-table-redefined.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "station");
}

#[tokio::test]
async fn ac3_an_export_lacking_an_index_its_migrations_create_is_refused() {
    let refusal = refused_with("an-index-dropped.sql").await;
    match refusal {
        ImportError::Missing { kind, name } => {
            assert_eq!(
                (kind, name.as_str()),
                (SchemaObject::Index, "offer_supplier")
            );
        }
        other => panic!("refused otherwise: {other:?}"),
    }
}

fn assert_row_refused(refusal: &ImportError, table: &str) {
    match refusal {
        ImportError::RowRefused { table: named, .. } => assert_eq!(named, table),
        other => panic!("refused otherwise: {other:?}"),
    }
}

/// A value the CHECK constraints of the table refuse, written with them ignored.
#[tokio::test]
async fn ac4_a_row_its_checks_refuse_is_refused_naming_its_table() {
    let refusal = refused_with("a-row-past-its-checks.sql").await;
    assert_row_refused(&refusal, "article");
}

/// An offer whose supplier is gone, removed with the foreign keys off.
#[tokio::test]
async fn ac4_a_row_its_foreign_keys_refuse_is_refused_naming_its_table() {
    let refusal = refused_with("a-row-past-its-foreign-keys.sql").await;
    assert_row_refused(&refusal, "offer");
}

/// The file chosen is the database file of a station itself, with its journal: no export.
#[tokio::test]
async fn ac3_the_database_file_of_a_station_is_refused_as_no_export() {
    let other = a_station_with_data(false).await;
    let file = other.folder().join(DATABASE_FILE);

    let (refusal, _station) = refused(&file).await;

    assert!(
        matches!(refusal, ImportError::NotAnExport),
        "refused otherwise: {refusal:?}"
    );
}

/// A write unit made before the import, with the station the database held then, writes its entry
/// under the file's station: every unit reads the station inside its lock of writing.
#[tokio::test]
async fn a_write_after_the_import_names_the_station_of_the_file() {
    let export = an_export().await;
    let station = an_empty_station().await;
    let made_before = SqliteWriteUnit::new(
        station.pool().clone(),
        ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-01-16T08:00:00Z"))),
            Arc::new(TheseIds::new([Uuid::from_u128(
                0x0193_0000_0000_7000_8000_0000_0000_2299,
            )])),
            StationId::new(EMPTY_STATION),
        ),
    );

    station
        .database()
        .import_into_empty(&export.file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));
    written(&made_before, async |stores: &mut SqliteStores| {
        let built = a_supplier()
            .with_id(example_id(0x2290).into())
            .named("Fournisseur exemple");
        stores.add_supplier(&built.build()).await.map(|_| ())
    })
    .await;

    let last: String = sqlx::query_scalar(
        "SELECT station_id FROM change_entry ORDER BY recording_number DESC LIMIT 1",
    )
    .fetch_one(station.pool())
    .await
    .expect("the last entry");
    assert_eq!(last, EXPORTED_STATION.hyphenated().to_string());
}

/// The unit of the import takes the lock of writing as it begins: a unit of another connection
/// that writes while the import checks the file is waited for, and its row seen, so the import is
/// refused as one onto a station with data. A deferred `BEGIN` would read the station empty, then
/// fail to write on a snapshot gone stale.
#[tokio::test]
async fn the_import_waits_for_a_unit_writing_beside_it_and_sees_its_row() {
    let export = an_export().await;
    let station = an_empty_station().await;
    let mut beside = station.pool().acquire().await.expect("a connection");
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *beside)
        .await
        .expect("the lock of writing");
    sqlx::query(
        "INSERT INTO supplier (id, name, folded_name) VALUES \
         ('00000000-0000-4000-8000-000000002299', 'Fournisseur exemple', 'fournisseur exemple')",
    )
    .execute(&mut *beside)
    .await
    .expect("a supplier");
    let committed = tokio::spawn(async move {
        // Long enough for the import to check the file and begin its unit, under the busy timeout.
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        sqlx::query("COMMIT")
            .execute(&mut *beside)
            .await
            .expect("the commit");
    });

    let answer = station
        .database()
        .import_into_empty(&export.file, import_day())
        .await;

    committed.await.expect("the unit beside");
    assert!(
        matches!(answer, Err(ImportError::StationHasData)),
        "the import ended otherwise: {answer:?}"
    );
}

#[tokio::test]
async fn ac3_a_folder_is_refused_as_no_file() {
    let folder = TempDir::new().expect("a folder");

    let (refusal, _station) = refused(folder.path()).await;

    assert!(
        matches!(refusal, ImportError::NotAFile),
        "refused otherwise: {refusal:?}"
    );
}

/// A named pipe, which a copy would read forever.
#[cfg(unix)]
#[tokio::test]
async fn ac3_a_named_pipe_is_refused_as_no_file() {
    let folder = TempDir::new().expect("a folder");
    let pipe = folder.path().join("Tube exemple.comptoir");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the pipe is made");

    let (refusal, _station) = refused(&pipe).await;

    assert!(
        matches!(refusal, ImportError::NotAFile),
        "refused otherwise: {refusal:?}"
    );
}

/// A page of the file damaged past the schema: `quick_check` finds it before any row is read.
#[tokio::test]
async fn ac3_an_export_with_a_damaged_page_is_refused_as_no_sqlite() {
    let export = an_export().await;
    let mut bytes = std::fs::read(&export.file).expect("the file");
    let page = 4096;
    assert!(bytes.len() >= 6 * page, "the export holds pages to damage");
    for byte in &mut bytes[4 * page..5 * page] {
        *byte = 0xA5;
    }
    std::fs::write(&export.file, bytes).expect("the damaged file");

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::NotSqlite),
        "refused otherwise: {refusal:?}"
    );
}

/// A table `export` that is virtual, whose module would answer its format: refused before it is
/// read.
#[tokio::test]
async fn ac3_a_virtual_table_export_is_refused_before_it_is_read() {
    let refusal = refused_with("an-rtree-export.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "export");
}

#[tokio::test]
async fn ac3_a_virtual_table_of_full_text_search_is_refused() {
    let refusal = refused_with("an-fts-table.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "example_search");
}

/// The table of the migrations is read only once its definition is the one sqlx writes.
#[tokio::test]
async fn ac3_a_table_of_the_migrations_defined_otherwise_is_refused() {
    let refusal = refused_with("the-migrations-redefined.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "_sqlx_migrations");
}

#[tokio::test]
async fn ac3_a_generated_column_on_the_table_of_the_migrations_is_refused() {
    let refusal = refused_with("a-generated-column-on-the-migrations.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "_sqlx_migrations");
}

#[tokio::test]
async fn ac3_an_export_without_any_migration_is_refused_as_no_export() {
    let export = an_export().await;
    changed(&export.file, "DELETE FROM _sqlx_migrations").await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::NotAnExport),
        "refused otherwise: {refusal:?}"
    );
}

#[tokio::test]
async fn ac3_an_export_of_format_zero_is_refused_as_no_export() {
    let export = an_export().await;
    changed(&export.file, "UPDATE export SET format = 0").await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::NotAnExport),
        "refused otherwise: {refusal:?}"
    );
}

/// A migration recorded as failed is not the application's, whatever its checksum.
#[tokio::test]
async fn ac3_an_export_whose_migration_failed_is_refused_naming_it() {
    let export = an_export().await;
    changed(
        &export.file,
        "UPDATE _sqlx_migrations SET success = 0 WHERE version = 3",
    )
    .await;

    let (refusal, _station) = refused(&export.file).await;

    assert!(
        matches!(refusal, ImportError::OtherMigration { version: 3 }),
        "refused otherwise: {refusal:?}"
    );
}

#[tokio::test]
async fn ac3_an_export_whose_station_is_no_identifier_is_refused() {
    let refusal = refused_with("a-station-not-an-identifier.sql").await;
    assert!(
        matches!(refusal, ImportError::StationNotAnIdentifier),
        "refused otherwise: {refusal:?}"
    );
}

/// `ANALYZE` and `PRAGMA optimize` make `sqlite_stat1`, which the migrations do not create: an
/// export of a database the application analyzed would be refused. The application runs neither;
/// this test says what changes if it ever does.
#[tokio::test]
async fn an_export_sqlite_analyzed_is_refused_naming_its_table_of_statistics() {
    let refusal = refused_with("analyzed.sql").await;
    assert_not_created(&refusal, SchemaObject::Table, "sqlite_stat1");
}

/// The definitions the comparison takes as SQLite keeps them, pinned: the table of the migrations
/// as sqlx writes it (the same in sqlx 0.8 and 0.9), and the table `recipe` as SQLite rewrites it
/// after `ALTER TABLE … ADD COLUMN` (migration 10). Another text in a later sqlx or SQLite would
/// refuse the exports of an earlier one: this test fails first.
#[tokio::test]
async fn the_definitions_the_comparison_reads_are_the_ones_pinned() {
    let station = an_empty_station().await;
    let definition = |name: &'static str| {
        sqlx::query_scalar::<_, String>("SELECT sql FROM sqlite_schema WHERE name = ?")
            .bind(name)
            .fetch_one(station.pool())
    };

    assert_eq!(
        definition("_sqlx_migrations")
            .await
            .expect("the migrations"),
        "CREATE TABLE _sqlx_migrations (\n    version BIGINT PRIMARY KEY,\n    description TEXT \
         NOT NULL,\n    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,\n    success \
         BOOLEAN NOT NULL,\n    checksum BLOB NOT NULL,\n    execution_time BIGINT NOT NULL\n)"
    );
    let recipe = definition("recipe").await.expect("the recipe");
    assert!(
        recipe.contains(
            "\n  yield_noun TEXT, category_id TEXT\n  CONSTRAINT recipe_category_known REFERENCES \
             category (id)\n"
        ),
        "SQLite wrote the column added otherwise: {recipe}"
    );
}

/// The import runs on any thread of the runtime, as the application's shell spawns it.
#[tokio::test]
async fn the_import_is_a_future_any_thread_can_run() {
    fn sent<T: Send>(future: T) -> T {
        future
    }
    let export = an_export().await;
    let station = an_empty_station().await;

    let imported = sent(
        station
            .database()
            .import_into_empty(&export.file, import_day()),
    )
    .await;

    assert_eq!(
        imported.expect("the import"),
        Some(StationId::new(EXPORTED_STATION))
    );
}

/// The day of the imports of these tests, at the station.
fn import_day() -> comptoir_kernel::CalendarDay {
    comptoir_kernel::CalendarDay::parse("2026-03-02").expect("a day")
}
