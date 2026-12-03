//! One question about an image (CPT-24.3 AC2 and AC3): the request sent, the answer read, and the
//! failures of the API, played by a local server. Fictional key and image.

mod support;

use claude_api::{Client, Failure, ImageQuestion};
use serde_json::json;
use support::{Played, a_closed_address};

const KEY: &str = "exemple-cle";
const JPEG: &[u8] = b"\xff\xd8 exemple";

fn schema() -> serde_json::Value {
    json!({
        "type": "object",
        "properties": { "name": { "type": "string" } },
        "required": ["name"],
        "additionalProperties": false,
    })
}

/// A message of the API whose answer is `text`, ended as `stop_reason` says.
fn message(stop_reason: &str, text: &str) -> String {
    json!({
        "id": "msg_exemple",
        "type": "message",
        "role": "assistant",
        "model": "claude-exemple",
        "content": [{ "type": "text", "text": text }],
        "stop_reason": stop_reason,
    })
    .to_string()
}

async fn ask(base: &str) -> Result<serde_json::Value, Failure> {
    let schema = schema();
    let question = ImageQuestion {
        model: "claude-exemple",
        jpeg: JPEG,
        question: "Que montre la photo ?",
        schema: &schema,
        max_tokens: 4000,
    };
    Client::new(base).ask_about_an_image(KEY, &question).await
}

#[tokio::test]
async fn ac2_one_request_carries_the_key_the_image_and_the_schema_and_its_json_is_answered() {
    let played =
        Played::answering(200, message("end_turn", r#"{"name":"Cake citron pavot"}"#)).await;

    let answer = ask(&played.base()).await;

    assert_eq!(answer, Ok(json!({ "name": "Cake citron pavot" })));
    let request = played.request().await;
    assert!(request.starts_with("POST /v1/messages "), "{request}");
    assert!(request.contains("x-api-key: exemple-cle\r\n"), "{request}");
    assert!(
        request.contains("anthropic-version: 2026-10-21\r\n"),
        "{request}"
    );
    let body: serde_json::Value =
        serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
            .expect("a JSON body");
    assert_eq!(body["model"], "claude-exemple");
    assert_eq!(
        body["messages"][0]["content"][0]["source"]["data"],
        "/9ggZXhlbXBsZQ=="
    );
    assert_eq!(
        body["messages"][0]["content"][0]["source"]["media_type"],
        "image/jpeg"
    );
    assert_eq!(body["output_config"]["format"]["type"], "json_schema");
    assert_eq!(body["output_config"]["format"]["schema"], schema());
}

#[tokio::test]
async fn ac2_an_answer_that_is_no_json_cut_or_declined_is_a_failure_never_half_an_answer() {
    for (body, failure) in [
        (message("end_turn", "pas du JSON"), Failure::Unexpected),
        (message("max_tokens", r#"{"name":"Cake"#), Failure::Cut),
        (message("refusal", ""), Failure::Declined),
        ("pas un message".to_string(), Failure::Unexpected),
    ] {
        let played = Played::answering(200, body).await;

        assert_eq!(ask(&played.base()).await, Err(failure));
    }
}

#[tokio::test]
async fn ac3_the_failures_of_the_api_are_read_from_their_status() {
    for (status, body, failure) in [
        (
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
            Failure::KeyRefused,
        ),
        (
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API."}}"#,
            Failure::NoCredit,
        ),
        (
            429,
            r#"{"type":"error","error":{"type":"rate_limit_error","message":"Rate limited"}}"#,
            Failure::Busy,
        ),
        (
            529,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            Failure::Busy,
        ),
    ] {
        let played = Played::answering(status, body).await;

        assert_eq!(ask(&played.base()).await, Err(failure), "{status}");
    }
}

#[tokio::test]
async fn ac3_an_api_not_reached_is_unreachable() {
    assert_eq!(
        ask(&a_closed_address().await).await,
        Err(Failure::Unreachable)
    );
}
