use std::future::Future;

use serde_json::Value;

use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::RecordedEntry;
use crate::domain::write::JournalWrite;

/// An actor of the journal with the number of the writes it made (Bram, 2026-12-07).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorWithItsWrites {
    pub actor: ActorKey,
    pub write_count: u64,
}

/// Which entries are asked, the latest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntriesAsked<'a> {
    /// At most this many.
    pub count: usize,
    /// Only those recorded before the entry of this recording number, when given.
    pub before: Option<i64>,
    /// Only those of this actor, when given.
    pub actor: Option<&'a ActorKey>,
}

/// Which writes are asked, the latest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WritesAsked<'a> {
    /// At most this many writes.
    pub count: usize,
    /// Only the entries recorded before the entry of this recording number, when given.
    pub before: Option<i64>,
    /// Only those of this actor, when given.
    pub actor: Option<&'a ActorKey>,
}

/// The value one field of one object had once the entry of a recording number was recorded.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ValueAsked {
    pub object_kind: String,
    pub object_id: String,
    pub field: String,
    pub at_or_before: i64,
}

/// What reads the change journal, outside any write unit: it writes nothing. Its methods name the
/// entries. In memory the write unit reads its own journal; on SQLite, comptoir-sqlite implements
/// it as `impl ChangeJournalReading for SqliteReadUnit`, each method one statement on the pool, so
/// one read transaction of its own.
pub trait ChangeJournalReading {
    type Error;

    /// The entries asked, the latest first, each with its recording number.
    fn latest_entries(
        &self,
        asked: EntriesAsked<'_>,
    ) -> impl Future<Output = Result<Vec<RecordedEntry>, Self::Error>>;

    /// The writes asked, the latest first, each with its entries in the order of their recording,
    /// as `JournalWrite::of_the_latest` groups the entries read latest first: whole, but for the
    /// entries a write recorded at or after `before`, the mark of a page being the first entry of
    /// a write. The entries read do not depend on how many the journal holds beyond them.
    fn latest_writes(
        &self,
        asked: WritesAsked<'_>,
    ) -> impl Future<Output = Result<Vec<JournalWrite>, Self::Error>>;

    /// For each value asked, in the order asked: the value of its field in the latest entry of its
    /// object recorded at or before the number given that holds that field, its value after, or
    /// its value before when it has none after (a deletion); nothing when no such entry exists. A
    /// value found may be `null`.
    fn entry_values_at(
        &self,
        asked: &[ValueAsked],
    ) -> impl Future<Output = Result<Vec<Option<Value>>, Self::Error>>;

    /// Every actor of the journal once, with the number of its writes, the one whose latest entry
    /// was recorded last first: what the journal can be filtered by.
    fn entry_actors(&self) -> impl Future<Output = Result<Vec<ActorWithItsWrites>, Self::Error>>;
}
