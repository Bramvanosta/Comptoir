//! The undo of a write on SQLite (CPT-16.9): what a write read to undo answers holds once it is
//! undone, a write that waits on a later one undoes once that one is undone, and the banner of a
//! deletion of Purchasing undoes the whole write that deleted it when that write did more, a
//! merge, as `undo_write` undoes it, or what the deletion removed alone, an article with its
//! variants; both answer the reasons of `UndoReason`. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{article_id, recipe_id};
use comptoir_lib::commands::{
    add_step_inner, change_recipe_inner, change_step_inner, create_appliance_inner,
    create_article_inner, create_recipe_inner, create_variants_inner, delete_appliance_inner,
    delete_article_inner, delete_recipe_inner, remove_step_inner, undo_purchasing_deletion_inner,
    undo_recipes_deletion_inner,
};
use comptoir_lib::contract::{DeletionNotUndone, ErrorDto, UndoReason, WriteNotUndone};
use comptoir_purchasing::DeletedPurchasingObject;
use comptoir_recipes::DeletedRecipesObject;
use moves_support::MovesOnSqlite;
use serde_json::json;
use support::{arguments, id_of, json_of};
use undo_support::UndoOnSqlite;
use uuid::Uuid;

/// CPT-16.9 AC1: the costs the sheet announces are those the full cost of each recipe reads: its
/// cost now before the undo, and its cost after once the write is really undone.
#[tokio::test]
async fn cpt_16_9_ac1_the_costs_announced_are_those_after_the_undo() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;
    let read = set.read_to_undo(write).await.expect("the write read");
    assert_eq!(read.recipes.len(), 7);
    let mut before = Vec::new();
    for recipe in &read.recipes {
        before.push(set.cost_per_unit_of(&recipe.recipe_id).await);
    }

    set.undone(write).await.expect("the write undone");

    let mut moved = 0;
    for (recipe, now) in read.recipes.iter().zip(before) {
        let after = set.cost_per_unit_of(&recipe.recipe_id).await;
        assert_eq!(
            (recipe.now.as_deref(), recipe.after.as_deref()),
            (Some(now.as_str()), Some(after.as_str())),
            "{}",
            recipe.name
        );
        moved += usize::from(now != after);
    }
    // The figures shown move, though a cost that moves by less than a cent may show the same.
    assert!(moved > 0);
}

/// CPT-16.9 AC3: the first change of the tart's Crème citron undone is refused as
/// `changed_since` and writes nothing; once the second is undone, the first undoes.
#[tokio::test]
async fn cpt_16_9_ac3_a_write_undoes_once_the_later_one_is_undone() {
    let set = UndoOnSqlite::new().await;
    let first = set.creme_citron_of_the_tart_at("650").await;
    let second = set.creme_citron_of_the_tart_at("700").await;
    let entries = set.database.recorded().await.len();

    let refused = set.undone(first).await.expect_err("refused");

    assert!(
        matches!(
            refused,
            ErrorDto::WriteNotUndone {
                data: WriteNotUndone {
                    reason: UndoReason::ChangedSince,
                    ..
                },
                ..
            }
        ),
        "{refused:?}"
    );
    assert_eq!(set.database.recorded().await.len(), entries);
    set.undone(second).await.expect("the second undone");
    let read = set.read_to_undo(first).await.expect("the first read");
    assert_eq!(read.not_undone, None);
    set.undone(first).await.expect("the first undone");
}

/// The banner of the article a merge deleted undoes the whole merge (CPT-16.9): "Beurre doux"
/// back with its motte, the component of the recipe pointing at it again, and the merge marked
/// undone by the banner's write.
#[tokio::test]
async fn the_banner_of_a_merged_article_undoes_the_whole_merge() {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    set.recipe_holding("Tarte exemple", &[beurre_doux]).await;
    set.merged(article_id::BEURRE, beurre_doux, Some(motte))
        .await
        .expect("the merge");

    undo_purchasing_deletion_inner(
        &set.purchasing.ports().await,
        DeletedPurchasingObject::Article(beurre_doux.into()),
    )
    .await
    .expect("the merge undone");

    let offers = set.offers_of(beurre_doux).await;
    assert_eq!(offers["offers"][0]["id"], motte.to_string());
    assert_eq!(offers["offers"][0]["isPreferred"], true);
    let statement = "SELECT count(*) FROM recipe_component WHERE article_id = ?";
    assert_eq!(set.number(statement, &[beurre_doux.to_string()]).await, 1);
    let said = set.said().await;
    let (undo, merge) = (&said[0], &said[1]);
    assert_eq!(merge["undoneBy"], undo["write"]);
    assert_eq!(undo["undoes"], merge["write"]);

    // The same banner again: nothing to undo.
    let again = undo_purchasing_deletion_inner(
        &set.purchasing.ports().await,
        DeletedPurchasingObject::Article(beurre_doux.into()),
    )
    .await
    .expect_err("refused");
    assert_eq!(
        again,
        ErrorDto::DeletionNotUndone {
            message: match &again {
                ErrorDto::DeletionNotUndone { message, .. } => message.clone(),
                _ => String::new(),
            },
            data: DeletionNotUndone {
                reason: UndoReason::NothingToUndo,
                said: "C'est d\u{E9}j\u{E0} revenu.".to_string(),
            },
        }
    );
}

/// The banner of an article deleted with its variants brings them back as before (CPT-16.9): its
/// write holds the article and what it carries alone, and is marked undone by the banner's write.
#[tokio::test]
async fn the_banner_of_an_article_with_its_variants_undoes_its_deletion() {
    let set = UndoOnSqlite::new().await;
    let ports = set.purchasing.ports().await;
    let creation = arguments(json!({
        "name": "Article exemple",
        "type": "ingredient",
        "unit": "kilogram",
        "pieceWeight": { "value": "60", "unit": "gram" },
    }));
    let article = create_article_inner(&ports, creation)
        .await
        .expect("created");
    let id = Uuid::parse_str(&article.id).expect("an identifier");
    let variants = arguments(json!({ "firstName": "Exemple A", "name": "Exemple B" }));
    create_variants_inner(&ports, id, variants)
        .await
        .expect("its variants");
    delete_article_inner(&ports, id).await.expect("deleted");
    let deletion = set.latest_write().await;

    undo_purchasing_deletion_inner(&ports, DeletedPurchasingObject::Article(id.into()))
        .await
        .expect("undone");

    let changes = set.changes().await;
    assert_eq!(
        changes[0].undoes.as_deref(),
        Some(deletion.to_string().as_str())
    );
    assert_eq!(
        changes[1].undone_by.as_deref(),
        Some(changes[0].write.as_str())
    );
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM article_variant WHERE article_id = ?")
            .bind(id.to_string())
            .fetch_one(set.database.pool())
            .await
            .expect("a count");
    assert_eq!(count, 2);
}

/// A recipe created for the case with one step on an example oven created for it too: the
/// recipe, the step and the oven.
async fn a_step_on_an_example_oven(set: &UndoOnSqlite) -> (Uuid, Uuid, Uuid) {
    let venue = set.venue.ports().await;
    let creation = json!({ "name": "Four exemple", "power": "3 kW", "utilisation": "50 %" });
    let oven = create_appliance_inner(&venue, arguments(creation)).await;
    let oven = id_of(
        json_of(oven.expect("the oven"))["id"]
            .as_str()
            .expect("an id"),
    );
    let creation = json!({
        "name": "G\u{E2}teau exemple",
        "yield": { "value": "1", "unit": "kilogram" },
    });
    let recipe = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let recipe = id_of(&recipe.expect("the recipe").id);
    let addition = json!({ "text": "Cuire.", "applianceId": oven, "applianceTime": 25 });
    let step = add_step_inner(&set.recipes.ports(), recipe, arguments(addition)).await;
    let step = id_of(
        json_of(step.expect("the step"))["id"]
            .as_str()
            .expect("an id"),
    );
    (recipe, step, oven)
}

/// The oven deleted, no step using it any more, as Profitability deletes an appliance.
async fn the_oven_deleted(set: &UndoOnSqlite, oven: Uuid) {
    delete_appliance_inner(&set.venue.ports().await, oven)
        .await
        .expect("the oven deleted");
}

/// The count of the rows of a table that have the identifier.
async fn rows_of(set: &UndoOnSqlite, table: &str, id: Uuid) -> i64 {
    let query = format!("SELECT count(*) FROM {table} WHERE id = ?");
    sqlx::query_scalar(sqlx::AssertSqlSafe(query))
        .bind(id.to_string())
        .fetch_one(set.database.pool())
        .await
        .expect("the count")
}

fn refused_as_gone(refused: &ErrorDto) -> bool {
    match refused {
        ErrorDto::WriteNotUndone { data, .. } => data.reason == UndoReason::Gone,
        ErrorDto::DeletionNotUndone { data, .. } => data.reason == UndoReason::Gone,
        _ => false,
    }
}

/// CPT-16.20: a step on an appliance removed, then the appliance deleted: neither the banner nor
/// the undo of the write puts the step back on an appliance that is no more; both are refused as
/// `gone`, nothing written.
#[tokio::test]
async fn cpt_16_20_a_step_removed_does_not_come_back_on_an_appliance_deleted_since() {
    let set = UndoOnSqlite::new().await;
    let (recipe, step, oven) = a_step_on_an_example_oven(&set).await;
    remove_step_inner(&set.recipes.ports(), recipe, step)
        .await
        .expect("the step removed");
    let removal = set.latest_write().await;
    the_oven_deleted(&set, oven).await;
    let entries = set.database.recorded().await.len();

    let by_the_banner = undo_recipes_deletion_inner(
        &set.recipes.ports(),
        DeletedRecipesObject::Step(step.into()),
    )
    .await
    .expect_err("refused");
    let by_the_write = set.undone(removal).await.expect_err("refused");

    assert!(refused_as_gone(&by_the_banner), "{by_the_banner:?}");
    assert!(refused_as_gone(&by_the_write), "{by_the_write:?}");
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(rows_of(&set, "recipe_step", step).await, 0);
}

/// CPT-16.20: a step changed off an appliance, then the appliance deleted: the change undone is
/// refused as `gone`, the step left without an appliance.
#[tokio::test]
async fn cpt_16_20_a_step_changed_off_an_appliance_deleted_since_does_not_go_back_on_it() {
    let set = UndoOnSqlite::new().await;
    let (recipe, step, oven) = a_step_on_an_example_oven(&set).await;
    let change = json!({ "appliance": null, "applianceTime": null });
    change_step_inner(&set.recipes.ports(), recipe, step, arguments(change))
        .await
        .expect("the step changed");
    let change = set.latest_write().await;
    the_oven_deleted(&set, oven).await;
    let entries = set.database.recorded().await.len();

    let refused = set.undone(change).await.expect_err("refused");

    assert!(refused_as_gone(&refused), "{refused:?}");
    assert_eq!(set.database.recorded().await.len(), entries);
    let used: Option<String> =
        sqlx::query_scalar("SELECT appliance_id FROM recipe_step WHERE id = ?")
            .bind(step.to_string())
            .fetch_one(set.database.pool())
            .await
            .expect("the step");
    assert_eq!(used, None);
}

/// CPT-16.20: a recipe deleted with a step on an appliance, then the appliance deleted: the whole
/// recipe does not come back, by the banner or by the undo of the write, both refused as `gone`.
#[tokio::test]
async fn cpt_16_20_a_recipe_deleted_does_not_come_back_with_a_step_on_an_appliance_deleted_since() {
    let set = UndoOnSqlite::new().await;
    let (recipe, _, oven) = a_step_on_an_example_oven(&set).await;
    delete_recipe_inner(&set.recipes.ports(), recipe)
        .await
        .expect("the recipe deleted");
    let deletion = set.latest_write().await;
    the_oven_deleted(&set, oven).await;
    let entries = set.database.recorded().await.len();

    let by_the_banner = undo_recipes_deletion_inner(
        &set.recipes.ports(),
        DeletedRecipesObject::Recipe(recipe.into()),
    )
    .await
    .expect_err("refused");
    let by_the_write = set.undone(deletion).await.expect_err("refused");

    assert!(refused_as_gone(&by_the_banner), "{by_the_banner:?}");
    assert!(refused_as_gone(&by_the_write), "{by_the_write:?}");
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(rows_of(&set, "recipe", recipe).await, 0);
}

/// CPT-26.18 AC2: the Paris-brest of the example data weighed 70 g a piece after baking keeps it,
/// one entry records it, which Activité says "Poids après cuisson : rien devient 70 g"; the write
/// undone, it has none again.
#[tokio::test]
async fn cpt_26_18_ac2_the_paris_brest_weighed_70_g_after_baking_is_said_by_activite_and_undone() {
    let set = UndoOnSqlite::new().await;
    let entries = set.database.recorded().await.len();

    let weighed = change_recipe_inner(
        &set.recipes.ports(),
        recipe_id::PARIS_BREST,
        arguments(json!({ "pieceWeightAfterBaking": { "value": "70", "unit": "gram" } })),
    )
    .await
    .expect("the Paris-brest weighed");
    let write = set.latest_write().await;
    let said = set.changes().await;

    assert_eq!(
        json_of(weighed.piece_weight_after_baking),
        json!({ "value": { "numerator": "70", "denominator": "1" }, "unit": "gram" })
    );
    assert_eq!(set.database.recorded().await.len(), entries + 1);
    let last = said.first().expect("the change of the weight");
    assert_eq!(
        last.detail_shown.as_deref(),
        Some("Poids apr\u{E8}s cuisson\u{202F}: rien devient 70 g.")
    );
    set.undone(write).await.expect("the weight undone");
    let read =
        comptoir_lib::commands::read_recipe_inner(&set.recipes.ports(), recipe_id::PARIS_BREST)
            .await
            .expect("the Paris-brest");
    assert_eq!(read.piece_weight_after_baking, None);
}
