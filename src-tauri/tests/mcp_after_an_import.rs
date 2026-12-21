//! The MCP server, its real binary started on a throwaway data folder before an import into that
//! folder's station: after it, `about` answers the station of the file and a tool writes its entry
//! under it, though the server read its station before (CPT-21.2).

mod mcp_support;

use comptoir_journal::StationId;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_sqlite::Database;
use mcp_support::{CLIENT_NAME, client_on, data_at_the_current_schema, within};
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock};
use serde_json::{Value, json};
use tempfile::TempDir;

fn json_answered(answer: &CallToolResult) -> Value {
    assert_ne!(answer.is_error, Some(true), "{answer:?}");
    let [ContentBlock::Text(text)] = answer.content.as_slice() else {
        panic!("one text answered: {answer:?}");
    };
    serde_json::from_str(&text.text).expect("JSON")
}

fn text_of(station: StationId) -> String {
    station.uuid().hyphenated().to_string()
}

#[tokio::test]
async fn after_an_import_the_server_answers_and_writes_under_the_station_of_the_file() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported_station = data_at_the_current_schema(elsewhere.path()).await;
    let file = elsewhere.path().join("Comptoir 2026-03-02.comptoir");
    let exported = Database::open(elsewhere.path())
        .await
        .expect("the database opens");
    exported
        .export(
            &file,
            &FixedClock::at(time("2026-03-02T09:00:00Z")),
            "1.2.3-exemple",
        )
        .await
        .expect("the export");
    exported.close().await;
    let folder = TempDir::new().expect("a data folder");
    let own = data_at_the_current_schema(folder.path()).await;
    assert_ne!(own, exported_station);
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let about = || {
        within(
            "about answers",
            client.call_tool(CallToolRequestParams::new("about")),
        )
    };
    let before = about().await.expect("about answers");
    assert_eq!(json_answered(&before)["station"], text_of(own));

    let station = Database::open(folder.path())
        .await
        .expect("the database opens");
    let imported = station
        .import_into_empty(&file, import_day())
        .await
        .expect("the import");
    assert_eq!(imported, Some(exported_station));

    let after = about().await.expect("about answers");
    assert_eq!(json_answered(&after)["station"], text_of(exported_station));
    let Value::Object(arguments) = json!({ "name": "Grossiste exemple" }) else {
        unreachable!("an object");
    };
    let created = within(
        "the tool answers",
        client.call_tool(CallToolRequestParams::new("create_supplier").with_arguments(arguments)),
    )
    .await
    .expect("create_supplier answers");
    json_answered(&created);
    let stations: Vec<String> = sqlx::query_scalar("SELECT station_id FROM change_entry")
        .fetch_all(station.pool())
        .await
        .expect("the entries");
    assert_eq!(stations, [text_of(exported_station)]);
    within("the client closes", client.cancel())
        .await
        .expect("the client closes");
    station.close().await;
}

/// The day of the imports of these tests, at the station.
fn import_day() -> comptoir_kernel::CalendarDay {
    comptoir_kernel::CalendarDay::parse("2026-03-02").expect("a day")
}
