//! The stop of the local MCP server when the application migrates its database under it: the
//! calls under way end, no other starts, and the server stops saying to restart the assistant's
//! client. The server of the library is driven in this process, with a tool of the tests whose
//! call stays under way until the test releases it; the real binary, on a throwaway data folder,
//! is driven over its standard input and output.

mod mcp_support;

use std::time::Duration;

use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::shells::mcp::{ComptoirMcp, Ended, Watch};
use mcp_support::{
    AT_MOST, CLIENT_NAME, binary_on, client_declaring, data_at_the_current_schema,
    migrate_as_a_newer_version, read_to_end, server_in_this_process,
    server_of_this_process_serving, within,
};
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock};
use rmcp::service::ServiceExt;
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// A watch that reads the schema often, for a test that waits for it.
const QUICK: Watch = Watch {
    every: Duration::from_millis(50),
    grace: AT_MOST,
};

/// How long a test watches a session that must not end yet.
const STILL_RUNNING: Duration = Duration::from_millis(500);

/// The first text a call answered, its message when it is a refusal, and whether it is an error.
fn text_of(answer: &CallToolResult) -> (bool, String) {
    let Some(ContentBlock::Text(text)) = answer.content.first() else {
        panic!("a text answered: {answer:?}");
    };
    (answer.is_error == Some(true), text.text.clone())
}

#[tokio::test]
async fn ac3_a_call_under_way_ends_the_next_ones_are_not_started_and_the_session_then_ends() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (server, client_end, mut served) =
        server_of_this_process_serving(folder.path(), QUICK, ComptoirMcp::with_a_held_tool).await;
    let client = within(
        "the client initializes",
        client_declaring(CLIENT_NAME).serve(client_end),
    )
    .await
    .expect("the client initializes");
    let peer = client.peer().clone();
    let held = tokio::spawn(async move {
        peer.call_tool(CallToolRequestParams::new("held"))
            .await
            .expect("the held call is answered")
    });
    within("the held call is under way", server.a_held_call_started()).await;

    migrate_as_a_newer_version(folder.path()).await;
    let refused = within("a call is refused once the database is migrated", async {
        loop {
            let answer = client
                .call_tool(CallToolRequestParams::new("about"))
                .await
                .expect("the call is answered");
            let (is_error, text) = text_of(&answer);
            if is_error {
                let kind = answer
                    .structured_content
                    .as_ref()
                    .and_then(|refusal| refusal["kind"].as_str().map(str::to_string));
                return (kind, text);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    let still_running = tokio::time::timeout(STILL_RUNNING, &mut served).await;
    server.release_a_held_call();
    let answer = within("the held call answers", held)
        .await
        .expect("the held call runs");
    let ended = within("the session ends once no call is under way", served)
        .await
        .expect("the session runs");

    let (kind, refused) = refused;
    assert_eq!(kind.as_deref(), Some("server_stopping"));
    assert!(
        refused.contains("restart the assistant's client"),
        "{refused}"
    );
    assert!(
        still_running.is_err(),
        "the session ended with a call under way"
    );
    assert_eq!(text_of(&answer), (false, "released".to_string()));
    assert_eq!(ended, Ended::Migrated);
}

/// The line `id` answers among those `lines` gives, the others skipped.
async fn answer_to(
    lines: &mut tokio::io::Lines<BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>>,
    id: u64,
) -> serde_json::Value {
    loop {
        let line = lines
            .next_line()
            .await
            .expect("the server is read")
            .expect("the server answers");
        let message: serde_json::Value = serde_json::from_str(&line).expect("JSON-RPC");
        if message["id"] == id {
            return message;
        }
    }
}

#[tokio::test]
async fn ac3_the_answer_of_a_call_under_way_is_sent_before_the_session_ends() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (database, station) = within(
        "the database opens",
        comptoir_lib::shells::mcp::opening::open_current(folder.path()),
    )
    .await
    .expect("the database opens at the current schema");
    let server = ComptoirMcp::new(database, station).with_a_held_tool();
    // A client slow to read: the pipe holds less than an answer, so that the answer of the held
    // call is still being written when the call ends.
    let (client_end, server_end) = tokio::io::duplex(16);
    // Served as the binary serves: on a runtime of its own, dropped with every task it still
    // holds as soon as the session ends, so that an answer not sent by then is never sent.
    let serving = server.clone();
    let session = std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime")
            .block_on(comptoir_lib::shells::mcp::serve(serving, server_end, QUICK))
            .expect("the session ends without failing")
    });
    let (read, mut write) = tokio::io::split(client_end);
    let mut lines = BufReader::new(read).lines();
    let mut send = async |message: serde_json::Value| {
        within(
            "the server reads",
            write.write_all(format!("{message}\n").as_bytes()),
        )
        .await
        .expect("the server reads");
    };
    send(
        serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-11-25", "capabilities": {},
        "clientInfo": {"name": CLIENT_NAME, "version": "1.0.0"}}}),
    )
    .await;
    within("the server initializes", answer_to(&mut lines, 1)).await;
    send(serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).await;
    send(
        serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "held", "arguments": {}}}),
    )
    .await;
    within("the held call is under way", server.a_held_call_started()).await;

    migrate_as_a_newer_version(folder.path()).await;
    within("a call is refused once the database is migrated", async {
        for id in 3.. {
            send(
                serde_json::json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": {"name": "about", "arguments": {}}}),
            )
            .await;
            if answer_to(&mut lines, id).await["result"]["isError"] == true {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    server.release_a_held_call();
    // The client reads again only once the session had the time to end.
    let held = tokio::spawn(async move {
        tokio::time::sleep(STILL_RUNNING).await;
        answer_to(&mut lines, 2).await
    });
    let ended = within(
        "the session ends once no call is under way",
        tokio::task::spawn_blocking(move || session.join().expect("the session runs")),
    )
    .await
    .expect("the session is joined");
    let held = within("the answer of the held call", held)
        .await
        .expect("the answer is read");

    assert_eq!(ended, Ended::Migrated);
    assert_eq!(held["result"]["content"][0]["text"], "released");
    assert_eq!(held["result"]["isError"], false);
}

#[tokio::test]
async fn ac3_a_call_that_never_ends_holds_the_session_no_longer_than_the_grace() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let grace = Duration::from_millis(300);
    let (server, client_end, served) = server_in_this_process(
        folder.path(),
        Watch {
            every: QUICK.every,
            grace,
        },
    )
    .await;
    let _client = within(
        "the client initializes",
        client_declaring(CLIENT_NAME).serve(client_end),
    )
    .await
    .expect("the client initializes");
    let _never_ends = server.calls().begin().expect("a call starts");

    migrate_as_a_newer_version(folder.path()).await;

    let ended = within("the session ends once the grace has passed", served)
        .await
        .expect("the session runs");
    assert_eq!(ended, Ended::Migrated);
}

#[tokio::test]
async fn ac3_the_binary_stops_saying_to_restart_the_client_when_the_application_migrates_its_database()
 {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let mut command = binary_on(folder.path());
    command.env("COMPTOIR_MCP_SCHEMA_CHECK_MILLISECONDS", "50");
    let mut binary = command.spawn().expect("the binary starts");
    let mut stdin = binary.stdin.take().expect("its standard input");
    let mut stdout = BufReader::new(binary.stdout.take().expect("its standard output"));
    let stderr = binary.stderr.take().expect("its standard error");
    within(
        "the client initializes",
        stdin.write_all(
            concat!(
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"Assistant exemple","version":"1.0.0"}}}"#,
                "\n",
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
                "\n",
            )
            .as_bytes(),
        ),
    )
    .await
    .expect("the client initializes");
    let mut initialized = String::new();
    within("the binary answers", stdout.read_line(&mut initialized))
        .await
        .expect("the binary answers");
    assert!(initialized.contains(r#""id":1"#), "{initialized}");

    migrate_as_a_newer_version(folder.path()).await;
    let status = within(
        "the binary stops while its client is still connected",
        binary.wait(),
    )
    .await
    .expect("its status");

    let said = within("its standard error", read_to_end(stderr)).await;
    assert_eq!(status.code(), Some(1));
    assert!(
        said.contains(&format!("{PRODUCT_NAME} a mis ses données à jour")),
        "{said}"
    );
    assert!(
        said.contains("redémarre le client de ton assistant"),
        "{said}"
    );
    drop(stdin);
}
