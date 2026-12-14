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

use comptoir_example_data::article_id;
use comptoir_lib::commands::{
    create_article_inner, create_variants_inner, delete_article_inner,
    undo_purchasing_deletion_inner,
};
use comptoir_lib::contract::{DeletionNotUndone, ErrorDto, UndoReason, WriteNotUndone};
use comptoir_purchasing::DeletedPurchasingObject;
use moves_support::MovesOnSqlite;
use serde_json::json;
use support::arguments;
use undo_support::UndoOnSqlite;
use uuid::Uuid;

/// CPT-16.9 AC1: the costs the sheet announces are those the full cost of each recipe reads: its
/// cost now before the undo, and its cost after once the write is really undone.
#[tokio::test]
async fn cpt_16_9_ac1_the_costs_announced_are_those_after_the_undo() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;
    let read = set.read_to_undo(write).await.expect("the write read");
    assert_eq!(read.recipes.len(), 6);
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
