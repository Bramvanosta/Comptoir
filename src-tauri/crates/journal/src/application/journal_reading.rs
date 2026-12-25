use std::future::Future;

use serde_json::Value;

use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::RecordedEntry;
use crate::domain::write::{JournalWrite, WriteId};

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
    /// Only the writes that hold the entry of one of these recording numbers, in their order,
    /// when given: those a search found.
    pub holding: Option<&'a [i64]>,
}

/// A write that undoes another (CPT-16.6): the undo, and the write it undoes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UndoOfAWrite {
    pub undo: WriteId,
    pub undone: WriteId,
}

/// A field whose values name the objects of a kind (`ObjectNaming::fields`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamingField {
    pub object_kind: &'static str,
    pub field: &'static str,
}

/// An entry of the journal of a kind of object that is named, with the values it holds of the
/// fields that name the objects of its kind: of each, its value after, or its value before when
/// it has none after (a deletion), nothing when it holds neither.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryNamingValues {
    pub recording_number: i64,
    pub object_kind: String,
    pub object_id: String,
    pub values: Vec<(String, Option<Value>)>,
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
    /// a write. With `holding`, the writes that hold none of its entries are passed over and not
    /// counted. Without it, the entries read do not depend on how many the journal holds beyond
    /// them.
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

    /// Every entry of the journal of the kinds of the fields asked, in the order of their
    /// recording, each with the values it holds of the fields asked of its kind: what names every
    /// object of the journal at each of its entries, read at once for a search.
    fn naming_values(
        &self,
        fields: &[NamingField],
    ) -> impl Future<Output = Result<Vec<EntryNamingValues>, Self::Error>>;

    /// Every write that undoes one of these writes, and every write that undoes one of those, at
    /// any depth, each once with the write it undoes, in no order that is promised: what tells
    /// whether a write is undone, and by which write (CPT-16.9).
    fn undos_of(
        &self,
        writes: &[WriteId],
    ) -> impl Future<Output = Result<Vec<UndoOfAWrite>, Self::Error>>;

    /// Every actor of the journal once, with the number of its writes, the one whose latest entry
    /// was recorded last first: what the journal can be filtered by.
    fn entry_actors(&self) -> impl Future<Output = Result<Vec<ActorWithItsWrites>, Self::Error>>;

    /// The latest entry of each object of a kind among these identifiers, each with its recording
    /// number, in one read whatever their number, in no order that is promised; none for an
    /// object the journal holds no entry of: who decided a request, and when (CPT-16.5).
    fn latest_entries_of_the_objects(
        &self,
        object_kind: &str,
        object_ids: &[String],
    ) -> impl Future<Output = Result<Vec<RecordedEntry>, Self::Error>>;

    /// The latest entry of each object of a kind among these identifiers that holds one of the
    /// fields, each with its recording number, in one read whatever their number, in no order
    /// that is promised; none for an object no entry of which holds one: the day the allergens of
    /// an article last changed (CPT-26.19).
    fn latest_entries_holding(
        &self,
        object_kind: &str,
        object_ids: &[String],
        fields: &[&str],
    ) -> impl Future<Output = Result<Vec<RecordedEntry>, Self::Error>>;

    /// The latest entry of each object of a kind that an entry names as owned by one of the
    /// owners, by the value of its field `owner_field`, after or before (its creation, its
    /// deletion), each with that owner, in one read whatever their number, in no order that is
    /// promised: an object removed since is among them, its deletion its latest entry. The day the
    /// components of a recipe last changed, one removed included (CPT-26.19).
    fn latest_entries_of_what_is_owned(
        &self,
        object_kind: &str,
        owner_field: &str,
        owners: &[String],
    ) -> impl Future<Output = Result<Vec<OwnedEntry>, Self::Error>>;
}

/// The latest entry of an object, with the owner an entry of it names (`latest_entries_of_what_is_owned`).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedEntry {
    pub owner: String,
    pub latest: RecordedEntry,
}
