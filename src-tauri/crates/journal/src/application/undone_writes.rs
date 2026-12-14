//! Which writes of the journal are undone, and by which write (CPT-16.9): what Activité marks
//! "Annulé" and offers to bring back ("Rétablir le changement"). A write is undone by the write
//! that undoes it while that undo is in effect: an undo undone in its turn brings the write back,
//! and the undo of that undo undoes it again. A write is undone at most once at a time, since an
//! undo in effect leaves it nothing to undo (`WriteToUndo::undoable`), so its undos make one chain.

use super::journal_reading::{ChangeJournalReading, UndoOfAWrite};
use crate::domain::write::WriteId;

/// The undos of some writes and of their undos, at any depth, as the journal holds them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoneWrites {
    undos: Vec<UndoOfAWrite>,
}

impl UndoneWrites {
    /// Of the undos read.
    pub fn of(undos: Vec<UndoOfAWrite>) -> Self {
        Self { undos }
    }

    /// The write that undid this one, when that undo is in effect: none for a write that stands.
    pub fn undone_by(&self, write: WriteId) -> Option<WriteId> {
        self.undos
            .iter()
            .filter(|pair| pair.undone == write)
            .map(|pair| pair.undo)
            .find(|undo| self.in_effect(*undo, self.undos.len()))
    }

    /// Whether the write stands: no undo of it in effect. `depth` bounds the walk by the number of
    /// undos read, which a chain of undos never exceeds.
    fn in_effect(&self, write: WriteId, depth: usize) -> bool {
        depth == 0
            || !self
                .undos
                .iter()
                .filter(|pair| pair.undone == write)
                .any(|pair| self.in_effect(pair.undo, depth - 1))
    }
}

/// The undos of these writes, and of their undos, read in one read; nothing is read for no write.
pub async fn read_undone_writes<J: ChangeJournalReading>(
    journal: &J,
    writes: &[WriteId],
) -> Result<UndoneWrites, J::Error> {
    if writes.is_empty() {
        return Ok(UndoneWrites::default());
    }
    Ok(UndoneWrites::of(journal.undos_of(writes).await?))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn write(number: u128) -> WriteId {
        WriteId::new(Uuid::from_u128(number))
    }

    fn undo(undo: u128, undone: u128) -> UndoOfAWrite {
        UndoOfAWrite {
            undo: write(undo),
            undone: write(undone),
        }
    }

    #[test]
    fn a_write_is_undone_while_its_undo_stands_and_again_once_that_undo_is_undone_in_turn() {
        let once = UndoneWrites::of(vec![undo(2, 1)]);
        let brought_back = UndoneWrites::of(vec![undo(2, 1), undo(3, 2)]);
        let again = UndoneWrites::of(vec![undo(2, 1), undo(3, 2), undo(4, 3)]);

        assert_eq!(
            [
                once.undone_by(write(1)),
                once.undone_by(write(2)),
                brought_back.undone_by(write(1)),
                brought_back.undone_by(write(2)),
                again.undone_by(write(1)),
                again.undone_by(write(3)),
            ],
            [
                Some(write(2)),
                None,
                None,
                Some(write(3)),
                Some(write(2)),
                Some(write(4)),
            ]
        );
    }
}
