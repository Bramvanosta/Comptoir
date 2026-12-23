//! The requests to validate on SQLite (CPT-16.10), in the table `request` (migration 0032), read
//! back through the domain: a row the domain refuses, what it asks without a field the domain reads
//! or a time that is not one, is a corrupted one, whose read fails rather than give a request half
//! read. They are kept in the write unit of every context, so that an acceptance and the write its
//! operation makes are one unit; a unit holds the lock of writing from its first statement (`BEGIN
//! IMMEDIATE`), so a read for a change is a plain read, and the journal they read inside a unit is
//! read on the unit's connection, as it stands with what the unit wrote.

use chrono::{DateTime, SecondsFormat, Utc};
use comptoir_journal::{OwnedBy, RecordedEntry, StationId, WriteId};
use comptoir_kernel::{Amount, CalendarDay, RatioWireForm};
use comptoir_requests::{
    Asked, AskedPrice, JournalObject, LaterEntriesReading, Request, RequestDecision, RequestId,
    RequestReading, RequestRepository, RequestState, RequestStateKind,
};
use serde_json::{Map, Value, json};
use sqlx::{Executor, Sqlite};

use crate::journal_reading::{EntryRow, recorded_of};
use crate::rows::{corrupted, id_of};
use crate::{SqliteStores, SqliteWriteUnit};

/// The object a failure of a row names.
const REQUEST: &str = "request";

/// The columns of a request, in the order of the statements: its identifier, who asked it, its
/// station, its time, its write, its check, what it asks (the word and the object), what it is
/// about (three lists), and its state with the time and the write of its decision.
type RequestRow = (
    String,
    String,
    String,
    String,
    String,
    i64,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
);

/// The statement that reads requests, its columns in the order of `RequestRow`, followed by what it
/// is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_requests {
    ($rest:literal) => {
        concat!(
            "SELECT id, asked_by, station_id, asked_at, asked_in, asked_after, asks, asked, ",
            "objects, named, referenced, state, decided_at, decided_in FROM request ",
            $rest
        )
    };
}

/// A time as the table keeps it: RFC 3339 in UTC with nine digits, so that the texts sort as the
/// times.
fn written(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

/// What a request asks, as the column `asked` keeps it.
fn asked_of(asks: &Asked) -> Value {
    match asks {
        Asked::Deletion { object } => json!({ "objectKind": object.kind, "objectId": object.id }),
        Asked::SupplierPrices {
            supplier_id,
            day,
            prices,
        } => {
            let prices: Vec<Value> = prices
                .iter()
                .map(|price| {
                    let amount = RatioWireForm::of(price.amount.euros());
                    json!({
                        "offerId": price.offer_id.to_string(),
                        "amountNumerator": amount.numerator,
                        "amountDenominator": amount.denominator,
                    })
                })
                .collect();
            json!({
                "supplierId": supplier_id.to_string(),
                "day": day.to_string(),
                "prices": prices,
            })
        }
        Asked::WholeRecipe { recipe } => json!({ "recipe": recipe }),
        Asked::Merge {
            merged_article_id,
            kept_article_id,
            preferred_offer_id,
        } => json!({
            "mergedArticleId": merged_article_id.to_string(),
            "keptArticleId": kept_article_id.to_string(),
            "preferredOfferId": preferred_offer_id.map(|id| id.to_string()),
        }),
        Asked::Dose { article_id, dose } => json!({
            "articleId": article_id.to_string(),
            "dose": dose,
        }),
    }
}

/// An identifier a request's row keeps, written in lower case with hyphens as the application writes
/// it; any other text is said by `said`, naming the request and `what`, never the text.
fn uuid_in(
    text: &str,
    what: &str,
    said: &dyn Fn(&str) -> sqlx::Error,
) -> Result<uuid::Uuid, sqlx::Error> {
    uuid::Uuid::parse_str(text)
        .ok()
        .filter(|id| id.hyphenated().to_string() == text)
        .ok_or_else(|| said(&format!("{what} is not a UUID")))
}

/// The fields of the object a request's row keeps, each read once by `take` or refused.
struct Fields<'a> {
    fields: Map<String, Value>,
    said: &'a dyn Fn(&str) -> sqlx::Error,
}

impl Fields<'_> {
    fn take(&mut self, name: &str) -> Result<Value, sqlx::Error> {
        self.fields
            .remove(name)
            .ok_or_else(|| (self.said)(&format!("what it asks holds no {name}")))
    }

    fn text(&mut self, name: &str) -> Result<String, sqlx::Error> {
        match self.take(name)? {
            Value::String(text) => Ok(text),
            _ => Err((self.said)(&format!(
                "the {name} of what it asks is no text"
            ))),
        }
    }

    fn id(&mut self, name: &str) -> Result<uuid::Uuid, sqlx::Error> {
        let text = self.text(name)?;
        uuid_in(&text, &format!("the {name} of what it asks"), self.said)
    }

    /// Refused when a field was left unread.
    fn done(self) -> Result<(), sqlx::Error> {
        match self.fields.keys().next() {
            None => Ok(()),
            Some(name) => Err((self.said)(&format!("what it asks holds {name}, unknown"))),
        }
    }
}

/// What a request asks, read from its word and its object.
fn asks_of(
    word: &str,
    asked: &str,
    said: &dyn Fn(&str) -> sqlx::Error,
) -> Result<Asked, sqlx::Error> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(asked) else {
        return Err(said("what it asks is no JSON object"));
    };
    let mut fields = Fields { fields, said };
    let asks = match word {
        "deletion" => Asked::Deletion {
            object: JournalObject {
                kind: fields.text("objectKind")?,
                id: fields.text("objectId")?,
            },
        },
        "supplier-prices" => {
            let supplier_id = fields.id("supplierId")?;
            let day = CalendarDay::parse(&fields.text("day")?)
                .map_err(|_| said("the day of its prices is no day"))?;
            let Value::Array(listed) = fields.take("prices")? else {
                return Err(said("its prices are no list"));
            };
            let prices = listed
                .into_iter()
                .map(|price| price_of(price, said))
                .collect::<Result<Vec<_>, _>>()?;
            Asked::SupplierPrices {
                supplier_id,
                day,
                prices,
            }
        }
        "whole-recipe" => Asked::WholeRecipe {
            recipe: fields.take("recipe")?,
        },
        "merge" => Asked::Merge {
            merged_article_id: fields.id("mergedArticleId")?,
            kept_article_id: fields.id("keptArticleId")?,
            preferred_offer_id: match fields.take("preferredOfferId")? {
                Value::Null => None,
                Value::String(text) => Some(uuid_in(&text, "its preferredOfferId", said)?),
                _ => return Err(said("its preferred offer is no identifier")),
            },
        },
        "dose" => Asked::Dose {
            article_id: fields.id("articleId")?,
            dose: match fields.take("dose")? {
                dose @ Value::Object(_) => dose,
                _ => return Err(said("the dose it asks is no JSON object")),
            },
        },
        _ => return Err(said("what it asks is of no known kind")),
    };
    fields.done()?;
    Ok(asks)
}

/// One price of the prices of a supplier, as `asked_of` writes it.
fn price_of(price: Value, said: &dyn Fn(&str) -> sqlx::Error) -> Result<AskedPrice, sqlx::Error> {
    let Value::Object(fields) = price else {
        return Err(said("a price it asks is no JSON object"));
    };
    let mut fields = Fields { fields, said };
    let offer_id = fields.id("offerId")?;
    let amount = RatioWireForm {
        numerator: fields.text("amountNumerator")?,
        denominator: fields.text("amountDenominator")?,
    }
    .read()
    .map_err(|refusal| said(&format!("the amount of a price: {}", refusal.message)))?;
    fields.done()?;
    Ok(AskedPrice {
        offer_id,
        amount: Amount::of_euros(amount),
    })
}

/// The objects a request is about, as the column `objects` keeps them.
fn objects_of(objects: &[JournalObject]) -> String {
    let listed: Vec<Value> = objects
        .iter()
        .map(|object| json!({ "kind": object.kind, "id": object.id }))
        .collect();
    Value::Array(listed).to_string()
}

fn objects_read(
    text: &str,
    said: &dyn Fn(&str) -> sqlx::Error,
) -> Result<Vec<JournalObject>, sqlx::Error> {
    let Ok(Value::Array(listed)) = serde_json::from_str::<Value>(text) else {
        return Err(said("its objects are no list"));
    };
    listed
        .into_iter()
        .map(|object| {
            let Value::Object(fields) = object else {
                return Err(said("one of its objects is no JSON object"));
            };
            let mut fields = Fields { fields, said };
            let object = JournalObject {
                kind: fields.text("kind")?,
                id: fields.text("id")?,
            };
            fields.done()?;
            Ok(object)
        })
        .collect()
}

fn ids_read(
    text: &str,
    what: &str,
    said: &dyn Fn(&str) -> sqlx::Error,
) -> Result<Vec<String>, sqlx::Error> {
    let Ok(Value::Array(listed)) = serde_json::from_str::<Value>(text) else {
        return Err(said(&format!("its {what} identifiers are no list")));
    };
    listed
        .into_iter()
        .map(|id| match id {
            Value::String(id) => Ok(id),
            _ => Err(said(&format!("one of its {what} identifiers is no text"))),
        })
        .collect()
}

fn time_read(text: &str, said: &dyn Fn(&str) -> sqlx::Error) -> Result<DateTime<Utc>, sqlx::Error> {
    DateTime::parse_from_rfc3339(text)
        .map(|at| at.to_utc())
        .map_err(|_| said("a time it keeps is not in RFC 3339"))
}

/// The request a row holds, through the domain.
fn request_of(row: RequestRow) -> Result<Request, sqlx::Error> {
    let (id, asked_by, station, asked_at, asked_in, asked_after, asks, asked) =
        (row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7);
    let (objects, named, referenced, state, decided_at, decided_in) =
        (row.8, row.9, row.10, row.11, row.12, row.13);
    // The identifier first: a failure that names the request names an identifier the domain
    // takes, never the text of a row kept past the checks.
    let id: RequestId = id_of(REQUEST, &id)?.into();
    let shown = id.to_string();
    let said = |why: &str| corrupted(REQUEST, &shown, why);
    let state = match (state.as_str(), decided_at, decided_in) {
        ("waiting", None, None) => RequestState::Waiting,
        ("accepted", Some(at), Some(write)) => RequestState::Accepted {
            at: time_read(&at, &said)?,
            write: WriteId::new(uuid_in(&write, "its decided_in", &said)?),
        },
        ("refused", Some(at), None) => RequestState::Refused {
            at: time_read(&at, &said)?,
        },
        _ => return Err(said("its state is none the domain knows")),
    };
    Ok(Request {
        id,
        asked_by,
        station: StationId::new(uuid_in(&station, "its station_id", &said)?),
        asked_at: time_read(&asked_at, &said)?,
        asked_in: WriteId::new(uuid_in(&asked_in, "its asked_in", &said)?),
        asked_after,
        asks: asks_of(&asks, &asked, &said)?,
        objects: objects_read(&objects, &said)?,
        named: ids_read(&named, "named", &said)?,
        referenced: ids_read(&referenced, "referenced", &said)?,
        state,
    })
}

/// The columns of the state of a request: its word, the time and the write of its decision.
fn state_columns(state: &RequestState) -> (&'static str, Option<String>, Option<String>) {
    match state {
        RequestState::Waiting => ("waiting", None, None),
        RequestState::Accepted { at, write } => {
            ("accepted", Some(written(*at)), Some(write.to_string()))
        }
        RequestState::Refused { at } => ("refused", Some(written(*at)), None),
    }
}

async fn waiting_requests<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Request>, sqlx::Error> {
    let rows: Vec<RequestRow> = sqlx::query_as(select_requests!(
        "WHERE state = 'waiting' ORDER BY asked_at, position"
    ))
    .fetch_all(executor)
    .await?;
    rows.into_iter().map(request_of).collect()
}

async fn requests_in<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    states: &[RequestStateKind],
) -> Result<Vec<Request>, sqlx::Error> {
    // The words of the states, a JSON list bound as one value: the statement is written once.
    let words: Vec<&str> = states.iter().map(|state| state.word()).collect();
    let rows: Vec<RequestRow> = sqlx::query_as(select_requests!(
        "WHERE state IN (SELECT value FROM json_each(?)) \
         ORDER BY state <> 'waiting', \
         CASE WHEN state = 'waiting' THEN asked_at END, \
         CASE WHEN state = 'waiting' THEN position END, \
         decided_at DESC, position DESC"
    ))
    .bind(json!(words).to_string())
    .fetch_all(executor)
    .await?;
    rows.into_iter().map(request_of).collect()
}

async fn request_of_id<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: RequestId,
) -> Result<Option<Request>, sqlx::Error> {
    let row: Option<RequestRow> = sqlx::query_as(select_requests!("WHERE id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    row.map(request_of).transpose()
}

/// The requests read at each call, outside any unit, each read its own read transaction.
impl RequestReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn waiting_requests(&self) -> Result<Vec<Request>, sqlx::Error> {
        waiting_requests(self.pool()).await
    }

    async fn requests_in(&self, states: &[RequestStateKind]) -> Result<Vec<Request>, sqlx::Error> {
        requests_in(self.pool(), states).await
    }

    async fn find_request(&self, id: RequestId) -> Result<Option<Request>, sqlx::Error> {
        request_of_id(self.pool(), id).await
    }
}

/// The write lock of the unit keeps the requests from any other change.
impl RequestRepository for SqliteStores {
    type Error = sqlx::Error;

    /// The request takes the position after every one kept, which the write lock of the unit holds
    /// free until it ends. An identifier another request has is refused by the table: a failure.
    async fn add_request(&mut self, request: &Request) -> Result<(), sqlx::Error> {
        let (state, decided_at, decided_in) = state_columns(&request.state);
        let named = Value::from(request.named.clone()).to_string();
        let referenced = Value::from(request.referenced.clone()).to_string();
        sqlx::query(
            "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
             asked_after, asks, asked, objects, named, referenced, state, decided_at, decided_in) \
             VALUES (?, (SELECT coalesce(max(position), 0) + 1 FROM request), ?, ?, ?, ?, ?, ?, \
             ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(request.id.to_string())
        .bind(&request.asked_by)
        .bind(request.station.uuid().hyphenated().to_string())
        .bind(written(request.asked_at))
        .bind(request.asked_in.to_string())
        .bind(request.asked_after)
        .bind(request.asks.word())
        .bind(asked_of(&request.asks).to_string())
        .bind(objects_of(&request.objects))
        .bind(named)
        .bind(referenced)
        .bind(state)
        .bind(decided_at)
        .bind(decided_in)
        .execute(self.connection())
        .await?;
        Ok(())
    }

    async fn find_request_for_change(
        &mut self,
        id: RequestId,
    ) -> Result<Option<Request>, sqlx::Error> {
        request_of_id(self.connection(), id).await
    }

    /// Only a waiting request takes the decision: the statement changes no other, and the table
    /// refuses that a decided one changes.
    async fn decide_request(
        &mut self,
        id: RequestId,
        state: &RequestState,
    ) -> Result<RequestDecision, sqlx::Error> {
        let (word, decided_at, decided_in) = state_columns(state);
        let decided = sqlx::query(
            "UPDATE request SET state = ?, decided_at = ?, decided_in = ? \
             WHERE id = ? AND state = 'waiting'",
        )
        .bind(word)
        .bind(decided_at)
        .bind(decided_in)
        .bind(id.to_string())
        .execute(self.connection())
        .await?;
        if decided.rows_affected() == 1 {
            return Ok(RequestDecision::Decided);
        }
        let kept: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM request WHERE id = ?)")
            .bind(id.to_string())
            .fetch_one(self.connection())
            .await?;
        Ok(if kept {
            RequestDecision::NoLongerWaiting
        } else {
            RequestDecision::UnknownRequest
        })
    }
}

/// The columns of an entry, in the order of `EntryRow`, of the table `change_entry` as `e`.
macro_rules! entry_columns {
    () => {
        concat!(
            "e.recording_number, e.id, e.happened_at, e.station_id, e.actor_kind, e.actor_name, ",
            "e.object_kind, e.object_id, e.action, e.fields, e.source, e.write_id, e.undoes_write_id"
        )
    };
}

/// The entries recorded after a number (`?2`) of an object of one of the identifiers of a JSON
/// list (`?1`), whatever its kind: a seek on the index of the entries by object identifier for
/// each.
pub(crate) const OF_THE_IDS_AFTER: &str = concat!(
    "SELECT ",
    entry_columns!(),
    " FROM change_entry AS e WHERE e.object_id IN (SELECT value FROM json_each(?1)) ",
    "AND e.recording_number > ?2"
);

/// The entries of a kind (`?1`) recorded after a number (`?2`) whose field of a name (`?3`) holds,
/// before or after, one of the identifiers of a JSON list (`?4`): those that name one of them as
/// their owner. A seek on the index of the entries by kind, from the number on.
pub(crate) const NAMING_AN_OWNER_AFTER: &str = concat!(
    "SELECT ",
    entry_columns!(),
    " FROM change_entry AS e WHERE e.object_kind = ?1 AND e.recording_number > ?2 ",
    "AND EXISTS (SELECT 1 FROM json_each(e.fields) AS f ",
    "WHERE json_extract(f.value, '$.name') = ?3 ",
    "AND (json_extract(f.value, '$.before') IN (SELECT value FROM json_each(?4)) ",
    "OR json_extract(f.value, '$.after') IN (SELECT value FROM json_each(?4))))"
);

/// The entries recorded after a number (`?2`) of the writes an undo joins to those of a JSON list
/// (`?1`), whichever way: the undos of a write, the write an undo undoes, and in turn those of each
/// write so joined, so that the use case nets every write with its undos as the journal holds them,
/// also a write about other objects that an undo about the request's undoes. Each step a seek on
/// the index of the entries by the write they undo or by their write, from the number on; a write
/// recorded before writes were kept is never one of the entries after a request's check, which came
/// after them.
pub(crate) const JOINED_BY_UNDOS_AFTER: &str = concat!(
    "WITH RECURSIVE joined(write) AS (",
    "SELECT value FROM json_each(?1) ",
    "UNION SELECT u.write_id FROM change_entry AS u JOIN joined ON u.undoes_write_id = joined.write ",
    "WHERE u.recording_number > ?2 ",
    "UNION SELECT d.undoes_write_id FROM change_entry AS d JOIN joined ON d.write_id = joined.write ",
    "WHERE d.undoes_write_id IS NOT NULL AND d.recording_number > ?2) ",
    "SELECT ",
    entry_columns!(),
    " FROM change_entry AS e WHERE e.write_id IN (SELECT write FROM joined) ",
    "AND e.recording_number > ?2"
);

/// What the asking and the acceptance of a request read of the journal, on the unit's connection.
impl LaterEntriesReading for SqliteStores {
    type Error = sqlx::Error;

    async fn last_recording_number(&mut self) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar("SELECT coalesce(max(recording_number), 0) FROM change_entry")
            .fetch_one(self.connection())
            .await
    }

    /// The entries after `after` of an object of one of the identifiers of the request, its
    /// objects', named and referenced, whatever their kinds; those of a kind of `owned` that name
    /// one of its objects or named identifiers by their field; and those of the writes an undo joins
    /// to theirs, whichever way and in turn. Each read on an index, from `after` on.
    async fn entries_after(
        &mut self,
        after: i64,
        request: &Request,
        owned: &[OwnedBy],
    ) -> Result<Vec<RecordedEntry>, sqlx::Error> {
        let owners: Vec<&str> = request
            .objects
            .iter()
            .map(|object| object.id.as_str())
            .chain(request.named.iter().map(String::as_str))
            .collect();
        let ids: Vec<&str> = owners
            .iter()
            .copied()
            .chain(request.referenced.iter().map(String::as_str))
            .collect();
        let owners = Value::from(owners).to_string();
        let mut rows: Vec<EntryRow> = sqlx::query_as(OF_THE_IDS_AFTER)
            .bind(Value::from(ids).to_string())
            .bind(after)
            .fetch_all(self.connection())
            .await?;
        for owner in owned {
            let naming: Vec<EntryRow> = sqlx::query_as(NAMING_AN_OWNER_AFTER)
                .bind(owner.object_kind)
                .bind(after)
                .bind(owner.field)
                .bind(&owners)
                .fetch_all(self.connection())
                .await?;
            rows.extend(naming);
        }
        // The write of an entry kept before writes were: the entry alone.
        let mut writes: Vec<&str> = rows
            .iter()
            .map(|row| row.11.as_deref().unwrap_or(&row.1))
            .collect();
        writes.sort_unstable();
        writes.dedup();
        let joined: Vec<EntryRow> = sqlx::query_as(JOINED_BY_UNDOS_AFTER)
            .bind(Value::from(writes).to_string())
            .bind(after)
            .fetch_all(self.connection())
            .await?;
        rows.extend(joined);
        rows.sort_by_key(|row| row.0);
        rows.dedup_by_key(|row| row.0);
        rows.into_iter().map(recorded_of).collect()
    }
}

#[cfg(test)]
mod tests {
    //! The plans SQLite makes for what the acceptance of a request reads of the journal: each a
    //! seek on an index from the recording number on, never a scan of the journal, which grows
    //! with every write of the station.

    use tempfile::TempDir;

    use super::{JOINED_BY_UNDOS_AFTER, NAMING_AN_OWNER_AFTER, OF_THE_IDS_AFTER};
    use crate::Database;

    /// The steps of the plan of `statement`, given the values of its parameters.
    async fn plan_of(database: &Database, statement: &str, binds: &[&str]) -> Vec<String> {
        let mut query = sqlx::query_as::<_, (i64, i64, i64, String)>(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {statement}"
        )));
        for bind in binds {
            query = query.bind(*bind);
        }
        let rows = query.fetch_all(database.pool()).await.expect("the plan");
        rows.into_iter().map(|row| row.3).collect()
    }

    /// Whether a step reads every row of the journal.
    fn scans_the_journal(step: &str) -> bool {
        ["SCAN e", "SCAN u", "SCAN d", "SCAN change_entry"]
            .iter()
            .any(|scan| step == *scan || step.starts_with(&format!("{scan} ")))
    }

    #[tokio::test]
    async fn the_entries_after_a_check_are_read_on_indexes_never_by_a_scan_of_the_journal() {
        let folder = TempDir::new().expect("a folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let ids = r#"["00000000-0000-4000-8000-000000000a01"]"#;

        let of_the_ids = plan_of(&database, OF_THE_IDS_AFTER, &[ids, "7"]).await;
        let naming = plan_of(
            &database,
            NAMING_AN_OWNER_AFTER,
            &["component", "7", "recipeId", ids],
        )
        .await;
        let joined = plan_of(&database, JOINED_BY_UNDOS_AFTER, &[ids, "7"]).await;

        for (plan, index) in [
            (&of_the_ids, "change_entry_by_object_id"),
            (&naming, "change_entry_by_kind"),
            (&joined, "change_entry_by_undone_write"),
            (&joined, "change_entry_by_write"),
        ] {
            println!("{plan:#?}");
            assert!(
                !plan.iter().any(|step| scans_the_journal(step)),
                "{plan:#?}"
            );
            assert!(
                plan.iter()
                    .any(|step| step.starts_with("SEARCH") && step.contains(index)),
                "{plan:#?}"
            );
        }
        database.close().await;
    }
}
