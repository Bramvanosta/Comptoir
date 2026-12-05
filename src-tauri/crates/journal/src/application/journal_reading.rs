use std::future::Future;

use serde_json::Value;

use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::RecordedEntry;

/// Which entries are asked, the latest first.
/// An actor of the journal with the number of the entries it recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorWithItsEntries {
    pub actor: ActorKey,
    pub entry_count: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntriesAsked<'a> {
    /// At most this many.
    pub count: usize,
    /// Only those recorded before the entry of this recording number, when given.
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

    /// For each value asked, in the order asked: the value of its field in the latest entry of its
    /// object recorded at or before the number given that holds that field, its value after, or
    /// its value before when it has none after (a deletion); nothing when no such entry exists. A
    /// value found may be `null`.
    fn entry_values_at(
        &self,
        asked: &[ValueAsked],
    ) -> impl Future<Output = Result<Vec<Option<Value>>, Self::Error>>;

    /// Every actor of the journal once, with the number of its entries, the one whose latest entry
    /// was recorded last first: what the journal can be filtered by.
    fn entry_actors(&self) -> impl Future<Output = Result<Vec<ActorWithItsEntries>, Self::Error>>;
}
