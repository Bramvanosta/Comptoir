//! An export written at the first schema of M1, imported into an empty station: its rows brought
//! to the current schema and read back through the operations of Purchasing, Recipes, the material
//! cost and the journal, composed as the application composes them (AC2 of CPT-21.2). The export
//! is built from `fixtures/export-at-schema-8.sql`, a text kept as it was written.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use comptoir_journal::StationId;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    list_actors_inner, list_articles_inner, list_changes_inner, list_offers_of_article_inner,
    list_purchase_prices_of_offer_inner, list_recipe_costs_inner, list_suppliers_inner,
    read_recipe_cost_inner, read_recipe_inner,
};
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_sqlite::{Database, ImportError, MIGRATIONS};
use serde_json::{Value, json};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use sqlx::{AssertSqlSafe, Connection, SqliteConnection};
use support::{NOW, arguments, id_of, json_of};
use tempfile::TempDir;
use uuid::Uuid;

/// The station the fixture was exported from.
const EXPORTED_STATION: &str = "01930000-0000-7000-8000-000000002290";

/// The objects of the fixture.
const FLOUR: &str = "00000000-0000-4000-8000-000000000003";
const FLOUR_OFFER: &str = "00000000-0000-4000-8000-000000000005";
const DOUGH: &str = "00000000-0000-4000-8000-000000000015";
const TART: &str = "00000000-0000-4000-8000-00000000001b";

/// The export of the fixture, written as a file in `folder`, as the version of the first schema
/// of M1 would have written it.
async fn the_older_export(folder: &Path) -> PathBuf {
    the_older_export_in(folder, "UTF-8").await
}

/// The export of the fixture, its text written in `encoding`.
async fn the_older_export_in(folder: &Path, encoding: &str) -> PathBuf {
    let file = folder.join("Comptoir 2026-03-02.comptoir");
    let statements = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/export-at-schema-8.sql"),
    )
    .expect("the fixture");
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the file is made");
    sqlx::raw_sql(AssertSqlSafe(format!(
        "PRAGMA encoding = '{encoding}';\n{statements}"
    )))
    .execute(&mut connection)
    .await
    .expect("the fixture is written");
    connection.close().await.expect("the file closes");
    file
}

/// The station as the application composes it.
struct Station {
    database: Database,
    purchasing: Purchasing,
    recipes: Recipes,
    journal: Journal,
    _folder: TempDir,
}

async fn an_empty_station() -> Station {
    let folder = TempDir::new().expect("a data folder");
    let database = Database::open(folder.path()).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let station_time = Arc::new(FixedStationTime::at(time(NOW), 1));
    let purchasing = Purchasing::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        station_time.clone(),
    );
    let recipes = Recipes::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
    );
    let journal = Journal::on(&database, station, station_time);
    Station {
        database,
        purchasing,
        recipes,
        journal,
        _folder: folder,
    }
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn names_of(list: &Value, key: &str) -> Vec<String> {
    list[key]
        .as_array()
        .unwrap_or_else(|| panic!("no list {key}: {list}"))
        .iter()
        .map(|item| item["name"].as_str().expect("a name").to_string())
        .collect()
}

#[tokio::test]
async fn ac2_an_export_of_the_first_schema_is_brought_to_the_current_one_and_read_back() {
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export(folder.path()).await;
    let mut older = SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(&file))
        .await
        .expect("the file opens");
    let schema: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(&mut older)
        .await
        .expect("its schema");
    older.close().await.expect("the file closes");
    let current = MIGRATIONS
        .iter()
        .map(|m| m.version)
        .max()
        .expect("a migration");
    assert_eq!(schema, 8);
    assert!(current > schema, "the fixture is no older than the schema");
    let station = an_empty_station().await;

    let imported = station
        .database
        .import_into_empty(&file)
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let exported_station = StationId::new(Uuid::parse_str(EXPORTED_STATION).expect("a UUID"));
    assert_eq!(imported, Some(exported_station));

    let purchasing = station.purchasing.ports();
    let articles = json_of(
        list_articles_inner(&purchasing)
            .await
            .expect("the articles"),
    );
    assert_eq!(
        names_of(&articles, "articles"),
        ["Beurre exemple", "Farine exemple", "Sucre exemple"]
    );
    let suppliers = json_of(
        list_suppliers_inner(&purchasing)
            .await
            .expect("the suppliers"),
    );
    assert_eq!(names_of(&suppliers, "suppliers"), ["Grossiste exemple"]);
    let offers = json_of(
        list_offers_of_article_inner(&purchasing, id_of(FLOUR))
            .await
            .expect("the offers of the flour"),
    );
    assert_eq!(offers["offers"][0]["id"], FLOUR_OFFER, "{offers}");
    let prices = json_of(
        list_purchase_prices_of_offer_inner(&purchasing, id_of(FLOUR_OFFER))
            .await
            .expect("the prices of the offer"),
    );
    assert_eq!(prices["prices"][0]["date"], "2026-03-01", "{prices}");
    assert_eq!(prices["prices"][0]["amount"], ratio("6", "5"), "{prices}");

    let recipes = station.recipes.ports();
    let tart = json_of(
        read_recipe_inner(&recipes, id_of(TART))
            .await
            .expect("the tart"),
    );
    assert_eq!(tart["name"], "Tarte exemple");
    assert_eq!(tart["categoryId"], Value::Null, "{tart}");
    assert_eq!(
        tart["components"].as_array().map(Vec::len),
        Some(2),
        "{tart}"
    );
    let dough = json_of(
        read_recipe_inner(&recipes, id_of(DOUGH))
            .await
            .expect("the dough"),
    );
    assert_eq!(dough["name"], "Pâte exemple");

    let costs = CostsPorts::of(&purchasing, &recipes);
    // 600 g of flour at 1,20 € the kg and 400 g of butter at 9,80 € the kg: 4,64 € the kg of
    // dough; half a kg of it and 100 g of sugar at 1,50 € the kg: 2,47 € for the 8 parts.
    let dough_cost = json_of(
        read_recipe_cost_inner(&costs, id_of(DOUGH))
            .await
            .expect("the cost"),
    );
    assert_eq!(dough_cost["total"], ratio("116", "25"), "{dough_cost}");
    let tart_cost = json_of(
        read_recipe_cost_inner(&costs, id_of(TART))
            .await
            .expect("the cost"),
    );
    assert_eq!(tart_cost["total"], ratio("247", "100"), "{tart_cost}");
    assert_eq!(tart_cost["missing"], json!([]), "{tart_cost}");
    let all = json_of(list_recipe_costs_inner(&costs).await.expect("every cost"));
    assert_eq!(all["costs"].as_array().map(Vec::len), Some(2), "{all}");

    let page = json_of(
        list_changes_inner(
            &station.journal.ports().await.expect("the ports"),
            arguments(json!({})),
        )
        .await
        .expect("the journal"),
    );
    let changes = page["changes"].as_array().expect("the changes");
    assert_eq!(changes.len(), 16, "{page}");
    let latest_first: Vec<String> = changes
        .iter()
        .map(|change| {
            let names: Vec<&str> = change["object"]["names"]
                .as_array()
                .unwrap_or_else(|| panic!("an object named: {change}"))
                .iter()
                .map(|name| name["name"].as_str().expect("a name"))
                .collect();
            format!(
                "{} {} {}",
                change["action"].as_str().expect("an action"),
                change["object"]["kind"].as_str().expect("a kind"),
                names.join(" / ")
            )
        })
        .collect();
    assert_eq!(
        latest_first,
        [
            "created recipe-component Tarte exemple / Sucre exemple",
            "created recipe-component Tarte exemple / Pâte exemple",
            "created recipe Tarte exemple",
            "created recipe-component Pâte exemple / Beurre exemple",
            "created recipe-component Pâte exemple / Farine exemple",
            "created recipe Pâte exemple",
            "created purchase-price Sucre exemple / Grossiste exemple",
            "created offer Sucre exemple / Grossiste exemple",
            "created article Sucre exemple",
            "created purchase-price Beurre exemple / Grossiste exemple",
            "created offer Beurre exemple / Grossiste exemple",
            "created article Beurre exemple",
            "created purchase-price Farine exemple / Grossiste exemple",
            "created offer Farine exemple / Grossiste exemple",
            "created article Farine exemple",
            "created supplier Grossiste exemple",
        ]
    );
    assert!(
        changes
            .iter()
            .all(|change| change["actor"]["station"] == EXPORTED_STATION),
        "{page}"
    );
    // The journal, opened before the import, reads the station the import gave the database:
    // the person at the exported station is the person at this one (CPT-09.6).
    assert!(
        changes
            .iter()
            .all(|change| change["actor"]["nameShown"] == "Ce poste"),
        "{page}"
    );
    let actors = json_of(
        list_actors_inner(&station.journal.ports().await.expect("the ports"))
            .await
            .expect("the actors"),
    );
    assert_eq!(
        actors,
        json!({ "actors": [{
            "kind": "person",
            "key": format!("person:{EXPORTED_STATION}"),
            "station": EXPORTED_STATION,
            "nameShown": "Ce poste",
        }] })
    );
    assert_eq!(
        station.database.kept_station().await.expect("the station"),
        Some(exported_station)
    );
}

#[tokio::test]
async fn an_export_whose_text_is_not_in_utf_8_is_no_export() {
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export_in(folder.path(), "UTF-16le").await;
    let station = an_empty_station().await;

    let refused = station.database.import_into_empty(&file).await;

    assert!(
        matches!(refused, Err(ImportError::NotAnExport)),
        "{refused:?}"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM article")
            .fetch_one(station.database.pool())
            .await
            .expect("the articles"),
        0
    );
}

/// The icon each article keeps, by its identifier, as the table holds it.
async fn icons_kept(database: &Database) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT id, icon FROM article ORDER BY id")
        .fetch_all(database.pool())
        .await
        .expect("the icons")
}

#[tokio::test]
async fn cpt_25_7_ac4_each_article_of_an_older_schema_keeps_the_icon_its_name_suggests_once_imported_or_opened()
 {
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export(folder.path()).await;
    let station = an_empty_station().await;
    let opened_folder = TempDir::new().expect("a data folder");
    std::fs::copy(&file, opened_folder.path().join("comptoir.db")).expect("the older database");

    station
        .database
        .import_into_empty(&file)
        .await
        .expect("the import");
    let opened = Database::open(opened_folder.path())
        .await
        .expect("the older database, migrated");

    let suggested = vec![
        (FLOUR.to_string(), Some("farine".to_string())),
        (
            "00000000-0000-4000-8000-000000000009".to_string(),
            Some("beurre".to_string()),
        ),
        (
            "00000000-0000-4000-8000-00000000000f".to_string(),
            Some("sucre".to_string()),
        ),
    ];
    assert_eq!(icons_kept(&station.database).await, suggested);
    assert_eq!(icons_kept(&opened).await, suggested);
    let listed = json_of(
        list_articles_inner(&station.purchasing.ports())
            .await
            .expect("the articles"),
    );
    let icons: Vec<&Value> = listed["articles"]
        .as_array()
        .expect("the articles")
        .iter()
        .map(|article| &article["icon"])
        .collect();
    assert_eq!(icons, [&json!("beurre"), &json!("farine"), &json!("sucre")]);
    opened.close().await;
}
