//! The ledger of the readings by AI on SQLite: the table `ai_reading`, one row for each reading,
//! written alone, without an entry of the change journal, since no person edits a reading.

use chrono::{DateTime, SecondsFormat, Utc};
use comptoir_assistant::{AiReading, ReadingLedger};
use sqlx::SqlitePool;

use crate::Database;
use crate::rows::{corrupted, id_of};

/// The object a failure of a row names.
const READING: &str = "reading by AI";

/// The ledger of the readings of a database.
#[derive(Debug, Clone)]
pub struct SqliteReadingLedger {
    pool: SqlitePool,
}

impl SqliteReadingLedger {
    /// The ledger of the readings of `database`.
    pub fn on(database: &Database) -> Self {
        Self {
            pool: database.pool().clone(),
        }
    }
}

/// A time as the table keeps it: RFC 3339 in UTC with nine digits, so that the texts sort as the
/// times.
fn written(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

/// A whole number the table keeps, refused above the largest one SQLite holds.
fn whole(number: u64, column: &str) -> Result<i64, sqlx::Error> {
    i64::try_from(number).map_err(|_| {
        sqlx::Error::Encode(format!("the {column} of a reading by AI is too large").into())
    })
}

type ReadingRow = (String, String, String, i64, i64, i64);

fn reading_of(row: ReadingRow) -> Result<AiReading, sqlx::Error> {
    let (id, read_at, model, input_tokens, output_tokens, cost) = row;
    let at = DateTime::parse_from_rfc3339(&read_at)
        .map_err(|_| corrupted(READING, &id, "its time is not in RFC 3339"))?
        .to_utc();
    let whole = |number: i64| {
        u64::try_from(number).map_err(|_| corrupted(READING, &id, "a number is below zero"))
    };
    Ok(AiReading {
        id: id_of(READING, &id)?,
        at,
        model,
        input_tokens: whole(input_tokens)?,
        output_tokens: whole(output_tokens)?,
        cost: whole(cost)?,
    })
}

impl ReadingLedger for SqliteReadingLedger {
    type Error = sqlx::Error;

    async fn keep_reading(&self, reading: &AiReading) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO ai_reading (id, read_at, model, input_tokens, output_tokens, \
             cost_in_millionths_of_a_dollar) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(reading.id.hyphenated())
        .bind(written(reading.at))
        .bind(&reading.model)
        .bind(whole(reading.input_tokens, "input tokens")?)
        .bind(whole(reading.output_tokens, "output tokens")?)
        .bind(whole(reading.cost, "cost")?)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn readings_since(&self, since: DateTime<Utc>) -> Result<Vec<AiReading>, sqlx::Error> {
        sqlx::query_as::<_, ReadingRow>(
            "SELECT id, read_at, model, input_tokens, output_tokens, \
             cost_in_millionths_of_a_dollar FROM ai_reading WHERE read_at >= ? \
             ORDER BY read_at, id",
        )
        .bind(written(since))
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(reading_of)
        .collect()
    }

    async fn find_reading(&self, id: uuid::Uuid) -> Result<Option<AiReading>, sqlx::Error> {
        sqlx::query_as::<_, ReadingRow>(
            "SELECT id, read_at, model, input_tokens, output_tokens, \
             cost_in_millionths_of_a_dollar FROM ai_reading WHERE id = ?",
        )
        .bind(id.hyphenated())
        .fetch_optional(&self.pool)
        .await?
        .map(reading_of)
        .transpose()
    }
}
