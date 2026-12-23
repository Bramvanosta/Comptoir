//! The requests to validate on SQLite (CPT-16.10 AC1 to AC3): the contract suite of the requests
//! (`comptoir_requests::testing::contract`), each case on a database of its own, then what holds
//! on SQLite alone: the rows the table refuses, a row the domain refuses, whose read fails, and two
//! acceptances of one request from two connections; the undo of a change since, read whatever the
//! objects of its entries. Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome,
    RecordedEntry, WriteUnit,
};
use comptoir_kernel::Refusal;
use comptoir_requests::testing::contract::{RequestsHarness, recorder};
use comptoir_requests::{
    AcceptRequestPorts, AskRequestPorts, AskRequestRequest, Asked, DecideRequestRequest,
    JournalObject, LaterEntriesReading, REQUEST_OBJECT_KIND, Request, RequestOutcome,
    RequestReading, RequestState, RequestedOperations, accept_request, ask_request,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use serde_json::json;
use uuid::Uuid;

/// The requests on a database of their own, written through the write unit of the product.
pub struct RequestsOnSqlite {
    unit: SqliteWriteUnit,
    database: TestDatabase,
}

impl RequestsHarness for RequestsOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        let database = TestDatabase::new().await;
        let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
        Self { unit, database }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        sqlx::Error::Protocol("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

mod contract {
    use super::RequestsOnSqlite;

    comptoir_requests::requests_contract!(RequestsOnSqlite, #[tokio::test] async);
}

const TART: &str = "00000000-0000-4000-8000-000000000a01";
const REQUEST: u128 = 0x0000_0000_0000_4000_8000_0000_0000_0e01;

fn the_tart() -> JournalObject {
    JournalObject {
        kind: "recipe".to_string(),
        id: TART.to_string(),
    }
}

/// The fake operation of a request: the deletion of its object, journaled, nothing else written.
struct DeletesItsObject;

impl RequestedOperations<SqliteStores> for DeletesItsObject {
    type Error = sqlx::Error;
    type Outcome = ();

    async fn run(
        &self,
        _stores: &mut SqliteStores,
        entries: &mut Entries,
        _actor: &Actor,
        asked: &Asked,
    ) -> Result<Result<(), Refusal<()>>, sqlx::Error> {
        let Asked::Deletion { object } = asked else {
            return Err(sqlx::Error::Protocol("the fake deletes alone".to_string()));
        };
        entries.record(ObjectChange {
            object_kind: object.kind.clone(),
            object_id: object.id.clone(),
            action: ChangeAction::Deleted,
            fields: vec![FieldChange::deleted("name", json!("Tarte exemple"))],
        });
        Ok(Ok(()))
    }
}

/// A database holding the deletion of the tart asked by an assistant, waiting.
async fn a_deletion_asked() -> (RequestsOnSqlite, Request) {
    let harness = RequestsOnSqlite::new(recorder()).await;
    let ids = TheseIds::new([Uuid::from_u128(REQUEST)]);
    let ports = AskRequestPorts {
        writes: &harness.unit,
        ids: &ids,
        operations: &DeletesItsObject,
    };
    let asked = AskRequestRequest {
        asks: Asked::Deletion { object: the_tart() },
        actor: Actor::Assistant {
            name: "Assistant exemple".to_string(),
        },
    };
    let request = ask_request(ports, asked).await.expect("the unit");
    let request = request.expect("the request asked");
    (harness, request)
}

/// Accepts the request through its use case, as the person.
async fn accept_through<
    U: comptoir_journal::WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
>(
    writes: &U,
    request: &Request,
) -> Result<Request, RequestOutcome<()>> {
    let ports = AcceptRequestPorts {
        writes,
        operations: &DeletesItsObject,
        owned: &[],
    };
    let decided = DecideRequestRequest {
        request: request.id,
        actor: Actor::Person,
    };
    let accepted = accept_request(ports, decided).await.expect("the unit");
    accepted
        .map(|decided| decided.request)
        .map_err(|refusal| refusal.outcome)
}

/// The message of a refusal of SQLite, or a panic naming what was let through.
fn refused_with(
    result: Result<sqlx::sqlite::SqliteQueryResult, sqlx::Error>,
    what: &str,
) -> String {
    match result {
        Ok(_) => panic!("{what} was let through"),
        Err(e) => match e.as_database_error() {
            Some(e) => e.message().to_string(),
            None => panic!("{what} is answered otherwise: {e}"),
        },
    }
}

/// AC2: a request accepted, set back to waiting past the application, is refused by the table, as
/// is any other change of it, its removal, so that it is never kept again waiting, and a request
/// that would replace it. The request reads as it was.
#[tokio::test]
async fn ac2_a_request_decided_set_back_to_waiting_past_the_application_is_refused_by_the_table() {
    let (harness, request) = a_deletion_asked().await;
    let accepted = accept_through(&harness.unit, &request)
        .await
        .expect("accepted");
    let pool = harness.database.pool();
    let id = request.id.to_string();

    let back = sqlx::query(
        "UPDATE request SET state = 'waiting', decided_at = NULL, decided_in = NULL WHERE id = ?",
    )
    .bind(&id)
    .execute(pool)
    .await;
    let refused =
        sqlx::query("UPDATE request SET state = 'refused', decided_in = NULL WHERE id = ?")
            .bind(&id)
            .execute(pool)
            .await;
    let replaced = sqlx::query(
        "INSERT OR REPLACE INTO request SELECT id, position, asked_by, station_id, asked_at, \
         asked_in, asked_after, asks, asked, objects, named, referenced, 'waiting', NULL, NULL \
         FROM request WHERE id = ?",
    )
    .bind(&id)
    .execute(pool)
    .await;
    let removed = sqlx::query("DELETE FROM request WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await;

    assert_eq!(
        refused_with(back, "a request set back to waiting"),
        "A request accepted or refused is never changed."
    );
    assert_eq!(
        refused_with(refused, "a request accepted, then refused"),
        "A request accepted or refused is never changed."
    );
    assert_eq!(
        refused_with(replaced, "a request replaced"),
        "A request is never replaced."
    );
    assert_eq!(
        refused_with(removed, "a request removed"),
        "A request is never removed."
    );
    let read = harness
        .unit
        .find_request(request.id)
        .await
        .expect("the request");
    assert_eq!(read, Some(accepted));
}

/// AC2: what a waiting request asks is never changed, and the table refuses a state the domain
/// has not: waiting with a decision, accepted without its write, a word it does not know.
#[tokio::test]
async fn ac2_the_table_refuses_a_change_of_what_is_asked_and_a_state_the_domain_has_not() {
    let (harness, request) = a_deletion_asked().await;
    let pool = harness.database.pool();
    let id = request.id.to_string();

    let asked = sqlx::query("UPDATE request SET asked = '{}' WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await;
    assert_eq!(
        refused_with(asked, "what is asked changed"),
        "What a request asks is never changed."
    );
    let at = "2026-12-04T15:52:00.000000000Z";
    for (state, at) in [
        ("waiting", Some(at)),
        ("accepted", Some(at)),
        ("refused", None),
        ("forgotten", None),
    ] {
        let set = sqlx::query(
            "UPDATE request SET state = ?, decided_at = ?, decided_in = ? WHERE id = ?",
        )
        .bind(state)
        .bind(at)
        .bind(None::<String>)
        .bind(&id)
        .execute(pool)
        .await;
        let message = refused_with(set, state);
        assert!(
            message.contains("CHECK constraint failed"),
            "{state}: {message}"
        );
    }
    let read = harness
        .unit
        .find_request(request.id)
        .await
        .expect("the request");
    assert_eq!(read, Some(request));
}

/// AC2: a row the table keeps but the domain refuses makes its read fail, whether by its identifier
/// or among those waiting, naming the request and why, never its values: what it asks without the
/// identifier of its object, with an article of a merge that is no identifier, or a change of dose
/// that is no object.
#[tokio::test]
async fn ac2_a_row_whose_data_the_domain_refuses_makes_its_read_fail() {
    let id = Uuid::from_u128(REQUEST);
    for (asks, asked, why) in [
        (
            "deletion",
            r#"{"objectKind": "recipe"}"#,
            "what it asks holds no objectId",
        ),
        (
            "merge",
            r#"{"mergedArticleId": "Farine exemple", "keptArticleId": "00000000-0000-4000-8000-000000000c02", "preferredOfferId": null}"#,
            "the mergedArticleId of what it asks is not a UUID",
        ),
        (
            "dose",
            r#"{"articleId": "00000000-0000-4000-8000-000000000c03", "dose": "60"}"#,
            "the dose it asks is no JSON object",
        ),
    ] {
        let harness = RequestsOnSqlite::new(recorder()).await;
        sqlx::query(
            "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
             asked_after, asks, asked, objects, named, referenced, state) VALUES (?, 1, \
             'Assistant exemple', '01930000-0000-7000-8000-000000000001', \
             '2026-12-04T15:40:00.000000000Z', '00000000-0000-4000-8000-000000000f01', 0, ?, ?, \
             '[]', '[]', '[]', 'waiting')",
        )
        .bind(id.to_string())
        .bind(asks)
        .bind(asked)
        .execute(harness.database.pool())
        .await
        .expect("a row the table keeps");

        let by_id = harness.unit.find_request(id.into()).await;
        let waiting = harness.unit.waiting_requests().await;

        for read in [by_id.map(|_| ()), waiting.map(|_| ())] {
            let message = read.expect_err("a read of the row").to_string();
            assert!(
                message.contains(&format!(
                    "the request {id} is kept in a row the domain refuses"
                )) && message.contains(why)
                    && !message.contains("Farine"),
                "{message}"
            );
        }
    }
}

/// AC3: one waiting request accepted by two units on two connections: the first accepts it and
/// makes its write; the second waits for the lock, reads it accepted and is refused as no longer
/// waiting, its unit ending without an error. The journal holds one acceptance.
#[tokio::test]
async fn ac3_one_request_accepted_from_two_connections_is_accepted_once_and_the_second_refused_as_no_longer_waiting()
 {
    let (harness, request) = a_deletion_asked().await;

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| accept_through(holding, &request).await,
        async || accept_through(&harness.unit, &request).await,
    )
    .await;

    let accepted = first.expect("the first acceptance");
    assert!(matches!(accepted.state, RequestState::Accepted { .. }));
    assert_eq!(second, Err(RequestOutcome::NoLongerWaiting));
    let read = harness
        .unit
        .find_request(request.id)
        .await
        .expect("the request");
    assert_eq!(read, Some(accepted.clone()));
    let journaled: Vec<(String, ChangeAction)> = harness
        .database
        .recorded()
        .await
        .into_iter()
        .map(|recorded| {
            let entry = recorded.entry;
            (entry.object_kind().to_string(), entry.action())
        })
        .collect();
    assert_eq!(
        journaled,
        [
            (REQUEST_OBJECT_KIND.to_string(), ChangeAction::Created),
            ("recipe".to_string(), ChangeAction::Deleted),
            (REQUEST_OBJECT_KIND.to_string(), ChangeAction::Changed),
        ]
    );
}

/// A change of an example object, made by the person in a unit of its own, undoing `undone` when
/// given; gives the write of the unit.
async fn a_change(
    harness: &RequestsOnSqlite,
    object: &JournalObject,
    undone: Option<comptoir_journal::WriteId>,
) -> comptoir_journal::WriteId {
    let unit = harness.unit.run(
        &Actor::Person,
        async |_: &mut SqliteStores, entries: &mut Entries| {
            if let Some(undone) = undone {
                entries.undoing(undone);
            }
            entries.record(ObjectChange {
                object_kind: object.kind.clone(),
                object_id: object.id.clone(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed("name", json!("avant"), json!("après"))],
            });
            Ok(Outcome::Commit(entries.write()))
        },
    );
    let write = unit.await.expect("the unit");
    write.expect("the write of the change")
}

/// The entries read after the asking hold the undo of a change since even when the undo's entries
/// are of other objects than the request's, found by the write it undoes: the change and its undo
/// net out, and the request is not stale.
#[tokio::test]
async fn the_undo_of_a_change_since_is_read_whatever_the_objects_of_its_entries() {
    let (harness, request) = a_deletion_asked().await;
    let other = JournalObject {
        kind: "recipe".to_string(),
        id: "00000000-0000-4000-8000-000000000a02".to_string(),
    };
    let changed = a_change(&harness, &the_tart(), None).await;
    let undo = a_change(&harness, &other, Some(changed)).await;

    let read = harness.unit.run(
        &Actor::Person,
        async |stores: &mut SqliteStores, _: &mut Entries| {
            let later = stores
                .entries_after(request.asked_after, &request, &[])
                .await?;
            Ok(Outcome::Undo(later))
        },
    );
    let later = read.await.expect("the entries after");

    let writes: Vec<_> = later
        .iter()
        .map(|recorded| recorded.entry.write())
        .collect();
    assert_eq!(writes, [Some(changed), Some(undo)]);
    assert_eq!(request.changed_since(&later, &[]), None);
}

/// The rows of the requests, every column as SQLite keeps it, in the order of their positions.
async fn request_rows(pool: &sqlx::SqlitePool) -> Vec<Vec<Option<String>>> {
    use sqlx::Row;
    let rows = sqlx::query(
        "SELECT id, CAST(position AS TEXT), asked_by, station_id, asked_at, asked_in, \
         CAST(asked_after AS TEXT), asks, asked, objects, named, referenced, state, decided_at, \
         decided_in FROM request ORDER BY position",
    )
    .fetch_all(pool)
    .await
    .expect("the rows of the requests");
    rows.iter()
        .map(|row| (0..15).map(|at| row.get::<Option<String>, _>(at)).collect())
        .collect()
}

/// The schema of the requests: the statement of the table but its list of what a request asks,
/// its columns, and its index and triggers.
async fn schema_of_the_requests(pool: &sqlx::SqlitePool) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as(
        "SELECT type, name, sql FROM sqlite_master WHERE tbl_name = 'request' \
         AND type IN ('index', 'trigger') ORDER BY type, name",
    )
    .fetch_all(pool)
    .await
    .expect("the index and triggers of the requests")
}

/// A request waiting, its row as `request_rows` reads it, inserted as the table keeps it.
async fn a_request_row(pool: &sqlx::SqlitePool, number: u8, asks: &str, asked: &str) {
    sqlx::query(
        "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
         asked_after, asks, asked, objects, named, referenced, state) VALUES (?, ?, \
         'Assistant exemple', '01930000-0000-7000-8000-000000000001', \
         '2026-12-04T15:40:00.000000000Z', '00000000-0000-4000-8000-000000000f01', 3, ?, ?, \
         '[]', '[]', '[]', 'waiting')",
    )
    .bind(format!("00000000-0000-4000-8000-0000000000{number:02}"))
    .bind(i64::from(number))
    .bind(asks)
    .bind(asked)
    .execute(pool)
    .await
    .map(|_| ())
    .unwrap_or_else(|e| panic!("the request {number}: {e}"));
}

/// CPT-6 (2026-12-23): migration 0044 makes the requests again to take what a change of dose asks.
/// On a database at migration 0043 holding a request waiting and one accepted, every row is as it
/// was, the index and the triggers as migration 0032 made them; the table takes `dose` and refuses
/// a word outside the list, and still refuses a change of a decided request, a removal and a
/// replacement.
#[tokio::test]
async fn cpt_6_the_requests_made_again_for_a_dose_keep_every_row_and_their_guards() {
    use comptoir_sqlite::{Database, MIGRATIONS};
    use sqlx::migrate::Migrator;
    let folder = tempfile::TempDir::new().expect("a temporary folder");
    let at_0043 = Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 43)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder.path(), &at_0043)
        .await
        .expect("the database at migration 0043");
    a_request_row(
        before.pool(),
        1,
        "deletion",
        r#"{"objectKind": "recipe", "objectId": "00000000-0000-4000-8000-0000000000a1"}"#,
    )
    .await;
    a_request_row(
        before.pool(),
        2,
        "merge",
        r#"{"mergedArticleId": "00000000-0000-4000-8000-000000000c01", "keptArticleId": "00000000-0000-4000-8000-000000000c02", "preferredOfferId": null}"#,
    )
    .await;
    sqlx::query(
        "UPDATE request SET state = 'accepted', decided_at = '2026-12-04T15:42:00.000000000Z', \
         decided_in = '00000000-0000-4000-8000-000000000f02' WHERE position = 2",
    )
    .execute(before.pool())
    .await
    .expect("the merge accepted");
    let refused_dose = sqlx::query(
        "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
         asked_after, asks, asked, objects, named, referenced, state) VALUES \
         ('00000000-0000-4000-8000-000000000005', 5, 'Assistant exemple', \
         '01930000-0000-7000-8000-000000000001', '2026-12-04T15:40:00.000000000Z', \
         '00000000-0000-4000-8000-000000000f01', 0, 'dose', '{}', '[]', '[]', '[]', 'waiting')",
    )
    .execute(before.pool())
    .await
    .expect_err("a dose at migration 0043");
    assert_eq!(
        refused_dose
            .as_database_error()
            .map(|e| e.message().to_string()),
        Some("CHECK constraint failed: request_asks_known".to_string())
    );
    let rows = request_rows(before.pool()).await;
    let schema = schema_of_the_requests(before.pool()).await;
    before.close().await;

    let after = Database::open(folder.path())
        .await
        .expect("the database migrated");
    let pool = after.pool();

    assert_eq!(request_rows(pool).await, rows);
    assert_eq!(schema_of_the_requests(pool).await, schema);
    let sql: String = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'request'",
    )
    .fetch_one(pool)
    .await
    .expect("the statement of the requests");
    assert!(sql.trim_end().ends_with(") STRICT"), "{sql}");
    a_request_row(
        pool,
        3,
        "dose",
        r#"{"articleId": "00000000-0000-4000-8000-000000000c03", "dose": {"unit": "piece"}}"#,
    )
    .await;
    let unknown = sqlx::query(
        "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
         asked_after, asks, asked, objects, named, referenced, state) VALUES \
         ('00000000-0000-4000-8000-000000000004', 4, 'Assistant exemple', \
         '01930000-0000-7000-8000-000000000001', '2026-12-04T15:40:00.000000000Z', \
         '00000000-0000-4000-8000-000000000f01', 0, 'rename', '{}', '[]', '[]', '[]', 'waiting')",
    )
    .execute(pool)
    .await
    .expect_err("a word outside the list");
    assert_eq!(
        unknown.as_database_error().map(|e| e.message().to_string()),
        Some("CHECK constraint failed: request_asks_known".to_string())
    );
    for (statement, said) in [
        (
            "UPDATE request SET state = 'refused' WHERE position = 2",
            "A request accepted or refused is never changed.",
        ),
        (
            "UPDATE request SET asked = '{}' WHERE position = 3",
            "What a request asks is never changed.",
        ),
        ("DELETE FROM request", "A request is never removed."),
        (
            "INSERT INTO request (id, position, asked_by, station_id, asked_at, asked_in, \
             asked_after, asks, asked, objects, named, referenced, state) VALUES \
             ('00000000-0000-4000-8000-000000000001', 9, 'Assistant exemple', \
             '01930000-0000-7000-8000-000000000001', '2026-12-04T15:40:00.000000000Z', \
             '00000000-0000-4000-8000-000000000f01', 0, 'dose', '{}', '[]', '[]', '[]', \
             'waiting')",
            "A request is never replaced.",
        ),
    ] {
        let refused = sqlx::query(statement)
            .execute(pool)
            .await
            .expect_err(statement);
        assert_eq!(
            refused.as_database_error().map(|e| e.message().to_string()),
            Some(said.to_string()),
            "{statement}"
        );
    }
    after.close().await;
}
