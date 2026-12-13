//! The write a person undoes from Activité (CPT-16.1): its entries, and the writes recorded after
//! it that are about one of its objects, which tell whether it still undoes. A write undoes until
//! a later write still in effect, other than its own undo, changed one of its objects; a write of
//! the system does not undo.

use super::actor::ActorKind;
use super::change_entry::{ChangeAction, ChangeEntry};
use super::undo::{LaterChange, UndoOutcome, undo_refused};
use super::write::{JournalWrite, WriteId};
use comptoir_kernel::Refusal;

/// A field by which an entry of a kind names the object it belongs to, which the deletion of that
/// object deletes with it: a price names its offer by `offerId`, a variant its article by
/// `articleId`. A later entry that names an object the write to undo created is about that object:
/// undoing its creation would delete it too. With `or_changing`, a later entry that names an
/// object whose field of that name the write changed is about it too: a step added to or removed
/// from a recipe whose order of the steps (`stepOrder`) the write changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedBy {
    pub object_kind: &'static str,
    pub field: &'static str,
    pub or_changing: Option<&'static str>,
}

/// A write to undo, read inside the unit that undoes it: its entries, in the order of their
/// recording, and the writes recorded after it about one of its objects, each whole, in the order
/// of their recording, with the first of its entries about one of them.
#[derive(Clone, Debug, PartialEq)]
pub struct WriteToUndo {
    write: JournalWrite,
    later: Vec<(JournalWrite, usize)>,
}

impl WriteToUndo {
    /// Whether `entry`, recorded after the write, is about one of its objects: it is an entry of
    /// one of them, or it names, by a field of `owned`, an object the write created, or one whose
    /// field `or_changing` it changed.
    pub fn concerns(write: &JournalWrite, entry: &ChangeEntry, owned: &[OwnedBy]) -> bool {
        write.entries().iter().any(|recorded| {
            let of_the_write = &recorded.entry;
            let same_object = of_the_write.object_kind() == entry.object_kind()
                && of_the_write.object_id() == entry.object_id();
            same_object || names_as_its_owner(entry, of_the_write, owned)
        })
    }

    /// The identifiers of the objects of the write that a later entry of the kind of `owned` is
    /// about when it names one by its field: those the write created, and those whose field
    /// `or_changing` it changed. What an adapter looks the later entries up by.
    pub fn owners_of<'a>(write: &'a JournalWrite, owned: &OwnedBy) -> Vec<&'a str> {
        let mut owners: Vec<&str> = Vec::new();
        for recorded in write.entries() {
            let id = recorded.entry.object_id();
            if is_an_owner(&recorded.entry, owned) && !owners.contains(&id) {
                owners.push(id);
            }
        }
        owners
    }

    /// The write, and the writes `later` read after it, each whole: those of them recorded after
    /// its last entry with an entry about one of its objects (`concerns`) are kept, each once, in
    /// the order of their recording, the others left out, so that an adapter may read more than
    /// it needs.
    pub fn of(
        write: JournalWrite,
        later: impl IntoIterator<Item = JournalWrite>,
        owned: &[OwnedBy],
    ) -> Self {
        let last = last_number_of(&write);
        let mut kept: Vec<(JournalWrite, usize)> = Vec::new();
        for after in later {
            if first_number_of(&after) <= last || kept.iter().any(|(w, _)| w.id() == after.id()) {
                continue;
            }
            let about = after
                .entries()
                .iter()
                .position(|recorded| Self::concerns(&write, &recorded.entry, owned));
            if let Some(about) = about {
                kept.push((after, about));
            }
        }
        kept.sort_by_key(|(after, _)| first_number_of(after));
        Self { write, later: kept }
    }

    /// The identifier of the write.
    pub fn id(&self) -> WriteId {
        self.write.id()
    }

    /// The write, its entries in the order of their recording.
    pub fn write(&self) -> &JournalWrite {
        &self.write
    }

    /// The write, when it undoes, or why it does not. A write of the system does not undo
    /// (`not_undoable`). The later writes are read in their order, a write and its undo netting
    /// out: a write undone by a later write no longer counts, nor does that undo while it is in
    /// effect, and an undo of that undo puts the write back, as the undo of the undo. A write with
    /// a later write still in effect does not undo until that one is undone (`changed_since`), the
    /// latest of them named, with the first of its entries about one of the write's objects and its
    /// time. A write undone, its undo in effect, has nothing left to undo (`nothing_to_undo`):
    /// bringing it back is the undo of its undo.
    pub fn undoable(self) -> Result<JournalWrite, Refusal<UndoOutcome>> {
        let id = self.write.id();
        if self.write.subject().entry.actor().kind() == ActorKind::System {
            return Err(undo_refused(
                UndoOutcome::NotUndoable,
                format!("the write {id} is a write of the system, which does not undo"),
            ));
        }
        // The writes whose change stands, the write itself first, and the undos in effect, each
        // with the write it cancels.
        let mut in_effect: Vec<WriteId> = vec![id];
        let mut cancelling: Vec<(WriteId, WriteId)> = Vec::new();
        for (after, _) in &self.later {
            let undoes = after.entries().first().and_then(|r| r.entry.undoes());
            match undoes {
                Some(undone) if in_effect.contains(&undone) => {
                    in_effect.retain(|standing| *standing != undone);
                    cancelling.push((after.id(), undone));
                }
                Some(undone) if cancelling.iter().any(|(undo, _)| *undo == undone) => {
                    cancelling.retain(|(undo, _)| *undo != undone);
                    in_effect.push(after.id());
                }
                _ => in_effect.push(after.id()),
            }
        }
        let latest = self
            .later
            .iter()
            .rev()
            .find(|(after, _)| after.id() != id && in_effect.contains(&after.id()));
        if let Some((after, about)) = latest {
            let entry = &after.entries()[*about].entry;
            let later = LaterChange {
                write: after.id(),
                object_kind: entry.object_kind().to_string(),
                object_id: entry.object_id().to_string(),
                happened_at: entry.happened_at(),
            };
            let message = format!(
                "the {} {} has changed since, at {}: that change is undone first",
                later.object_kind, later.object_id, later.happened_at
            );
            return Err(undo_refused(UndoOutcome::ChangedSince(later), message));
        }
        if !in_effect.contains(&id) {
            return Err(undo_refused(
                UndoOutcome::NothingToUndo,
                format!("the write {id} is undone already"),
            ));
        }
        Ok(self.write)
    }
}

fn first_number_of(write: &JournalWrite) -> i64 {
    let numbers = write.entries().iter().map(|r| r.recording_number);
    numbers.min().unwrap_or(i64::MIN)
}

fn last_number_of(write: &JournalWrite) -> i64 {
    let numbers = write.entries().iter().map(|r| r.recording_number);
    numbers.max().unwrap_or(i64::MAX)
}

/// Whether an entry of the write makes its object an owner for `owned`: it created the object, or
/// changed its field `or_changing`.
fn is_an_owner(of_the_write: &ChangeEntry, owned: &OwnedBy) -> bool {
    match of_the_write.action() {
        ChangeAction::Created => true,
        ChangeAction::Changed => owned.or_changing.is_some_and(|changing| {
            of_the_write
                .fields()
                .iter()
                .any(|field| field.name() == changing)
        }),
        ChangeAction::Deleted => false,
    }
}

/// Whether the entry, of a kind of `owned`, names the object of the entry of the write by its
/// field, before or after, that entry making its object an owner.
fn names_as_its_owner(entry: &ChangeEntry, of_the_write: &ChangeEntry, owned: &[OwnedBy]) -> bool {
    let object_id = of_the_write.object_id();
    owned
        .iter()
        .filter(|owned| owned.object_kind == entry.object_kind())
        .filter(|owned| is_an_owner(of_the_write, owned))
        .any(|owned| {
            entry.fields().iter().any(|field| {
                field.name() == owned.field
                    && [field.before(), field.after()]
                        .into_iter()
                        .flatten()
                        .any(|value| value.as_str() == Some(object_id))
            })
        })
}
