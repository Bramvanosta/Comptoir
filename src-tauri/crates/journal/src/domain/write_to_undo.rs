//! The write a person undoes from Activité (CPT-16.1): its entries, and the entries recorded after
//! it about one of its objects, which tell whether it still undoes. A write undoes until a later
//! write, other than its own undo, changed one of its objects; a write of the system does not undo.

use super::actor::ActorKind;
use super::change_entry::{ChangeEntry, RecordedEntry};
use super::undo::{LaterChange, UndoOutcome, undo_refused};
use super::write::{JournalWrite, WriteId};
use comptoir_kernel::Refusal;

/// A write to undo, read inside the unit that undoes it: its entries, in the order of their
/// recording, and the entries recorded after its last one about one of its objects, by their kind
/// and their identifier, in the order of their recording.
#[derive(Clone, Debug, PartialEq)]
pub struct WriteToUndo {
    write: JournalWrite,
    later: Vec<RecordedEntry>,
}

impl WriteToUndo {
    /// The write, and the entries `later` read after it: those of them recorded after its last
    /// entry and about one of its objects are kept, the others left out, so that an adapter may
    /// read more than it needs.
    pub fn of(write: JournalWrite, later: impl IntoIterator<Item = RecordedEntry>) -> Self {
        let last = write
            .entries()
            .iter()
            .map(|recorded| recorded.recording_number)
            .max()
            .unwrap_or(i64::MAX);
        let later = later
            .into_iter()
            .filter(|recorded| recorded.recording_number > last)
            .filter(|recorded| is_about_one_of(&write, &recorded.entry))
            .collect();
        Self { write, later }
    }

    /// The identifier of the write.
    pub fn id(&self) -> WriteId {
        self.write.id()
    }

    /// The write, its entries in the order of their recording.
    pub fn write(&self) -> &JournalWrite {
        &self.write
    }

    /// The write, when it undoes, or why it does not: a write of the system does not undo
    /// (`not_undoable`); a write a later write changed one of the objects of, other than a write
    /// that undoes it, does not undo until that later write is undone (`changed_since`), the
    /// latest of them named, with the first object of its own entries that the write is about and
    /// its time; a write undone since, and not changed by another write after, has nothing left to
    /// undo (`nothing_to_undo`): bringing it back is the undo of its undo.
    pub fn undoable(self) -> Result<JournalWrite, Refusal<UndoOutcome>> {
        let id = self.write.id();
        if self.write.subject().entry.actor().kind() == ActorKind::System {
            return Err(undo_refused(
                UndoOutcome::NotUndoable,
                format!("the write {id} is a write of the system, which does not undo"),
            ));
        }
        let latest = self
            .later
            .iter()
            .rfind(|recorded| recorded.entry.undoes() != Some(id));
        if let Some(latest) = latest {
            let first = self
                .later
                .iter()
                .find(|recorded| {
                    recorded.entry.undoes() != Some(id)
                        && of_one_write(&recorded.entry, &latest.entry)
                })
                .unwrap_or(latest);
            let later = LaterChange {
                write: first
                    .entry
                    .write()
                    .unwrap_or_else(|| WriteId::new(first.entry.id())),
                object_kind: first.entry.object_kind().to_string(),
                object_id: first.entry.object_id().to_string(),
                happened_at: first.entry.happened_at(),
            };
            let message = format!(
                "the {} {} has changed since, at {}: that change is undone first",
                later.object_kind, later.object_id, later.happened_at
            );
            return Err(undo_refused(UndoOutcome::ChangedSince(later), message));
        }
        if !self.later.is_empty() {
            return Err(undo_refused(
                UndoOutcome::NothingToUndo,
                format!("the write {id} is undone already"),
            ));
        }
        Ok(self.write)
    }
}

/// Whether two entries are of one write: both hold its identifier, or, written before writes were
/// kept, both hold none and share a time, a station and an actor. Among the entries about the
/// objects of a write to undo, an older write is told no finer: the first of them names it.
fn of_one_write(one: &ChangeEntry, other: &ChangeEntry) -> bool {
    match (one.write(), other.write()) {
        (Some(write), Some(next)) => write == next,
        (None, None) => {
            one.happened_at() == other.happened_at()
                && one.station() == other.station()
                && one.actor() == other.actor()
        }
        _ => false,
    }
}

/// Whether the entry is about one of the objects of the write.
fn is_about_one_of(write: &JournalWrite, entry: &ChangeEntry) -> bool {
    write.entries().iter().any(|recorded| {
        recorded.entry.object_kind() == entry.object_kind()
            && recorded.entry.object_id() == entry.object_id()
    })
}
