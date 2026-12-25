//! The allergens and the values of the articles on SQLite (CPT-26.16 AC4): migration 0046 applied
//! to a database of the example data of M4 keeps every row and entry as it was, each article not
//! typed; and the articles listed with their allergens and their values ask as many statements for
//! a hundred and fifty as for fifteen, counted by `comptoir_sqlite::testing::statements` alone in a
//! child process of this binary. Every article and figure is an example of a fictional pastry
//! shop.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{CalendarDay, Ratio};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::list_shown_articles_inner;
use comptoir_lib::contract::ArticleFilter;
use comptoir_lib::example_data::{LoadOptions, load_example_data_into};
use comptoir_lib::purchasing::Purchasing;
use comptoir_purchasing::testing::an_article;
use comptoir_purchasing::testing::contract::an_example_write;
use comptoir_purchasing::{
    Allergen, Allergens, ArticleReading, ArticleRepository, Cereal, NutritionChange,
    NutritionValues, SourcedValues, ValuesSource,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::statements::counted;
use comptoir_sqlite::{Database, MIGRATIONS, SqliteStores, SqliteWriteUnit};
use sqlx::Connection;
use tempfile::TempDir;
use uuid::Uuid;

const COUNTING_CHILD: &str = "COMPTOIR_ARTICLE_ALLERGENS_STATEMENTS_CHILD";

/// The columns migration 0045 and migration 0046 add to tables kept before them.
const NEW_COLUMNS: [&str; 6] = [
    "piece_weight_after_baking_numerator",
    "piece_weight_after_baking_denominator",
    "piece_weight_after_baking_unit",
    "without_nutrition_values",
    "allergens_typed",
    "label_name",
];

/// The names of the tables of a database a person writes, but `_sqlx_migrations`.
async fn tables_of(connection: &mut sqlx::SqliteConnection) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT name FROM main.sqlite_master WHERE type = 'table' \
         AND name NOT LIKE 'sqlite_%' AND name <> '_sqlx_migrations' ORDER BY name",
    )
    .fetch_all(&mut *connection)
    .await
    .expect("the tables")
}

/// The columns of a table a person writes, in their order: none hidden or generated.
async fn columns_of(
    connection: &mut sqlx::SqliteConnection,
    schema: &str,
    table: &str,
) -> Vec<String> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT name FROM pragma_table_xinfo('{table}', '{schema}') WHERE hidden = 0 ORDER BY cid"
    )))
    .fetch_all(&mut *connection)
    .await
    .unwrap_or_else(|e| panic!("the columns of {table}: {e}"))
}

/// The rows of the tables named, each written by SQL's `quote` in the order of its columns, without
/// the columns named in `leaving`, in the order of the rows.
async fn rows_of(
    connection: &mut sqlx::SqliteConnection,
    tables: &[String],
    leaving: &[&str],
) -> Vec<(String, Vec<String>)> {
    let mut every = Vec::new();
    for table in tables {
        let quoted: Vec<String> = columns_of(connection, "main", table)
            .await
            .iter()
            .filter(|column| !leaving.contains(&column.as_str()))
            .map(|column| format!("quote(\"{column}\")"))
            .collect();
        let statement = format!(
            "SELECT {} FROM \"{table}\" ORDER BY 1",
            quoted.join(" || ',' || ")
        );
        let mut rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(statement))
            .fetch_all(&mut *connection)
            .await
            .unwrap_or_else(|e| panic!("the rows of {table}: {e}"));
        rows.sort();
        every.push((table.clone(), rows));
    }
    every
}

/// The data of M4 in a folder of its own: the set loaded on today's schema, copied table by table
/// and column by column into a database at migration 0044, the entries that typed what AL and
/// CPT-26.18 add left behind.
async fn the_example_data_of_m4(folder: &Path) {
    let loaded = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    load_example_data_into(
        loaded.path(),
        Path::new("/nowhere"),
        &example_data(),
        LoadOptions::default(),
    )
    .await
    .expect("the load");
    let at_0044 = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 44)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder, &at_0044)
        .await
        .expect("the database at migration 0044");
    let mut connection = before.pool().acquire().await.expect("a connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await
        .expect("no foreign key while copying");
    sqlx::query("ATTACH DATABASE ? AS loaded")
        .bind(loaded.path().join("comptoir.db").display().to_string())
        .execute(&mut *connection)
        .await
        .expect("the set attached");
    for table in tables_of(&mut connection).await {
        let columns: Vec<String> = columns_of(&mut connection, "main", &table)
            .await
            .iter()
            .map(|column| format!("\"{column}\""))
            .collect();
        let columns = columns.join(", ");
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM main.\"{table}\"")))
            .execute(&mut *connection)
            .await
            .unwrap_or_else(|e| panic!("{table} emptied: {e}"));
        let of_m4 = if table == "change_entry" {
            " WHERE fields NOT LIKE '%pieceWeightAfterBaking%' \
             AND fields NOT LIKE '%withoutNutritionValues%' \
             AND fields NOT LIKE '%\"allergens\"%' AND fields NOT LIKE '%\"traces\"%' \
             AND fields NOT LIKE '%\"nutrition\"%' AND fields NOT LIKE '%\"valuesSource\"%' \
             AND fields NOT LIKE '%\"labelName\"%'"
        } else {
            ""
        };
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO main.\"{table}\" ({columns}) SELECT {columns} FROM loaded.\"{table}\"{of_m4}"
        )))
        .execute(&mut *connection)
        .await
        .unwrap_or_else(|e| panic!("{table} copied: {e}"));
    }
    sqlx::query("DETACH DATABASE loaded")
        .execute(&mut *connection)
        .await
        .expect("the set detached");
    connection.close().await.expect("the connection closed");
    before.close().await;
}

#[tokio::test]
async fn ac4_the_example_data_of_m4_migrated_keeps_every_row_and_entry_and_no_article_is_typed() {
    let folder = TempDir::with_prefix("comptoir-of-m4-").expect("a temporary folder");
    the_example_data_of_m4(folder.path()).await;
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(folder.path().join("comptoir.db"))
        .create_if_missing(false);
    let mut connection = sqlx::SqliteConnection::connect_with(&options)
        .await
        .expect("the data of M4");
    let tables = tables_of(&mut connection).await;
    let rows = rows_of(&mut connection, &tables, &[]).await;
    let count = |table: &str| {
        rows.iter()
            .find(|(name, _)| name == table)
            .map_or(0, |(_, rows)| rows.len())
    };
    assert_eq!(
        count("article"),
        example_data().articles.len(),
        "the articles of M4"
    );
    assert!(count("change_entry") > 0, "the entries of M4");
    connection.close().await.expect("the connection closed");

    let after = Database::open(folder.path())
        .await
        .expect("the database migrated");
    let mut connection = after.pool().acquire().await.expect("a connection");

    assert_eq!(rows_of(&mut connection, &tables, &NEW_COLUMNS).await, rows);
    let typed: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM article WHERE allergens_typed <> 0 OR label_name IS NOT NULL), \
         (SELECT count(*) FROM article_allergen), (SELECT count(*) FROM article_allergen_kind), \
         (SELECT count(*) FROM article_values), (SELECT count(*) FROM article)",
    )
    .fetch_one(&mut *connection)
    .await
    .expect("the articles typed");
    assert_eq!(
        typed,
        (
            0,
            0,
            0,
            0,
            i64::try_from(count("article")).expect("a count")
        )
    );
    drop(connection);
    let purchasing = the_purchasing_of(&after).await;
    let ports = purchasing.ports().await;
    let articles = ports.unit.list_articles().await.expect("the articles read");
    assert!(
        articles
            .iter()
            .all(|article| !article.allergens().is_typed()
                && article.values().is_none()
                && article.label_name().is_none()),
        "every article not typed"
    );
}

/// Purchasing as the person at the station of the database writes and reads it.
async fn the_purchasing_of(database: &Database) -> Purchasing {
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(None, SystemClock, database)
        .await
        .expect("a noon");
    Purchasing::of_the_person_at_the_station(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    )
}

/// `count` articles from `from` on, each with gluten of blé, lait and a trace of fruits à coque,
/// its values from its supplier's label and its name on the label, kept in one unit as a test
/// keeps them.
async fn articles_with_their_facts(unit: &SqliteWriteUnit, from: u32, count: u32) {
    let allergens = Allergens::typed(
        [Allergen::Gluten, Allergen::Milk],
        [Cereal::Wheat],
        [],
        [Allergen::Nuts],
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let value = |text: &str| Some(Ratio::parse(text).expect("a decimal number"));
    let values = NutritionValues::typed(&NutritionChange {
        energy: value("452"),
        fat: value("24"),
        saturates: value("15"),
        carbohydrate: value("51"),
        sugars: value("22"),
        protein: value("6,5"),
        salt: value("0,6"),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    .expect("seven values");
    let day = CalendarDay::parse("2026-11-30").expect("a day");
    let articles: Vec<_> = (from..from + count)
        .map(|n| {
            an_article()
                .with_id(
                    Uuid::from_u128(0xa000_0000_0000_4000_8000_0000_0000_0000 | u128::from(n))
                        .into(),
                )
                .named(&format!("Sablé exemple {n:03}"))
                .with_allergens(allergens.clone())
                .with_values(SourcedValues::of(
                    values.clone(),
                    ValuesSource::ReferenceTable,
                    day,
                    None,
                ))
                .with_label_name("sablé (*blé*, *beurre*)")
                .build()
        })
        .collect();
    unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, entries: &mut Entries| {
            for article in &articles {
                stores.add_article(article).await?;
            }
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    )
    .await
    .expect("the articles kept");
}

/// CPT-26.16 AC4, the count itself: alone in a child process of this binary, since the statements
/// are counted for the whole process.
#[tokio::test]
#[ignore = "run alone in a child process by ac4_the_articles_are_listed_with_their_allergens_and_values_in_as_many_statements_for_150_as_for_15"]
async fn counts_the_statements_of_the_articles_listed_with_their_allergens_and_values() {
    assert!(
        std::env::var_os(COUNTING_CHILD).is_some(),
        "run by its parent test alone in its process"
    );
    let database = TestDatabase::new().await;
    let purchasing = the_purchasing_of(database.database()).await;
    let ports = purchasing.ports().await;
    let every = || ArticleFilter {
        search: String::new(),
        article_type: None,
        without: None,
    };
    let listed = async || {
        counted(async || {
            let articles = ports.unit.list_articles().await.expect("the articles");
            let shown = list_shown_articles_inner(&ports, every())
                .await
                .expect("the screen's list");
            (articles, shown.articles.len())
        })
        .await
    };

    articles_with_their_facts(ports.unit, 0, 15).await;
    let ((fifteen, shown_fifteen), for_fifteen) = listed().await;
    articles_with_their_facts(ports.unit, 15, 135).await;
    let ((hundred_and_fifty, shown_150), for_150) = listed().await;

    assert_eq!((fifteen.len(), shown_fifteen), (15, 15));
    assert_eq!((hundred_and_fifty.len(), shown_150), (150, 150));
    assert!(
        hundred_and_fifty.iter().all(|article| {
            article.allergens().as_typed().is_some_and(|typed| {
                typed.cereals() == [Cereal::Wheat] && typed.traces() == [Allergen::Nuts]
            }) && article.values().is_some()
                && article.name_on_the_label().marked() == ["blé", "beurre"]
        }),
        "each with its allergens, its values and its name on the label"
    );
    assert!(for_fifteen > 0, "no statement was counted");
    assert_eq!(for_150, for_fifteen, "as many statements");
}

#[test]
fn ac4_the_articles_are_listed_with_their_allergens_and_values_in_as_many_statements_for_150_as_for_15()
 {
    let binary = std::env::current_exe().expect("the test binary");
    let output = Command::new(binary)
        .args([
            "counts_the_statements_of_the_articles_listed_with_their_allergens_and_values",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(COUNTING_CHILD, "1")
        .output()
        .expect("the child process");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        output.status.success() && said.contains("1 passed"),
        "the count in its child process:\n{said}"
    );
}
