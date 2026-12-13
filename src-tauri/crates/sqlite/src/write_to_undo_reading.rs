//! What the undo of a write reads of the change journal on SQLite, inside its write unit
//! (CPT-16.1): the write of an identifier, and the writes recorded after it about its objects,
//! found by the entries of each of its objects, on the index of the entries by object, and by the
//! entries that name an object it created as their owner, each read whole.

use comptoir_journal::{
    ChangeAction, JournalWrite, OwnedBy, WriteId, WriteToUndo, WriteToUndoReading,
};

use crate::journal_reading::EntryRow;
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

/// The entries of a kind recorded after a recording number whose field of a name holds an
/// identifier, before or after: those that name an object as their owner.
const NAMING_THE_OWNER_AFTER: &str = concat!(
    "SELECT e.recording_number, e.id, e.happened_at, e.station_id, e.actor_kind, e.actor_name, ",
    "e.object_kind, e.object_id, e.action, e.fields, e.source, e.write_id, e.undoes_write_id ",
    "FROM change_entry e, json_each(e.fields) f ",
    "WHERE e.object_kind = ?1 AND e.recording_number > ?2 ",
    "AND json_extract(f.value, '$.name') = ?3 ",
    "AND (json_extract(f.value, '$.before') = ?4 OR json_extract(f.value, '$.after') = ?4) ",
    "ORDER BY e.recording_number"
);

impl WriteToUndoReading for SqliteStores {
    type Error = sqlx::Error;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, sqlx::Error> {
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
        let mut objects: Vec<(String, String)> = Vec::new();
        let mut created: Vec<String> = Vec::new();
        for recorded in found.entries() {
            let entry = &recorded.entry;
            let object = (
                entry.object_kind().to_string(),
                entry.object_id().to_string(),
            );
            if !objects.contains(&object) {
                objects.push(object);
            }
            if entry.action() == ChangeAction::Created {
                created.push(entry.object_id().to_string());
            }
        }
        let mut rows: Vec<EntryRow> = Vec::new();
        for (kind, id) in &objects {
            let of_the_object: Vec<EntryRow> = sqlx::query_as(OF_THE_OBJECT_AFTER)
                .bind(kind)
                .bind(id)
                .bind(last)
                .fetch_all(self.connection())
                .await?;
            rows.extend(of_the_object);
        }
        for owner in owned {
            for id in &created {
                let naming: Vec<EntryRow> = sqlx::query_as(NAMING_THE_OWNER_AFTER)
                    .bind(owner.object_kind)
                    .bind(last)
                    .bind(owner.field)
                    .bind(id)
                    .fetch_all(self.connection())
                    .await?;
                rows.extend(naming);
            }
        }
        rows.sort_by_key(|row| row.0);
        rows.dedup_by_key(|row| row.0);
        let mut later: Vec<JournalWrite> = Vec::new();
        for row in rows {
            let number = row.0;
            let read_already = later
                .iter()
                .any(|kept| kept.entries().iter().any(|r| r.recording_number == number));
            if !read_already {
                later.push(write_of_the_row(self.connection(), row).await?);
            }
        }
        Ok(Some(WriteToUndo::of(found, later, owned)))
    }
}
