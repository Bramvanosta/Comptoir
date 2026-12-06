//! The reading of a sheet on Anthropic's API (CPT-24.3 AC2 and AC3), the API played by a local
//! server: the key of the store, the request sent, the answer read into a sheet, and each failure;
//! each message the API answered kept as a reading by AI with its cost (Recette rc.5 K). A
//! fictional key and a fictional sheet.

use std::sync::Arc;

use comptoir_assistant::AiReading;
use comptoir_assistant::testing::contract::instant;
use comptoir_assistant::testing::{InMemoryKeyStore, InMemoryReadingLedger};
use comptoir_journal::testing::{FixedClock, TheseIds};
use comptoir_lib::assistant::question_of;
use comptoir_lib::assistant::{ClaudeSheetReading, READING_MODEL, ReadingsKept, schema_of_a_sheet};
use comptoir_recipes::{
    ApplianceAsRead, LineAsRead, NamesKnown, PhotoShows, ReadAndProposed, ReadingFailure,
    RecipeSheetReading, SheetAsRead, StepAsRead, TimeAsRead,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use uuid::Uuid;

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

/// A message of the API whose answer is the JSON given, which took 1834 tokens in and 712 out.
fn message(answer: &serde_json::Value) -> String {
    ended(answer, "end_turn")
}

/// A message of the API whose answer is the JSON given, ended as `stop_reason` says.
fn ended(answer: &serde_json::Value, stop_reason: &str) -> String {
    json!({
        "type": "message",
        "role": "assistant",
        "content": [{ "type": "text", "text": answer.to_string() }],
        "stop_reason": stop_reason,
        "usage": { "input_tokens": 1834, "output_tokens": 712 },
    })
    .to_string()
}

/// The identifier of the reading kept, an example.
const READING_ID: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0b01);

/// The moment of the reading, an example.
const NOW: &str = "2026-12-05T13:12:00Z";

/// The reading on the API at `base`, with the key of `keys`, its readings kept in `ledger`.
fn reading_kept_in(
    base: &str,
    keys: InMemoryKeyStore,
    ledger: &Arc<InMemoryReadingLedger>,
) -> ClaudeSheetReading<InMemoryKeyStore, Arc<InMemoryReadingLedger>> {
    ClaudeSheetReading::on(
        base,
        keys,
        ReadingsKept {
            ledger: Arc::clone(ledger),
            clock: Arc::new(FixedClock::at(instant(NOW))),
            ids: Arc::new(TheseIds::new([READING_ID])),
        },
    )
}

fn reading_on(
    base: &str,
    keys: InMemoryKeyStore,
) -> ClaudeSheetReading<InMemoryKeyStore, Arc<InMemoryReadingLedger>> {
    reading_kept_in(base, keys, &Arc::default())
}

/// The reading of the message of the tests, kept: at $4 and $20 per million tokens, 1834 tokens in
/// and 712 out cost 7336 and 14 240 millionths of a dollar.
fn the_reading_kept() -> AiReading {
    AiReading {
        id: READING_ID,
        at: instant(NOW),
        model: READING_MODEL.to_string(),
        input_tokens: 1834,
        output_tokens: 712,
        cost: 21_576,
    }
}

fn names() -> NamesKnown {
    NamesKnown {
        articles: vec!["Farine T55".to_string(), "Sucre semoule".to_string()],
        recipes: vec!["Crème citron".to_string()],
        categories: vec!["Biscuits".to_string(), "Tartes".to_string()],
        appliances: vec!["Four ventilé".to_string(), "Batteur mélangeur".to_string()],
    }
}

/// A time of an answer, the words of the sheet and the whole minutes.
fn time(written: &str, minutes: i64) -> serde_json::Value {
    json!({ "written": written, "minutes": minutes })
}

/// A step of an answer: its text written and proposed, and no time.
fn a_step(written: &str, proposed: &str) -> serde_json::Value {
    json!({
        "text": { "written": written, "proposed": proposed },
        "working": time("", 0),
        "resting": time("", 0),
        "appliance": { "name": "", "time": time("", 0) },
    })
}

#[tokio::test]
async fn ac2_the_key_the_image_and_the_schema_are_sent_and_the_answer_is_a_sheet() {
    let mut cooking = a_step("cuire 45 min four ventilé", "Cuire.");
    cooking["appliance"] = json!({ "name": "Four ventilé", "time": time("45 min", 45) });
    let answer = json!({
        "shows": "recipe",
        "name": { "written": "Cake citron pavot", "proposed": "Cake citron pavot" },
        "yield": "2 cakes",
        "category": { "proposed": "Biscuits", "isNew": false },
        "lines": [
            { "written": "250 g farine T55", "quantity": "250", "unit": "g", "name": { "written": "farine T55", "proposed": "Farine T55" }, "note": "", "legible": true },
            { "written": "1 pinc… s…", "quantity": "", "unit": "", "name": { "written": "", "proposed": "" }, "note": "", "legible": false },
        ],
        "steps": [cooking],
    });
    let (base, request) = played(200, message(&answer)).await;
    let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

    let sheet = reading.read_sheet(JPEG, &names()).await;

    assert_eq!(
        sheet,
        Ok(SheetAsRead {
            shows: PhotoShows::ARecipe,
            name: ReadAndProposed::proposing("Cake citron pavot", "Cake citron pavot"),
            r#yield: Some("2 cakes".to_string()),
            category: Some("Biscuits".to_string()),
            lines: vec![
                LineAsRead {
                    written: "250 g farine T55".to_string(),
                    quantity: Some("250".to_string()),
                    unit: Some("g".to_string()),
                    name: ReadAndProposed::proposing("farine T55", "Farine T55"),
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
                text: ReadAndProposed::proposing("cuire 45 min four ventilé", "Cuire."),
                appliance: Some(ApplianceAsRead {
                    name: "Four ventilé".to_string(),
                    time: TimeAsRead {
                        written: "45 min".to_string(),
                        minutes: 45,
                    },
                }),
                ..StepAsRead::default()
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
    assert!(question.contains("Biscuits | Tartes"), "{question}");
}

#[test]
fn recette_rc5_entry_9_the_schema_gives_the_name_written_and_proposed_and_the_question_asks_for_it_alone()
 {
    let schema = schema_of_a_sheet();
    let question = question_of(&names());

    assert_eq!(
        schema["properties"]["name"]["required"],
        json!(["written", "proposed"])
    );
    assert_eq!(
        schema["properties"]["lines"]["items"]["properties"]["name"]["required"],
        json!(["written", "proposed"])
    );
    assert!(question.contains("the name of the recipe alone, with a capital"));
    assert!(question.contains("without the yield"));
    assert!(!question.contains("Transcribe it, do not interpret it"));
}

#[test]
fn recette_rc5_entries_11_12_and_13_the_schema_sorts_the_times_of_a_step_and_proposes_its_text() {
    let step = &schema_of_a_sheet()["properties"]["steps"]["items"];
    let question = question_of(&names());

    assert_eq!(
        step["required"],
        json!(["text", "working", "resting", "appliance"])
    );
    assert_eq!(
        step["properties"]["text"]["required"],
        json!(["written", "proposed"])
    );
    for time in [
        &step["properties"]["working"],
        &step["properties"]["resting"],
        &step["properties"]["appliance"]["properties"]["time"],
    ] {
        assert_eq!(time["properties"]["minutes"]["type"], "integer");
        assert_eq!(time["required"], json!(["written", "minutes"]));
    }
    assert_eq!(
        step["properties"]["appliance"]["required"],
        json!(["name", "time"])
    );
    for asked in [
        "one of the known appliances below written as it is",
        "a rest is never an appliance",
        "a range is its upper bound (\"1h à 1h15\" is 75)",
        "in the infinitive or the imperative",
        "\"+\" and \"=\" written as words",
    ] {
        assert!(question.contains(asked), "{asked}");
    }
}

#[test]
fn recette_rc5_entry_16_the_schema_proposes_a_category_among_the_known_ones_or_a_new_one() {
    let schema = schema_of_a_sheet();

    assert_eq!(
        schema["properties"]["category"]["required"],
        json!(["proposed", "isNew"])
    );
    assert!(question_of(&names()).contains("Known categories: Biscuits | Tartes"));
}

#[tokio::test]
async fn cpt_11_11_ac1_the_reading_is_told_the_names_of_the_appliances_of_the_venue_and_nothing_else()
 {
    let answer = json!({
        "shows": "recipe",
        "name": { "written": "Brioche", "proposed": "Brioche" },
        "yield": "",
        "category": { "proposed": "", "isNew": false },
        "lines": [],
        "steps": [],
    });
    let (base, request) = played(200, message(&answer)).await;
    let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

    reading
        .read_sheet(JPEG, &names())
        .await
        .expect("a sheet read");

    let request = request.await.expect("the request");
    let body: serde_json::Value =
        serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
            .expect("a JSON body");
    let question = body["messages"][0]["content"][1]["text"]
        .as_str()
        .expect("a question");
    assert!(
        question.ends_with("\nKnown appliances: Four ventilé | Batteur mélangeur"),
        "{question}"
    );
    // Their names alone: the appliances are named once, and nothing of their power nor their use.
    assert_eq!(
        question.matches("Batteur mélangeur").count(),
        1,
        "{question}"
    );
    for never in ["kW", "%"] {
        assert!(!question.contains(never), "{never}: {question}");
    }
}

#[test]
fn cpt_11_11_ac4_a_venue_without_an_appliance_is_said_to_have_none() {
    let question = question_of(&NamesKnown {
        appliances: Vec::new(),
        ..names()
    });

    assert!(question.ends_with("\nKnown appliances: none"), "{question}");
}

#[tokio::test]
async fn recette_rc5_entry_11_a_time_without_its_words_or_its_minutes_and_an_appliance_without_a_name_are_none()
 {
    let mut step = a_step("pétrir", "Pétrir.");
    step["working"] = time("", 10);
    step["resting"] = time("30 min", 0);
    step["appliance"] = json!({ "name": " ", "time": time("12 min", 12) });
    let answer = json!({
        "shows": "recipe",
        "name": { "written": "Recette brioche", "proposed": "Brioche" },
        "yield": "",
        "category": { "proposed": "", "isNew": false },
        "lines": [],
        "steps": [step],
    });
    let (base, _) = played(200, message(&answer)).await;
    let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

    let sheet = reading.read_sheet(JPEG, &names()).await.expect("a sheet");

    assert_eq!(
        sheet.name,
        ReadAndProposed::proposing("Recette brioche", "Brioche")
    );
    assert_eq!(sheet.category, None);
    assert_eq!(
        sheet.steps,
        vec![StepAsRead {
            text: ReadAndProposed::proposing("pétrir", "Pétrir."),
            ..StepAsRead::default()
        }]
    );
}

#[tokio::test]
async fn ac2_an_answer_that_does_not_fit_the_schema_is_a_failure_never_half_a_sheet() {
    let (base, _) = played(200, message(&json!({ "shows": "recipe", "name": "Cake" }))).await;
    let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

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
        let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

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
    let reading = reading_on(&base, InMemoryKeyStore::holding(KEY));

    assert_eq!(
        reading.read_sheet(JPEG, &names()).await,
        Err(ReadingFailure::ProviderUnreachable)
    );
}

#[tokio::test]
async fn ac3_without_a_key_kept_the_reading_is_key_missing_and_nothing_is_sent() {
    // An address where nothing listens: a request sent would fail otherwise.
    let reading = reading_on("http://127.0.0.1:9", InMemoryKeyStore::default());

    assert_eq!(
        reading.read_sheet(JPEG, &names()).await,
        Err(ReadingFailure::KeyMissing)
    );
}

#[tokio::test]
async fn recette_rc5_k_a_sheet_read_keeps_its_moment_its_model_its_tokens_and_its_cost() {
    let answer = json!({
        "shows": "not_a_recipe",
        "name": { "written": "", "proposed": "" },
        "yield": "",
        "category": { "proposed": "", "isNew": false },
        "lines": [],
        "steps": [],
    });
    let (base, _) = played(200, message(&answer)).await;
    let ledger = Arc::default();
    let reading = reading_kept_in(&base, InMemoryKeyStore::holding(KEY), &ledger);

    let _ = reading.read_sheet(JPEG, &names()).await;

    assert_eq!(ledger.kept(), [the_reading_kept()]);
}

#[tokio::test]
async fn recette_rc5_k_a_reading_that_failed_after_anthropic_answered_is_kept_at_its_cost() {
    for body in [
        ended(&json!({}), "refusal"),
        ended(&json!({ "shows": "recipe" }), "end_turn"),
        ended(&json!({}), "max_tokens"),
    ] {
        let (base, _) = played(200, body).await;
        let ledger = Arc::default();
        let reading = reading_kept_in(&base, InMemoryKeyStore::holding(KEY), &ledger);

        assert!(reading.read_sheet(JPEG, &names()).await.is_err());
        assert_eq!(ledger.kept(), [the_reading_kept()]);
    }
}

#[tokio::test]
async fn recette_rc5_k_a_reading_that_never_got_a_message_is_not_kept() {
    let (refused, _) = played(
        401,
        r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#
            .to_string(),
    )
    .await;
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let closed = format!("http://{}", listener.local_addr().expect("an address"));
    drop(listener);
    for (base, keys) in [
        (refused.as_str(), InMemoryKeyStore::holding(KEY)),
        (closed.as_str(), InMemoryKeyStore::holding(KEY)),
        (closed.as_str(), InMemoryKeyStore::default()),
    ] {
        let ledger = Arc::default();
        let reading = reading_kept_in(base, keys, &ledger);

        assert!(reading.read_sheet(JPEG, &names()).await.is_err());
        assert_eq!(ledger.kept(), []);
    }
}
