//! What an export of the data folder keeps through an import into an empty station, read back
//! through the operations of the application. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    add_component_inner, change_component_inner, create_article_inner, create_recipe_inner,
    read_recipe_inner,
};
use comptoir_lib::recipes::Recipes;
use comptoir_sqlite::Database;
use serde_json::{Value, json};
use support::{NOW, OnSqlite, arguments, id_of, json_of};
use tempfile::TempDir;

/// Recipes composed on the database given, as the application composes it.
async fn recipes_on(database: &Database) -> Recipes {
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    Recipes::of_the_person_at_the_station(
        database,
        station,
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
    )
}

/// Each component of the recipe read, with whether it is on demand.
async fn on_demand_of(recipes: &Recipes, recipe: &str) -> Vec<(Value, Value)> {
    let read = read_recipe_inner(&recipes.ports(), id_of(recipe))
        .await
        .expect("the recipe");
    json_of(read)["components"]
        .as_array()
        .expect("the components")
        .iter()
        .map(|line| (line["id"].clone(), line["onDemand"].clone()))
        .collect()
}

/// CPT-14.13 AC4: a cup whose milk is on demand, exported and imported into an empty station,
/// reads its milk still on demand and its tea counted.
#[tokio::test]
async fn cpt_14_13_ac4_a_component_on_demand_exported_and_imported_is_still_on_demand() {
    let elsewhere = TempDir::new().expect("a folder");
    let exported = OnSqlite::new().await;
    let recipes = recipes_on(&exported.database).await;
    let article = async |name: &str, unit: &str| {
        let creation = json!({ "name": name, "type": "ingredient", "unit": unit });
        create_article_inner(&exported.ports().await, arguments(creation))
            .await
            .expect("the article")
            .id
    };
    let (tea, milk) = (
        article("Thé exemple", "gram").await,
        article("Lait exemple", "millilitre").await,
    );
    let cup = create_recipe_inner(
        &recipes.ports(),
        arguments(json!({
            "name": "Tasse exemple",
            "yield": { "value": "1", "unit": "piece" },
            "yieldNoun": "tasse",
        })),
    )
    .await
    .expect("the cup")
    .id;
    let line = async |article: &str, quantity: Value| {
        let addition = json!({ "articleId": article, "quantity": quantity });
        json_of(
            add_component_inner(&recipes.ports(), id_of(&cup), arguments(addition))
                .await
                .expect("the line"),
        )["id"]
            .clone()
    };
    let tea_line = line(&tea, json!({ "value": "4", "unit": "gram" })).await;
    let milk_line = line(&milk, json!({ "value": "20", "unit": "millilitre" })).await;
    change_component_inner(
        &recipes.ports(),
        id_of(&cup),
        id_of(milk_line.as_str().expect("an identifier")),
        arguments(json!({ "onDemand": true })),
    )
    .await
    .expect("the milk on demand");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .database
        .export(&file, &FixedClock::at(time(NOW)), "1.2.3-exemple")
        .await
        .expect("the export");
    let folder = TempDir::new().expect("a data folder");
    let empty = Database::open(folder.path()).await.expect("the database");

    empty.import_into_empty(&file).await.expect("the import");

    let imported = recipes_on(&empty).await;
    assert_eq!(
        on_demand_of(&imported, &cup).await,
        [(tea_line, json!(false)), (milk_line, json!(true))]
    );
}
