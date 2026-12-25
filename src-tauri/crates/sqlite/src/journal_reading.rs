//! The reading of the change journal on SQLite, outside any write unit, in the table
//! `change_entry` (migration 0001) and its index of the entries by object (migration 0009). Each
//! method is one statement, so one read transaction of its own, whatever it is asked: a page of
//! the journal asks one statement for the entries of its writes and one per level of the names of
//! their objects, never one per entry or per write. An entry is built by the domain again when it is read: a row the
//! domain refuses fails the read, naming the entry and never a value of the row.

use chrono::DateTime;
use comptoir_journal::{
    Actor, ActorKey, ActorWithItsWrites, ChangeAction, ChangeEntry, ChangeJournalReading,
    EntriesAsked, EntryNamingValues, FieldChange, JournalWrite, NamingField, ObjectChange,
    OwnedEntry, RecordedEntry, Source, StationId, UndoOfAWrite, ValueAsked, WriteId, WritesAsked,
};
use serde_json::{Value, json};

use crate::SqliteReadUnit;
use crate::rows::{column_id_of, corrupted, id_of};

/// What a row of the journal is called in the failure of a read.
const ENTRY: &str = "entry of the change journal";

/// The latest entries, below a recording number, of an actor when its kind is given (`?2`): the
/// person by its station (`?3`), an assistant by its station and its name (`?4`), the system by its
/// name on every station, `?3` then null. The page is read backwards on the rowid.
const LATEST_ENTRIES: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ",
    "WHERE recording_number < ?1 ",
    "AND (?2 IS NULL OR (actor_kind = ?2 AND (?3 IS NULL OR station_id = ?3) ",
    "AND actor_name IS ?4)) ",
    "ORDER BY recording_number DESC LIMIT ?5"
);

/// Whether the entry `older` is of the write of `newer`, the entry recorded after it among those
/// read, as `JournalWrite::of_the_latest` tells it: one identifier of a write, or none on both and
/// one time, one station, one actor and recording numbers that follow each other. One for a new
/// write, zero otherwise; a null compared is a new write.
macro_rules! starts_a_write {
    ($older:literal, $newer:literal) => {
        concat!(
            "CASE WHEN (",
            $newer,
            ".write_id IS NOT NULL AND ",
            $newer,
            ".write_id = ",
            $older,
            ".write_id) OR (",
            $newer,
            ".write_id IS NULL AND ",
            $older,
            ".write_id IS NULL AND ",
            $newer,
            ".happened_at = ",
            $older,
            ".happened_at AND ",
            $newer,
            ".station_id = ",
            $older,
            ".station_id AND ",
            $newer,
            ".actor_kind = ",
            $older,
            ".actor_kind AND ",
            $newer,
            ".actor_name IS ",
            $older,
            ".actor_name AND ",
            $older,
            ".recording_number = ",
            $newer,
            ".recording_number - 1) THEN 0 ELSE 1 END"
        )
    };
}

/// The filter of an actor on the entry `entry`, as `LATEST_ENTRIES` filters: its kind (`?2`), its
/// station (`?3`) and its name (`?4`).
macro_rules! of_the_actor {
    ($entry:literal) => {
        concat!(
            "(?2 IS NULL OR (",
            $entry,
            ".actor_kind = ?2 AND (?3 IS NULL OR ",
            $entry,
            ".station_id = ?3) AND ",
            $entry,
            ".actor_name IS ?4))"
        )
    };
}

/// Whether the entry `entry` is no asking (`ChangeEntry::is_an_asking`): the pages, the search and
/// the actors of the journal leave the askings out (CPT-16.11). `'request'` is the journal's
/// `ASKED_OBJECT_KIND`, which a unit test holds.
macro_rules! not_an_asking {
    ($entry:literal) => {
        concat!(
            "NOT (",
            $entry,
            ".object_kind = 'request' AND ",
            $entry,
            ".action = 'created')"
        )
    };
}

/// Whether the entry `entry` is one of those a search found, a JSON list of recording numbers in
/// `?6`, every entry when `?6` is null: one or zero. The list is read once into an index of its
/// own, not once per entry.
macro_rules! found {
    ($entry:literal) => {
        concat!(
            "CASE WHEN ?6 IS NULL OR ",
            $entry,
            ".recording_number IN (SELECT found.value FROM json_each(?6) AS found) ",
            "THEN 1 ELSE 0 END"
        )
    };
}

/// The entries of the latest writes (`?5`), below a recording number (`?1`), of an actor when its
/// kind is given (`?2` to `?4`, as `LATEST_ENTRIES`), that hold an entry a search found when its
/// list is given (`?6`), the latest first. The journal is walked back one entry at a time on the
/// rowid, from the latest, each entry counting the writes up to it (`writes`), whether its write
/// holds an entry found up to it (`holds`), and the writes holding one before its own (`kept`),
/// and stops past the last write asked: without a search, the entries read are those of the page,
/// whatever the journal holds before them; with one, those up to the last write found. The domain
/// groups them again (`JournalWrite::of_the_latest`).
const LATEST_WRITES: &str = concat!(
    "WITH RECURSIVE walk(recording_number, write_id, happened_at, station_id, actor_kind, ",
    "actor_name, writes, holds, kept) AS (",
    "SELECT * FROM (SELECT recording_number, write_id, happened_at, station_id, actor_kind, ",
    "actor_name, 1, ",
    found!("entry"),
    ", 0 FROM change_entry AS entry WHERE recording_number < ?1 AND ",
    of_the_actor!("entry"),
    " AND ",
    not_an_asking!("entry"),
    " ORDER BY recording_number DESC LIMIT 1) ",
    "UNION ALL ",
    "SELECT older.recording_number, older.write_id, older.happened_at, older.station_id, ",
    "older.actor_kind, older.actor_name, walk.writes + ",
    starts_a_write!("older", "walk"),
    ", CASE WHEN ",
    starts_a_write!("older", "walk"),
    " = 1 THEN ",
    found!("older"),
    " ELSE max(walk.holds, ",
    found!("older"),
    ") END, walk.kept + walk.holds * ",
    starts_a_write!("older", "walk"),
    " ",
    "FROM walk JOIN change_entry AS older ON older.recording_number = (",
    "SELECT entry.recording_number FROM change_entry AS entry ",
    "WHERE entry.recording_number < walk.recording_number AND ",
    of_the_actor!("entry"),
    " AND ",
    not_an_asking!("entry"),
    " ORDER BY entry.recording_number DESC LIMIT 1) ",
    "WHERE walk.kept < ?5) ",
    "SELECT entry.recording_number, entry.id, entry.happened_at, entry.station_id, ",
    "entry.actor_kind, entry.actor_name, entry.object_kind, entry.object_id, entry.action, ",
    "entry.fields, entry.source, entry.write_id, entry.undoes_write_id ",
    "FROM (SELECT recording_number, kept, max(holds) OVER (PARTITION BY writes) AS kept_write ",
    "FROM walk) AS walked ",
    "CROSS JOIN change_entry AS entry ON entry.recording_number = walked.recording_number ",
    "WHERE walked.kept < ?5 AND walked.kept_write = 1 ORDER BY entry.recording_number DESC"
);

/// Every entry of the journal of the kinds a JSON list of `{kind, field}` names (`?1`), in the
/// order of its recording, once with each field of the list of its kind it holds, its value after
/// or its value before (a deletion), and once with no field when it holds none. The list is read
/// once (`named`, materialized) and each entry's fields are looked up in it through an index of its
/// own, never by reading the list again: the statement costs one scan of the journal and of the
/// fields of its entries, which grows with the journal (0.3 s for 200,000 entries of four fields
/// on a Mac with Apple Silicon, where the list read again for each field took 5 s), and a search
/// asks it once a page.
const NAMING_VALUES: &str = concat!(
    "WITH named AS MATERIALIZED (SELECT value ->> '$.kind' AS kind, value ->> '$.field' AS field ",
    "FROM json_each(?1)) ",
    "SELECT entry.recording_number, entry.object_kind, entry.object_id, ",
    "told.value ->> '$.name', coalesce(told.value -> '$.after', told.value -> '$.before') ",
    "FROM change_entry AS entry LEFT JOIN json_each(entry.fields) AS told ",
    "ON (entry.object_kind, told.value ->> '$.name') IN (SELECT kind, field FROM named) ",
    "WHERE entry.object_kind IN (SELECT kind FROM named) ",
    "ORDER BY entry.recording_number, told.key"
);

/// For each value asked, in a JSON list of `{kind, id, field, at}`, in its order: the value of the
/// field in the latest entry of the object at or before the number that holds the field, read on
/// the index of the entries by object. `->` gives the JSON of a value, the text `null` for a value
/// null, and SQL's null when the entry holds no value after (a deletion), which then falls back to
/// the value before.
pub(crate) const VALUES_AT: &str = concat!(
    "SELECT asked.key, (",
    "SELECT coalesce(told.value -> '$.after', told.value -> '$.before') ",
    "FROM change_entry AS entry, json_each(entry.fields) AS told ",
    "WHERE entry.object_kind = asked.value ->> '$.kind' ",
    "AND entry.object_id = asked.value ->> '$.id' ",
    "AND entry.recording_number <= asked.value ->> '$.at' ",
    "AND told.value ->> '$.name' = asked.value ->> '$.field' ",
    "ORDER BY entry.recording_number DESC LIMIT 1",
    ") FROM json_each(?) AS asked ORDER BY asked.key"
);

/// Every actor once, by its kind, its station (none for the system, one actor on every station)
/// and its name, with the number of its writes, the one whose latest entry was recorded last
/// first: each entry compared with the one recorded before it to tell where a write starts, then
/// one grouping of the whole journal, a cost accepted at a tea room's volume.
const ENTRY_ACTORS: &str = concat!(
    "SELECT newer.actor_kind, CASE newer.actor_kind WHEN 'system' THEN NULL ",
    "ELSE newer.station_id END AS station, newer.actor_name, sum(",
    starts_a_write!("older", "newer"),
    ") FROM change_entry AS newer LEFT JOIN change_entry AS older ",
    "ON older.recording_number = newer.recording_number - 1 ",
    "WHERE ",
    not_an_asking!("newer"),
    " GROUP BY newer.actor_kind, station, newer.actor_name ",
    "ORDER BY max(newer.recording_number) DESC"
);

/// The writes that undo one of the writes of a JSON list of identifiers (`?1`), and those that
/// undo one of them, at any depth, each once with the write it undoes (CPT-16.9). An undo names
/// the write it undoes on each of its entries, which always hold their own write (migration 0030).
const UNDOS_OF: &str = concat!(
    "WITH RECURSIVE undo(write_id, undoes_write_id) AS (",
    "SELECT write_id, undoes_write_id FROM change_entry ",
    "WHERE undoes_write_id IN (SELECT asked.value FROM json_each(?1) AS asked) ",
    "UNION SELECT entry.write_id, entry.undoes_write_id FROM change_entry AS entry ",
    "JOIN undo ON entry.undoes_write_id = undo.write_id) ",
    "SELECT write_id, undoes_write_id FROM undo"
);

/// The latest entry of each object of a kind (`?1`) among the identifiers of a JSON list (`?2`):
/// for each, its recording number read on the index of the entries by object, then its row by it.
const LATEST_OF_THE_OBJECTS: &str = concat!(
    "SELECT entry.recording_number, entry.id, entry.happened_at, entry.station_id, ",
    "entry.actor_kind, entry.actor_name, entry.object_kind, entry.object_id, entry.action, ",
    "entry.fields, entry.source, entry.write_id, entry.undoes_write_id ",
    "FROM json_each(?2) AS asked JOIN change_entry AS entry ON entry.recording_number = (",
    "SELECT latest.recording_number FROM change_entry AS latest ",
    "WHERE latest.object_kind = ?1 AND latest.object_id = asked.value ",
    "ORDER BY latest.recording_number DESC LIMIT 1)"
);

/// The latest entry of each object of a kind among those asked (`?2`, a JSON list) that holds one
/// of the fields asked (`?3`, a JSON list of their names), by the index of the entries of an
/// object, walked back from its latest.
const LATEST_HOLDING: &str = concat!(
    "SELECT entry.recording_number, entry.id, entry.happened_at, entry.station_id, ",
    "entry.actor_kind, entry.actor_name, entry.object_kind, entry.object_id, entry.action, ",
    "entry.fields, entry.source, entry.write_id, entry.undoes_write_id ",
    "FROM json_each(?2) AS asked JOIN change_entry AS entry ON entry.recording_number = (",
    "SELECT latest.recording_number FROM change_entry AS latest ",
    "WHERE latest.object_kind = ?1 AND latest.object_id = asked.value AND EXISTS (",
    "SELECT 1 FROM json_each(latest.fields) AS held JOIN json_each(?3) AS field ",
    "ON json_extract(held.value, '$.name') = field.value) ",
    "ORDER BY latest.recording_number DESC LIMIT 1)"
);

/// The latest entry of each object of a kind (`?1`) that an entry names as owned, by the value of
/// its field `?2` after or before, by one of the owners asked (`?3`, a JSON list), with that
/// owner: the entries of the kind read once by the index of the kinds, then each object's latest
/// by the index of the entries of an object.
const LATEST_OF_WHAT_IS_OWNED: &str = concat!(
    "SELECT owned.owner, entry.recording_number, entry.id, entry.happened_at, entry.station_id, ",
    "entry.actor_kind, entry.actor_name, entry.object_kind, entry.object_id, entry.action, ",
    "entry.fields, entry.source, entry.write_id, entry.undoes_write_id ",
    "FROM (SELECT DISTINCT naming.object_id AS object_id, coalesce(",
    "json_extract(held.value, '$.after'), json_extract(held.value, '$.before')) AS owner ",
    "FROM change_entry AS naming, json_each(naming.fields) AS held ",
    "WHERE naming.object_kind = ?1 AND json_extract(held.value, '$.name') = ?2) AS owned ",
    "JOIN json_each(?3) AS asked ON asked.value = owned.owner ",
    "JOIN change_entry AS entry ON entry.recording_number = (",
    "SELECT latest.recording_number FROM change_entry AS latest ",
    "WHERE latest.object_kind = ?1 AND latest.object_id = owned.object_id ",
    "ORDER BY latest.recording_number DESC LIMIT 1)"
);

/// Every entry of the journal, in the order of its recording, for the database of a test.
#[cfg(feature = "test-support")]
pub(crate) const ALL_ENTRIES: &str = concat!(
    "SELECT recording_number, id, happened_at, station_id, actor_kind, actor_name, object_kind, ",
    "object_id, action, fields, source, write_id, undoes_write_id FROM change_entry ORDER BY recording_number"
);

pub(crate) type EntryRow = (
    i64,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// A row of `LATEST_OF_WHAT_IS_OWNED`: the owner, then the columns of an entry.
type OwnedRow = (
    String,
    i64,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The owner of a row of `LATEST_OF_WHAT_IS_OWNED`, and its entry.
fn owned_of(row: OwnedRow) -> (String, EntryRow) {
    (
        row.0,
        (
            row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10, row.11, row.12,
            row.13,
        ),
    )
}

/// A row of `NAMING_VALUES`: the recording number, the kind and the identifier of the object of an
/// entry, and a field that names it with its value, none when the entry holds none.
type NamingValueRow = (i64, String, String, Option<String>, Option<String>);

/// The columns that filter by an actor: its kind, its station, its name.
type ActorColumns = (Option<&'static str>, Option<String>, Option<String>);

fn columns_of(actor: Option<&ActorKey>) -> ActorColumns {
    let Some(actor) = actor else {
        return (None, None, None);
    };
    let kind = actor.actor().kind().as_str();
    let station = actor
        .station()
        .map(|station| station.uuid().hyphenated().to_string());
    let name = actor.actor().name().map(str::to_string);
    (Some(kind), station, name)
}

/// The actor of a row: its kind and its name, as the table holds them together.
fn actor_of(id: &str, kind: &str, name: Option<String>) -> Result<Actor, sqlx::Error> {
    match (kind, name) {
        ("person", None) => Ok(Actor::Person),
        ("assistant", Some(name)) => Ok(Actor::Assistant { name }),
        ("system", Some(name)) => Ok(Actor::System { name }),
        _ => Err(corrupted(ENTRY, id, "its actor is none the journal knows")),
    }
}

fn action_of(id: &str, action: &str) -> Result<ChangeAction, sqlx::Error> {
    match action {
        "created" => Ok(ChangeAction::Created),
        "changed" => Ok(ChangeAction::Changed),
        "deleted" => Ok(ChangeAction::Deleted),
        _ => Err(corrupted(ENTRY, id, "its action is none the journal knows")),
    }
}

/// The source of a row, none when it holds none.
fn source_of(id: &str, source: Option<&str>) -> Result<Option<Source>, sqlx::Error> {
    source
        .map(|word| {
            Source::of_word(word)
                .ok_or_else(|| corrupted(ENTRY, id, "its source is none the journal knows"))
        })
        .transpose()
}

/// The identifier of a write a column of a row holds, none when it holds none.
fn write_of(column: &str, write: Option<&str>) -> Result<Option<WriteId>, sqlx::Error> {
    write
        .map(|write| column_id_of(ENTRY, column, write).map(WriteId::new))
        .transpose()
}

/// The fields of a row, a JSON list of `{"name", "before"?, "after"?}`.
fn fields_of(id: &str, fields: &str) -> Result<Vec<FieldChange>, sqlx::Error> {
    let unread = || corrupted(ENTRY, id, "its fields are not a list of named fields");
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(fields) else {
        return Err(unread());
    };
    list.iter()
        .map(|field| {
            let name = field
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(unread)?;
            Ok(FieldChange::with_values(
                name,
                field.get("before").cloned(),
                field.get("after").cloned(),
            ))
        })
        .collect()
}

/// The entry a row keeps, built by the domain.
pub(crate) fn recorded_of(row: EntryRow) -> Result<RecordedEntry, sqlx::Error> {
    let (recording_number, id, happened_at, station, actor_kind, actor_name, object_kind) =
        (row.0, row.1, row.2, row.3, row.4, row.5, row.6);
    let (object_id, action, fields, source) = (row.7, row.8, row.9, row.10);
    let (write, undoes) = (row.11, row.12);
    let entry_id = id_of(ENTRY, &id)?;
    let station = StationId::new(id_of(ENTRY, &station)?);
    let happened_at = DateTime::parse_from_rfc3339(&happened_at)
        .map_err(|_| corrupted(ENTRY, &id, "its time is not in RFC 3339"))?
        .to_utc();
    let change = ObjectChange {
        object_kind,
        object_id,
        action: action_of(&id, &action)?,
        fields: fields_of(&id, &fields)?,
    };
    let actor = actor_of(&id, &actor_kind, actor_name)?;
    let source = source_of(&id, source.as_deref())?;
    let write = write_of("write_id", write.as_deref())?;
    let undoes = write_of("undoes_write_id", undoes.as_deref())?;
    let entry = ChangeEntry::of(entry_id, &actor, station, happened_at, change)
        .map_err(|refusal| corrupted(ENTRY, &id, &refusal.message))?
        .from_source(source)
        .in_write(write)
        .undoing(undoes);
    Ok(RecordedEntry {
        recording_number,
        entry,
    })
}

/// The actor of a grouping of the journal.
fn listed_actor(
    kind: String,
    station: Option<String>,
    name: Option<String>,
) -> Result<ActorKey, sqlx::Error> {
    let unread = || {
        sqlx::Error::Decode(
            "an actor of the change journal is kept with no actor it knows"
                .to_string()
                .into(),
        )
    };
    let station = station
        .map(|station| id_of(ENTRY, &station).map(StationId::new))
        .transpose()?;
    let key = match (kind.as_str(), station, name) {
        ("person", Some(station), None) => ActorKey::Person { station },
        ("assistant", Some(station), Some(name)) => ActorKey::Assistant { station, name },
        ("system", None, Some(name)) => ActorKey::System { name },
        _ => return Err(unread()),
    };
    // Read back through the domain: a name it would not keep (a control character, a line
    // break) names no actor, as a key holding it would. A key it parses is this one.
    match ActorKey::parse(&key.to_string()) {
        Ok(_) => Ok(key),
        Err(_) => Err(unread()),
    }
}

// On the pool of the read unit: each method is one statement, which SQLite runs in a read
// transaction of its own, so it needs no transaction of the read unit.
impl ChangeJournalReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn latest_entries(
        &self,
        asked: EntriesAsked<'_>,
    ) -> Result<Vec<RecordedEntry>, sqlx::Error> {
        let (kind, station, name) = columns_of(asked.actor);
        let count = i64::try_from(asked.count).unwrap_or(i64::MAX);
        let rows: Vec<EntryRow> = sqlx::query_as(LATEST_ENTRIES)
            .bind(asked.before.unwrap_or(i64::MAX))
            .bind(kind)
            .bind(station)
            .bind(name)
            .bind(count)
            .fetch_all(self.pool())
            .await?;
        rows.into_iter().map(recorded_of).collect()
    }

    async fn latest_writes(
        &self,
        asked: WritesAsked<'_>,
    ) -> Result<Vec<JournalWrite>, sqlx::Error> {
        let (kind, station, name) = columns_of(asked.actor);
        let count = i64::try_from(asked.count).unwrap_or(i64::MAX);
        let holding = asked
            .holding
            .map(|found| Value::from(found.to_vec()).to_string());
        let rows: Vec<EntryRow> = sqlx::query_as(LATEST_WRITES)
            .bind(asked.before.unwrap_or(i64::MAX))
            .bind(kind)
            .bind(station)
            .bind(name)
            .bind(count)
            .bind(holding)
            .fetch_all(self.pool())
            .await?;
        let read = rows
            .into_iter()
            .map(recorded_of)
            .collect::<Result<Vec<RecordedEntry>, _>>()?;
        let mut writes = JournalWrite::of_the_latest(read);
        writes.truncate(asked.count);
        Ok(writes)
    }

    async fn entry_values_at(
        &self,
        asked: &[ValueAsked],
    ) -> Result<Vec<Option<Value>>, sqlx::Error> {
        let list: Vec<Value> = asked
            .iter()
            .map(|one| {
                json!({
                    "kind": one.object_kind,
                    "id": one.object_id,
                    "field": one.field,
                    "at": one.at_or_before,
                })
            })
            .collect();
        let rows: Vec<(i64, Option<String>)> = sqlx::query_as(VALUES_AT)
            .bind(Value::Array(list).to_string())
            .fetch_all(self.pool())
            .await?;
        rows.into_iter()
            .map(|(_, found)| {
                found
                    .map(|value| serde_json::from_str(&value))
                    .transpose()
                    .map_err(|_| {
                        sqlx::Error::Decode(
                            "a value of the change journal is not JSON"
                                .to_string()
                                .into(),
                        )
                    })
            })
            .collect()
    }

    async fn naming_values(
        &self,
        fields: &[NamingField],
    ) -> Result<Vec<EntryNamingValues>, sqlx::Error> {
        let list: Vec<Value> = fields
            .iter()
            .map(|naming| json!({ "kind": naming.object_kind, "field": naming.field }))
            .collect();
        let rows: Vec<NamingValueRow> = sqlx::query_as(NAMING_VALUES)
            .bind(Value::Array(list).to_string())
            .fetch_all(self.pool())
            .await?;
        let mut entries: Vec<EntryNamingValues> = Vec::new();
        for (recording_number, object_kind, object_id, field, value) in rows {
            let value = value
                .map(|value| serde_json::from_str(&value))
                .transpose()
                .map_err(|_| {
                    sqlx::Error::Decode("a value of the change journal is not JSON".into())
                })?;
            let entry = match entries.last_mut() {
                Some(last) if last.recording_number == recording_number => last,
                _ => {
                    entries.push(EntryNamingValues {
                        recording_number,
                        object_kind,
                        object_id,
                        values: Vec::new(),
                    });
                    entries.last_mut().expect("the entry just pushed")
                }
            };
            if let Some(field) = field {
                entry.values.push((field, value));
            }
        }
        Ok(entries)
    }

    async fn undos_of(&self, writes: &[WriteId]) -> Result<Vec<UndoOfAWrite>, sqlx::Error> {
        let asked: Vec<Value> = writes
            .iter()
            .map(|write| Value::from(write.to_string()))
            .collect();
        let rows: Vec<(String, String)> = sqlx::query_as(UNDOS_OF)
            .bind(Value::Array(asked).to_string())
            .fetch_all(self.pool())
            .await?;
        rows.into_iter()
            .map(|(undo, undone)| {
                let read = |column: &str, write: &str| {
                    write_of(column, Some(write))?
                        .ok_or_else(|| sqlx::Error::Decode("an undo names no write".into()))
                };
                Ok(UndoOfAWrite {
                    undo: read("write_id", &undo)?,
                    undone: read("undoes_write_id", &undone)?,
                })
            })
            .collect()
    }

    async fn latest_entries_of_the_objects(
        &self,
        object_kind: &str,
        object_ids: &[String],
    ) -> Result<Vec<RecordedEntry>, sqlx::Error> {
        if object_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = serde_json::to_string(object_ids).expect("identifiers are written as JSON");
        let rows: Vec<EntryRow> = sqlx::query_as(LATEST_OF_THE_OBJECTS)
            .bind(object_kind)
            .bind(ids)
            .fetch_all(self.pool())
            .await?;
        rows.into_iter().map(recorded_of).collect()
    }

    async fn latest_entries_holding(
        &self,
        object_kind: &str,
        object_ids: &[String],
        fields: &[&str],
    ) -> Result<Vec<RecordedEntry>, sqlx::Error> {
        if object_ids.is_empty() || fields.is_empty() {
            return Ok(Vec::new());
        }
        let ids = serde_json::to_string(object_ids).expect("identifiers are written as JSON");
        let fields = serde_json::to_string(fields).expect("names are written as JSON");
        let rows: Vec<EntryRow> = sqlx::query_as(LATEST_HOLDING)
            .bind(object_kind)
            .bind(ids)
            .bind(fields)
            .fetch_all(self.pool())
            .await?;
        rows.into_iter().map(recorded_of).collect()
    }

    async fn latest_entries_of_what_is_owned(
        &self,
        object_kind: &str,
        owner_field: &str,
        owners: &[String],
    ) -> Result<Vec<OwnedEntry>, sqlx::Error> {
        if owners.is_empty() {
            return Ok(Vec::new());
        }
        let owners = serde_json::to_string(owners).expect("identifiers are written as JSON");
        let rows: Vec<OwnedRow> = sqlx::query_as(LATEST_OF_WHAT_IS_OWNED)
            .bind(object_kind)
            .bind(owner_field)
            .bind(owners)
            .fetch_all(self.pool())
            .await?;
        rows.into_iter()
            .map(|row| {
                let (owner, entry) = owned_of(row);
                Ok(OwnedEntry {
                    owner,
                    latest: recorded_of(entry)?,
                })
            })
            .collect()
    }

    async fn entry_actors(&self) -> Result<Vec<ActorWithItsWrites>, sqlx::Error> {
        let rows: Vec<(String, Option<String>, Option<String>, i64)> =
            sqlx::query_as(ENTRY_ACTORS).fetch_all(self.pool()).await?;
        rows.into_iter()
            .map(|(kind, station, name, count)| {
                Ok(ActorWithItsWrites {
                    actor: listed_actor(kind, station, name)?,
                    write_count: u64::try_from(count).map_err(|_| {
                        sqlx::Error::Decode("a count of writes is below zero".into())
                    })?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{LATEST_OF_THE_OBJECTS, LATEST_WRITES, NAMING_VALUES, VALUES_AT};
    use crate::Database;

    /// The statements leave out the askings by the kind the journal knows as asked, written in
    /// them as a literal.
    #[test]
    fn an_asking_is_left_out_by_the_kind_the_journal_knows_as_asked() {
        assert_eq!(comptoir_journal::ASKED_OBJECT_KIND, "request");
        assert!(LATEST_WRITES.contains("object_kind = 'request' AND entry.action = 'created'"));
    }

    /// The latest writes are read by walking the journal back on its rowid, one entry at a time,
    /// never by a scan of the journal: the plan of the statement the reading ships.
    #[tokio::test]
    async fn the_latest_writes_are_read_on_the_rowid_never_by_a_scan_of_the_journal() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {LATEST_WRITES}"
        )))
        .fetch_all(database.pool())
        .await
        .expect("the plan");

        let details: Vec<String> = plan.into_iter().map(|(_, _, _, detail)| detail).collect();
        assert!(
            details.iter().all(
                |detail| !detail.starts_with("SCAN entry") && !detail.starts_with("SCAN older")
            ),
            "{details:#?}"
        );
    }

    /// With a search, the writes are read on the rowid as well, and the list of the entries it
    /// found is read once into an index, never once per entry walked (CPT-16.19).
    #[tokio::test]
    async fn the_writes_a_search_found_are_read_on_the_rowid_the_list_of_its_entries_read_once() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {LATEST_WRITES}"
        )))
        .bind(i64::MAX)
        .bind(None::<String>)
        .bind(None::<String>)
        .bind(None::<String>)
        .bind(50)
        .bind("[1,2]")
        .fetch_all(database.pool())
        .await
        .expect("the plan");

        let details: Vec<String> = plan.into_iter().map(|(_, _, _, detail)| detail).collect();
        assert!(
            details
                .iter()
                .all(|detail| !detail.starts_with("SCAN entry")
                    && !detail.starts_with("SCAN older")
                    && !detail.starts_with("CORRELATED LIST SUBQUERY")),
            "{details:#?}"
        );
        assert!(
            details
                .iter()
                .any(|detail| detail.starts_with("LIST SUBQUERY")),
            "{details:#?}"
        );
    }

    /// The list of the fields that name is read once, materialized, and looked up through an
    /// index of its own: never once per field of an entry (CPT-16.19).
    #[tokio::test]
    async fn the_fields_that_name_are_read_once_never_once_per_field_of_an_entry() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {NAMING_VALUES}"
        )))
        .bind(r#"[{"kind":"article","field":"name"}]"#)
        .fetch_all(database.pool())
        .await
        .expect("the plan");

        let details: Vec<String> = plan.into_iter().map(|(_, _, _, detail)| detail).collect();
        assert!(
            details
                .iter()
                .all(|detail| !detail.starts_with("CORRELATED")),
            "{details:#?}"
        );
        assert!(
            details
                .iter()
                .any(|detail| detail.starts_with("MATERIALIZE named")),
            "{details:#?}"
        );
    }

    /// The values asked are read on the index of the entries by object, never by a scan of the
    /// journal: the plan of the statement the reading ships.
    #[tokio::test]
    async fn the_values_asked_are_read_on_the_index_of_the_entries_by_object() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {VALUES_AT}"
        )))
        .bind("[]")
        .fetch_all(database.pool())
        .await
        .expect("the plan");

        let details: Vec<String> = plan.into_iter().map(|(_, _, _, detail)| detail).collect();
        assert_eq!(
            details,
            [
                "SCAN asked VIRTUAL TABLE INDEX 1:",
                "CORRELATED SCALAR SUBQUERY 1",
                "SEARCH entry USING INDEX change_entry_by_object (object_kind=? AND object_id=? AND recording_number<?)",
                "SCAN told VIRTUAL TABLE INDEX 1:",
                "USE TEMP B-TREE FOR ORDER BY",
            ]
        );
    }

    /// The latest entry of each object asked is found on the index of the entries by object,
    /// then read by its recording number: never by a scan of the journal (CPT-16.5).
    #[tokio::test]
    async fn the_latest_entries_of_objects_are_read_on_the_index_of_the_entries_by_object() {
        let folder = tempfile::TempDir::with_prefix("comptoir-test-").expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");

        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {LATEST_OF_THE_OBJECTS}"
        )))
        .bind("request")
        .bind("[]")
        .fetch_all(database.pool())
        .await
        .expect("the plan");

        let details: Vec<String> = plan.into_iter().map(|(_, _, _, detail)| detail).collect();
        assert_eq!(
            details,
            [
                "SCAN asked VIRTUAL TABLE INDEX 1:",
                "SEARCH entry USING INTEGER PRIMARY KEY (rowid=?)",
                "CORRELATED SCALAR SUBQUERY 1",
                "SEARCH latest USING COVERING INDEX change_entry_by_object (object_kind=? AND object_id=?)",
            ]
        );
    }
}
