//! The MCP server, its real binary started on a throwaway data folder whose station has data, while
//! an import replaces that data: its calls go on during the import, and its next call after it
//! answers from the imported data, the station keeping its own identifier, without a restart
//! (CPT-21.3, AC4).

mod mcp_support;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::CalendarDay;
use comptoir_sqlite::{CheckedExport, Database};
use mcp_support::{CLIENT_NAME, answered, client_on, closed, data_at_the_current_schema, within};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The names of the articles `list_articles` answers.
fn names_of(answer: &Value) -> Vec<String> {
    answer["articles"]
        .as_array()
        .unwrap_or_else(|| panic!("a list of articles: {answer}"))
        .iter()
        .map(|article| {
            article["name"]
                .as_str()
                .unwrap_or_else(|| panic!("a name: {article}"))
                .to_string()
        })
        .collect()
}

#[tokio::test]
async fn after_an_import_onto_its_data_the_server_answers_from_the_imported_data() {
    let elsewhere = TempDir::new().expect("a folder");
    data_at_the_current_schema(elsewhere.path()).await;
    let (client, _stderr) = client_on(elsewhere.path(), CLIENT_NAME).await;
    answered(
        &client,
        "create_article",
        json!({ "name": "Miel exemple", "type": "ingredient", "unit": "gram" }),
    )
    .await;
    closed(client).await;
    let file = elsewhere.path().join("Comptoir 2026-03-01.comptoir");
    let exported = Database::open(elsewhere.path())
        .await
        .expect("the database opens");
    exported
        .export(
            &file,
            &FixedClock::at(time("2026-03-01T09:00:00Z")),
            "1.2.3-exemple",
        )
        .await
        .expect("the export");
    exported.close().await;
    let folder = TempDir::new().expect("a data folder");
    let own = data_at_the_current_schema(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    answered(
        &client,
        "create_article",
        json!({ "name": "Farine exemple", "type": "ingredient", "unit": "gram" }),
    )
    .await;
    let before = answered(&client, "list_articles", json!({})).await;
    assert_eq!(names_of(&before), ["Farine exemple"]);
    let station = Database::open(folder.path())
        .await
        .expect("the database opens");
    let held = station.held_counts().await.expect("what the station holds");
    let checked = CheckedExport::of(&file).await.expect("the file checked");

    // The server is called while the import runs: each call answers the data before or after it,
    // never a mix and never a failure.
    let calling = async {
        let mut answers = Vec::new();
        for _ in 0..5 {
            answers.push(names_of(
                &answered(&client, "list_articles", json!({})).await,
            ));
        }
        answers
    };
    let importing = checked.replacing(
        &station,
        &held,
        CalendarDay::parse("2026-03-02").expect("a day"),
    );
    let (answers, replaced) = within("the import and the calls", async {
        tokio::join!(calling, importing)
    })
    .await;
    replaced.expect("the import");
    for answer in answers {
        assert!(
            answer == ["Farine exemple"] || answer == ["Miel exemple"],
            "an answer during the import: {answer:?}"
        );
    }

    let after = answered(&client, "list_articles", json!({})).await;
    assert_eq!(names_of(&after), ["Miel exemple"]);
    let about = answered(&client, "about", json!({})).await;
    assert_eq!(about["station"], own.uuid().hyphenated().to_string());
    closed(client).await;
    station.close().await;
}
