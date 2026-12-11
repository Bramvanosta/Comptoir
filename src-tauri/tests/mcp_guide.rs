//! The guide of the local MCP server (CPT-14.15), its real binary driven by rmcp's client on a
//! throwaway data folder: the text of each topic, `start` when none is asked, and a topic it does
//! not have refused.

mod mcp_support;

use comptoir_lib::shells::mcp::guide::Topic;
use mcp_support::{CLIENT_NAME, called, client_on, closed, data_at_the_current_schema, refusal_of};
use rmcp::model::ContentBlock;
use serde_json::{Value, json};
use tempfile::TempDir;

/// The one text a call of the guide answers.
async fn text_of(client: &mcp_support::Client, arguments: Value) -> String {
    let answer = called(client, "guide", arguments).await;
    assert_ne!(answer.is_error, Some(true), "{answer:?}");
    let [ContentBlock::Text(text)] = answer.content.as_slice() else {
        panic!("one text answered: {answer:?}");
    };
    text.text.clone()
}

#[tokio::test]
async fn cpt_14_15_ac2_the_guide_answers_start_without_a_topic_and_each_topic_asked() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let without = text_of(&client, json!({})).await;
    let mut asked = Vec::new();
    for topic in Topic::ALL {
        asked.push((
            topic,
            text_of(&client, json!({"topic": topic.name()})).await,
        ));
    }
    closed(client).await;

    assert_eq!(without, Topic::Start.text());
    for topic in Topic::ALL.iter().filter(|topic| **topic != Topic::Start) {
        assert!(
            without.contains(&format!("`{}`", topic.name())),
            "{}",
            topic.name()
        );
    }
    for (topic, text) in asked {
        assert_eq!(text, topic.text(), "{}", topic.name());
    }
}

#[tokio::test]
async fn cpt_14_15_ac3_a_topic_the_guide_does_not_have_is_refused_on_topic() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let unknown = called(&client, "guide", json!({"topic": "stock"})).await;
    let null = called(&client, "guide", json!({"topic": null})).await;
    closed(client).await;

    for answer in [unknown, null] {
        let (refusal, _message) = refusal_of(&answer);
        assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
        assert_eq!(refusal["data"]["field"], "topic", "{refusal}");
    }
}
