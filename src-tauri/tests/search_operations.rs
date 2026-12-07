//! The search of "Aller à…" (`search_everything_inner`), on the example data loaded into a SQLite
//! of the test helper: the results grouped, ordered and written by the core.

use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::StationId;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{change_recipe_inner, search_everything_inner};
use comptoir_lib::contract::RecipeChange;
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::journal::Journal;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_sqlite::Database;
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::{Value, json};
use uuid::Uuid;

/// The example data loaded into a migrated database, with Purchasing, Recipes and the journal on
/// it as the person at the station writes and reads them, at the set's today.
struct TheExampleData {
    _database: TestDatabase,
    purchasing: Purchasing,
    recipes: Recipes,
    journal: Journal,
}

async fn the_example_data() -> TheExampleData {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    load_example_data(database.database(), station, &example_data())
        .await
        .expect("the example data is loaded");
    let (purchasing, recipes, journal) = the_contexts(database.database(), station).await;
    TheExampleData {
        _database: database,
        purchasing,
        recipes,
        journal,
    }
}

async fn the_contexts(database: &Database, station: StationId) -> (Purchasing, Recipes, Journal) {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    let purchasing = Purchasing::of_the_person_at_the_station(
        database,
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
        Arc::clone(&station_time),
    );
    let recipes =
        Recipes::of_the_person_at_the_station(database, station, clock, Arc::new(UuidV7Generator));
    let journal = Journal::on(database, station, station_time);
    (purchasing, recipes, journal)
}

/// The results of a text as the wire carries them.
async fn searched(data: &TheExampleData, text: &str) -> Value {
    let (purchasing, recipes) = (data.purchasing.ports().await, data.recipes.ports());
    let journal = data.journal.ports().await.expect("the journal");
    let results = search_everything_inner(&purchasing, &recipes, &journal, text.to_string())
        .await
        .expect("the search answers");
    serde_json::to_value(results).expect("the results as JSON")
}

/// Each group by its title, with each result's name and detail.
fn read(results: &Value) -> Vec<(String, Vec<(String, Value)>)> {
    results["groups"]
        .as_array()
        .expect("the groups")
        .iter()
        .map(|group| {
            (
                group["title"].as_str().expect("a title").to_string(),
                group["results"]
                    .as_array()
                    .expect("the results")
                    .iter()
                    .map(|result| {
                        (
                            result["name"].as_str().expect("a name").to_string(),
                            result["detail"].clone(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// The names of the results of one group, by its title.
fn names_in(results: &Value, title: &str) -> Vec<String> {
    read(results)
        .into_iter()
        .find(|(group, _)| group == title)
        .map(|(_, found)| found.into_iter().map(|(name, _)| name).collect())
        .unwrap_or_default()
}

fn titles_of(results: &Value) -> Vec<String> {
    read(results).into_iter().map(|(title, _)| title).collect()
}

#[tokio::test]
async fn cpt_25_15_ac1_tarte_answers_the_recipe_the_category_and_the_article_grouped_and_written() {
    let data = the_example_data().await;

    let results = searched(&data, "tarte").await;

    assert_eq!(
        read(&results),
        [
            (
                "Recettes".to_string(),
                vec![
                    (
                        "Tartelette citron meringuée".to_string(),
                        json!("0,80\u{a0}€ / pièce")
                    ),
                    (
                        "Tartes et flans".to_string(),
                        json!("catégorie, 2 recettes")
                    )
                ]
            ),
            (
                "Articles".to_string(),
                vec![(
                    "Boîte à tartelette".to_string(),
                    json!("0,28\u{a0}€ / pièce")
                )]
            ),
        ]
    );
    let groups = results["groups"].as_array().expect("the groups");
    let first = |index: usize| groups[index]["results"][0].clone();
    assert_eq!(first(0)["found"]["kind"], "recipe");
    assert_eq!(first(0)["icon"], "tartelette");
    let category = groups[0]["results"][1].clone();
    assert_eq!(category["found"]["kind"], "category");
    assert_eq!(category["icon"], "citrus");
    assert_eq!(first(1)["found"]["kind"], "article");
    assert_eq!(first(1)["icon"], "boite");
    assert!(
        first(1)["found"]["id"]
            .as_str()
            .is_some_and(|id| Uuid::parse_str(id).is_ok()),
        "an article found is opened by its identifier"
    );
}

#[tokio::test]
async fn cpt_25_25_a_recipe_and_a_category_found_carry_the_colour_of_the_category_an_article_none()
{
    let data = the_example_data().await;

    let results = searched(&data, "tarte").await;

    let groups = results["groups"].as_array().expect("the groups");
    let colours = [
        groups[0]["results"][0]["colour"].clone(),
        groups[0]["results"][1]["colour"].clone(),
        groups[1]["results"][0]["colour"].clone(),
    ];
    assert_eq!(colours[0], colours[1]);
    assert!(
        colours[0].is_string(),
        "the tartlet's category has a colour"
    );
    assert_eq!(colours[2], Value::Null);
}

#[tokio::test]
async fn cpt_25_15_ac1_the_names_that_start_with_the_text_come_first_whatever_its_accents() {
    let data = the_example_data().await;

    let results = searched(&data, "CRE").await;

    assert_eq!(
        names_in(&results, "Recettes"),
        [
            "Crème citron",
            "Crème pâtissière vanille",
            "Café crème",
            "Pâte sucrée"
        ]
    );
    assert_eq!(names_in(&results, "Articles"), ["Sucre semoule"]);
    assert_eq!(
        names_in(&searched(&data, "reglages").await, "Commandes"),
        ["Réglages…"]
    );
}

#[tokio::test]
async fn cpt_25_15_ac1_an_action_found_carries_what_it_runs_and_its_keys() {
    let data = the_example_data().await;

    let results = searched(&data, "nouvelle rec").await;

    assert_eq!(titles_of(&results), ["Commandes"]);
    assert_eq!(
        results["groups"][0]["results"][0],
        json!({
            "found": { "kind": "action", "action": "new_recipe", "keysShown": "⌘N" },
            "icon": "plus",
            "name": "Nouvelle recette",
            "detail": null,
            "colour": null,
        })
    );
}

#[tokio::test]
async fn cpt_25_15_ac2_an_empty_text_answers_the_recipes_changed_last_and_the_actions() {
    let data = the_example_data().await;
    let before = searched(&data, "").await;
    assert_eq!(titles_of(&before), ["Recettes", "Commandes"]);
    assert_eq!(names_in(&before, "Recettes").len(), 5);
    assert_eq!(
        names_in(&before, "Commandes"),
        [
            "Nouvelle recette",
            "Nouvel article",
            "Nouveau fournisseur",
            "Exporter les données…",
            "Importer des données…",
            "Réglages…",
        ]
    );
    let meringue = searched(&data, "meringue italienne").await["groups"][0]["results"][0]["found"]
        ["id"]
        .as_str()
        .map(|id| Uuid::parse_str(id).expect("an identifier"))
        .expect("the recipe found");
    assert!(!names_in(&before, "Recettes").contains(&"Meringue italienne".to_string()));

    let change: RecipeChange =
        serde_json::from_value(json!({ "icon": "macaron" })).expect("a change");
    change_recipe_inner(&data.recipes.ports(), meringue, change)
        .await
        .expect("the recipe is changed");
    let after = searched(&data, "").await;

    let recent = names_in(&after, "Recettes");
    assert_eq!(recent.len(), 5);
    assert_eq!(recent[0], "Meringue italienne");
    assert_eq!(recent[1..], names_in(&before, "Recettes")[..4]);
    assert_eq!(names_in(&searched(&data, "  ").await, "Recettes"), recent);
}

#[tokio::test]
async fn cpt_25_15_ac3_a_text_that_matches_nothing_answers_no_group() {
    let data = the_example_data().await;

    let results = searched(&data, "zzz").await;

    assert_eq!(results, json!({ "groups": [] }));
}
