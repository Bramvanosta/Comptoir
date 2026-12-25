//! An export written at the first schema of M1, imported into an empty station: its rows brought
//! to the current schema and read back through the operations of Purchasing, Recipes, the material
//! cost and the journal, composed as the application composes them (AC2 of CPT-21.2). The export
//! is built from `fixtures/export-at-schema-8.sql`, a text kept as it was written. Imported from
//! the menu into a station opened as the application opens it, the export, which holds no venue,
//! leaves the station with the venue the core makes (CPT-12.5 AC1), with no fixed charge, no
//! target hourly rate and no production hours (CPT-12.7 AC4), and with no appliance and no price of
//! the kWh (CPT-11.8 AC5). Brought to the migrations before the appliance of a step, with steps that
//! name their appliances, opened or imported, every step keeps its name without an appliance
//! (CPT-11.5 AC5). Brought to the last migration before the invoices, imported, it holds no
//! invoice, and an invoice dropped then is read (CPT-29.10 AC5). Brought to the last migration
//! before the forecast, imported, it holds its data and no forecast, and Prévisionnel says what the
//! forecast needs before it starts (CPT-27.35 AC3). Brought to the last migration before the
//! allergens and the values of an article, imported, every article of it is not typed (CPT-26.14
//! AC4).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::StationId;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    create_supplier_inner, list_actors_inner, list_articles_inner, list_changes_inner,
    list_invoices_inner, list_offers_of_article_inner, list_purchase_prices_of_offer_inner,
    list_recipe_costs_inner, list_suppliers_inner, read_forecast_inner, read_recipe_cost_inner,
    read_recipe_inner,
};
use comptoir_lib::contract::{InvoiceFilter, ShownInvoiceState};
use comptoir_lib::example_data::the_invoice_to_read_as_read;
use comptoir_lib::import::{ImportDialogs, import_from_the_menu};
use comptoir_lib::invoice_reading::InvoiceReadings;
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::startup::{self, Exit, OpenedData, Refusal, RefusalDialog};
use comptoir_lib::venue::{MADE_AFTER_AN_IMPORT, VatOfTheVenue};
use comptoir_profitability::VenueReading;
use comptoir_purchasing::{InvoiceFile, InvoiceFileRead, InvoiceFileReading, InvoiceNamesKnown};
use comptoir_sqlite::{Database, ImportError, MIGRATIONS, Schema, SqliteReadUnit};
use serde_json::{Value, json};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use sqlx::{AssertSqlSafe, Connection, SqliteConnection};
use support::{
    NOW, arguments, id_of, json_of, settings_of_the_venue, the_settings_of_a_venue,
    the_systems_zone, venue_making,
};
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
        .import_into_empty(&file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let exported_station = StationId::new(Uuid::parse_str(EXPORTED_STATION).expect("a UUID"));
    assert_eq!(imported, Some(exported_station));

    let purchasing = station.purchasing.ports().await;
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
    // The export's entries hold no write, and share one time, one station and one actor with
    // recording numbers that follow each other: read by write (CPT-16.16), they are one write,
    // told by its first entry, whose sixteen entries read through it.
    assert_eq!(changes.len(), 1, "{page}");
    assert_eq!(changes[0]["object"]["kind"], "supplier", "{page}");
    let latest_first: Vec<String> = changes[0]["entries"]
        .as_array()
        .expect("the entries of the write")
        .iter()
        .rev()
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
    // The person made one write, its sixteen entries (CPT-16.16).
    let actors = json_of(
        list_actors_inner(&station.journal.ports().await.expect("the ports"))
            .await
            .expect("the actors"),
    );
    assert_eq!(
        actors,
        json!({ "actors": [{
            "actor": {
                "kind": "person",
                "key": format!("person:{EXPORTED_STATION}"),
                "station": EXPORTED_STATION,
                "nameShown": "Ce poste",
            },
            "countShown": "1",
            "hue": "slate",
        }], "countShown": "1" })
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

    let refused = station
        .database
        .import_into_empty(&file, import_day())
        .await;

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
        .import_into_empty(&file, import_day())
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
        list_articles_inner(&station.purchasing.ports().await)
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

/// The categories an export written at the thirteenth migration holds, the last before the hues
/// and icons of a category (CPT-25.8): one of each of the five colours and of the eight icons
/// there were, with the colour and the icon the table of the ticket gives each.
const CATEGORIES_AT_SCHEMA_13: [(&str, &str, &str); 8] = [
    (
        "00000000-0000-4000-8000-0000000000c1",
        "amber",
        "cake-slice",
    ),
    ("00000000-0000-4000-8000-0000000000c2", "gold", "cookie"),
    ("00000000-0000-4000-8000-0000000000c3", "copper", "citrus"),
    ("00000000-0000-4000-8000-0000000000c4", "rose", "croissant"),
    ("00000000-0000-4000-8000-0000000000c5", "lavender", "layers"),
    ("00000000-0000-4000-8000-0000000000c6", "amber", "candy"),
    ("00000000-0000-4000-8000-0000000000c7", "gold", "egg"),
    ("00000000-0000-4000-8000-0000000000c8", "copper", "milk"),
];

/// The export of the fixture brought to the thirteenth migration, with the categories of
/// `CATEGORIES_AT_SCHEMA_13`, as the version before CPT-25.8 would have written it.
async fn an_export_at_schema_13(folder: &Path) -> PathBuf {
    let file = the_older_export(folder).await;
    let up_to_13 = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 13)
            .cloned()
            .collect(),
    );
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    up_to_13
        .run(&mut connection)
        .await
        .expect("the export at the thirteenth migration");
    for (position, (id, colour, icon)) in (1..).zip(CATEGORIES_AT_SCHEMA_13) {
        let name = format!("Catégorie exemple {position}");
        sqlx::query(
            "INSERT INTO category (id, name, folded_name, colour, icon, position) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&name)
        .bind(name.to_lowercase())
        .bind(colour)
        .bind(icon)
        .bind(position)
        .execute(&mut connection)
        .await
        .expect("a category of the export");
    }
    sqlx::query("UPDATE recipe SET category_id = ? WHERE id = ?")
        .bind(CATEGORIES_AT_SCHEMA_13[0].0)
        .bind(TART)
        .execute(&mut connection)
        .await
        .expect("the tart in a category");
    connection.close().await.expect("the export closes");
    file
}

async fn categories_kept(database: &Database) -> Vec<(String, String, String)> {
    sqlx::query_as("SELECT id, colour, icon FROM category ORDER BY position")
        .fetch_all(database.pool())
        .await
        .expect("the categories")
}

fn the_table() -> Vec<(String, String, String)> {
    CATEGORIES_AT_SCHEMA_13
        .iter()
        .map(|(id, colour, icon)| (id.to_string(), colour.to_string(), icon.to_string()))
        .collect()
}

#[tokio::test]
async fn cpt_25_8_ac2_a_database_before_the_hues_and_icons_of_a_category_keeps_the_colour_and_the_icon_of_the_table_once_migrated()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_at_schema_13(folder.path()).await;
    let opened_folder = TempDir::new().expect("a data folder");
    std::fs::copy(&file, opened_folder.path().join("comptoir.db")).expect("the older database");

    let opened = Database::open(opened_folder.path())
        .await
        .expect("the older database, migrated");

    assert_eq!(categories_kept(&opened).await, the_table());
    let in_a_category: Option<String> =
        sqlx::query_scalar("SELECT category_id FROM recipe WHERE id = ?")
            .bind(TART)
            .fetch_one(opened.pool())
            .await
            .expect("the tart");
    assert_eq!(in_a_category.as_deref(), Some(CATEGORIES_AT_SCHEMA_13[0].0));
    let broken: Vec<(String,)> = sqlx::query_as("SELECT \"table\" FROM pragma_foreign_key_check")
        .fetch_all(opened.pool())
        .await
        .expect("the foreign keys checked");
    assert_eq!(broken, []);
    opened.close().await;
}

#[tokio::test]
async fn cpt_25_8_ac3_an_export_before_the_hues_and_icons_of_a_category_imported_gives_its_categories_the_values_of_the_table()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_at_schema_13(folder.path()).await;
    let station = an_empty_station().await;

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");

    assert_eq!(categories_kept(&station.database).await, the_table());
    let listed = json_of(
        comptoir_lib::commands::list_categories_inner(&station.recipes.ports())
            .await
            .expect("the categories"),
    );
    let read: Vec<(&str, &str)> = listed["categories"]
        .as_array()
        .expect("the categories")
        .iter()
        .map(|category| {
            (
                category["colour"].as_str().expect("a colour"),
                category["icon"].as_str().expect("an icon"),
            )
        })
        .collect();
    let table: Vec<(&str, &str)> = CATEGORIES_AT_SCHEMA_13
        .iter()
        .map(|(_, colour, icon)| (*colour, *icon))
        .collect();
    assert_eq!(read, table);
}

/// The recipes an export written before the icon of a recipe adds to those of the fixture: one in
/// the third category, its icon the citrus, and one in none, whose names suggest nothing.
const RECIPES_WITHOUT_A_SUGGESTION: [(&str, &str, Option<&str>); 2] = [
    (
        "00000000-0000-4000-8000-0000000000d1",
        "Exemple 42",
        Some("00000000-0000-4000-8000-0000000000c3"),
    ),
    ("00000000-0000-4000-8000-0000000000d2", "Exemple 43", None),
];

/// The export at the thirteenth migration, with the recipes of `RECIPES_WITHOUT_A_SUGGESTION`.
async fn an_export_before_the_icon_of_a_recipe(folder: &Path) -> PathBuf {
    let file = an_export_at_schema_13(folder).await;
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    for (id, name, category) in RECIPES_WITHOUT_A_SUGGESTION {
        sqlx::query(
            "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
             yield_unit, yield_noun, category_id) VALUES (?, ?, ?, '1', '1', 'kilogram', NULL, ?)",
        )
        .bind(id)
        .bind(name)
        .bind(name.to_lowercase())
        .bind(category)
        .execute(&mut connection)
        .await
        .expect("a recipe of the export");
    }
    connection.close().await.expect("the export closes");
    file
}

async fn recipe_icons_kept(database: &Database) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT name, icon FROM recipe ORDER BY name")
        .fetch_all(database.pool())
        .await
        .expect("the icons of the recipes")
}

#[tokio::test]
async fn cpt_25_9_ac3_every_recipe_of_a_database_before_the_icon_of_a_recipe_has_the_icon_its_name_or_its_category_suggests_once_opened_or_imported()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_icon_of_a_recipe(folder.path()).await;
    let station = an_empty_station().await;
    let opened_folder = TempDir::new().expect("a data folder");
    std::fs::copy(&file, opened_folder.path().join("comptoir.db")).expect("the older database");

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");
    let opened = Database::open(opened_folder.path())
        .await
        .expect("the older database, migrated");

    // "Pâte" is a keyword of the praliné, "Tarte" of the tart; "Exemple 42" takes the citrus of
    // its category, "Exemple 43", in none, the chef's hat.
    let icons = vec![
        ("Exemple 42".to_string(), Some("citrus".to_string())),
        ("Exemple 43".to_string(), Some("chef-hat".to_string())),
        ("Pâte exemple".to_string(), Some("pot-pate".to_string())),
        ("Tarte exemple".to_string(), Some("tarte".to_string())),
    ];
    assert_eq!(recipe_icons_kept(&station.database).await, icons);
    assert_eq!(recipe_icons_kept(&opened).await, icons);
    let read = json_of(
        read_recipe_inner(&station.recipes.ports(), id_of(TART))
            .await
            .expect("the tart"),
    );
    assert_eq!(read["icon"], "tarte");
    opened.close().await;
}

/// The dialogs of an import as a person answers them: the file given, the replacing confirmed.
struct Confirming(PathBuf);

impl ImportDialogs for Confirming {
    async fn ask_file(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    async fn confirm_replacing(&self, _: &str) -> bool {
        true
    }

    fn say_refused(&self, reason: &str) {
        panic!("the file was refused: {reason}");
    }

    fn reload(&self) {}
}

/// No refusal is expected at the opening.
struct NoRefusal;

impl RefusalDialog for NoRefusal {
    fn show(&self, refusal: &Refusal, _: Box<dyn FnOnce() + Send>) {
        panic!("the data did not open: {}", refusal.reason);
    }
}

impl Exit for NoRefusal {
    fn exit(&self, code: i32) {
        panic!("the exit was asked: {code}");
    }
}

/// The venue of the database as its zone, VAT and name, and its entries as their action, actor
/// and station.
async fn the_venue_and_its_entries(
    database: &Database,
) -> (
    (String, bool, Option<String>),
    Vec<(String, String, Option<String>, String)>,
) {
    let venue = SqliteReadUnit::new(database.pool().clone())
        .find_venue()
        .await
        .expect("the venue reads")
        .expect("a venue");
    let entries = sqlx::query_as(
        "SELECT action, actor_kind, actor_name, station_id FROM change_entry \
         WHERE object_kind = 'venue' ORDER BY recording_number",
    )
    .fetch_all(database.pool())
    .await
    .expect("the entries");
    (
        (
            venue.time_zone().name().to_string(),
            venue.is_subject_to_vat(),
            venue.name().map(|name| name.value().to_string()),
        ),
        entries,
    )
}

#[tokio::test]
async fn ac1_an_export_of_m1_imported_into_a_station_without_data_or_onto_one_that_has_some_leaves_a_venue_made_as_at_the_opening()
 {
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export(folder.path()).await;
    let exported = EXPORTED_STATION.to_string();
    for holds_data in [false, true] {
        let data = TempDir::new().expect("a data folder");
        let OpenedData { database, station } =
            startup::open_data_in(data.path(), &the_systems_zone(), &NoRefusal, NoRefusal)
                .await
                .expect("the data open");
        if holds_data {
            let (_, ours) = the_venue_and_its_entries(&database).await;
            assert_eq!(ours.len(), 1, "the venue made at the opening");
            let purchasing = Purchasing::of_the_person_at_the_station(
                &database,
                station,
                Arc::new(FixedClock::at(time(NOW))),
                Arc::new(UuidV7Generator),
                Arc::new(FixedStationTime::at(time(NOW), 1)),
            );
            create_supplier_inner(
                &purchasing.ports().await,
                arguments(json!({ "name": "Fournisseur exemple" })),
            )
            .await
            .expect("a supplier of the station");
        }

        // Into a station without data the import adopts the file's station; onto one that has
        // some, the station keeps its own: the venue's entry is on the station held after.
        let held_after = if holds_data {
            station.uuid().hyphenated().to_string()
        } else {
            exported.clone()
        };
        import_from_the_menu(
            &database,
            &Confirming(file.clone()),
            &FixedStationTime::at(time(NOW), 1),
            venue_making(&the_systems_zone()),
        )
        .await;

        assert_eq!(
            the_venue_and_its_entries(&database).await,
            (
                ("Europe/Paris".to_string(), true, None),
                vec![(
                    "created".to_string(),
                    "system".to_string(),
                    Some(MADE_AFTER_AN_IMPORT.to_string()),
                    held_after
                )]
            ),
            "the station {}",
            if holds_data {
                "with data"
            } else {
                "without data"
            }
        );
        database.close().await;
    }
}

/// CPT-12.7 AC4: the export at the first schema of M1, which has no table of the fixed charges,
/// the target hourly rate or the production hours, imports into a station without data with none,
/// and onto a station that has some replaces them with none.
#[tokio::test]
async fn cpt_12_7_ac4_an_export_of_m1_imports_with_no_fixed_charge_no_rate_and_no_production_hours()
{
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export(folder.path()).await;
    for holds_settings in [false, true] {
        let data = TempDir::new().expect("a data folder");
        let OpenedData { database, .. } =
            startup::open_data_in(data.path(), &the_systems_zone(), &NoRefusal, NoRefusal)
                .await
                .expect("the data open");
        if holds_settings {
            the_settings_of_a_venue(&database).await;
            assert_eq!(
                settings_of_the_venue(&database).await.fixed_charges.len(),
                2
            );
        }

        import_from_the_menu(
            &database,
            &Confirming(file.clone()),
            &FixedStationTime::at(time(NOW), 1),
            venue_making(&the_systems_zone()),
        )
        .await;

        let settings = settings_of_the_venue(&database).await;
        let said = if holds_settings {
            "onto a station with settings"
        } else {
            "into a station without data"
        };
        assert_eq!(settings.fixed_charges, [], "{said}");
        assert_eq!(settings.target_hourly_rate.values(), [], "{said}");
        assert_eq!(settings.production_hours.values(), [], "{said}");
        let recipes: i64 = sqlx::query_scalar("SELECT count(*) FROM recipe")
            .fetch_one(database.pool())
            .await
            .expect("the recipes");
        assert!(recipes > 0, "the file's recipes, {said}");
        database.close().await;
    }
}

/// CPT-11.8 AC5: the export at the first schema of M1, written before the appliances and the price
/// of the kWh had their tables, is migrated as it is imported: into a station without data, and
/// onto a station that has appliances and prices, it leaves none of either, and reads back as it
/// was, the file's recipes and articles kept.
#[tokio::test]
async fn cpt_11_8_ac5_an_export_of_m1_is_migrated_with_no_appliance_and_no_price_of_the_kwh_and_reads_back_as_it_was()
 {
    let folder = TempDir::new().expect("a folder");
    let file = the_older_export(folder.path()).await;
    let in_the_file = rows_of_the_older_export(&file).await;
    for holds_settings in [false, true] {
        let data = TempDir::new().expect("a data folder");
        let OpenedData { database, .. } =
            startup::open_data_in(data.path(), &the_systems_zone(), &NoRefusal, NoRefusal)
                .await
                .expect("the data open");
        if holds_settings {
            the_settings_of_a_venue(&database).await;
            let settings = settings_of_the_venue(&database).await;
            assert_eq!(
                (settings.appliances.len(), settings.kwh_price.values().len()),
                (2, 2)
            );
        }

        import_from_the_menu(
            &database,
            &Confirming(file.clone()),
            &FixedStationTime::at(time(NOW), 1),
            venue_making(&the_systems_zone()),
        )
        .await;

        let said = if holds_settings {
            "onto a station with appliances and prices"
        } else {
            "into a station without data"
        };
        assert_eq!(
            database.schema(&MIGRATIONS).await.expect("the schema"),
            Schema::Current,
            "{said}"
        );
        let settings = settings_of_the_venue(&database).await;
        assert_eq!(settings.appliances, [], "{said}");
        assert_eq!(settings.kwh_price.values(), [], "{said}");
        for (table, rows) in &in_the_file {
            let statement = format!("SELECT id, name FROM {table} ORDER BY id");
            let read: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(statement))
                .fetch_all(database.pool())
                .await
                .expect("the rows");
            assert_eq!(&read, rows, "{table}, {said}");
        }
        database.close().await;
    }
}

/// The appliance of the venue an export before the appliance of a step holds, named as one of its
/// steps names its appliance.
const OVEN: &str = "00000000-0000-4000-8000-0000000005d1";

/// The steps of the tart an export before the appliance of a step holds: each its identifier, its
/// name of an appliance and its time, the first named as the oven of the venue is, the second as
/// no appliance is.
const STEPS_BEFORE_THE_APPLIANCE: [(&str, &str, i64); 2] = [
    ("00000000-0000-4000-8000-0000000005b1", "Four ventilé", 25),
    ("00000000-0000-4000-8000-0000000005b2", "Four à sole", 40),
];

/// The export of the fixture brought to the twenty-fourth migration, the last before the appliance of
/// a step (CPT-11.5), with the oven and the steps of `STEPS_BEFORE_THE_APPLIANCE`, as the version
/// before CPT-11.5 would have written it.
async fn an_export_before_the_appliance_of_a_step(folder: &Path) -> PathBuf {
    let file = the_older_export(folder).await;
    let up_to_24 = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 24)
            .cloned()
            .collect(),
    );
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    up_to_24
        .run(&mut connection)
        .await
        .expect("the export at the twenty-fourth migration");
    sqlx::query(
        "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
         utilisation_numerator, utilisation_denominator) \
         VALUES (?, 'Four ventilé', 'four ventile', '6', '1', '100', '1')",
    )
    .bind(OVEN)
    .execute(&mut connection)
    .await
    .expect("the oven of the export");
    for (position, (id, appliance, time)) in (1..).zip(STEPS_BEFORE_THE_APPLIANCE) {
        sqlx::query(
            "INSERT INTO recipe_step (id, recipe_id, position, text, appliance, appliance_time) \
             VALUES (?, ?, ?, 'Cuire.', ?, ?)",
        )
        .bind(id)
        .bind(TART)
        .bind(position)
        .bind(appliance)
        .bind(time)
        .execute(&mut connection)
        .await
        .expect("a step of the export");
    }
    connection.close().await.expect("the export closes");
    file
}

/// The appliance of each step of the tart, its name without an appliance and its appliance, as the
/// table holds them.
async fn step_appliances_kept(
    database: &Database,
) -> Vec<(String, Option<String>, Option<String>)> {
    sqlx::query_as(
        "SELECT id, appliance, appliance_id FROM recipe_step WHERE recipe_id = ? ORDER BY position",
    )
    .bind(TART)
    .fetch_all(database.pool())
    .await
    .expect("the steps")
}

/// CPT-11.5 AC5: a database before the appliance of a step, whose steps name their appliances, one
/// as the oven of the venue is named, keeps every step's name without an appliance once opened or
/// imported: none is linked by the migration, and the tart reads back with its names and their
/// times, each total under its own name.
#[tokio::test]
async fn cpt_11_5_ac5_a_database_before_the_appliance_of_a_step_keeps_every_name_without_an_appliance_once_opened_or_imported()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_appliance_of_a_step(folder.path()).await;
    let station = an_empty_station().await;
    let opened_folder = TempDir::new().expect("a data folder");
    std::fs::copy(&file, opened_folder.path().join("comptoir.db")).expect("the older database");

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");
    let opened = Database::open(opened_folder.path())
        .await
        .expect("the older database, migrated");

    let kept: Vec<(String, Option<String>, Option<String>)> = STEPS_BEFORE_THE_APPLIANCE
        .iter()
        .map(|(id, appliance, _)| (id.to_string(), Some(appliance.to_string()), None))
        .collect();
    assert_eq!(step_appliances_kept(&station.database).await, kept);
    assert_eq!(step_appliances_kept(&opened).await, kept);
    let read = json_of(
        read_recipe_inner(&station.recipes.ports(), id_of(TART))
            .await
            .expect("the tart"),
    );
    let steps: Vec<(&Value, &Value)> = read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| (&step["appliance"], &step["applianceTime"]))
        .collect();
    assert_eq!(
        steps,
        [
            (&json!("Four ventilé"), &json!(25)),
            (&json!("Four à sole"), &json!(40)),
        ]
    );
    assert_eq!(
        read["stepTotals"]["applianceTimes"],
        json!([
            { "appliance": "Four ventilé", "time": 25 },
            { "appliance": "Four à sole", "time": 40 },
        ])
    );
    opened.close().await;
}

/// The icon of each appliance, by its name, as the table holds it.
async fn appliance_icons_kept(database: &Database) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT name, icon FROM appliance ORDER BY name")
        .fetch_all(database.pool())
        .await
        .expect("the icons of the appliances")
}

/// CPT-39: an appliance of a database before the icon of an appliance has the icon its name
/// suggests once opened or imported: the oven, its own.
#[tokio::test]
async fn cpt_39_an_appliance_of_a_database_before_its_icon_has_the_icon_its_name_suggests_once_opened_or_imported()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_appliance_of_a_step(folder.path()).await;
    let station = an_empty_station().await;
    let opened_folder = TempDir::new().expect("a data folder");
    std::fs::copy(&file, opened_folder.path().join("comptoir.db")).expect("the older database");

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");
    let opened = Database::open(opened_folder.path())
        .await
        .expect("the older database, migrated");

    let icons = vec![("Four ventilé".to_string(), Some("four".to_string()))];
    assert_eq!(appliance_icons_kept(&station.database).await, icons);
    assert_eq!(appliance_icons_kept(&opened).await, icons);
    opened.close().await;
}

/// The recipes and the articles of the older export, each by its identifier and its name, as the
/// file holds them.
async fn rows_of_the_older_export(file: &Path) -> Vec<(&'static str, Vec<(String, String)>)> {
    let options = SqliteConnectOptions::new().filename(file).read_only(true);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the file opens");
    let mut held = Vec::new();
    for table in ["recipe", "article"] {
        let statement = format!("SELECT id, name FROM {table} ORDER BY id");
        let rows: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(statement))
            .fetch_all(&mut connection)
            .await
            .expect("the rows");
        assert!(!rows.is_empty(), "the file holds no {table}");
        held.push((table, rows));
    }
    connection.close().await.expect("the file closes");
    held
}

/// The last migration before the invoices (CPT-29.12, `0034_create_invoice.sql`).
const BEFORE_THE_INVOICES: i64 = 33;

/// The export of the fixture brought to the last migration before the invoices, as a version
/// before CPT-29.12 would have written it.
async fn an_export_before_the_invoices(folder: &Path) -> PathBuf {
    let file = the_older_export(folder).await;
    let before = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= BEFORE_THE_INVOICES)
            .cloned()
            .collect(),
    );
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    before
        .run(&mut connection)
        .await
        .expect("the export before the invoices");
    let invoices: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'invoice'",
    )
    .fetch_one(&mut connection)
    .await
    .expect("its tables");
    assert_eq!(invoices, 0, "the export holds no table of the invoices");
    connection.close().await.expect("the export closes");
    file
}

/// The reading of a file as a test plays it, without the provider and without a key: EX-2041 of
/// the example set, as its reading answers it, no reading by AI kept.
struct ReadAsEx2041;

impl InvoiceFileReading for ReadAsEx2041 {
    async fn read_invoice_file(&self, _: &InvoiceFile, _: &InvoiceNamesKnown) -> InvoiceFileRead {
        InvoiceFileRead {
            answer: Ok(the_invoice_to_read_as_read(&example_data())),
            reading: None,
        }
    }
}

/// CPT-29.10 AC5: an export made before the migration of the invoices, imported into an empty
/// station, gives the station its data and no invoice; an invoice dropped then is read and listed.
#[tokio::test]
async fn cpt_29_10_ac5_an_export_before_the_invoices_imports_its_data_without_an_invoice_and_invoices_are_read_after()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_invoices(folder.path()).await;
    let held = rows_of_the_older_export(&file).await;
    let station = an_empty_station().await;

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let ports = station.purchasing.ports().await;
    let articles = json_of(list_articles_inner(&ports).await.expect("the articles"));
    let (_, articles_held) = held
        .iter()
        .find(|(table, _)| *table == "article")
        .expect("the articles of the export");
    let mut names: Vec<String> = articles_held.iter().map(|(_, name)| name.clone()).collect();
    let mut read = names_of(&articles, "articles");
    names.sort();
    read.sort();
    assert_eq!(read, names);
    let every = || InvoiceFilter {
        supplier_id: None,
        search: String::new(),
    };
    let none = list_invoices_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        ports.station_time,
        every(),
    )
    .await
    .expect("the invoices");
    assert!(none.invoices.is_empty(), "{none:?}");
    let imported_station = station
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let readings = InvoiceReadings::on(
        &station.database,
        imported_station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        Arc::new(FixedStationTime::at(time(NOW), 1)),
        ReadAsEx2041,
    );
    let pdf = invoice_files()
        .into_iter()
        .find(|file| file.name == example_data().invoice_to_read.file_name)
        .expect("the file of EX-2041");
    let given = readings
        .add_and_read(vec![(pdf.name.to_string(), pdf.bytes)])
        .await
        .expect("the unit")
        .expect("the file added");
    for _ in 0..400 {
        if !readings.is_reading() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let listed = list_invoices_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        ports.station_time,
        every(),
    )
    .await
    .expect("the invoices");
    let states: Vec<(Uuid, ShownInvoiceState, String)> = listed
        .invoices
        .iter()
        .map(|invoice| (invoice.id, invoice.state, invoice.title.clone()))
        .collect();
    assert_eq!(
        states,
        [(
            Uuid::from(given[0]),
            ShownInvoiceState::ToReview,
            "EX-2041".to_string()
        )]
    );
}

/// The last migration before the forecast (CPT-27.20, `0040_create_forecast.sql`).
const BEFORE_THE_FORECAST: i64 = 39;

/// The export of the fixture brought to the last migration before the forecast, as a version
/// before CPT-27.20 would have written it.
async fn an_export_before_the_forecast(folder: &Path) -> PathBuf {
    let file = the_older_export(folder).await;
    let before = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= BEFORE_THE_FORECAST)
            .cloned()
            .collect(),
    );
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    before
        .run(&mut connection)
        .await
        .expect("the export before the forecast");
    let tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name LIKE 'forecast%'",
    )
    .fetch_one(&mut connection)
    .await
    .expect("its tables");
    assert_eq!(tables, 0, "the export holds no table of the forecast");
    connection.close().await.expect("the export closes");
    file
}

/// CPT-27.35 AC3: an export made before the migration of the forecast, imported into an empty
/// station composed as the application composes it, gives the station its data and no forecast:
/// every table of the forecast is empty, and `read_forecast` says the forecast is not started, with
/// what it needs, as Prévisionnel offers to start one.
#[tokio::test]
async fn cpt_27_35_ac3_an_export_before_the_forecast_imports_its_data_without_a_forecast_and_says_what_it_needs()
 {
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_forecast(folder.path()).await;
    let held = rows_of_the_older_export(&file).await;
    let data_folder = TempDir::new().expect("a data folder");
    let data = data_folder.path().to_path_buf();
    let empty = Database::open(&data).await.expect("the database");
    empty.station(&UuidV7Generator).await.expect("the station");
    empty.close().await;
    let station = forecast_support::ForecastStation::opened(data_folder, &data).await;

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let ports = station.purchasing.ports().await;
    let articles = json_of(list_articles_inner(&ports).await.expect("the articles"));
    let (_, articles_held) = held
        .iter()
        .find(|(table, _)| *table == "article")
        .expect("the articles of the export");
    let mut names: Vec<String> = articles_held.iter().map(|(_, name)| name.clone()).collect();
    let mut read = names_of(&articles, "articles");
    names.sort();
    read.sort();
    assert_eq!(read, names);
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'forecast%' \
         ORDER BY name",
    )
    .fetch_all(station.database.pool())
    .await
    .expect("the tables of the forecast");
    assert_eq!(tables.len(), 16, "{tables:?}");
    for table in &tables {
        let rows: i64 =
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM \"{table}\"")))
                .fetch_one(station.database.pool())
                .await
                .expect("its rows");
        assert_eq!(rows, 0, "{table} empty");
    }
    let forecast = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| json_of(
            read_forecast_inner(&ports, None)
                .await
                .expect("the forecast read")
        )
    );
    assert_eq!(
        [
            &forecast["state"],
            &forecast["title"],
            &forecast["startLabel"]
        ],
        [
            &json!("not_started"),
            &json!("Pas encore de pr\u{E9}visionnel"),
            &json!("Commencer le pr\u{E9}visionnel 2027")
        ],
        "{forecast}"
    );
    let needs: Vec<(Value, Value, Value)> = (forecast["needs"].as_array())
        .expect("its needs")
        .iter()
        .map(|need| {
            (
                need["key"].clone(),
                need["said"].clone(),
                need["ready"].clone(),
            )
        })
        .collect();
    assert_eq!(
        needs,
        [
            (json!("recipes"), json!("0 sur 2"), json!(false)),
            (json!("channels"), json!("0 canal, 0 prix"), json!(false)),
            (
                json!("fixed_charges"),
                json!("0\u{A0}\u{20AC} par mois"),
                json!(false)
            ),
            (
                json!("vat"),
                json!("assujetti, dans \u{C9}tablissement"),
                json!(true)
            ),
            (
                json!("contributions"),
                json!("un taux et un montant net \u{E0} donner"),
                json!(false)
            ),
        ],
        "{forecast}"
    );
}

/// The last migration before the allergens and the values of an article (CPT-26.16,
/// `0046_add_allergens_and_values_to_article.sql`).
const BEFORE_THE_ALLERGENS: i64 = 45;

/// The export of the fixture brought to the last migration before the allergens and the values
/// of an article, as a version before CPT-26.16 would have written it.
async fn an_export_before_the_allergens(folder: &Path) -> PathBuf {
    let file = the_older_export(folder).await;
    let before = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= BEFORE_THE_ALLERGENS)
            .cloned()
            .collect(),
    );
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Delete);
    let mut connection = SqliteConnection::connect_with(&options)
        .await
        .expect("the export opens");
    before
        .run(&mut connection)
        .await
        .expect("the export before the allergens");
    let tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name LIKE 'article_allergen%'",
    )
    .fetch_one(&mut connection)
    .await
    .expect("its tables");
    assert_eq!(tables, 0, "the export holds no table of the allergens");
    connection.close().await.expect("the export closes");
    file
}

/// CPT-26.14 AC4: an export made before the migration of the allergens and the values of an
/// article, imported into an empty station, gives the station its articles every one not typed:
/// no allergen, no value, no name on the label, each ingredient "Pas saisis" on its page, its
/// allergens and its values.
#[tokio::test]
async fn cpt_26_14_ac4_an_export_before_the_allergens_imports_with_every_article_not_typed() {
    use comptoir_lib::commands::read_article_on_its_page_inner;
    let folder = TempDir::new().expect("a folder");
    let file = an_export_before_the_allergens(folder.path()).await;
    let station = an_empty_station().await;

    station
        .database
        .import_into_empty(&file, import_day())
        .await
        .unwrap_or_else(|e| panic!("the import: {e}"));

    let ports = station.purchasing.ports().await;
    let articles = json_of(list_articles_inner(&ports).await.expect("the articles"));
    let articles = articles["articles"].as_array().expect("the articles");
    assert!(!articles.is_empty(), "the export holds articles");
    let mut ingredients = 0;
    for article in articles {
        let id = id_of(article["id"].as_str().expect("an identifier"));
        let page = json_of(
            read_article_on_its_page_inner(&ports, id)
                .await
                .expect("the article read"),
        );
        if article["type"] == "packaging" {
            assert_eq!(page["facts"], Value::Null, "{}", article["name"]);
            continue;
        }
        ingredients += 1;
        assert_eq!(
            (
                &page["facts"]["allergens"]["shown"],
                &page["facts"]["values"]["shown"],
                &page["facts"]["form"]["labelName"],
            ),
            (&json!("Pas saisis"), &json!("Pas saisis"), &json!("")),
            "{}",
            article["name"]
        );
    }
    assert!(ingredients > 0, "the export holds ingredients");
    let (typed, named): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE allergens_typed = 1), count(label_name) FROM article",
    )
    .fetch_one(station.database.pool())
    .await
    .expect("the articles counted");
    assert_eq!((typed, named), (0, 0));
    for table in [
        "article_allergen",
        "article_allergen_kind",
        "article_values",
    ] {
        let rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(station.database.pool())
            .await
            .expect("its rows");
        assert_eq!(rows, 0, "{table} empty");
    }
}

/// The day of the imports of these tests, at the station.
fn import_day() -> comptoir_kernel::CalendarDay {
    comptoir_kernel::CalendarDay::parse("2026-03-02").expect("a day")
}
