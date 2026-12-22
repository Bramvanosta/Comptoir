use std::future::Future;

use crate::domain::undo::UnitOfADeletion;
use crate::domain::write::JournalWrite;

/// What the undo of a deletion reads of the change journal, inside its write unit, so that the
/// deletion it undoes is the latest entry of its object until the unit ends: implemented by the
/// stores of a unit.
pub trait DeletionReading {
    type Error;

    /// The entries of the unit that deleted the object, when the latest entry of the object is its
    /// deletion; nothing when the journal has no entry of it, or when it came back since (its
    /// latest entry is a creation or a change). The entries of one unit are those recorded one
    /// after the other with its time, its station and its actor: the clock is read once per unit.
    fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> impl Future<Output = Result<Option<UnitOfADeletion>, Self::Error>>;
}

/// What the undo of a removal reads of the change journal, inside its write unit: the latest
/// write of an object, whatever it did, so that a part of the object removed by a change (a change
/// of a scenario, CPT-27.24) is undone while that change is the latest write of it. Implemented by
/// the stores of a unit.
pub trait LatestWriteReading {
    type Error;

    /// The write of the latest entry of the object, with each of its entries; nothing when the
    /// journal has no entry of it.
    fn latest_write_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> impl Future<Output = Result<Option<JournalWrite>, Self::Error>>;
}
