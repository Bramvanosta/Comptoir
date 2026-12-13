//! The appliance of a step on SQLite (CPT-11.5): the contract suite of the appliance of a step
//! (`comptoir_recipes::testing::contract`), each case on a database of its own, gives the answers,
//! refusals and entries it gives in memory (AC5); then what holds on SQLite alone: what the table
//! refuses of the appliance of a step, an appliance a step uses kept when removed (CPT-16.8), and a
//! database of M1 whose steps name their appliances,
//! migrated, every step keeping its name without an appliance. The appliances, recipes and times
//! are examples of a fictional tea room.

#[allow(dead_code)]
mod recipes_harness;
#[allow(dead_code)]
mod support;

mod contract {
    use super::support::Sqlite;

    comptoir_recipes::step_appliances_contract!(Sqlite, #[tokio::test] async);
}

use std::str::FromStr;
use std::sync::Arc;

use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder};
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteUnit,
};
use comptoir_profitability::{ApplianceId, ApplianceRemoval, ApplianceRepository};
use comptoir_recipes::{ApplianceOfAStep, RecipeId, RecipeReading};
use comptoir_sqlite::{MIGRATIONS, SqliteStores, SqliteWriteUnit};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use support::{Sqlite, sqlite};
use uuid::Uuid;

const TART: &str = "00000000-0000-4000-8000-0000000005e1";
const OVEN: &str = "00000000-0000-4000-8000-0000000005d1";
const NOWHERE: &str = "00000000-0000-4000-8000-0000000005d9";

/// The columns of a step a case writes past the application: its position, its name without an
/// appliance, its appliance and its time.
type StepRow<'a> = (i64, Option<&'a str>, Option<&'a str>, Option<i64>);

async fn insert_step(pool: &SqlitePool, row: StepRow<'_>) -> Result<(), sqlx::Error> {
    let (position, appliance, appliance_id, appliance_time) = row;
    sqlx::query(
        "INSERT INTO recipe_step (id, recipe_id, position, text, appliance, appliance_id, \
         appliance_time) VALUES (?, ?, ?, 'Cuire.', ?, ?, ?)",
    )
    .bind(format!("00000000-0000-4000-8000-0000000005b{position:x}"))
    .bind(TART)
    .bind(position)
    .bind(appliance)
    .bind(appliance_id)
    .bind(appliance_time)
    .execute(pool)
    .await
    .map(|_| ())
}

/// The tart and the oven, written past the application.
async fn with_a_tart_and_an_oven() -> Sqlite {
    let harness = sqlite().await;
    let pool = harness.database.pool();
    sqlx::query(
        "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
         yield_unit, yield_noun, icon) VALUES (?, 'Tarte exemple', 'tarte exemple', '8', '1', \
         'piece', 'parts', 'tarte')",
    )
    .bind(TART)
    .execute(pool)
    .await
    .expect("the tart");
    sqlx::query(
        "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
         utilisation_numerator, utilisation_denominator) \
         VALUES (?, 'Four ventilé', 'four ventile', '6', '1', '100', '1')",
    )
    .bind(OVEN)
    .execute(pool)
    .await
    .expect("the oven");
    harness
}

/// A step that uses an appliance and its name at once, an appliance without its time, a time
/// without an appliance, an appliance no row has and an identifier spelled otherwise than the
/// application writes it are each refused by the table; a step of the oven, and one of a name
/// without an appliance, are kept.
#[tokio::test]
async fn the_table_refuses_an_appliance_with_a_name_without_its_time_or_that_no_appliance_is() {
    let harness = with_a_tart_and_an_oven().await;
    let pool = harness.database.pool();
    let upper = OVEN.to_uppercase();
    let refused: [(&str, StepRow<'_>); 5] = [
        (
            "an appliance and a name",
            (1, Some("Four ventilé"), Some(OVEN), Some(25)),
        ),
        ("an appliance without its time", (1, None, Some(OVEN), None)),
        ("a time without an appliance", (1, None, None, Some(25))),
        (
            "an appliance no row has",
            (1, None, Some(NOWHERE), Some(25)),
        ),
        (
            "an identifier in capitals",
            (1, None, Some(&upper), Some(25)),
        ),
    ];

    for (said, row) in refused {
        let inserted = insert_step(pool, row).await;
        assert!(inserted.is_err(), "{said}: {inserted:?}");
    }
    insert_step(pool, (1, None, Some(OVEN), Some(25)))
        .await
        .expect("a step of the oven");
    insert_step(pool, (2, Some("Four à sole"), None, Some(40)))
        .await
        .expect("a step of a name without an appliance");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM recipe_step")
        .fetch_one(pool)
        .await
        .expect("the count");
    assert_eq!(count, 2);
}

/// CPT-16.8: an appliance a step uses is not removed, said as a value, and is kept; once the step
/// no longer uses it, it is removed.
#[tokio::test]
async fn an_appliance_a_step_uses_is_kept_and_said_so_and_removed_once_none_does() {
    let harness = with_a_tart_and_an_oven().await;
    let pool = harness.database.pool();
    insert_step(pool, (1, None, Some(OVEN), Some(25)))
        .await
        .expect("a step of the oven");
    let oven = ApplianceId::from(Uuid::parse_str(OVEN).expect("an identifier"));
    let remove = async || {
        let work = async |stores: &mut SqliteStores, entries: &mut Entries| {
            let removal = stores.remove_appliance(oven).await?;
            // A unit keeps no write without an entry.
            entries.record(ObjectChange {
                object_kind: "appliance".to_string(),
                object_id: OVEN.to_string(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed("example", json!(0), json!(1))],
            });
            Ok(Outcome::Commit(removal))
        };
        harness
            .unit
            .run(&Actor::Person, work)
            .await
            .expect("the unit")
    };

    assert_eq!(remove().await, ApplianceRemoval::UsedByAStep);
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM appliance")
        .fetch_one(pool)
        .await
        .expect("the count");
    assert_eq!(kept, 1);

    sqlx::query(
        "UPDATE recipe_step SET appliance_id = NULL, appliance = 'Four', appliance_time = 25",
    )
    .execute(pool)
    .await
    .expect("the step without the oven");
    assert_eq!(remove().await, ApplianceRemoval::Removed);
}

/// CPT-11.5 AC5: a database at the migrations of M1 and of the appliances (up to 0024), whose steps
/// name their appliances, one of them as an appliance of the venue is named, is migrated: every
/// step keeps its name without an appliance and its time, read so through the stores, none is
/// linked by the migration, and no foreign key is broken.
#[tokio::test]
async fn ac5_a_database_of_m1_whose_steps_name_their_appliances_keeps_every_name_without_an_appliance_once_migrated()
 {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")
        .expect("the options")
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("a database in memory");
    let before_the_step_appliance = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 24)
            .cloned()
            .collect(),
    );
    before_the_step_appliance
        .run(&pool)
        .await
        .expect("the migrations up to 0024");
    sqlx::query(
        "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
         yield_unit, yield_noun, icon) VALUES (?, 'Tarte exemple', 'tarte exemple', '8', '1', \
         'piece', 'parts', 'tarte')",
    )
    .bind(TART)
    .execute(&pool)
    .await
    .expect("the tart");
    sqlx::query(
        "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
         utilisation_numerator, utilisation_denominator) \
         VALUES (?, 'Four ventilé', 'four ventile', '6', '1', '100', '1')",
    )
    .bind(OVEN)
    .execute(&pool)
    .await
    .expect("the oven");
    for (position, name, time) in [(1, "Four ventilé", 25), (2, "four à sole", 40)] {
        sqlx::query(
            "INSERT INTO recipe_step (id, recipe_id, position, text, appliance, appliance_time) \
             VALUES (?, ?, ?, 'Cuire.', ?, ?)",
        )
        .bind(format!("00000000-0000-4000-8000-0000000005b{position:x}"))
        .bind(TART)
        .bind(position)
        .bind(name)
        .bind(time)
        .execute(&pool)
        .await
        .expect("a step of M1");
    }

    MIGRATIONS.run(&pool).await.expect("the migrations");

    let kept: Vec<(String, Option<String>, Option<i64>)> = sqlx::query_as(
        "SELECT appliance, appliance_id, appliance_time FROM recipe_step ORDER BY position",
    )
    .fetch_all(&pool)
    .await
    .expect("the steps");
    assert_eq!(
        kept,
        [
            ("Four ventilé".to_string(), None, Some(25)),
            ("four à sole".to_string(), None, Some(40)),
        ]
    );
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-03-02T08:30:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = SqliteWriteUnit::new(pool.clone(), recorder);
    let tart: RecipeId = Uuid::parse_str(TART).expect("an identifier").into();
    let read = unit
        .find_recipe(tart)
        .await
        .expect("the read")
        .expect("the tart");
    let held: Vec<String> = read
        .steps()
        .iter()
        .filter_map(|step| match step.appliance().map(|used| &used.appliance) {
            Some(ApplianceOfAStep::NameWithoutAnAppliance(name)) => Some(name.value().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(held, ["Four ventilé", "four à sole"]);
    let broken: Vec<(String,)> = sqlx::query_as("SELECT \"table\" FROM pragma_foreign_key_check")
        .fetch_all(&pool)
        .await
        .expect("the foreign keys checked");
    assert_eq!(broken, []);
}
