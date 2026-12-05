//! The venue on SQLite (CPT-12.5 AC1 to AC3): the contract suite of the venue
//! (`comptoir_profitability::testing::contract::venue`), each case on a database of its own, then
//! what holds on SQLite alone: the rows the table refuses, and a row the domain refuses, whose
//! read fails naming the venue and none of its values.

use std::sync::Arc;

use comptoir_journal::{ChangeRecorder, RecordedEntry};
use comptoir_profitability::VenueReading;
use comptoir_profitability::testing::contract::{VenueHarness, recorder};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};

pub struct Sqlite {
    unit: Arc<SqliteWriteUnit>,
    database: TestDatabase,
}

impl VenueHarness for Sqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        let database = TestDatabase::new().await;
        let unit = Arc::new(SqliteWriteUnit::new(database.pool().clone(), recorder));
        Self { unit, database }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        sqlx::Error::Protocol("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

mod contract {
    use super::Sqlite;

    comptoir_profitability::venue_contract!(Sqlite, #[tokio::test] async);
}

const AN_ID: &str = "00000000-0000-4000-8000-000000000e01";

async fn inserted(
    harness: &Sqlite,
    row: (&str, Option<&str>, &str, i64),
) -> Result<(), sqlx::Error> {
    let (id, name, time_zone, subject_to_vat) = row;
    sqlx::query(
        "INSERT INTO venue (only_row, id, name, time_zone, subject_to_vat) VALUES (1, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(time_zone)
    .bind(subject_to_vat)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

fn refused_by(result: Result<(), sqlx::Error>, constraint: &str) {
    match result {
        Ok(()) => panic!("{constraint} let the row through"),
        Err(e) => {
            let message = e
                .as_database_error()
                .map(|e| e.message().to_string())
                .unwrap_or_else(|| panic!("{constraint}: {e}"));
            assert!(message.contains(constraint), "{constraint}: {message}");
        }
    }
}

#[tokio::test]
async fn the_table_refuses_an_identifier_that_is_no_uuid_an_empty_name_or_zone_and_a_vat_that_is_no_boolean()
 {
    let harness = Sqlite::new(recorder()).await;

    refused_by(
        inserted(&harness, ("0E01", None, "Europe/Paris", 1)).await,
        "venue_id_a_uuid",
    );
    refused_by(
        inserted(&harness, (AN_ID, Some(""), "Europe/Paris", 1)).await,
        "venue_name_not_empty",
    );
    refused_by(
        inserted(&harness, (AN_ID, None, "", 1)).await,
        "venue_time_zone_not_empty",
    );
    refused_by(
        inserted(&harness, (AN_ID, None, "Europe/Paris", 2)).await,
        "venue_subject_to_vat_a_boolean",
    );
    inserted(&harness, (AN_ID, None, "Europe/Paris", 1))
        .await
        .expect("the venue");
    refused_by(
        inserted(&harness, (AN_ID, None, "Europe/Paris", 1)).await,
        "venue.only_row",
    );
}

#[tokio::test]
async fn a_venue_kept_in_a_zone_the_tz_database_does_not_know_fails_its_read_naming_the_venue_alone()
 {
    let harness = Sqlite::new(recorder()).await;
    inserted(
        &harness,
        (AN_ID, Some("Salon de thé exemple"), "Europe/Pariss", 1),
    )
    .await
    .expect("a row the table takes");

    let read = harness.unit.find_venue().await;

    let message = read.expect_err("a corrupted row").to_string();
    assert!(message.contains(&format!("the venue {AN_ID}")), "{message}");
    assert!(!message.contains("Pariss"), "{message}");
    assert!(!message.contains("Salon"), "{message}");
}
