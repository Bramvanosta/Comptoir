//! The reading of a sheet on Anthropic's API (CPT-24.3 AC2 and AC3), the API played by a local
//! server: the key of the store, the request sent, the answer read into a sheet, and each failure.
//! A fictional key and a fictional sheet.

use comptoir_assistant::testing::InMemoryKeyStore;
use comptoir_lib::assistant::{ClaudeSheetReading, READING_MODEL, schema_of_a_sheet};
use comptoir_recipes::{
    LineAsRead, NamesKnown, PhotoShows, ReadingFailure, RecipeSheetReading, SheetAsRead, StepAsRead,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

const KEY: &str = "sk-ant-exemple-0000-fictive-a1b2";
const JPEG: &[u8] = b"\xff\xd8 exemple";

/// A local server that answers one request with a status and a body, and gives the request back.
async fn played(status: u16, body: String) -> (String, oneshot::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    let (sent, request) = oneshot::channel();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("a connection");
        let mut read = Vec::new();
        let mut buffer = [0u8; 65536];
        loop {
            let count = socket.read(&mut buffer).await.expect("a read");
            read.extend_from_slice(&buffer[..count]);
            let text = String::from_utf8_lossy(&read).to_string();
            let Some(end) = text.find("\r\n\r\n") else {
                continue;
            };
            let length = text[..end]
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if count == 0 || read.len() >= end + 4 + length {
                break;
            }
        }
        let answer = format!(
            "HTTP/1.1 {status} Played\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        socket
            .write_all(answer.as_bytes())
            .await
            .expect("an answer");
        let _ = sent.send(String::from_utf8_lossy(&read).to_string());
    });
    (base, request)
}

/// A message of the API whose answer is the JSON given.
fn message(answer: &serde_json::Value) -> String {
    json!({
        "type": "message",
        "role": "assistant",
        "content": [{ "type": "text", "text": answer.to_string() }],
        "stop_reason": "end_turn",
    })
    .to_string()
}

fn names() -> NamesKnown {
    NamesKnown {
        articles: vec!["Farine T55".to_string(), "Sucre semoule".to_string()],
        recipes: vec!["Crème citron".to_string()],
    }
}

#[tokio::test]
async fn ac2_the_key_the_image_and_the_schema_are_sent_and_the_answer_is_a_sheet() {
    let answer = json!({
        "shows": "recipe",
        "name": "Cake citron pavot",
        "yield": "2 cakes",
        "lines": [
            { "written": "250 g farine T55", "quantity": "250", "unit": "g", "name": "Farine T55", "note": "", "legible": true },
            { "written": "1 pinc… s…", "quantity": "", "unit": "", "name": "", "note": "", "legible": false },
        ],
        "steps": [{ "text": "Cuire.", "times": ["45 min four ventilé", " "] }],
    });
    let (base, request) = played(200, message(&answer)).await;
    let reading = ClaudeSheetReading::on(&base, InMemoryKeyStore::holding(KEY));

    let sheet = reading.read_sheet(JPEG, &names()).await;

    assert_eq!(
        sheet,
        Ok(SheetAsRead {
            shows: PhotoShows::ARecipe,
            name: Some("Cake citron pavot".to_string()),
            r#yield: Some("2 cakes".to_string()),
            lines: vec![
                LineAsRead {
                    written: "250 g farine T55".to_string(),
                    quantity: Some("250".to_string()),
                    unit: Some("g".to_string()),
                    name: Some("Farine T55".to_string()),
                    note: None,
                    is_legible: true,
                },
                LineAsRead {
                    written: "1 pinc… s…".to_string(),
                    is_legible: false,
                    ..LineAsRead::default()
                },
            ],
            steps: vec![StepAsRead {
                text: "Cuire.".to_string(),
                times: vec!["45 min four ventilé".to_string()],
            }],
        })
    );
    let request = request.await.expect("the request");
    assert!(request.starts_with("POST /v1/messages "), "{request}");
    assert!(request.contains(&format!("x-api-key: {KEY}\r\n")));
    let body: serde_json::Value =
        serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
            .expect("a JSON body");
    assert_eq!(body["model"], READING_MODEL);
    assert_eq!(
        body["output_config"]["format"]["schema"],
        schema_of_a_sheet()
    );
    let question = body["messages"][0]["content"][1]["text"]
        .as_str()
        .expect("a question");
    assert!(
        question.contains("Farine T55 | Sucre semoule"),
        "{question}"
    );
    assert!(question.contains("Crème citron"), "{question}");
}

#[tokio::test]
async fn ac2_an_answer_that_does_not_fit_the_schema_is_a_failure_never_half_a_sheet() {
    let (base, _) = played(200, message(&json!({ "shows": "recipe", "name": "Cake" }))).await;
    let reading = ClaudeSheetReading::on(&base, InMemoryKeyStore::holding(KEY));

    assert_eq!(
        reading.read_sheet(JPEG, &names()).await,
        Err(ReadingFailure::PhotoUnreadable)
    );
}

#[tokio::test]
async fn ac3_the_failures_of_the_api_are_those_of_the_reading() {
    for (status, body, failure) in [
        (
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
            ReadingFailure::KeyRefused,
        ),
        (
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API."}}"#,
            ReadingFailure::NoCredit,
        ),
        (
            429,
            r#"{"type":"error","error":{"type":"rate_limit_error","message":"Rate limited"}}"#,
            ReadingFailure::ProviderBusy,
        ),
        (
            529,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            ReadingFailure::ProviderBusy,
        ),
    ] {
        let (base, _) = played(status, body.to_string()).await;
        let reading = ClaudeSheetReading::on(&base, InMemoryKeyStore::holding(KEY));

        assert_eq!(
            reading.read_sheet(JPEG, &names()).await,
            Err(failure),
            "{status}"
        );
    }
}

#[tokio::test]
async fn ac3_an_api_not_reached_is_provider_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    drop(listener);
    let reading = ClaudeSheetReading::on(&base, InMemoryKeyStore::holding(KEY));

    assert_eq!(
        reading.read_sheet(JPEG, &names()).await,
        Err(ReadingFailure::ProviderUnreachable)
    );
}

#[tokio::test]
async fn ac3_without_a_key_kept_the_reading_is_key_missing_and_nothing_is_sent() {
    // An address where nothing listens: a request sent would fail otherwise.
    let reading = ClaudeSheetReading::on("http://127.0.0.1:9", InMemoryKeyStore::default());

    assert_eq!(
        reading.read_sheet(JPEG, &names()).await,
        Err(ReadingFailure::KeyMissing)
    );
}
