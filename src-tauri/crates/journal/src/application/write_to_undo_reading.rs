use std::future::Future;

use crate::domain::write::WriteId;
use crate::domain::write_to_undo::{OwnedBy, WriteToUndo};

/// What the undo of a write reads of the change journal, inside its write unit, so that no write
/// changes one of its objects until the unit ends: implemented by the stores of a unit.
pub trait WriteToUndoReading {
    type Error;

    /// The write of this identifier, its entries read as `JournalWrite::of_the_entry` reads them,
    /// with each write recorded after it that holds an entry about one of its objects
    /// (`WriteToUndo::concerns`, the fields `owned` naming an object it created), read whole as
    /// `JournalWrite::of_the_entry` reads it; nothing when the journal holds no write of this
    /// identifier. A write recorded before writes were kept is named by its first entry.
    fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> impl Future<Output = Result<Option<WriteToUndo>, Self::Error>>;
}
