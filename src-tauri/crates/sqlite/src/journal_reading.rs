//! The reading of the change journal on SQLite, outside any write unit, in the table
//! `change_entry` (migration 0001) and its index of the entries by object (migration 0009). Each
//! method is one statement, so one read transaction of its own, whatever it is asked: a page of
//! the journal asks one statement for its entries and one per level of the names of their
//! objects, never one per entry. An entry is built by the domain again when it is read: a row the
//! domain refuses fails the read, naming the entry and never a value of the row.

use chrono::DateTime;
use comptoir_journal::{
    Actor, ActorKey, ActorWithItsEntries, ChangeAction, ChangeEntry, ChangeJournalReading,
    EntriesAsked, FieldChange, ObjectChange, RecordedEntry, Source, StationId, ValueAsked, WriteId,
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
/// and its name, the one whose latest entry was recorded last first: one grouping of the whole
/// journal, a cost accepted at a tea room's volume.
const ENTRY_ACTORS: &str = concat!(
    "SELECT actor_kind, CASE actor_kind WHEN 'system' THEN NULL ELSE station_id END, actor_name, ",
    "count(*) FROM change_entry ",
    "GROUP BY actor_kind, CASE actor_kind WHEN 'system' THEN NULL ELSE station_id END, actor_name ",
    "ORDER BY max(recording_number) DESC"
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

    async fn entry_actors(&self) -> Result<Vec<ActorWithItsEntries>, sqlx::Error> {
        let rows: Vec<(String, Option<String>, Option<String>, i64)> =
            sqlx::query_as(ENTRY_ACTORS).fetch_all(self.pool()).await?;
        rows.into_iter()
            .map(|(kind, station, name, count)| {
                Ok(ActorWithItsEntries {
                    actor: listed_actor(kind, station, name)?,
                    entry_count: u64::try_from(count).map_err(|_| {
                        sqlx::Error::Decode("a count of entries is below zero".into())
                    })?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::VALUES_AT;
    use crate::Database;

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
}
