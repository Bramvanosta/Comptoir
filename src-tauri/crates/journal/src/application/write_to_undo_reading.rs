use std::future::Future;

use comptoir_kernel::Refusal;

use super::write_unit::{Entries, Outcome};
use crate::domain::undo::{UndoOutcome, undo_refused};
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

/// The end of the work of an undo, refused `nothing_to_undo` when it would commit without having
/// recorded an entry: a later write that took away what it would write back leaves it nothing to
/// write, and an undo that writes nothing does not say it undid. A refusal, or an undo of the
/// unit, is given as it is; `refused` turns the refusal of the undo into the outcome of the use
/// case.
pub fn unless_it_wrote_nothing<T, O>(
    entries: &Entries,
    done: Outcome<Result<T, Refusal<O>>>,
    refused: impl FnOnce(Refusal<UndoOutcome>) -> Refusal<O>,
) -> Outcome<Result<T, Refusal<O>>> {
    match done {
        Outcome::Commit(Ok(_)) if entries.is_empty() => Outcome::Undo(Err(refused(undo_refused(
            UndoOutcome::NothingToUndo,
            "the undo writes nothing: what the write did is gone or as it was already",
        )))),
        done => done,
    }
}
