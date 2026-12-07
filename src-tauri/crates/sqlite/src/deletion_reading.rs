//! What the undo of a deletion reads of the change journal on SQLite, inside its write unit: the
//! entries of the unit that deleted an object, while that deletion is the latest entry of it.

use comptoir_journal::{ChangeAction, DeletionReading, UnitOfADeletion};

use crate::journal_reading::{EntryRow, recorded_of};
use crate::rows::corrupted;
use crate::write_unit::SqliteStores;

/// The latest entry of an object, read on the index of the entries by object.
const LATEST_OF_THE_OBJECT: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source FROM change_entry ",
    "WHERE object_kind = ? AND object_id = ? ORDER BY recording_number DESC LIMIT 1"
);

/// The entries of a time, a station and an actor, in the order of their recording: those of the
/// unit that recorded one of them, and of another unit only when a clock gave both one time.
const OF_THE_SAME_UNIT: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source FROM change_entry ",
    "WHERE happened_at = ? AND station_id = ? AND actor_kind = ? AND actor_name IS ? ",
    "ORDER BY recording_number"
);

impl DeletionReading for SqliteStores {
    type Error = sqlx::Error;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, sqlx::Error> {
        let latest: Option<EntryRow> = sqlx::query_as(LATEST_OF_THE_OBJECT)
            .bind(object_kind)
            .bind(object_id)
            .fetch_optional(self.connection())
            .await?;
        let Some(latest) = latest else {
            return Ok(None);
        };
        if latest.8 != ChangeAction::Deleted.as_str() {
            return Ok(None);
        }
        let number = latest.0;
        let rows: Vec<EntryRow> = sqlx::query_as(OF_THE_SAME_UNIT)
            .bind(&latest.2)
            .bind(&latest.3)
            .bind(&latest.4)
            .bind(&latest.5)
            .fetch_all(self.connection())
            .await?;
        // A unit inserts its entries one after the other under the lock of writing: its entries are
        // those whose numbers follow each other around the deletion.
        let Some(at) = rows.iter().position(|row| row.0 == number) else {
            let why = "it is not among the entries of its time";
            return Err(corrupted("entry of the change journal", &latest.1, why));
        };
        let first = (0..at)
            .rev()
            .take_while(|&index| rows[index].0 == rows[index + 1].0 - 1)
            .last()
            .unwrap_or(at);
        let last = (at + 1..rows.len())
            .take_while(|&index| rows[index].0 == rows[index - 1].0 + 1)
            .last()
            .unwrap_or(at);
        let entries = rows
            .into_iter()
            .skip(first)
            .take(last - first + 1)
            .map(|row| recorded_of(row).map(|recorded| recorded.entry))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(UnitOfADeletion::of(entries)))
    }
}
