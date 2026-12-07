//! The contract of the steps of a recipe in its repository (the cases of CPT-07.8 of the
//! TypeScript, removed in CPT-07.27). A write the TypeScript answered `false` for, of a step of
//! another recipe or of none, fails here inside the adapter, and its unit keeps nothing
//! (CPT-07.18).

use super::recipes::{failed, find, for_change, harness, recipe, recipe_id, step, step_id};
use super::{RecipesHarness, articles_of, in_a_unit, read, tried_in_a_unit};
use crate::testing::a_step;
use crate::{Recipe, RecipeReading, RecipeRepository, Step, StepContent};

/// The steps of the recipe, read for a change through the unit.
async fn steps_for_change<H: RecipesHarness>(harness: &H, recipe: u32, case: u32) -> Vec<Step> {
    let read = for_change(harness, recipe_id(case, recipe)).await;
    read.map(|recipe| recipe.steps().to_vec())
        .unwrap_or_else(|| panic!("the recipe {recipe} of the case {case}"))
}

/// The steps of the recipe, read outside any unit.
async fn steps_read<H: RecipesHarness>(harness: &H, recipe: u32, case: u32) -> Vec<Step> {
    let read = find(harness, recipe_id(case, recipe)).await;
    read.map(|recipe| recipe.steps().to_vec())
        .unwrap_or_else(|| panic!("the recipe {recipe} of the case {case}"))
}

/// The tart of a case and "Flan exemple <case>", its second recipe, kept.
async fn tart_and_flan<H: RecipesHarness>(harness: &H, case: u32) {
    articles_of(harness, case).await;
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(case, 1).build()).await?;
        let flan = recipe(case, 2).named(&format!("Flan exemple {case}"));
        stores.add_recipe(&flan.build()).await.map(|_| ())
    })
    .await;
}

/// CPT-07.8 AC1: keeps a step added with a text and no time last, after the steps of the recipe,
/// and reads them in their order through the unit.
pub async fn keeps_a_step_added_with_a_text_and_no_time_last_and_reads_them_in_their_order<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 80).await;
    let first = step(80, 1).saying("Foncer.").working(15).build();
    let second = step(80, 2)
        .saying("Cuire.")
        .using("Four exemple", 25)
        .build();
    let third = step(80, 3).saying("Zester le citron.").build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_step(recipe_id(80, 1), &first).await?;
        stores.add_step(recipe_id(80, 1), &second).await?;
        let of_the_flan = step(80, 4).saying("Cuire.").at(1).build();
        stores.add_step(recipe_id(80, 2), &of_the_flan).await
    })
    .await;

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_step(recipe_id(80, 1), &third).await
    })
    .await;

    assert_eq!(
        steps_for_change(&harness, 1, 80).await,
        [first, second, third.clone()]
    );
    assert_eq!(
        third.content(),
        StepContent {
            text: "Zester le citron.".to_string(),
            working_time: None,
            appliance: None,
            appliance_id: None,
            appliance_time: None,
            resting_time: None,
        }
    );
}

/// CPT-07.8 AC4: keeps the three steps of a recipe at new positions all at once, the third first,
/// reads them in that order, keeps none when none is given, and fails the unit, which keeps
/// nothing, for a step of another recipe, alone or given with a step of the recipe, and for one no
/// recipe has given with a step of the recipe: that step keeps its position.
pub async fn keeps_the_three_steps_of_a_recipe_at_new_positions_at_once_the_third_first<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 22).await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for number in 1..=3 {
            stores
                .add_step(recipe_id(22, 1), &step(22, number).build())
                .await?;
        }
        stores
            .add_step(recipe_id(22, 2), &step(22, 4).at(1).build())
            .await
    })
    .await;
    let moved = [
        step(22, 3).at(1).build(),
        step(22, 1).at(2).build(),
        step(22, 2).at(3).build(),
    ];

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.reposition_steps(recipe_id(22, 1), &moved).await?;
        stores.reposition_steps(recipe_id(22, 1), &[]).await
    })
    .await;
    let of_another = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let first = step(22, 1).at(1).build();
        stores.reposition_steps(recipe_id(22, 2), &[first]).await
    })
    .await;

    let mixed = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let kept = step(22, 4).at(2).build();
        let first = step(22, 1).at(1).build();
        stores
            .reposition_steps(recipe_id(22, 2), &[kept, first])
            .await
    })
    .await;
    let with_an_unknown = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let kept = step(22, 4).at(2).build();
        let unknown = step(22, 9).at(1).build();
        stores
            .reposition_steps(recipe_id(22, 2), &[kept, unknown])
            .await
    })
    .await;

    failed(of_another, "a step of another recipe");
    failed(mixed, "a step of the recipe with one of another recipe");
    failed(
        with_an_unknown,
        "a step of the recipe with one no recipe has",
    );
    assert_eq!(steps_read(&harness, 1, 22).await, moved);
    assert_eq!(
        steps_read(&harness, 2, 22).await,
        [step(22, 4).at(1).build()]
    );
}

/// Removes a step of a recipe alone, then closes the gap, and fails the unit, which keeps nothing,
/// for a step of another recipe and for one no recipe has.
pub async fn removes_a_step_of_a_recipe_alone_and_fails_for_one_of_another_recipe_or_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 23).await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for number in 1..=3 {
            stores
                .add_step(recipe_id(23, 1), &step(23, number).build())
                .await?;
        }
        Ok(())
    })
    .await;

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_step(recipe_id(23, 1), step_id(23, 2)).await?;
        let closing = [step(23, 3).at(2).build()];
        stores.reposition_steps(recipe_id(23, 1), &closing).await
    })
    .await;
    let remove = async |recipe: u32, number: u32| {
        tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores
                .remove_step(recipe_id(23, recipe), step_id(23, number))
                .await
        })
        .await
    };
    failed(remove(2, 1).await, "a step of another recipe");
    failed(remove(1, 9).await, "a step no recipe has");

    assert_eq!(
        steps_read(&harness, 1, 23).await,
        [step(23, 1).build(), step(23, 3).at(2).build()]
    );
}

/// Keeps a step with every field at its bounds, read back exactly: a text of 2000 characters on
/// several lines with an emoji sequence, an appliance of 120 characters, times of 1 minute and of
/// 30 days.
pub async fn keeps_a_step_with_every_field_at_its_bounds_read_back_exactly<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    articles_of(&harness, 81).await;
    let opening = "Foncer.\nCuire \u{1F468}\u{200D}\u{1F373}.\n";
    let text = format!(
        "{opening}{}",
        "a".repeat(2000 - opening.encode_utf16().count())
    );
    let appliance = "a".repeat(120);
    let at_its_bounds = a_step()
        .with_id(step_id(81, 1))
        .saying(&text)
        .working(1)
        .using(&appliance, 43_200)
        .resting(43_200)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(81, 1).build()).await?;
        stores.add_step(recipe_id(81, 1), &at_its_bounds).await
    })
    .await;

    let kept = steps_for_change(&harness, 1, 81).await;

    assert_eq!(text.encode_utf16().count(), 2000);
    let contents: Vec<StepContent> = kept.iter().map(Step::content).collect();
    assert_eq!(
        contents,
        [StepContent {
            text,
            working_time: Some(1),
            appliance: Some(appliance),
            appliance_id: None,
            appliance_time: Some(43_200),
            resting_time: Some(43_200),
        }]
    );
}

/// Replaces the text and the times of a step alone: one given at another position keeps its
/// position; and fails the unit, which keeps nothing, for a step of another recipe and for one no
/// recipe has.
pub async fn replaces_the_text_and_the_times_of_a_step_alone_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 82).await;
    let first = step(82, 1).saying("Foncer.");
    let second = step(82, 2)
        .saying("Cuire.")
        .working(15)
        .using("Four exemple", 25)
        .resting(120);
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .add_step(recipe_id(82, 1), &first.clone().build())
            .await?;
        stores.add_step(recipe_id(82, 1), &second.build()).await
    })
    .await;
    let elsewhere = a_step()
        .with_id(step_id(82, 2))
        .saying("Cuire à blanc.")
        .resting(90)
        .at(1);

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .replace_step(recipe_id(82, 1), &elsewhere.clone().build())
            .await
    })
    .await;
    let replace = async |recipe: u32, replacement: Step| {
        tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores
                .replace_step(recipe_id(82, recipe), &replacement)
                .await
        })
        .await
    };
    failed(
        replace(2, first.clone().build()).await,
        "a step of another recipe",
    );
    failed(
        replace(1, step(82, 9).build()).await,
        "a step no recipe has",
    );

    assert_eq!(
        steps_for_change(&harness, 1, 82).await,
        [first.build(), elsewhere.at(2).build()]
    );
}

/// CPT-11.3 AC5: reads every recipe expanded and every recipe listed with its components with its
/// steps too, each with its times in their order, as the recipe read alone holds them: the costs
/// read the times of the recipes below without a read per recipe.
pub async fn reads_the_steps_of_each_recipe_expanded_and_listed_with_the_components_in_their_order<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    tart_and_flan(&harness, 83).await;
    let first = step(83, 1).saying("Foncer.").working(15).build();
    let second = step(83, 2)
        .saying("Cuire.")
        .using("Four exemple", 25)
        .build();
    let third = step(83, 3).saying("Garnir.").working(10).build();
    let of_the_flan = step(83, 4).saying("Cuire.").working(5).at(1).build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_step(recipe_id(83, 1), &first).await?;
        stores.add_step(recipe_id(83, 2), &of_the_flan).await?;
        stores.add_step(recipe_id(83, 1), &second).await?;
        stores.add_step(recipe_id(83, 1), &third).await
    })
    .await;

    let below = harness
        .unit()
        .find_recipe_and_every_recipe_below(recipe_id(83, 1))
        .await;
    let below = read(below, "the recipe expanded");
    let listed = read(
        harness.unit().list_recipes_with_components().await,
        "every recipe with its components",
    );

    let steps_of = |recipes: &[Recipe], number: u32| -> Vec<Step> {
        let recipe = recipes
            .iter()
            .find(|recipe| recipe.id() == recipe_id(83, number))
            .unwrap_or_else(|| panic!("the recipe {number} among {recipes:?}"));
        recipe.steps().to_vec()
    };
    let of_the_tart = [first, second, third];
    assert_eq!(steps_read(&harness, 1, 83).await, of_the_tart);
    assert_eq!(below.len(), 1, "the recipe expanded: {below:?}");
    assert_eq!(steps_of(&below, 1), of_the_tart, "the tart expanded");
    assert_eq!(listed.len(), 2, "every recipe: {listed:?}");
    assert_eq!(steps_of(&listed, 1), of_the_tart, "the tart listed");
    assert_eq!(steps_of(&listed, 2), [of_the_flan], "the flan listed");
}

/// The tests of every case of this suite for a harness: `steps_contract!(Harness, #[test] with
/// at_once)` or `steps_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! steps_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(steps; [$($form)*];
            keeps_a_step_added_with_a_text_and_no_time_last_and_reads_them_in_their_order,
            keeps_the_three_steps_of_a_recipe_at_new_positions_at_once_the_third_first,
            removes_a_step_of_a_recipe_alone_and_fails_for_one_of_another_recipe_or_not_kept,
            keeps_a_step_with_every_field_at_its_bounds_read_back_exactly,
            replaces_the_text_and_the_times_of_a_step_alone_and_fails_for_one_not_kept,
            reads_the_steps_of_each_recipe_expanded_and_listed_with_the_components_in_their_order,
        );
    };
}
