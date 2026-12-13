//! What the undo of a write reads of the change journal on SQLite, inside its write unit
//! (CPT-16.1): the write of an identifier, and the entries recorded after it about each of its
//! objects, read on the index of the entries by object.

use comptoir_journal::{RecordedEntry, WriteId, WriteToUndo, WriteToUndoReading};

use crate::journal_reading::{EntryRow, recorded_of};
use crate::write_reading::write_of_the_row;
use crate::write_unit::SqliteStores;

/// The first entry of a write: one that holds its identifier, on the index of the entries by
/// write, or, written before writes were kept, the entry of that identifier.
const FIRST_OF_THE_WRITE: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE write_id = ?1 OR (write_id IS NULL AND id = ?1) ORDER BY recording_number LIMIT 1"
);

/// The entries of an object recorded after a recording number, in the order of their recording.
const OF_THE_OBJECT_AFTER: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE object_kind = ? AND object_id = ? AND recording_number > ? ORDER BY recording_number"
);

impl WriteToUndoReading for SqliteStores {
    type Error = sqlx::Error;

    async fn write_to_undo(&mut self, write: WriteId) -> Result<Option<WriteToUndo>, sqlx::Error> {
        let first: Option<EntryRow> = sqlx::query_as(FIRST_OF_THE_WRITE)
            .bind(write.to_string())
            .fetch_optional(self.connection())
            .await?;
        let Some(first) = first else {
            return Ok(None);
        };
        let found = write_of_the_row(self.connection(), first).await?;
        if found.id() != write {
            return Ok(None);
        }
        let last = found
            .entries()
            .iter()
            .map(|recorded| recorded.recording_number)
            .max()
            .unwrap_or(i64::MAX);
        let mut objects: Vec<(&str, &str)> = Vec::new();
        for recorded in found.entries() {
            let object = (recorded.entry.object_kind(), recorded.entry.object_id());
            if !objects.contains(&object) {
                objects.push(object);
            }
        }
        let mut later: Vec<RecordedEntry> = Vec::new();
        for (kind, id) in objects {
            let rows: Vec<EntryRow> = sqlx::query_as(OF_THE_OBJECT_AFTER)
                .bind(kind)
                .bind(id)
                .bind(last)
                .fetch_all(self.connection())
                .await?;
            for row in rows {
                later.push(recorded_of(row)?);
            }
        }
        later.sort_by_key(|recorded| recorded.recording_number);
        later.dedup_by_key(|recorded| recorded.recording_number);
        Ok(Some(WriteToUndo::of(found, later)))
    }
}
