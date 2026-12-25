//! The guide of the local MCP server (CPT-14.15), its real binary driven by rmcp's client on a
//! throwaway data folder: the text of each topic, `start` when none is asked, and a topic it does
//! not have refused.

mod mcp_support;

use comptoir_lib::shells::mcp::guide::Topic;
use mcp_support::{
    CLIENT_NAME, FORECAST_DELETION_TOOLS, FORECAST_READING_TOOLS, FORECAST_WRITING_TOOLS, called,
    client_on, closed, data_at_the_current_schema, refusal_of,
};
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

/// CPT-27.17 AC5: the guide answers the topic `forecast`, which names every reading tool of the
/// forecast and says that the figures are Comptoir's, and `start` names it.
#[tokio::test]
async fn cpt_27_17_ac5_the_guide_answers_the_topic_forecast_naming_its_tools() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let forecast = text_of(&client, json!({"topic": "forecast"})).await;
    let start = text_of(&client, json!({})).await;
    closed(client).await;

    assert_eq!(forecast, Topic::Forecast.text());
    for tool in FORECAST_READING_TOOLS {
        assert!(forecast.contains(&format!("`{tool}`")), "{tool}");
    }
    let product = comptoir_lib::PRODUCT_NAME;
    assert!(
        forecast.contains(&format!("{product} computes every figure")),
        "{forecast}"
    );
    assert!(start.contains("`forecast`"), "{start}");
}

/// CPT-27.34 AC1: the guide answers the topic `forecast`, which names every writing tool of the
/// forecast, every deletion and removal and the export, each in its section.
#[tokio::test]
async fn cpt_27_34_ac1_the_topic_forecast_names_the_tools_that_write_the_forecast() {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let forecast = text_of(&client, json!({"topic": "forecast"})).await;
    closed(client).await;

    assert_eq!(forecast, Topic::Forecast.text());
    let writing = FORECAST_WRITING_TOOLS.map(|(tool, _)| tool);
    for tool in (writing.iter())
        .chain(&FORECAST_DELETION_TOOLS)
        .chain(&["export_forecast"])
    {
        assert!(forecast.contains(&format!("`{tool}`")), "{tool}");
    }
    for section in ["## Writing", "## Deleting and removing", "## Exporting"] {
        assert!(forecast.contains(section), "{section}");
    }
}

/// CPT-26.14 AC1: the guide answers the topics `purchasing` and `recipes` naming the tools of the
/// facts for the label, each saying that the application draws a recipe's allergens from its
/// articles.
#[tokio::test]
async fn cpt_26_14_ac1_the_topics_purchasing_and_recipes_name_the_tools_of_the_allergens_and_the_values()
 {
    let folder = TempDir::new().expect("a temporary folder");
    data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let purchasing = text_of(&client, json!({"topic": "purchasing"})).await;
    let recipes = text_of(&client, json!({"topic": "recipes"})).await;
    closed(client).await;

    assert_eq!(purchasing, Topic::Purchasing.text());
    assert_eq!(recipes, Topic::Recipes.text());
    for tool in ["read_article", "change_article"] {
        assert!(purchasing.contains(&format!("`{tool}`")), "{tool}");
    }
    for tool in ["read_recipe_label", "change_article", "change_recipe"] {
        assert!(recipes.contains(&format!("`{tool}`")), "{tool}");
    }
    let product = comptoir_lib::PRODUCT_NAME;
    for topic in [&purchasing, &recipes] {
        let said = topic.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            said.contains(&format!("{product} draws a recipe's allergens")),
            "{topic}"
        );
    }
}
