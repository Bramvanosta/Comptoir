//! AC3 of CPT-07.30: a recipe read expanded on SQLite asks as many queries whatever the number of
//! recipes it nests. The statements are counted by `comptoir_sqlite::testing::statements`, this
//! test alone in its binary.

mod recipes_harness;
// Shared with the other tests of the database, which use what this one does not.
#[allow(dead_code)]
mod support;

use comptoir_journal::testing::IdsInOrder;
use comptoir_kernel::{Quantity, Unit};
use comptoir_recipes::testing::contract::{
    RecipesHarness, articles_of, example_id, in_a_unit, recorder,
};
use comptoir_recipes::testing::{a_component, a_recipe};
use comptoir_recipes::{ReadRecipePorts, RecipeId, RecipeRepository, read_expanded_recipe};
use support::Sqlite;

fn recipe_id(number: u32) -> RecipeId {
    example_id('e', 41, number).into()
}

#[tokio::test]
async fn a_recipe_read_expanded_asks_as_many_queries_whether_it_nests_one_recipe_or_ten() {
    let harness = Sqlite::new(recorder(IdsInOrder::default())).await;
    let articles = articles_of(&harness, 41).await;
    let flour = articles.flour.id;
    // The first holds the second; the third holds the fourth, which holds the fifth, and so on
    // down to the thirteenth: ten recipes below it. Each holds some flour.
    in_a_unit(
        &harness,
        async |stores: &mut <Sqlite as RecipesHarness>::Stores| {
            for number in 1..=13 {
                let recipe = a_recipe()
                    .with_id(recipe_id(number))
                    .named(&format!("Recette exemple 41 numéro {number}"))
                    .yielding(Quantity::of(1, Unit::Kilogram), None)
                    .build();
                stores.add_recipe(&recipe).await?;
                let ingredient = a_component()
                    .with_id(example_id('7', 41, number).into())
                    .of(flour)
                    .at(1);
                stores
                    .add_component(recipe_id(number), &ingredient.build())
                    .await?;
            }
            for holder in [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] {
                let nesting = a_component()
                    .with_id(example_id('7', 42, holder).into())
                    .nesting(recipe_id(holder + 1))
                    .at(2);
                stores
                    .add_component(recipe_id(holder), &nesting.build())
                    .await?;
            }
            Ok(())
        },
    )
    .await;
    let asked = async |id: RecipeId| {
        let read = async || {
            let ports = ReadRecipePorts {
                recipes: harness.unit(),
                ingredients: &articles.ingredients,
                appliances: &articles.appliances,
            };
            let read = read_expanded_recipe(ports, id).await.expect("the read");
            read.map(|expanded| expanded.recipes.len())
                .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        };
        read().await;
        comptoir_sqlite::testing::statements::counted(read).await
    };

    let (one_below, asked_for_one) = asked(recipe_id(1)).await;
    let (ten_below, asked_for_ten) = asked(recipe_id(3)).await;

    assert_eq!((one_below, ten_below), (2, 11), "the recipes read");
    assert!(asked_for_one > 0, "no query was counted");
    assert_eq!(asked_for_ten, asked_for_one, "the queries asked");
}
