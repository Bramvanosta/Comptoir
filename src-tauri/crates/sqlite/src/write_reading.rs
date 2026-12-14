//! The write of an entry on SQLite (CPT-16.6): the entries that hold its identifier, read on the
//! index of the entries by write (migration 0030), or, for an entry written before writes were
//! kept, the entries of its time, its station and its actor that hold none, which the domain
//! narrows to those whose recording numbers follow each other around it.

use comptoir_journal::{JournalWrite, RecordedEntry, WriteId, WriteReading};
use sqlx::SqliteConnection;
use uuid::Uuid;

use crate::SqliteReadUnit;
use crate::journal_reading::{EntryRow, recorded_of};
use crate::rows::corrupted;

/// The entry of an identifier.
const ENTRY_OF_THE_ID: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry WHERE id = ?"
);

/// The entries of a write, in the order of their recording.
const OF_THE_WRITE: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE write_id = ? ORDER BY recording_number"
);

/// The entries of the writes of identifiers given as a JSON array, in the order of their recording.
const OF_THE_WRITES: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE write_id IN (SELECT value FROM json_each(?)) ORDER BY recording_number"
);

/// The entries written before writes were kept of a time, a station and an actor, in the order of
/// their recording: those of the unit that recorded one of them, and of another unit only when a
/// clock gave both one time.
const OF_THE_SAME_TIME: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE write_id IS NULL AND happened_at = ? AND station_id = ? AND actor_kind = ? ",
    "AND actor_name IS ? ORDER BY recording_number"
);

/// The write of the entry a row keeps, read on `connection`: inside a write unit, or in a read
/// transaction, so that both statements read the journal at one time.
pub(crate) async fn write_of_the_row(
    connection: &mut SqliteConnection,
    row: EntryRow,
) -> Result<JournalWrite, sqlx::Error> {
    let number = row.0;
    let id = row.1.clone();
    let rows: Vec<EntryRow> = match &row.11 {
        Some(write) => {
            sqlx::query_as(OF_THE_WRITE)
                .bind(write)
                .fetch_all(&mut *connection)
                .await?
        }
        None => {
            sqlx::query_as(OF_THE_SAME_TIME)
                .bind(&row.2)
                .bind(&row.3)
                .bind(&row.4)
                .bind(&row.5)
                .fetch_all(&mut *connection)
                .await?
        }
    };
    let journal = rows
        .into_iter()
        .map(recorded_of)
        .collect::<Result<Vec<RecordedEntry>, _>>()?;
    JournalWrite::of_the_entry(number, &journal)
        .ok_or_else(|| corrupted("entry of the change journal", &id, "it is not in its write"))
}

impl WriteReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn write_of_the_entry(&self, entry: Uuid) -> Result<Option<JournalWrite>, sqlx::Error> {
        self.read(async |stores| {
            let row: Option<EntryRow> = sqlx::query_as(ENTRY_OF_THE_ID)
                .bind(entry.hyphenated().to_string())
                .fetch_optional(stores.connection())
                .await?;
            match row {
                Some(row) => write_of_the_row(stores.connection(), row).await.map(Some),
                None => Ok(None),
            }
        })
        .await
    }

    async fn writes_of_the_ids(
        &self,
        writes: &[WriteId],
    ) -> Result<Vec<JournalWrite>, sqlx::Error> {
        if writes.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<String> = writes.iter().map(ToString::to_string).collect();
        let ids = serde_json::to_string(&ids).expect("identifiers are written as JSON");
        self.read(async |stores| {
            let rows: Vec<EntryRow> = sqlx::query_as(OF_THE_WRITES)
                .bind(ids)
                .fetch_all(stores.connection())
                .await?;
            let journal = rows
                .into_iter()
                .map(recorded_of)
                .collect::<Result<Vec<RecordedEntry>, _>>()?;
            Ok(JournalWrite::of_the_ids(&journal))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::OF_THE_WRITES;
    use crate::Database;

    /// The writes of identifiers are read on the index of the entries by write, never by a scan of
    /// the journal: the plan of the statement the reading ships.
    #[tokio::test]
    async fn the_writes_of_identifiers_are_read_on_the_index_of_the_entries_by_write() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {OF_THE_WRITES}"
        )))
        .bind("[]")
        .fetch_all(database.pool())
        .await
        .expect("the plan");
        let details: Vec<&str> = plan
            .iter()
            .map(|(_, _, _, detail)| detail.as_str())
            .collect();

        assert!(
            details
                .iter()
                .any(|detail| detail.contains("change_entry_by_write")),
            "{details:?}"
        );
        assert!(
            !details
                .iter()
                .any(|detail| *detail == "SCAN change_entry"
                    || detail.starts_with("SCAN change_entry ")),
            "{details:?}"
        );
        database.close().await;
    }
}
