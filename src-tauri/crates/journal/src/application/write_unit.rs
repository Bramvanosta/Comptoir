use std::fmt;
use std::future::Future;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use comptoir_kernel::{Clock, IdGenerator, Refusal};

use crate::domain::actor::Actor;
use crate::domain::change_entry::{ChangeEntry, EntryOutcome, ObjectChange, Source};
use crate::domain::station::StationId;
use crate::domain::write::WriteId;

/// Why a write unit kept nothing.
#[derive(Debug)]
pub enum WriteFailure<E> {
    /// An entry could not be made of a change the work recorded: what it wrote is undone.
    Refused(Refusal<EntryOutcome>),
    /// The work, or the recording of an entry, failed: what was written is undone.
    Failed(E),
    /// The work committed what it wrote without recording an entry: it is undone, since every
    /// write goes with its entry.
    Unrecorded,
}

impl<E: fmt::Display> fmt::Display for WriteFailure<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "{}", refusal.message),
            Self::Failed(e) => write!(f, "the change was not written: {e}"),
            Self::Unrecorded => f.write_str(
                "the change was not written: it recorded no entry of the change journal",
            ),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for WriteFailure<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Refused(_) | Self::Unrecorded => None,
            Self::Failed(e) => Some(e),
        }
    }
}

/// How a piece of work ends its unit, with what it gives back to the use case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<R> {
    /// Keep what the work wrote, with the entries it recorded.
    Commit(R),
    /// Keep nothing, and give back `R`, such as the refusal of a name already used: not a
    /// failure of the unit.
    Undo(R),
}

/// The port through which a use case writes a change with the entries of the change journal that
/// tell it, all or nothing. The unit runs a piece of work inside one transaction that holds the
/// lock of writing from its start: what the work reads, such as the values before, no other unit
/// changes until it ends. The work reads and writes through the stores, which a context declares
/// and an adapter implements, and records one entry per change of one object. On
/// `Outcome::Commit`, the writes and the entries are kept together; on `Outcome::Undo`, on a
/// failure of the work or of an entry, and when the work recorded no entry, nothing is kept. A
/// work that commits what it wrote without recording an entry fails with
/// `WriteFailure::Unrecorded`; one that neither wrote nor recorded gives its value. A work that
/// keeps an invoice outside the journal (`Entries::keep_invoice_outside_the_journal`) commits the
/// invoice without an entry, and nothing else: any other write without its entry still fails.
///
/// The work holds the lock of writing for as long as it runs: it does nothing slow and waits on
/// nothing but its stores, reads and writes only through the unit's stores, and never runs another
/// unit inside it, which would wait for ever on the lock it holds.
///
/// The future of `run` is not declared `Send`: the work's future cannot be bounded on stable Rust,
/// so code generic over a unit cannot require it. Where the unit is concrete, in the app crate,
/// the future of the SQLite unit is `Send`, and a test spawns it.
pub trait WriteUnit: Send + Sync {
    /// What the work reads and writes through.
    type Stores;
    /// What the stores and the adapter fail with.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Runs the work for `actor` and gives back what it gave, or the failure.
    fn run<R, W>(
        &self,
        actor: &Actor,
        work: W,
    ) -> impl Future<Output = Result<R, WriteFailure<Self::Error>>>
    where
        W: AsyncFnOnce(&mut Self::Stores, &mut Entries) -> Result<Outcome<R>, Self::Error>;
}

/// What makes the entries of a unit: the clock, the generator of identifiers and the station,
/// given to a write unit where it is composed. An adapter whose database keeps the station reads it
/// inside each unit instead (`entries_on`); the recorder's is the station of a database that keeps
/// none, and of the units in memory.
#[derive(Clone)]
pub struct ChangeRecorder {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    station: StationId,
    source: Option<Source>,
}

impl ChangeRecorder {
    pub fn new(clock: Arc<dyn Clock>, ids: Arc<dyn IdGenerator>, station: StationId) -> Self {
        Self {
            clock,
            ids,
            station,
            source: None,
        }
    }

    /// The recorder of the units whose writes start from `source`: each of their entries holds it.
    /// Given where a unit is composed, as the actor is, for a write whose source its caller knows
    /// (a draft from a photo); a use case whose writes always start from one says it itself
    /// (`Entries::from_source`).
    #[must_use]
    pub fn from_source(mut self, source: Source) -> Self {
        self.source = Some(source);
        self
    }

    pub fn station(&self) -> StationId {
        self.station
    }

    /// The entries of a unit by `actor`, none recorded yet, on the station of the recorder. An
    /// adapter makes them once the unit holds its lock.
    pub fn entries_for(&self, actor: &Actor) -> Entries {
        self.entries_on(actor, self.station)
    }

    /// The entries of a unit by `actor` on `station`: the station the database holds, which an
    /// adapter reads once the unit holds its lock, so that an import that changed it (CPT-21.2)
    /// is followed by every unit after it, whatever process runs it.
    pub fn entries_on(&self, actor: &Actor, station: StationId) -> Entries {
        Entries {
            recorder: self.clone(),
            station,
            actor: actor.clone(),
            happened_at: None,
            lead: None,
            undoes: None,
            made: Vec::new(),
            refusal: None,
            outside_the_journal: false,
            source: self.source,
        }
    }
}

/// The entries a piece of work records, one per change of one object. They take one time per
/// unit, read from the clock when the first is recorded, inside the unit, each a new identifier,
/// and one identifier of their write (CPT-16.6): that of the entry the work names its lead, the
/// change the write is about (CPT-16.16), otherwise that of the first; and the write the unit
/// undoes when the work says it undoes one.
pub struct Entries {
    recorder: ChangeRecorder,
    station: StationId,
    actor: Actor,
    happened_at: Option<DateTime<Utc>>,
    lead: Option<WriteId>,
    undoes: Option<WriteId>,
    made: Vec<ChangeEntry>,
    refusal: Option<Refusal<EntryOutcome>>,
    outside_the_journal: bool,
    source: Option<Source>,
}

impl Entries {
    /// Records the change of one object. An entry that cannot be made of it undoes the unit when
    /// the work ends, which then fails with its refusal: the work need not check.
    pub fn record(&mut self, change: ObjectChange) {
        self.recorded(change);
    }

    /// Records the change of one object as the lead of the write: the change the write is about,
    /// which Activité tells it by and whose identifier names the write, wherever it is recorded
    /// among the others (a recipe created from a draft after the articles it creates, an article
    /// deleted by a merge after the offers it moves). The last lead named is the lead: a use case
    /// that composes others, which may name their own, names its own after theirs.
    pub fn record_lead(&mut self, change: ObjectChange) {
        if let Some(lead) = self.recorded(change) {
            self.lead = Some(lead);
        }
    }

    /// Records the change, and gives the identifier of its entry when it could be made.
    fn recorded(&mut self, change: ObjectChange) -> Option<WriteId> {
        if self.refusal.is_some() {
            return None;
        }
        let happened_at = self.time();
        match ChangeEntry::of(
            self.recorder.ids.new_id(),
            &self.actor,
            self.station,
            happened_at,
            change,
        ) {
            Ok(entry) => {
                let id = WriteId::new(entry.id());
                self.made.push(entry.from_source(self.source));
                Some(id)
            }
            Err(refusal) => {
                self.refusal = Some(refusal);
                None
            }
        }
    }

    /// Says that the write starts from `source`, whatever the unit was composed with: each of its
    /// entries, recorded before or after, holds it. For a use case whose writes always start from
    /// one, the recording of an invoice (CPT-29.4), so that no caller can forget it.
    pub fn from_source(&mut self, source: Source) {
        self.source = Some(source);
        let made = std::mem::take(&mut self.made);
        self.made = made
            .into_iter()
            .map(|entry| entry.from_source(Some(source)))
            .collect();
    }

    /// Says that the unit undoes the write `undone`: each of its entries, recorded before or
    /// after, names it as the write it undoes.
    pub fn undoing(&mut self, undone: WriteId) {
        self.undoes = Some(undone);
    }

    /// The station the entries are recorded on.
    pub fn station(&self) -> StationId {
        self.station
    }

    /// The time of the entries of the unit: read from the clock once, by the first entry or by
    /// this call, whichever comes first, so that what the work keeps beside its entries, such as
    /// the time a request is decided (CPT-16.2), is their time.
    pub fn time(&mut self) -> DateTime<Utc> {
        *self
            .happened_at
            .get_or_insert_with(|| self.recorder.clock.now())
    }

    /// The write of the entries recorded so far: that of the lead, or of the first when the work
    /// named none; none before the first. What a work keeps beside its entries as the write it
    /// made, once it records no other lead.
    pub fn write(&self) -> Option<WriteId> {
        self.lead
            .or_else(|| self.made.first().map(|first| WriteId::new(first.id())))
    }

    /// The entries recorded so far, in the order of their recording, each as it was made: what a
    /// work reads of what it wrote, such as the objects a request is about (CPT-16.2). Their write
    /// is given when the unit ends (`into_entries`).
    pub fn made(&self) -> &[ChangeEntry] {
        &self.made
    }

    /// Whether the work has recorded no entry yet, none refused: an entry that could not be made
    /// keeps its own refusal, which the unit gives when the work ends.
    pub fn is_empty(&self) -> bool {
        self.made.is_empty() && self.refusal.is_none()
    }

    /// Marks the invoice the work writes as a write the change journal does not tell, by
    /// decision: an invoice dropped, read and corrected before its recording (decisions.md, "The
    /// choices of the tickets of M5", 2). On `Outcome::Commit` the unit keeps it although the work
    /// recorded no entry; it tells the invoice from any other write by its store, which masks the
    /// invoices in memory and counts the rows they changed on SQLite. Any other write without its
    /// entry still fails `WriteFailure::Unrecorded`; `Outcome::Undo` and an entry refused keep
    /// nothing, the invoice neither.
    pub fn keep_invoice_outside_the_journal(&mut self) {
        self.outside_the_journal = true;
    }

    /// Whether the work marked an invoice it writes as kept outside the journal.
    pub fn is_keeping_an_invoice_outside_the_journal(&self) -> bool {
        self.outside_the_journal
    }

    /// The entries recorded, in order, each in the write of the lead, or of the first when the work
    /// named none, or the refusal of the first that could not be made.
    pub fn into_entries(self) -> Result<Vec<ChangeEntry>, Refusal<EntryOutcome>> {
        if let Some(refusal) = self.refusal {
            return Err(refusal);
        }
        let write = self.write();
        Ok(self
            .made
            .into_iter()
            .map(|entry| entry.in_write(write).undoing(self.undoes))
            .collect())
    }
}
