//! A recipe's label read on SQLite (CPT-26.19 AC4): the labelling's ports fulfilled from Recipes
//! and Purchasing ask as many statements for a recipe of six levels and forty components as for
//! one of three levels and four, counted by `comptoir_sqlite::testing::statements` alone in a
//! child process of this binary; and nothing is kept between two reads, so that the allergens of
//! an article changed between them show at the second. Every recipe, article and figure is an
//! example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use std::process::Command;

use comptoir_lib::commands::{add_component_inner, change_article_inner, create_recipe_inner};
use comptoir_sqlite::testing::statements::counted;
use labelling_support::{ExampleOnSqlite, article_of_the_set, recipe_of_the_set};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

const COUNTING_CHILD: &str = "COMPTOIR_RECIPE_LABEL_STATEMENTS_CHILD";

fn arguments<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("the arguments are unreadable: {e}"))
}

/// The articles of the set the recipes of these cases hold, in turn.
const ARTICLES: [&str; 4] = [
    "Farine T55",
    "Beurre doux 82 %",
    "Sucre semoule",
    "Oeufs entiers liquides",
];

/// A recipe of the case, yielding a kilogram, created through its use case.
async fn a_recipe(on: &ExampleOnSqlite, name: &str) -> Uuid {
    let creation = json!({ "name": name, "yield": { "value": "1", "unit": "kilogram" } });
    let created = create_recipe_inner(&on.recipes.ports(), arguments(creation))
        .await
        .unwrap_or_else(|e| panic!("the recipe: {e:?}"));
    created.id.parse().expect("an identifier")
}

/// A component of 100 g added to a recipe through its use case: an article or a base.
async fn a_component(on: &ExampleOnSqlite, recipe: Uuid, held: Value) {
    let mut addition = json!({ "quantity": { "value": "100", "unit": "gram" } });
    addition
        .as_object_mut()
        .expect("an object")
        .extend(held.as_object().expect("an object").clone());
    add_component_inner(&on.recipes.ports(), recipe, arguments(addition))
        .await
        .unwrap_or_else(|e| panic!("the component: {e:?}"));
}

/// A recipe of `levels` levels, each but the first holding the one below, the first `first`
/// articles and each other `each` articles, the articles of the case in turn: the recipe at the
/// top.
async fn a_recipe_of_levels(
    on: &ExampleOnSqlite,
    named: &str,
    levels: usize,
    first: usize,
    each: usize,
) -> Uuid {
    let mut below: Option<Uuid> = None;
    let mut held = 0;
    for level in 1..=levels {
        let recipe = a_recipe(on, &format!("{named} {level}")).await;
        if let Some(base) = below {
            a_component(on, recipe, json!({ "recipeId": base })).await;
        }
        let count = if level == 1 { first } else { each };
        for _ in 0..count {
            let article = article_of_the_set(ARTICLES[held % ARTICLES.len()]);
            a_component(on, recipe, json!({ "articleId": article })).await;
            held += 1;
        }
        below = Some(recipe);
    }
    below.expect("a level at least")
}

/// CPT-26.19 AC4, the count itself: alone in a child process of this binary, since the statements
/// are counted for the whole process.
#[tokio::test]
#[ignore = "run alone in a child process by cpt_26_19_ac4_a_label_reads_as_many_statements_for_six_levels_and_forty_components_as_for_three_and_four"]
async fn counts_the_statements_of_a_label_of_three_levels_then_of_six() {
    assert!(
        std::env::var_os(COUNTING_CHILD).is_some(),
        "run by its parent test alone in its process"
    );
    let on = ExampleOnSqlite::loaded().await;
    // Three levels: 1, then 2 at each of the two above, five in all; six: 10, then 6 at each of the
    // five above, forty in all.
    let small = a_recipe_of_levels(&on, "Petite recette exemple", 3, 1, 1).await;
    let large = a_recipe_of_levels(&on, "Grande recette exemple", 6, 10, 5).await;

    let (small_read, for_small) = counted(async || on.label(small).await).await;
    let (large_read, for_large) = counted(async || on.label(large).await).await;

    let small_read = small_read.expect("the label of three levels");
    let large_read = large_read.expect("the label of six levels");
    assert_eq!(small_read["label"]["name"], "Petite recette exemple 3");
    assert_eq!(large_read["label"]["name"], "Grande recette exemple 6");
    let tags = |read: &Value| -> Vec<String> {
        (read["allergens"].as_array().expect("the allergens").iter())
            .map(|one| one["tag"]["shown"].as_str().expect("its words").to_string())
            .collect()
    };
    assert_eq!(tags(&small_read), ["Gluten (blé)", "Lait"]);
    assert_eq!(tags(&large_read), ["Gluten (blé)", "Œufs", "Lait"]);
    println!("a label of three levels: {for_small} statements; of six: {for_large}");
    assert!(for_small > 0, "no statement was counted");
    assert_eq!(for_large, for_small, "as many statements");
}

#[test]
fn cpt_26_19_ac4_a_label_reads_as_many_statements_for_six_levels_and_forty_components_as_for_three_and_four()
 {
    let binary = std::env::current_exe().expect("the test binary");
    let output = Command::new(binary)
        .args([
            "counts_the_statements_of_a_label_of_three_levels_then_of_six",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(COUNTING_CHILD, "1")
        .output()
        .expect("the child process");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        output.status.success() && said.contains("1 passed"),
        "the count in its child process:\n{said}"
    );
}

/// CPT-26.19 AC4: the butter's allergens changed between two reads of the tartelette's label, the
/// second says them: soja, which the butter now brings too.
#[tokio::test]
async fn cpt_26_19_ac4_the_allergens_of_the_butter_changed_between_two_reads_show_at_the_second() {
    let on = ExampleOnSqlite::loaded().await;
    let tartelette = recipe_of_the_set("Tartelette citron meringuée");
    let butter = article_of_the_set("Beurre doux 82 %");
    let contained = |read: &Value| -> Vec<String> {
        (read["allergens"].as_array().expect("the allergens").iter())
            .map(|one| one["tag"]["shown"].as_str().expect("its words").to_string())
            .collect()
    };

    let before = on.label(tartelette).await.expect("the label");
    change_article_inner(
        &on.purchasing.ports().await,
        butter,
        arguments(json!({ "allergens": ["soybeans", "milk"] })),
    )
    .await
    .unwrap_or_else(|e| panic!("the butter changed: {e:?}"));
    let after = on.label(tartelette).await.expect("the label");

    assert_eq!(contained(&before), ["Gluten (blé)", "Œufs", "Lait"]);
    assert_eq!(contained(&after), ["Gluten (blé)", "Œufs", "Soja", "Lait"]);
    assert_eq!(
        after["allergens"][2]["broughtBy"],
        "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %"
    );
    assert_eq!(
        after["notContainedShown"],
        "10, sous réserve de Citron vert"
    );
}
