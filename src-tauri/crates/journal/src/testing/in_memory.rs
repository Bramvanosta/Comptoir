use std::fmt;
use std::pin::pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};

use serde_json::Value;

use crate::application::deletion_reading::{DeletionReading, LatestWriteReading};
use crate::application::journal_reading::{
    ActorWithItsWrites, ChangeJournalReading, EntriesAsked, EntryNamingValues, NamingField,
    OwnedEntry, UndoOfAWrite, ValueAsked, WritesAsked,
};
use crate::application::write_reading::WriteReading;
use crate::application::write_to_undo_reading::WriteToUndoReading;
use crate::application::write_unit::{ChangeRecorder, Entries, Outcome, WriteFailure, WriteUnit};
use crate::domain::actor::Actor;
use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::{ChangeAction, ChangeEntry, RecordedEntry};
use crate::domain::undo::UnitOfADeletion;
use crate::domain::write::{JournalWrite, WriteId};
use crate::domain::write_to_undo::{OwnedBy, WriteToUndo};

/// Why a store in memory, or the in-memory write unit, failed.
#[derive(Debug, PartialEq, Eq)]
pub struct InMemoryFailure(pub String);

impl fmt::Display for InMemoryFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InMemoryFailure {}

/// The result of a future of the in-memory unit and of stores in memory, which is ready at once:
/// they wait on nothing. A test runs a use case on them without an async runtime.
pub fn at_once<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a future in memory waited"),
    }
}

/// The journal of an in-memory write unit: the entries its units recorded, in the order of their
/// recording, shared by its clones. Stores in memory that read the journal inside a unit, as the
/// undo of a deletion and of a write do, hold a clone of the unit's (`InMemoryWriteUnit::on`): it
/// is no content of theirs, so any two are equal, and a unit compares its stores without it.
#[derive(Clone, Default)]
pub struct InMemoryJournal(Arc<Mutex<Vec<RecordedEntry>>>);

impl fmt::Debug for InMemoryJournal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InMemoryJournal")
    }
}

impl PartialEq for InMemoryJournal {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for InMemoryJournal {}

impl InMemoryJournal {
    fn lock(&self) -> MutexGuard<'_, Vec<RecordedEntry>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The entries recorded, in the order of their recording.
    pub fn recorded(&self) -> Vec<RecordedEntry> {
        self.lock().clone()
    }
}

// Read inside a unit, which holds the lock of the stores: no unit records an entry meanwhile.
impl DeletionReading for InMemoryJournal {
    type Error = InMemoryFailure;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, InMemoryFailure> {
        let recorded = self.lock();
        let latest = recorded.iter().rev().find(|recorded| {
            recorded.entry.object_kind() == object_kind && recorded.entry.object_id() == object_id
        });
        Ok(latest
            .filter(|latest| latest.entry.action() == ChangeAction::Deleted)
            .and_then(|latest| JournalWrite::of_the_entry(latest.recording_number, &recorded))
            .map(UnitOfADeletion::of))
    }
}

// Read inside a unit, which holds the lock of the stores: no unit records an entry meanwhile.
impl LatestWriteReading for InMemoryJournal {
    type Error = InMemoryFailure;

    async fn latest_write_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<JournalWrite>, InMemoryFailure> {
        let recorded = self.lock();
        let latest = recorded.iter().rev().find(|recorded| {
            recorded.entry.object_kind() == object_kind && recorded.entry.object_id() == object_id
        });
        Ok(
            latest
                .and_then(|latest| JournalWrite::of_the_entry(latest.recording_number, &recorded)),
        )
    }
}

// Read inside a unit, as the SQLite adapter reads it.
impl WriteToUndoReading for InMemoryJournal {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        let recorded = self.lock();
        let named = recorded.iter().find(|recorded| {
            recorded.entry.write() == Some(write)
                || (recorded.entry.write().is_none() && recorded.entry.id() == write.uuid())
        });
        let Some(found) = named
            .and_then(|named| JournalWrite::of_the_entry(named.recording_number, &recorded))
            .filter(|found| found.id() == write)
        else {
            return Ok(None);
        };
        let last = found
            .entries()
            .iter()
            .map(|recorded| recorded.recording_number)
            .max()
            .unwrap_or(i64::MAX);
        let later: Vec<JournalWrite> = recorded
            .iter()
            .filter(|after| after.recording_number > last)
            .filter(|after| WriteToUndo::concerns(&found, &after.entry, owned))
            .filter_map(|after| JournalWrite::of_the_entry(after.recording_number, &recorded))
            .collect();
        Ok(Some(WriteToUndo::of(found, later, owned)))
    }
}

struct Kept<S> {
    stores: S,
}

/// The write unit in memory: the stores `S` of a context and the journal behind one lock, held
/// for the whole unit, so that units run one after the other. The work writes into a copy of the
/// stores, kept with its entries only when the unit commits, as a transaction is; the copy is
/// compared with the stores to tell a work that wrote without recording an entry. A clone shares
/// the same stores and journal. Its future waits on nothing the stores do not wait on, and holds
/// the lock: it is for tests, not sent to another thread.
pub struct InMemoryWriteUnit<S> {
    recorder: ChangeRecorder,
    kept: Arc<Mutex<Kept<S>>>,
    journal: InMemoryJournal,
    without_invoices: Option<fn(&S) -> S>,
}

impl<S> Clone for InMemoryWriteUnit<S> {
    fn clone(&self) -> Self {
        Self {
            recorder: self.recorder.clone(),
            kept: Arc::clone(&self.kept),
            journal: self.journal.clone(),
            without_invoices: self.without_invoices,
        }
    }
}

impl<S: Clone> InMemoryWriteUnit<S> {
    pub fn new(stores: S, recorder: ChangeRecorder) -> Self {
        Self::on(InMemoryJournal::default(), stores, recorder)
    }

    /// The unit that records into `journal`, which the stores may hold a clone of to read it
    /// inside a unit.
    pub fn on(journal: InMemoryJournal, stores: S, recorder: ChangeRecorder) -> Self {
        Self {
            recorder,
            kept: Arc::new(Mutex::new(Kept { stores })),
            journal,
            without_invoices: None,
        }
    }

    /// This unit, whose works may keep an invoice outside the journal
    /// (`Entries::keep_invoice_outside_the_journal`): `without_invoices` gives the stores with
    /// their invoices masked, which the unit compares to tell a work that wrote anything else
    /// without recording an entry. A unit composed without it keeps no invoice outside the
    /// journal: a work that wrote one without an entry fails `WriteFailure::Unrecorded`.
    #[must_use]
    pub fn keeping_invoices_outside_the_journal(mut self, without_invoices: fn(&S) -> S) -> Self {
        self.without_invoices = Some(without_invoices);
        self
    }

    /// A unit on the same stores and journal whose writes start from `source`, each of its entries
    /// holding it, as the SQLite unit composed for a source is (`SqliteWriteUnit::from_source`).
    #[must_use]
    pub fn from_source(&self, source: crate::Source) -> Self {
        Self {
            recorder: self.recorder.clone().from_source(source),
            ..self.clone()
        }
    }

    /// The stores, as the units committed them.
    pub fn stores(&self) -> S {
        self.lock().stores.clone()
    }

    /// The entries of the journal, in the order of their recording.
    pub fn recorded(&self) -> Vec<RecordedEntry> {
        self.journal.recorded()
    }

    /// The journal the unit records into, shared.
    pub fn journal(&self) -> InMemoryJournal {
        self.journal.clone()
    }

    /// This unit with the entries recorded after those it holds, in their order, as if units had
    /// recorded them: entries of any actor, station and time, or those of other units merged.
    pub fn holding_entries(self, entries: impl IntoIterator<Item = ChangeEntry>) -> Self {
        {
            let mut recorded = self.journal.lock();
            for entry in entries {
                let recording_number = recorded.last().map_or(1, |last| last.recording_number + 1);
                recorded.push(RecordedEntry {
                    recording_number,
                    entry,
                });
            }
        }
        self
    }

    fn lock(&self) -> MutexGuard<'_, Kept<S>> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl<S: Clone + PartialEq + Send> WriteUnit for InMemoryWriteUnit<S> {
    type Stores = S;
    type Error = InMemoryFailure;

    // The lock stands for the lock of writing of a transaction, held until the unit ends. A test
    // that runs two units at once on one thread would wait for ever: the in-memory units of a
    // test run one after the other.
    #[expect(
        clippy::await_holding_lock,
        reason = "the lock of the unit, held until it ends"
    )]
    async fn run<R, W>(&self, actor: &Actor, work: W) -> Result<R, WriteFailure<InMemoryFailure>>
    where
        W: AsyncFnOnce(&mut S, &mut Entries) -> Result<Outcome<R>, InMemoryFailure>,
    {
        let mut kept = self.lock();
        let mut stores = kept.stores.clone();
        let mut entries = self.recorder.entries_for(actor);
        let outcome = work(&mut stores, &mut entries)
            .await
            .map_err(WriteFailure::Failed)?;
        let outside_the_journal = entries.is_keeping_an_invoice_outside_the_journal();
        let entries = entries.into_entries().map_err(WriteFailure::Refused)?;
        let value = match outcome {
            Outcome::Undo(value) => return Ok(value),
            Outcome::Commit(value) => value,
        };
        if entries.is_empty() {
            // A work that changed its stores without recording an entry is undone, unless all it
            // changed is an invoice it keeps outside the journal.
            let unchanged = match self.without_invoices {
                Some(without_invoices) if outside_the_journal => {
                    without_invoices(&stores) == without_invoices(&kept.stores)
                }
                _ => stores == kept.stores,
            };
            if !unchanged {
                return Err(WriteFailure::Unrecorded);
            }
            if outside_the_journal {
                kept.stores = stores;
            }
            return Ok(value);
        }
        let mut journal = self.journal.lock();
        let mut recorded = journal.clone();
        for entry in entries {
            if recorded.iter().any(|r| r.entry.id() == entry.id()) {
                return Err(WriteFailure::Failed(InMemoryFailure(format!(
                    "an entry of the change journal has the identifier {} already",
                    entry.id()
                ))));
            }
            let recording_number = recorded.last().map_or(1, |last| last.recording_number + 1);
            recorded.push(RecordedEntry {
                recording_number,
                entry,
            });
        }
        kept.stores = stores;
        *journal = recorded;
        Ok(value)
    }
}

/// The value of a field an entry holds: its value after, or before when it has none after.
fn value_held(entry: &ChangeEntry, field: &str) -> Option<Value> {
    let held = entry.fields().iter().find(|held| held.name() == field)?;
    held.after().or(held.before()).cloned()
}

// The reading of the journal on the entries the unit recorded, as the SQLite adapter reads its
// table: it never fails.
impl<S: Clone> ChangeJournalReading for InMemoryWriteUnit<S> {
    type Error = InMemoryFailure;

    async fn latest_entries(
        &self,
        asked: EntriesAsked<'_>,
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        Ok(self
            .journal
            .lock()
            .iter()
            .rev()
            .filter(|recorded| {
                asked
                    .before
                    .is_none_or(|before| recorded.recording_number < before)
            })
            .filter(|recorded| asked.actor.is_none_or(|actor| actor.made(&recorded.entry)))
            .take(asked.count)
            .cloned()
            .collect())
    }

    async fn latest_writes(
        &self,
        asked: WritesAsked<'_>,
    ) -> Result<Vec<JournalWrite>, InMemoryFailure> {
        let read: Vec<RecordedEntry> = self
            .journal
            .lock()
            .iter()
            .rev()
            .filter(|recorded| {
                asked
                    .before
                    .is_none_or(|before| recorded.recording_number < before)
            })
            .filter(|recorded| asked.actor.is_none_or(|actor| actor.made(&recorded.entry)))
            .filter(|recorded| !recorded.entry.is_an_asking())
            .cloned()
            .collect();
        let mut writes: Vec<JournalWrite> = JournalWrite::of_the_latest(read)
            .into_iter()
            .filter(|write| {
                asked.holding.is_none_or(|holding| {
                    write
                        .entries()
                        .iter()
                        .any(|recorded| holding.binary_search(&recorded.recording_number).is_ok())
                })
            })
            .collect();
        writes.truncate(asked.count);
        Ok(writes)
    }

    async fn naming_values(
        &self,
        fields: &[NamingField],
    ) -> Result<Vec<EntryNamingValues>, InMemoryFailure> {
        Ok(self
            .journal
            .lock()
            .iter()
            .filter(|recorded| {
                fields
                    .iter()
                    .any(|naming| naming.object_kind == recorded.entry.object_kind())
            })
            .map(|recorded| EntryNamingValues {
                recording_number: recorded.recording_number,
                object_kind: recorded.entry.object_kind().to_string(),
                object_id: recorded.entry.object_id().to_string(),
                values: recorded
                    .entry
                    .fields()
                    .iter()
                    .filter(|held| {
                        fields.iter().any(|naming| {
                            naming.object_kind == recorded.entry.object_kind()
                                && naming.field == held.name()
                        })
                    })
                    .map(|held| {
                        (
                            held.name().to_string(),
                            held.after().or(held.before()).cloned(),
                        )
                    })
                    .collect(),
            })
            .collect())
    }

    async fn entry_values_at(
        &self,
        asked: &[ValueAsked],
    ) -> Result<Vec<Option<Value>>, InMemoryFailure> {
        let recorded = self.journal.lock();
        Ok(asked
            .iter()
            .map(|one| {
                recorded
                    .iter()
                    .rev()
                    .filter(|recorded| recorded.recording_number <= one.at_or_before)
                    .filter(|recorded| {
                        recorded.entry.object_kind() == one.object_kind
                            && recorded.entry.object_id() == one.object_id
                    })
                    .find_map(|recorded| value_held(&recorded.entry, &one.field))
            })
            .collect())
    }

    async fn latest_entries_of_the_objects(
        &self,
        object_kind: &str,
        object_ids: &[String],
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        let journal = self.journal.lock();
        Ok(object_ids
            .iter()
            .filter_map(|id| {
                journal
                    .iter()
                    .rev()
                    .find(|recorded| {
                        recorded.entry.object_kind() == object_kind
                            && recorded.entry.object_id() == id
                    })
                    .cloned()
            })
            .collect())
    }

    async fn latest_entries_holding(
        &self,
        object_kind: &str,
        object_ids: &[String],
        fields: &[&str],
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        let journal = self.journal.lock();
        Ok(object_ids
            .iter()
            .filter_map(|id| {
                journal
                    .iter()
                    .rev()
                    .find(|recorded| {
                        recorded.entry.object_kind() == object_kind
                            && recorded.entry.object_id() == id
                            && (recorded.entry.fields().iter())
                                .any(|held| fields.contains(&held.name()))
                    })
                    .cloned()
            })
            .collect())
    }

    async fn latest_entries_of_what_is_owned(
        &self,
        object_kind: &str,
        owner_field: &str,
        owners: &[String],
    ) -> Result<Vec<OwnedEntry>, InMemoryFailure> {
        let journal = self.journal.lock();
        let mut owned: Vec<(String, String)> = Vec::new();
        for recorded in journal.iter() {
            if recorded.entry.object_kind() != object_kind {
                continue;
            }
            let Some(owner) = value_held(&recorded.entry, owner_field) else {
                continue;
            };
            let Some(owner) = owner
                .as_str()
                .filter(|owner| owners.iter().any(|o| o == owner))
            else {
                continue;
            };
            let pair = (recorded.entry.object_id().to_string(), owner.to_string());
            if !owned.contains(&pair) {
                owned.push(pair);
            }
        }
        Ok(owned
            .into_iter()
            .filter_map(|(object, owner)| {
                let latest = journal
                    .iter()
                    .rev()
                    .find(|recorded| {
                        recorded.entry.object_kind() == object_kind
                            && recorded.entry.object_id() == object
                    })?
                    .clone();
                Some(OwnedEntry { owner, latest })
            })
            .collect())
    }

    async fn undos_of(&self, writes: &[WriteId]) -> Result<Vec<UndoOfAWrite>, InMemoryFailure> {
        let every: Vec<UndoOfAWrite> = {
            let journal = self.journal.lock();
            let mut every: Vec<UndoOfAWrite> = Vec::new();
            for recorded in journal.iter() {
                let (Some(undo), Some(undone)) = (recorded.entry.write(), recorded.entry.undoes())
                else {
                    continue;
                };
                let pair = UndoOfAWrite { undo, undone };
                if !every.contains(&pair) {
                    every.push(pair);
                }
            }
            every
        };
        let mut reached: Vec<WriteId> = writes.to_vec();
        let mut found: Vec<UndoOfAWrite> = Vec::new();
        while let Some(pair) = every
            .iter()
            .find(|pair| reached.contains(&pair.undone) && !found.contains(pair))
        {
            found.push(*pair);
            reached.push(pair.undo);
        }
        Ok(found)
    }

    async fn entry_actors(&self) -> Result<Vec<ActorWithItsWrites>, InMemoryFailure> {
        let latest_first: Vec<RecordedEntry> = self
            .journal
            .lock()
            .iter()
            .rev()
            .filter(|recorded| !recorded.entry.is_an_asking())
            .cloned()
            .collect();
        let mut actors: Vec<ActorWithItsWrites> = Vec::new();
        for write in JournalWrite::of_the_latest(latest_first) {
            let actor = ActorKey::of_entry(&write.entries()[0].entry);
            match actors.iter_mut().find(|counted| counted.actor == actor) {
                Some(counted) => counted.write_count += 1,
                None => actors.push(ActorWithItsWrites {
                    actor,
                    write_count: 1,
                }),
            }
        }
        Ok(actors)
    }
}

// The write of an entry among the entries the unit recorded, as the SQLite adapter reads it.
impl<S: Clone> WriteReading for InMemoryWriteUnit<S> {
    type Error = InMemoryFailure;

    async fn write_of_the_entry(
        &self,
        entry: uuid::Uuid,
    ) -> Result<Option<JournalWrite>, InMemoryFailure> {
        let journal = self.journal.lock();
        Ok(journal
            .iter()
            .find(|recorded| recorded.entry.id() == entry)
            .and_then(|recorded| JournalWrite::of_the_entry(recorded.recording_number, &journal)))
    }

    async fn writes_of_the_ids(
        &self,
        writes: &[crate::WriteId],
    ) -> Result<Vec<JournalWrite>, InMemoryFailure> {
        let journal = self.journal.lock();
        let held: Vec<RecordedEntry> = journal
            .iter()
            .filter(|recorded| {
                recorded
                    .entry
                    .write()
                    .is_some_and(|write| writes.contains(&write))
            })
            .cloned()
            .collect();
        Ok(JournalWrite::of_the_ids(&held))
    }
}
