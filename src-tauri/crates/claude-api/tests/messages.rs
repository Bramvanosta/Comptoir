//! One question about an image (CPT-24.3 AC2 and AC3): the request sent, the answer read, and the
//! failures of the API, played by a local server. Fictional key and image.

mod support;

use claude_api::{Answered, Client, Failure, ImageQuestion, Price, Usage};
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
        "usage": { "input_tokens": 1834, "output_tokens": 712 },
    })
    .to_string()
}

/// What the messages of the tests took.
const USAGE: Usage = Usage {
    input_tokens: 1834,
    output_tokens: 712,
};

async fn ask(base: &str) -> Result<serde_json::Value, Failure> {
    asked(base).await.answer
}

async fn asked(base: &str) -> Answered {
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
async fn recette_rc5_k_a_message_says_what_it_took_also_when_its_answer_is_a_failure() {
    for body in [
        message("end_turn", r#"{"name":"Cake"}"#),
        message("end_turn", "pas du JSON"),
        message("refusal", ""),
    ] {
        let played = Played::answering(200, body).await;

        assert_eq!(asked(&played.base()).await.usage, Some(USAGE));
    }
}

#[tokio::test]
async fn recette_rc5_k_an_error_of_the_api_or_an_api_not_reached_took_nothing() {
    let played = Played::answering(
        529,
        r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
    )
    .await;
    assert_eq!(asked(&played.base()).await.usage, None);
    assert_eq!(asked(&a_closed_address().await).await.usage, None);
}

#[test]
fn recette_rc5_k_a_usage_costs_its_tokens_at_the_price_in_millionths_of_a_dollar() {
    // Examples: $4 and $20 per million tokens; 1834 tokens in, 712 out.
    let price = Price {
        input_per_million_tokens: 4_000_000,
        output_per_million_tokens: 20_000_000,
    };
    assert_eq!(price.cost_of(USAGE), 1834 * 4 + 712 * 20);
    // A price below a millionth of a dollar a token rounds half up: 3 tokens at $0.10 per million
    // cost 0.3 millionths, 5 cost 0.5.
    let cheap = Price {
        input_per_million_tokens: 100_000,
        output_per_million_tokens: 0,
    };
    let tokens = |input_tokens| Usage {
        input_tokens,
        output_tokens: 0,
    };
    assert_eq!(cheap.cost_of(tokens(3)), 0);
    assert_eq!(cheap.cost_of(tokens(5)), 1);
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
