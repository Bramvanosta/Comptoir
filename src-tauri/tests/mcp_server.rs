//! The local MCP server, its real binary driven over its standard input and output as an
//! assistant's client drives it, on a throwaway data folder: what it lists and answers on a
//! database at the current schema, and its stop on a database it must not open. The writes of its
//! assistant are proven on the server of the library, driven in this process.

mod mcp_support;

use std::path::Path;

use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::commands::create_supplier_inner;
use comptoir_lib::contract::SupplierCreation;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::shells::mcp::{ComptoirMcp, Ended, WATCH};
use comptoir_sqlite::{BUSY_TIMEOUT, DATABASE_FILE, Database};
use mcp_support::{
    CLIENT_NAME, binary_on, client_declaring, client_on, data_at_an_older_schema,
    data_at_the_current_schema, migrate_as_a_newer_version, read_to_end, server_in_this_process,
    within,
};
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, ProtocolVersion, Tool};
use rmcp::service::{ClientLifecycleMode, ClientServiceExt};
use sqlx::Connection;
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// Every file of a folder, with its bytes, sorted by name.
fn contents_of(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .expect("the folder of the test")
        .map(|entry| {
            let entry = entry.expect("a file of the folder");
            let bytes = std::fs::read(entry.path()).expect("the file");
            (entry.file_name().to_string_lossy().into_owned(), bytes)
        })
        .collect();
    files.sort();
    files
}

/// The contents of the folder but the journal of the database, `-wal` and `-shm`, which SQLite
/// removes as its last connection ends, on a thread of the pool that may end after the close.
fn contents_but_the_journal(folder: &Path) -> Vec<(String, Vec<u8>)> {
    contents_of(folder)
        .into_iter()
        .filter(|(name, _)| !name.ends_with("-wal") && !name.ends_with("-shm"))
        .collect()
}

/// The tools ordered by name.
fn by_name(mut tools: Vec<Tool>) -> Vec<Tool> {
    tools.sort_by(|a, b| a.name.cmp(&b.name));
    tools
}

/// The one text a call answered, read as JSON.
fn json_answered(answer: &CallToolResult) -> serde_json::Value {
    assert_ne!(answer.is_error, Some(true), "{answer:?}");
    let [ContentBlock::Text(text)] = answer.content.as_slice() else {
        panic!("one text answered: {answer:?}");
    };
    serde_json::from_str(&text.text).expect("JSON")
}

#[tokio::test]
async fn ac1_about_is_listed_read_only_and_answers_the_version_and_the_station() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let tools = within("the tools are listed", client.list_all_tools())
        .await
        .expect("the tools are listed");
    let answer = within(
        "about answers",
        client.call_tool(CallToolRequestParams::new("about")),
    )
    .await
    .expect("about answers");

    let instructions = client
        .peer_info()
        .and_then(|info| info.instructions.clone());
    assert_eq!(instructions, Some(ComptoirMcp::instructions()));
    assert_eq!(by_name(tools.clone()), ComptoirMcp::tools());
    let about = tools
        .iter()
        .find(|tool| tool.name == "about")
        .expect("about is listed");
    assert_eq!(about.title.as_deref(), Some("Version and station"));
    let annotations = about.annotations.as_ref().expect("about is annotated");
    assert_eq!(annotations.title.as_deref(), Some("Version and station"));
    assert_eq!(annotations.read_only_hint, Some(true));
    assert_eq!(
        json_answered(&answer),
        serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "station": station.uuid().hyphenated().to_string(),
        })
    );
    within("the client closes", client.cancel())
        .await
        .expect("the client closes");
}

#[tokio::test]
async fn ac1_nothing_but_json_rpc_is_written_on_the_standard_output() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let mut binary = binary_on(folder.path()).spawn().expect("the binary starts");
    let mut stdin = binary.stdin.take().expect("its standard input");
    let mut stdout = BufReader::new(binary.stdout.take().expect("its standard output"));
    let stderr = binary.stderr.take().expect("its standard error");
    let session = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"Assistant exemple","version":"1.0.0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"about"}}"#,
    ];

    let mut lines = Vec::new();
    for message in session {
        within(
            "the message is sent",
            stdin.write_all(format!("{message}\n").as_bytes()),
        )
        .await
        .expect("the message is sent");
    }
    within("the binary answers the last call", async {
        while !lines.iter().any(|line: &String| line.contains(r#""id":3"#)) {
            let mut line = String::new();
            if stdout.read_line(&mut line).await.expect("a line") == 0 {
                break;
            }
            lines.push(line);
        }
    })
    .await;
    drop(stdin);
    let rest = within("the binary closes its standard output", read_to_end(stdout)).await;
    let status = within("the binary stops", binary.wait())
        .await
        .expect("its status");

    lines.extend(rest.lines().map(|line| format!("{line}\n")));
    let said = within("its standard error", read_to_end(stderr)).await;
    assert!(status.success(), "{status}: {said}");
    let written: Vec<String> = lines
        .iter()
        .map(|line| {
            let message: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("a line that is no JSON ({e}): {line:?}"));
            assert_eq!(message["jsonrpc"], "2.0", "{line}");
            match message["id"].as_i64() {
                Some(id) => format!("answer {id}"),
                None => format!("notification {}", message["method"]),
            }
        })
        .collect();
    assert_eq!(written, ["answer 1", "answer 2", "answer 3"]);
}

/// What the binary on `folder` says on its standard error when it stops at once, with its status
/// and what it wrote on its standard output.
async fn stopped_on(folder: &Path) -> (bool, String, String) {
    let binary = binary_on(folder).spawn().expect("the binary starts");
    let output = within("the binary stops", binary.wait_with_output())
        .await
        .expect("its output");
    (
        output.status.success(),
        String::from_utf8(output.stdout).expect("UTF-8"),
        String::from_utf8(output.stderr).expect("UTF-8"),
    )
}

#[tokio::test]
async fn ac2_without_a_database_it_creates_nothing_and_says_to_open_the_application() {
    let folder = TempDir::new().expect("a temporary folder");

    let (succeeded, stdout, stderr) = stopped_on(folder.path()).await;

    assert!(!succeeded);
    assert_eq!(stdout, "");
    assert!(stderr.contains("aucune donnée"), "{stderr}");
    assert!(
        stderr.contains(&format!("ouvre {PRODUCT_NAME} une première fois")),
        "{stderr}"
    );
    assert!(contents_of(folder.path()).is_empty());
}

#[tokio::test]
async fn ac2_on_a_database_without_its_station_it_writes_nothing_and_says_to_open_the_application()
{
    let folder = TempDir::new().expect("a temporary folder");
    // Migrated, as the application would, but its station never made.
    Database::open(folder.path())
        .await
        .expect("the database opens")
        .close()
        .await;
    let before = contents_but_the_journal(folder.path());

    let (succeeded, stdout, stderr) = stopped_on(folder.path()).await;

    assert!(!succeeded);
    assert_eq!(stdout, "");
    assert!(
        stderr.contains(&format!("ouvre {PRODUCT_NAME} une première fois")),
        "{stderr}"
    );
    assert_eq!(contents_but_the_journal(folder.path()), before);
}

#[tokio::test]
async fn ac2_on_a_database_of_an_older_schema_it_migrates_nothing_and_says_to_open_the_application()
{
    let folder = TempDir::new().expect("a temporary folder");
    data_at_an_older_schema(folder.path()).await;
    let before = contents_but_the_journal(folder.path());

    let (succeeded, stdout, stderr) = stopped_on(folder.path()).await;

    assert!(!succeeded);
    assert_eq!(stdout, "");
    assert!(
        stderr.contains(&format!("ouvre {PRODUCT_NAME} pour les mettre à jour")),
        "{stderr}"
    );
    assert!(
        stderr.contains("redémarre le client de ton assistant"),
        "{stderr}"
    );
    assert_eq!(contents_but_the_journal(folder.path()), before);
}

#[tokio::test]
async fn ac2_on_a_database_of_a_newer_schema_it_migrates_nothing_and_says_to_restart_the_client() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    migrate_as_a_newer_version(folder.path()).await;
    let before = contents_but_the_journal(folder.path());

    let (succeeded, stdout, stderr) = stopped_on(folder.path()).await;

    assert!(!succeeded);
    assert_eq!(stdout, "");
    assert!(stderr.contains("version plus récente"), "{stderr}");
    assert!(
        stderr.contains("redémarre le client de ton assistant"),
        "{stderr}"
    );
    assert_eq!(contents_but_the_journal(folder.path()), before);
}

#[tokio::test]
async fn about_answers_while_another_process_holds_the_lock_of_writing() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = data_at_the_current_schema(folder.path()).await;
    let (_server, client_end, served) = server_in_this_process(folder.path(), WATCH).await;
    let client = within(
        "the client initializes",
        rmcp::ServiceExt::serve(client_declaring(CLIENT_NAME), client_end),
    )
    .await
    .expect("the client initializes");
    // The application in the middle of a unit: it holds the lock of writing.
    let mut application = SqliteConnection::connect_with(
        &SqliteConnectOptions::new().filename(folder.path().join(DATABASE_FILE)),
    )
    .await
    .expect("another connection");
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut application)
        .await
        .expect("the lock of writing is taken");

    // A write would wait for the lock up to the busy timeout: `about` answers well before.
    let answer = tokio::time::timeout(
        BUSY_TIMEOUT / 2,
        client.call_tool(CallToolRequestParams::new("about")),
    )
    .await
    .expect("about answers without waiting for the lock")
    .expect("about answers");

    assert_eq!(
        json_answered(&answer)["station"],
        station.uuid().hyphenated().to_string()
    );
    sqlx::query("ROLLBACK")
        .execute(&mut application)
        .await
        .expect("the lock is released");
    within("the client closes", client.cancel())
        .await
        .expect("the client closes");
    assert_eq!(
        within("the session ends", served).await.expect("it runs"),
        Ended::Closed
    );
}

/// The actor of the entries of the journal, in their order.
async fn actors_journaled(folder: &Path) -> Vec<(String, Option<String>)> {
    let pool = sqlx::SqlitePool::connect_with(
        SqliteConnectOptions::new().filename(folder.join(DATABASE_FILE)),
    )
    .await
    .expect("the database opens");
    let actors =
        sqlx::query_as("SELECT actor_kind, actor_name FROM change_entry ORDER BY recording_number")
            .fetch_all(&pool)
            .await
            .expect("the entries");
    pool.close().await;
    actors
}

/// A supplier created through the operation of the commands, with the ports of `writes`.
async fn a_supplier_written_by(writes: &Purchasing) {
    within(
        "the supplier is created",
        create_supplier_inner(
            &writes.ports().await,
            SupplierCreation {
                name: "Fournisseur exemple".to_string(),
                note: None,
            },
        ),
    )
    .await
    .expect("the supplier is created");
}

#[tokio::test]
async fn ac4_the_writes_of_the_server_are_journaled_with_the_assistant_its_client_declared() {
    let lifecycles = [
        ClientLifecycleMode::Initialize,
        ClientLifecycleMode::Discover {
            preferred_versions: vec![ProtocolVersion::V_2026_07_28],
        },
    ];
    for lifecycle in lifecycles {
        let folder = TempDir::new().expect("a temporary folder");
        data_at_the_current_schema(folder.path()).await;
        let (server, client_end, served) = server_in_this_process(folder.path(), WATCH).await;
        let client = within(
            "the client starts",
            client_declaring("Assistant\u{7}exemple")
                .serve_with_lifecycle(client_end, lifecycle.clone()),
        )
        .await
        .expect("the client starts");

        let writes = server
            .writes()
            .expect("the assistant is composed at the start");
        a_supplier_written_by(&writes.purchasing).await;

        assert_eq!(
            actors_journaled(folder.path()).await,
            [(
                "assistant".to_string(),
                Some("Assistant exemple".to_string())
            )],
            "{lifecycle:?}"
        );
        within("the client closes", client.cancel())
            .await
            .expect("the client closes");
        assert_eq!(
            within("the session ends", served).await.expect("it runs"),
            Ended::Closed
        );
    }
}

#[tokio::test]
async fn ac4_a_client_that_neither_initializes_nor_discovers_is_named_by_its_first_call() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (server, client_end, served) = server_in_this_process(folder.path(), WATCH).await;
    let (from_server, mut to_server) = tokio::io::split(client_end);
    // A call of the revision 2026-07-28, which declares its client with itself.
    let call = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"about","_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{},"io.modelcontextprotocol/clientInfo":{"name":"Assistant exemple","version":"1.0.0"}}}}"#;

    within(
        "the call is sent",
        to_server.write_all(format!("{call}\n").as_bytes()),
    )
    .await
    .expect("the call is sent");
    let mut from_server = BufReader::new(from_server);
    let mut answer = String::new();
    within("the call is answered", from_server.read_line(&mut answer))
        .await
        .expect("the call is answered");

    assert!(answer.contains(r#""isError":false"#), "{answer}");
    let writes = server
        .writes()
        .expect("the assistant is composed at its first call");
    a_supplier_written_by(&writes.purchasing).await;
    assert_eq!(
        actors_journaled(folder.path()).await,
        [(
            "assistant".to_string(),
            Some("Assistant exemple".to_string())
        )]
    );
    drop(to_server);
    drop(from_server);
    assert_eq!(
        within("the session ends", served).await.expect("it runs"),
        Ended::Closed
    );
}

#[tokio::test]
async fn a_client_that_discovers_the_server_and_closes_ends_the_session_as_closed() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (_server, client_end, served) = server_in_this_process(folder.path(), WATCH).await;
    let client = within(
        "the client discovers the server",
        client_declaring(CLIENT_NAME).serve_with_lifecycle(
            client_end,
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        ),
    )
    .await
    .expect("the client discovers the server");

    within("the client closes", client.cancel())
        .await
        .expect("the client closes");

    assert_eq!(
        within("the session ends", served).await.expect("it runs"),
        Ended::Closed
    );
}
