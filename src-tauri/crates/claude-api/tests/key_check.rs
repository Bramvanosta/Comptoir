mod support;

use claude_api::{Client, Failure};
use support::Played;

#[tokio::test]
async fn a_key_the_api_accepts_is_checked_with_its_headers() {
    let played = Played::answering(200, r#"{"data":[],"has_more":true}"#).await;
    let checked = Client::new(&played.base()).check_key("exemple-cle").await;
    assert_eq!(checked, Ok(()));
    let request = played.request().await;
    assert!(request.starts_with("GET /v1/models?limit=1 "), "{request}");
    assert!(request.contains("x-api-key: exemple-cle\r\n"), "{request}");
    assert!(
        request.contains("anthropic-version: 2026-10-21\r\n"),
        "{request}"
    );
}

#[tokio::test]
async fn a_refused_key_is_said_refused() {
    let played = Played::answering(
        401,
        r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
    )
    .await;
    assert_eq!(
        Client::new(&played.base()).check_key("exemple-cle").await,
        Err(Failure::KeyRefused)
    );
}

#[tokio::test]
async fn an_overloaded_api_is_said_busy() {
    let played = Played::answering(
        529,
        r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
    )
    .await;
    assert_eq!(
        Client::new(&played.base()).check_key("exemple-cle").await,
        Err(Failure::Busy)
    );
}

#[tokio::test]
async fn an_api_not_reached_is_said_unreachable() {
    let address = support::a_closed_address().await;
    assert_eq!(
        Client::new(&address).check_key("exemple-cle").await,
        Err(Failure::Unreachable)
    );
}

#[test]
fn the_statuses_say_their_failures() {
    assert_eq!(claude_api::failure_of(402, ""), Failure::NoCredit);
    assert_eq!(
        claude_api::failure_of(
            400,
            r#"{"error":{"message":"Your credit balance is too low to access the Anthropic API."}}"#
        ),
        Failure::NoCredit
    );
    assert_eq!(
        claude_api::failure_of(400, r#"{"error":{}}"#),
        Failure::Unexpected
    );
    assert_eq!(claude_api::failure_of(429, ""), Failure::Busy);
    assert_eq!(claude_api::failure_of(404, ""), Failure::Unexpected);
}
