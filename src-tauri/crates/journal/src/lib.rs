//! The change journal: who changed what and when, one entry per change of one object, with its
//! actor, its station and the fields with their values before and after; how a context tells the
//! changes of one kind of object (`Journaled`); the write unit, the port through which a use case
//! writes a change with its entries, all or nothing, each entry with its write and the write it
//! undoes; the write of an entry; what the undo of a deletion and of a write reads of it; and
//! its reading, the changes listed latest first, one per write, with the names their objects had
//! then, and the actors with the number of their writes.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::deletion_reading::{DeletionReading, LatestWriteReading};
pub use application::journal_reading::{
    ActorWithItsWrites, ChangeJournalReading, EntriesAsked, EntryNamingValues, NamingField,
    OwnedEntry, UndoOfAWrite, ValueAsked, WritesAsked,
};
pub use application::list_changes::{
    CHANGES_PER_PAGE, ChangesPage, ListChangesPorts, ListChangesRequest, ListedChange, ListedEntry,
    list_actors, list_changes, read_listed_write, read_listed_writes,
};
pub use application::undone_writes::{UndoneWrites, read_undone_writes};
pub use application::write_reading::WriteReading;
pub use application::write_to_undo_reading::{WriteToUndoReading, unless_it_wrote_nothing};
pub use application::write_unit::{ChangeRecorder, Entries, Outcome, WriteFailure, WriteUnit};
pub use domain::actor::{Actor, ActorKind};
pub use domain::actor_key::{ActorKey, ActorKeyOutcome};
pub use domain::change_entry::{
    ASKED_OBJECT_KIND, ChangeAction, ChangeEntry, EntryOutcome, FieldChange,
    MAXIMUM_ACTOR_NAME_LENGTH, MAXIMUM_FIELD_NAME_LENGTH, MAXIMUM_OBJECT_ID_LENGTH,
    MAXIMUM_OBJECT_KIND_LENGTH, MAXIMUM_VALUE_DEPTH, ObjectChange, RecordedEntry, Source,
};
pub use domain::journaled::{Journaled, journaled_quantity, journaled_ratio};
pub use domain::object_naming::{
    KindNaming, ObjectName, ObjectNaming, ObjectNamings, Reference, ToldReference,
};
pub use domain::station::StationId;
pub use domain::undo::{
    LaterChange, UndoOutcome, UnitOfADeletion, ValuesBefore, nothing_to_undo, undo_refused,
};
pub use domain::write::{JournalWrite, WriteId};
pub use domain::write_to_undo::{OwnedBy, WriteToUndo};
