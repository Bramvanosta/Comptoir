//! Recipes' nested recipes on SQLite: the contract suites of the nestings, of the recipes that hold
//! a recipe and of the expanded reads, and of the nested recipes written with their entries
//! (`comptoir_recipes::testing::contract`), each case on a database of its own; then a recipe read
//! expanded on SQLite and in memory, which answer alike; then what PostgreSQL proved by a second
//! unit waiting for a lock where the order changes the answer, proven here on two connections, the
//! first unit holding the lock of writing until the second has asked for it.

mod recipes_harness;
// Shared with the other tests of the database, which use what these do not.
#[allow(dead_code)]
mod support;

use comptoir_journal::testing::IdsInOrder;
use comptoir_journal::{WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;
use comptoir_kernel::{Quantity, Unit};
use comptoir_recipes::testing::contract::nesting_writes::{RecipesOfACase, given_recipes};
use comptoir_recipes::testing::contract::{
    InMemory, RecipesHarness, an_actor, articles_of, example_id, in_a_unit, recorder,
};
use comptoir_recipes::testing::{InMemoryRecipeSales, a_component, a_recipe};
use comptoir_recipes::{
    AddNestedRecipeOutcome, AddNestedRecipePorts, AddNestedRecipeRequest, ChangeComponentPorts,
    ChangeComponentRequest, ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest,
    ComponentChange, ComponentWithNestedRecipe, DeleteRecipeOutcome, DeleteRecipePorts,
    DeleteRecipeRequest, ExpandedComponent, ExpandedRecipe, ReadRecipePorts, RecipeChange,
    RecipeId, RecipeReading, RecipeRepository, YieldDescription, add_nested_recipe,
    change_component, change_recipe, delete_recipe, read_expanded_recipe,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use support::Sqlite;

mod contract {
    use super::support::Sqlite;

    mod nesting {
        use super::Sqlite;

        comptoir_recipes::nesting_contract!(Sqlite, #[tokio::test] async);
    }

    mod nesting_writes {
        use super::Sqlite;

        comptoir_recipes::nesting_writes_contract!(Sqlite, #[tokio::test] async);
    }
}

fn recipe_id(case: u32, number: u32) -> RecipeId {
    example_id('e', case, number).into()
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

/// A recipe nesting another that nests a third, each with an ingredient, read expanded: the tart
/// holds the cream, which holds the syrup, and the tart holds the syrup too.
async fn a_tart_read_expanded<H: RecipesHarness>() -> ExpandedRecipe {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = articles_of(&harness, 40).await;
    let (flour, egg) = (articles.flour.id, articles.egg.id);
    let component = |number: u32| a_component().with_id(example_id('7', 40, number).into());
    let names = ["Tarte exemple 40", "Crème exemple 40", "Sirop exemple 40"];
    let recipes = (1..).zip(names).map(|(number, name)| {
        a_recipe()
            .with_id(recipe_id(40, number))
            .named(name)
            .yielding(Quantity::of(1, Unit::Kilogram), None)
            .build()
    });
    let recipes: Vec<_> = recipes.collect();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &recipes {
            stores.add_recipe(one).await?;
        }
        let lines = [
            (1, component(1).of(flour).measuring(grams(200)).at(3)),
            (
                1,
                component(2)
                    .nesting(recipe_id(40, 2))
                    .measuring(grams(300))
                    .at(1),
            ),
            (
                1,
                component(3)
                    .nesting(recipe_id(40, 3))
                    .measuring(grams(20))
                    .at(2),
            ),
            (
                2,
                component(4)
                    .of(egg)
                    .measuring(Quantity::of(3, Unit::Piece))
                    .at(2),
            ),
            (
                2,
                component(5)
                    .nesting(recipe_id(40, 3))
                    .measuring(grams(50))
                    .at(1),
            ),
            (3, component(6).of(flour).measuring(grams(80)).at(1)),
        ];
        for (holder, line) in lines {
            stores
                .add_component(recipe_id(40, holder), &line.build())
                .await?;
        }
        Ok(())
    })
    .await;
    let ports = ReadRecipePorts {
        recipes: harness.unit(),
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };
    let read = read_expanded_recipe(ports, recipe_id(40, 1)).await;
    let read = read.unwrap_or_else(|e| panic!("the expanded read: {e}"));
    read.unwrap_or_else(|refusal| panic!("the expanded read: {}", refusal.message))
}

/// AC2: a recipe nesting another that nests a third, read expanded on SQLite, is answered as the
/// in-memory adapter answers it: each recipe once, level by level, each ingredient with the name
/// and the unit Purchasing gives it.
#[tokio::test]
async fn a_recipe_nesting_another_that_nests_a_third_reads_expanded_as_in_memory() {
    let on_sqlite = a_tart_read_expanded::<Sqlite>().await;
    let in_memory = a_tart_read_expanded::<InMemory>().await;

    assert_eq!(on_sqlite, in_memory);
    let ids: Vec<RecipeId> = on_sqlite.recipes.iter().map(|one| one.id).collect();
    assert_eq!(ids, [1, 2, 3].map(|number| recipe_id(40, number)));
    let ingredients: Vec<(String, Unit)> = on_sqlite
        .recipes
        .iter()
        .flat_map(|one| one.components.iter())
        .filter_map(|one| match one {
            ExpandedComponent::WithIngredient(read) => {
                Some((read.ingredient.name.clone(), read.ingredient.unit))
            }
            ExpandedComponent::WithNestedRecipeId(_) => None,
        })
        .collect();
    assert_eq!(
        ingredients,
        [
            ("Farine exemple 40".to_string(), Unit::Gram),
            ("Oeuf exemple 40".to_string(), Unit::Piece),
            ("Farine exemple 40".to_string(), Unit::Gram),
        ]
    );
}

// What PostgreSQL proved by a second unit waiting for a lock, where the order changes the answer.

/// Adds a quantity of one recipe of a case to another through the unit given.
async fn nested_through<U>(
    the: &RecipesOfACase<Sqlite>,
    writes: &U,
    (holder, nested): (u32, u32),
) -> Answered<ComponentWithNestedRecipe, AddNestedRecipeOutcome>
where
    U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
{
    let ports = AddNestedRecipePorts {
        writes,
        ids: &the.ids,
    };
    let request = AddNestedRecipeRequest {
        recipe_id: recipe_id(the.case, holder),
        nested_recipe_id: recipe_id(the.case, nested),
        quantity: grams(100),
        note: None,
        actor: an_actor(),
    };
    add_nested_recipe(ports, request).await
}

/// The change of the yield of the second recipe of a case to 4 "abaisses", through the unit given.
async fn yielding_pieces_through<U>(
    the: &RecipesOfACase<Sqlite>,
    writes: &U,
) -> Result<ChangeRecipeOutcomeOrChanged, WriteFailure<sqlx::Error>>
where
    U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
{
    let ports = ChangeRecipePorts {
        recipes: &*the.harness.unit,
        writes,
        sales: &InMemoryRecipeSales::default(),
    };
    let request = ChangeRecipeRequest {
        id: recipe_id(the.case, 2),
        change: RecipeChange {
            r#yield: Some(YieldDescription {
                quantity: Quantity::of(4, Unit::Piece),
                noun: Some("abaisses".to_string()),
            }),
            ..RecipeChange::default()
        },
        actor: an_actor(),
    };
    let changed = change_recipe(ports, request).await?;
    Ok(changed.map(|_| ()).map_err(|refusal| refusal.outcome))
}

type ChangeRecipeOutcomeOrChanged = Result<(), ChangeRecipeOutcome>;

/// What a unit gives: its value or its refusal, or its failure.
type Answered<T, O> = Result<Result<T, Refusal<O>>, WriteFailure<sqlx::Error>>;

/// The deletion of a recipe of a case, through the unit given.
async fn deleted_through<U>(
    the: &RecipesOfACase<Sqlite>,
    writes: &U,
    number: u32,
) -> Answered<(), DeleteRecipeOutcome>
where
    U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
{
    let ports = DeleteRecipePorts {
        writes,
        sales: &InMemoryRecipeSales::default(),
    };
    let request = DeleteRecipeRequest {
        id: recipe_id(the.case, number),
        actor: an_actor(),
    };
    delete_recipe(ports, request).await
}

/// The units of what the first recipe of a case holds of the second, and the unit of the yield of
/// the second.
async fn kept_of(the: &RecipesOfACase<Sqlite>) -> (Vec<Unit>, Option<Unit>) {
    let unit = &the.harness.unit;
    let first = unit
        .find_recipe(recipe_id(the.case, 1))
        .await
        .expect("the first");
    let held = first.map(|recipe| {
        let components = recipe.components().iter();
        components.map(|one| one.quantity().unit()).collect()
    });
    let second = unit
        .find_recipe(recipe_id(the.case, 2))
        .await
        .expect("the second");
    (
        held.unwrap_or_default(),
        second.map(|recipe| recipe.r#yield().quantity().unit()),
    )
}

/// CPT-07.2 AC2 on PostgreSQL, "decides one after the other two additions that lock no recipe in
/// common": A holds C and D holds B; adding A to B holds the lock until adding D to C has asked
/// for it, which then reads what the first kept and is refused with the path through it.
#[tokio::test]
async fn a_second_addition_that_would_close_a_cycle_through_the_first_is_refused_with_its_path() {
    let the = given_recipes::<Sqlite>(33, 4).await;
    for (holder, nested) in [(1, 3), (4, 2)] {
        let added = the.nest(holder, nested, grams(100)).await;
        assert!(added.is_ok(), "{holder} holds {nested}: {added:?}");
    }

    let (first, second) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| nested_through(&the, holding, (2, 1)).await,
        async || nested_through(&the, &*the.harness.unit, (3, 4)).await,
    )
    .await;

    assert!(matches!(first, Ok(Ok(_))), "the first: {first:?}");
    let path = [3, 4, 2, 1, 3].map(|number| the.named(number)).to_vec();
    let refused = second.expect("the second's unit").map(|_| ());
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(AddNestedRecipeOutcome::RecipeWouldContainItself { path })
    );
    assert_eq!(the.nested_by(3).await, []);
}

/// CPT-07.2 AC1 on PostgreSQL, "holds the change of the yield back while an addition has read the
/// nested recipe": the component is kept in grams, and the change is refused with the recipe that
/// holds it.
#[tokio::test]
async fn a_change_of_the_yield_asked_while_an_addition_of_the_recipe_holds_the_lock_is_refused() {
    let the = given_recipes::<Sqlite>(36, 2).await;

    let (addition, change) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| nested_through(&the, holding, (1, 2)).await,
        async || yielding_pieces_through(&the, &*the.harness.unit).await,
    )
    .await;

    assert!(matches!(addition, Ok(Ok(_))), "the addition: {addition:?}");
    assert_eq!(
        change.expect("the change's unit"),
        Err(ChangeRecipeOutcome::RecipeUsedAsAComponent {
            uses: vec![the.named(1)]
        })
    );
    assert_eq!(
        kept_of(&the).await,
        (vec![Unit::Gram], Some(Unit::Kilogram))
    );
}

/// CPT-07.2 AC1 on PostgreSQL, "holds the addition back while a change of the yield has read the
/// recipe": the yield is set in pieces, and the addition in grams then meets it and is refused.
#[tokio::test]
async fn an_addition_asked_while_a_change_of_the_yield_holds_the_lock_meets_the_new_yield() {
    let the = given_recipes::<Sqlite>(37, 2).await;

    let (change, addition) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| yielding_pieces_through(&the, holding).await,
        async || nested_through(&the, &*the.harness.unit, (1, 2)).await,
    )
    .await;

    assert_eq!(change.expect("the change's unit"), Ok(()));
    let refusal = addition
        .expect("the addition's unit")
        .expect_err("the addition is refused");
    assert_eq!(refusal.outcome, AddNestedRecipeOutcome::InvalidQuantity);
    assert!(
        refusal
            .message
            .contains("is a number of pieces, as its yield"),
        "{}",
        refusal.message
    );
    assert_eq!(kept_of(&the).await, (vec![], Some(Unit::Piece)));
}

/// CPT-07.2 AC1 on PostgreSQL, "refuses the change of the yield while a change of the quantity of a
/// component that nests the recipe has read it without a lock": the component itself keeps the
/// dimension, and its quantity is changed.
#[tokio::test]
async fn a_change_of_the_yield_asked_while_a_change_of_a_nesting_quantity_holds_the_lock_is_refused()
 {
    let the = given_recipes::<Sqlite>(39, 2).await;
    let added = the.nest(1, 2, grams(100)).await;
    assert!(added.is_ok(), "the addition: {added:?}");
    let articles = articles_of(&the.harness, 39).await;

    let (quantity_change, yield_change) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            let ports = ChangeComponentPorts {
                writes: holding,
                ingredients: &articles.ingredients,
            };
            let request = ChangeComponentRequest {
                recipe_id: recipe_id(39, 1),
                component_id: example_id('7', 39, 1).into(),
                change: ComponentChange {
                    quantity: Some(Quantity::of(1, Unit::Kilogram)),
                    ..ComponentChange::default()
                },
                actor: an_actor(),
            };
            change_component(ports, request).await
        },
        async || yielding_pieces_through(&the, &*the.harness.unit).await,
    )
    .await;

    assert!(
        matches!(quantity_change, Ok(Ok(_))),
        "the change of the quantity: {quantity_change:?}"
    );
    assert_eq!(
        yield_change.expect("the change's unit"),
        Err(ChangeRecipeOutcome::RecipeUsedAsAComponent {
            uses: vec![the.named(1)]
        })
    );
    assert_eq!(
        kept_of(&the).await,
        (vec![Unit::Kilogram], Some(Unit::Kilogram))
    );
}

/// CPT-07.10 AC4 on PostgreSQL, "keeps the component and refuses the deletion, which names the
/// recipe that holds it, when the addition holds the recipe first".
#[tokio::test]
async fn a_deletion_asked_while_an_addition_of_the_recipe_holds_the_lock_is_refused_naming_the_holder()
 {
    let the = given_recipes::<Sqlite>(56, 2).await;

    let (addition, deletion) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| nested_through(&the, holding, (1, 2)).await,
        async || deleted_through(&the, &*the.harness.unit, 2).await,
    )
    .await;

    assert!(matches!(addition, Ok(Ok(_))), "the addition: {addition:?}");
    let refusal = deletion
        .expect("the deletion's unit")
        .expect_err("the deletion is refused");
    assert_eq!(
        refusal.message,
        "the recipe \"Recette exemple 56 B\" cannot be deleted: it is used by the recipe \
         \"Recette exemple 56 A\""
    );
    assert_eq!(
        refusal.outcome,
        DeleteRecipeOutcome::RecipeInUse {
            uses: vec![the.named(1)]
        }
    );
    assert_eq!(the.nested_by(1).await, [recipe_id(56, 2)]);
}

/// CPT-07.10 AC3 on PostgreSQL, "deletes the recipe and answers the addition that no recipe has
/// the identifier, never a failure of the foreign key, when the deletion holds the recipe first".
#[tokio::test]
async fn an_addition_asked_while_the_deletion_of_the_recipe_holds_the_lock_meets_no_recipe() {
    let the = given_recipes::<Sqlite>(57, 2).await;

    let (deletion, addition) = one_after_the_other(
        &the.harness.unit,
        async |holding: &HoldingTheLock<'_>| deleted_through(&the, holding, 2).await,
        async || nested_through(&the, &*the.harness.unit, (1, 2)).await,
    )
    .await;

    assert_eq!(deletion.expect("the deletion's unit"), Ok(()));
    let refusal = addition
        .expect("the addition's unit")
        .expect_err("the addition is refused");
    assert_eq!(refusal.outcome, AddNestedRecipeOutcome::UnknownRecipe);
    assert_eq!(
        refusal.message,
        format!("no recipe has the identifier {}", recipe_id(57, 2))
    );
    assert_eq!(the.nested_by(1).await, []);
    let gone = the.harness.unit.find_recipe(recipe_id(57, 2)).await;
    assert!(matches!(gone, Ok(None)), "the deleted recipe: {gone:?}");
}
