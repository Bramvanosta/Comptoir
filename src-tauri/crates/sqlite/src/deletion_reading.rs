//! What the undo of a deletion reads of the change journal on SQLite, inside its write unit: the
//! entries of the write that deleted an object, while that deletion is the latest entry of it.

use comptoir_journal::{
    ChangeAction, DeletionReading, JournalWrite, LatestWriteReading, UnitOfADeletion,
};

use crate::journal_reading::EntryRow;
use crate::write_reading::write_of_the_row;
use crate::write_unit::SqliteStores;

/// The latest entry of an object, read on the index of the entries by object.
const LATEST_OF_THE_OBJECT: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE object_kind = ? AND object_id = ? ORDER BY recording_number DESC LIMIT 1"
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
        let write = write_of_the_row(self.connection(), latest).await?;
        Ok(Some(UnitOfADeletion::of(write)))
    }
}

impl LatestWriteReading for SqliteStores {
    type Error = sqlx::Error;

    async fn latest_write_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<JournalWrite>, sqlx::Error> {
        let latest: Option<EntryRow> = sqlx::query_as(LATEST_OF_THE_OBJECT)
            .bind(object_kind)
            .bind(object_id)
            .fetch_optional(self.connection())
            .await?;
        match latest {
            Some(latest) => Ok(Some(write_of_the_row(self.connection(), latest).await?)),
            None => Ok(None),
        }
    }
}
