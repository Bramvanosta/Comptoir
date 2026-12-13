//! The undo of a move of an offer and of a merge of two articles on SQLite (CPT-16.18), composed
//! by the app crate across Purchasing and Recipes in one write unit (`undo_write`), on the example
//! data set loaded as the application loads it, where "Beurre doux" is made beside "Beurre doux
//! 82 %". Every name and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;

use comptoir_example_data::{article_id, offer_id};
use comptoir_journal::{UndoOutcome, WriteId};
use comptoir_kernel::{Quantity, Unit};
use comptoir_lib::commands::change_component_inner;
use comptoir_lib::undo::UndoWriteOutcome;
use comptoir_purchasing::{MoveOfferOutcome, UndoPurchasingWriteOutcome};
use comptoir_recipes::{Component, RecipeReading};
use moves_support::MovesOnSqlite;
use serde_json::{Value, json};
use support::arguments;
use uuid::Uuid;

/// The offers of an article, each by its identifier and whether it is the preferred one, in the
/// order of their identifiers.
async fn offers_of(set: &MovesOnSqlite, article: Uuid) -> Vec<(String, bool)> {
    let offers = set.offers_of(article).await;
    let mut offers: Vec<(String, bool)> = offers["offers"]
        .as_array()
        .expect("the offers")
        .iter()
        .map(|offer| {
            (
                offer["id"].as_str().expect("an id").to_string(),
                offer["isPreferred"].as_bool().expect("a flag"),
            )
        })
        .collect();
    offers.sort();
    offers
}

fn offer(id: Uuid, is_preferred: bool) -> (String, bool) {
    (id.to_string(), is_preferred)
}

/// How many prices the offer has.
async fn prices_of(set: &MovesOnSqlite, offer: Uuid) -> i64 {
    let statement = "SELECT count(*) FROM purchase_price WHERE offer_id = ?";
    set.number(statement, &[offer.to_string()]).await
}

/// Whether an article has the identifier.
async fn holds_article(set: &MovesOnSqlite, article: Uuid) -> bool {
    let statement = "SELECT count(*) FROM article WHERE id = ?";
    set.number(statement, &[article.to_string()]).await == 1
}

/// The components of a recipe, read outside any unit.
async fn components_of(set: &MovesOnSqlite, recipe: Uuid) -> Vec<Component> {
    let read = set.recipes.ports().unit.find_recipe(recipe.into()).await;
    let recipe = read.expect("the read").expect("the recipe");
    recipe.components().to_vec()
}

/// The component of a recipe, its article as an identifier, its quantity, its note and its pin.
fn as_held(component: &Component) -> (Option<Uuid>, Quantity, Option<String>, Option<Uuid>) {
    (
        component.article_id().map(Uuid::from),
        component.quantity().clone(),
        component.note().map(str::to_string),
        component.offer_id().map(Uuid::from),
    )
}

/// The component changed through its operation.
async fn changed(set: &MovesOnSqlite, recipe: Uuid, component: &Component, change: Value) {
    change_component_inner(
        &set.recipes.ports(),
        recipe,
        Uuid::from(component.id()),
        arguments(change),
    )
    .await
    .expect("the component changed");
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

/// CPT-16.18 AC3: Grossiste exemple's carton moved onto "Beurre doux", made for the test, is on
/// Beurre doux 82 % again once the move is undone, with its two prices, Laiterie exemple still its
/// preferred offer and the carton not; the undo of that undo moves it onto "Beurre doux" again.
#[tokio::test]
async fn ac3_the_carton_moved_onto_beurre_doux_undone_is_on_beurre_doux_82_again_with_its_prices() {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let before = offers_of(&set, article_id::BEURRE).await;
    set.moved(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await
        .expect("the move");
    let move_write = set.latest_write().await;

    assert_eq!(set.undone(move_write).await, Ok(()));

    assert_eq!(offers_of(&set, article_id::BEURRE).await, before);
    assert_eq!(before, {
        let mut expected = vec![
            offer(offer_id::BEURRE_GROSSISTE, false),
            offer(offer_id::BEURRE_LAITERIE, true),
        ];
        expected.sort();
        expected
    });
    assert_eq!(offers_of(&set, beurre_doux).await, []);
    assert_eq!(prices_of(&set, offer_id::BEURRE_GROSSISTE).await, 2);

    let undo = set.latest_write().await;
    assert_eq!(set.undone(undo).await, Ok(()));
    assert_eq!(
        offers_of(&set, beurre_doux).await,
        [offer(offer_id::BEURRE_GROSSISTE, true)]
    );
    assert_eq!(
        offers_of(&set, article_id::BEURRE).await,
        [offer(offer_id::BEURRE_LAITERIE, true)]
    );
}

/// CPT-16.18: the carton moved onto "Beurre doux", a motte added there since, the carton is the
/// preferred offer of an article that has another: it does not go back, as a move would refuse
/// it, rather than leave "Beurre doux" without a preferred offer, and nothing is written.
#[tokio::test]
async fn the_move_undone_after_an_offer_was_added_to_its_article_is_refused_and_writes_nothing() {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    set.moved(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await
        .expect("the move");
    let move_write = set.latest_write().await;
    let motte = set.motte_of(beurre_doux).await;
    let entries_before = set.entries().await;

    let refused = set.undone(move_write).await;

    assert_eq!(
        refused,
        Err(UndoWriteOutcome::Purchasing(
            UndoPurchasingWriteOutcome::OfferNotMoved(MoveOfferOutcome::PreferredOfferWithOthers)
        ))
    );
    assert_eq!(set.entries().await, entries_before);
    let mut on_beurre_doux = vec![offer(offer_id::BEURRE_GROSSISTE, true), offer(motte, false)];
    on_beurre_doux.sort();
    assert_eq!(offers_of(&set, beurre_doux).await, on_beurre_doux);
}

/// CPT-16.18: a component pinned since on the carton moved would name an offer of another article
/// once the carton went back: the pin is a later change of the move, named, and nothing is
/// written; once the pin is undone the move undoes.
#[tokio::test]
async fn the_move_undone_after_a_component_was_pinned_on_the_carton_is_refused_as_changed_since() {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let recipe = set.recipe_holding("Tarte exemple", &[beurre_doux]).await;
    set.moved(offer_id::BEURRE_GROSSISTE, beurre_doux)
        .await
        .expect("the move");
    let move_write = set.latest_write().await;
    let component = components_of(&set, recipe).await.remove(0);
    let pinned = json!({ "offerId": offer_id::BEURRE_GROSSISTE });
    changed(&set, recipe, &component, pinned).await;
    let pin = set.latest_write().await;
    let entries_before = set.entries().await;

    let refused = set.undone(move_write).await.expect_err("a refusal");

    assert!(
        matches!(&refused, UndoWriteOutcome::Undo(UndoOutcome::ChangedSince(since)) if since.write == pin),
        "{refused:?}"
    );
    assert_eq!(set.entries().await, entries_before);
    assert_eq!(set.undone(pin).await, Ok(()));
    assert_eq!(set.undone(move_write).await, Ok(()));
    assert!(
        offers_of(&set, article_id::BEURRE)
            .await
            .contains(&offer(offer_id::BEURRE_GROSSISTE, false))
    );
}

/// The merge of "Beurre doux", its motte and a recipe made for the test holding it, into Beurre
/// doux 82 %, the motte chosen as the preferred offer of the article kept, the component pinned
/// on the motte and noted: the set, "Beurre doux", its motte, the recipe and the merge's write.
async fn merged_with_the_motte_preferred() -> (MovesOnSqlite, Uuid, Uuid, Uuid, WriteId) {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    let recipe = set.recipe_holding("Tarte exemple", &[beurre_doux]).await;
    let component = components_of(&set, recipe).await.remove(0);
    let change = json!({ "offerId": motte, "note": "pommade" });
    changed(&set, recipe, &component, change).await;
    set.merged(article_id::BEURRE, beurre_doux, Some(motte))
        .await
        .expect("the merge");
    let merge = set.latest_write().await;
    (set, beurre_doux, motte, recipe, merge)
}

/// CPT-16.18 AC4: "Beurre doux" merged into Beurre doux 82 %, a recipe made for the test holding
/// it, the merge undone: "Beurre doux" is back with its identifier and its motte, its preferred
/// offer, Laiterie exemple the preferred offer of Beurre doux 82 % again, and the component of
/// the recipe names "Beurre doux" again with its quantity, its note and its pin; the undo of that
/// undo merges them again.
#[tokio::test]
async fn ac4_beurre_doux_merged_undone_is_back_with_its_offer_and_the_component_points_at_it() {
    let (set, beurre_doux, motte, recipe, merge) = merged_with_the_motte_preferred().await;
    assert!(!holds_article(&set, beurre_doux).await);
    let kept_before_the_merge = {
        let mut kept = vec![
            offer(offer_id::BEURRE_GROSSISTE, false),
            offer(offer_id::BEURRE_LAITERIE, true),
        ];
        kept.sort();
        kept
    };

    assert_eq!(set.undone(merge).await, Ok(()));

    assert!(holds_article(&set, beurre_doux).await);
    assert_eq!(offers_of(&set, beurre_doux).await, [offer(motte, true)]);
    assert_eq!(
        offers_of(&set, article_id::BEURRE).await,
        kept_before_the_merge
    );
    let held: Vec<_> = components_of(&set, recipe)
        .await
        .iter()
        .map(as_held)
        .collect();
    assert_eq!(
        held,
        [(
            Some(beurre_doux),
            grams(100),
            Some("pommade".to_string()),
            Some(motte)
        )]
    );

    let undo = set.latest_write().await;
    assert_eq!(set.undone(undo).await, Ok(()));
    assert!(!holds_article(&set, beurre_doux).await);
    assert!(
        offers_of(&set, article_id::BEURRE)
            .await
            .contains(&offer(motte, true))
    );
    let held: Vec<_> = components_of(&set, recipe)
        .await
        .iter()
        .map(as_held)
        .collect();
    assert_eq!(held[0].0, Some(article_id::BEURRE));
    assert_eq!(held[0].3, Some(motte));
}

/// CPT-16.18 AC5: the merge undone after a later write changed the quantity of a component it
/// pointed is refused as `changed_since`, naming that write, and nothing is written; once that
/// write is undone, it no longer counts and the merge undoes.
#[tokio::test]
async fn ac5_a_merge_undone_after_a_later_write_changed_a_component_it_pointed_is_refused() {
    let (set, beurre_doux, _, recipe, merge) = merged_with_the_motte_preferred().await;
    let component = components_of(&set, recipe).await.remove(0);
    let quantity = json!({ "quantity": { "value": "120", "unit": "gram" } });
    changed(&set, recipe, &component, quantity).await;
    let later = set.latest_write().await;
    let entries_before = set.entries().await;

    let refused = set.undone(merge).await.expect_err("a refusal");

    assert!(
        matches!(&refused, UndoWriteOutcome::Undo(UndoOutcome::ChangedSince(since))
            if since.write == later && since.object_id == Uuid::from(component.id()).to_string()),
        "{refused:?}"
    );
    assert_eq!(set.entries().await, entries_before);
    assert!(!holds_article(&set, beurre_doux).await);

    assert_eq!(set.undone(later).await, Ok(()));
    assert_eq!(set.undone(merge).await, Ok(()));
    assert!(holds_article(&set, beurre_doux).await);
}

/// CPT-16.18: the merge of an article no recipe holds, its motte and its deletion one run of
/// Purchasing, undone: the article comes back first, then its motte; the undo of that undo deletes
/// it once the motte moved again.
#[tokio::test]
async fn a_merge_no_recipe_follows_undone_brings_the_article_back_then_its_offer() {
    let set = MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    set.merged(article_id::BEURRE, beurre_doux, None)
        .await
        .expect("the merge");
    let merge = set.latest_write().await;

    assert_eq!(set.undone(merge).await, Ok(()));
    assert_eq!(offers_of(&set, beurre_doux).await, [offer(motte, true)]);

    let undo = set.latest_write().await;
    assert_eq!(set.undone(undo).await, Ok(()));
    assert!(!holds_article(&set, beurre_doux).await);
    assert!(
        offers_of(&set, article_id::BEURRE)
            .await
            .contains(&offer(motte, false))
    );
}
