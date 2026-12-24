//! The contract of the recipes and their components: their repository and their reads (the
//! TypeScript, removed in CPT-07.27), but for the nestings, the nested recipes and the expanded
//! reads (`nesting`), the steps (`steps`) and what Purchasing answers (CPT-07.31). A write the
//! TypeScript answered `false` for, of an object that is not kept, fails here inside the adapter,
//! and its unit keeps nothing (CPT-07.18).

use comptoir_journal::testing::IdsInOrder;
use comptoir_journal::{ChangeAction, Entries, FieldChange, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{BigInt, Name, Quantity, Ratio, RatioWireForm, Unit};
use futures_util::future::join_all;
use serde_json::json;

use super::tried_in_a_unit;
use super::{
    RecipesHarness, an_actor, articles_of, example_id, in_a_unit, read, read_in_a_unit, recorder,
};
use crate::testing::{ComponentBuilder, RecipeBuilder, StepBuilder, a_component, a_recipe, a_step};
use crate::{
    ArticleId, COMPONENT_OBJECT_KIND, ComponentId, ListedRecipe, NamedRecipe, ReadRecipePorts,
    Recipe, RecipeAddition, RecipeId, RecipeReading, RecipeReplacement, RecipeRepository, StepId,
    point_components_at_article, read_expanded_recipe,
};

/// How many writes of one name the cases at the same time start.
const SAME_TIME_WRITES: usize = 8;

pub(super) async fn harness<H: RecipesHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

pub(super) fn recipe_id(case: u32, number: u32) -> RecipeId {
    example_id('e', case, number).into()
}

pub(super) fn component_id(case: u32, number: u32) -> ComponentId {
    example_id('7', case, number).into()
}

pub(super) fn step_id(case: u32, number: u32) -> StepId {
    example_id('b', case, number).into()
}

/// A step of a case, "Étape exemple <number>.", at the position of its number.
pub(super) fn step(case: u32, number: u32) -> StepBuilder {
    a_step()
        .with_id(step_id(case, number))
        .saying(&format!("Étape exemple {number}."))
        .at(i64::from(number))
}

/// The recipe of a case, "Tarte exemple <case>" unless named otherwise.
pub(super) fn recipe(case: u32, number: u32) -> RecipeBuilder {
    a_recipe()
        .with_id(recipe_id(case, number))
        .named(&format!("Tarte exemple {case}"))
}

/// A component of a case, of the article given.
pub(super) fn component(case: u32, number: u32, article_id: ArticleId) -> ComponentBuilder {
    a_component()
        .with_id(component_id(case, number))
        .of(article_id)
}

/// The name of a recipe, as a person would write it.
fn name(text: &str) -> Name {
    a_recipe().named(text).build().name().clone()
}

pub(super) fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn big(digits: &str) -> BigInt {
    digits
        .parse()
        .unwrap_or_else(|e| panic!("the number {digits}: {e}"))
}

/// A ratio of forty digits above and forty below: (10^40 - 1) / 10^39.
fn of_forty_digits() -> Ratio {
    Ratio::of(big(&"9".repeat(40)), big(&format!("1{}", "0".repeat(39))))
}

/// A ratio as it travels: its numerator and its denominator.
fn written(ratio: &Ratio) -> (String, String) {
    let RatioWireForm {
        numerator,
        denominator,
    } = RatioWireForm::of(ratio);
    (numerator, denominator)
}

pub(super) async fn find<H: RecipesHarness>(harness: &H, id: RecipeId) -> Option<Recipe> {
    read(harness.unit().find_recipe(id).await, "the recipe")
}

async fn find_named<H: RecipesHarness>(harness: &H, text: &str) -> Option<ListedRecipe> {
    let found = harness.unit().find_recipe_by_name(&name(text)).await;
    read(found, "the recipe by its name")
}

pub(super) async fn listed<H: RecipesHarness>(harness: &H) -> Vec<ListedRecipe> {
    read(harness.unit().list_recipes().await, "the list")
}

pub(super) async fn for_change<H: RecipesHarness>(harness: &H, id: RecipeId) -> Option<Recipe> {
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.find_recipe_for_change(id).await
    })
    .await
}

/// Panics unless the unit failed with a failure of the adapter.
pub(super) fn failed<R: std::fmt::Debug, E: std::fmt::Debug>(
    tried: Result<R, WriteFailure<E>>,
    what: &str,
) {
    assert!(
        matches!(tried, Err(WriteFailure::Failed(_))),
        "{what}: the unit did not fail: {tried:?}"
    );
}

/// CPT-07.1 AC1: keeps a recipe with its name and a yield of 8 "parts", lists it, finds it by its
/// name in another letter case, and reads it alone without a component.
pub async fn keeps_a_recipe_lists_it_finds_it_by_its_name_and_reads_it_without_a_component<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let tart = recipe(1, 1)
        .yielding(Quantity::of(8, Unit::Piece), Some("parts"))
        .build();

    let addition = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&tart).await
    })
    .await;

    assert_eq!(addition, RecipeAddition::Added);
    let as_listed = ListedRecipe::from(&tart);
    assert!(listed(&harness).await.contains(&as_listed));
    assert_eq!(
        find_named(&harness, "TARTE exemple 1").await,
        Some(as_listed)
    );
    assert_eq!(find(&harness, tart.id()).await.as_ref(), Some(&tart));
    let kept = for_change(&harness, tart.id()).await;
    assert_eq!(kept.as_ref(), Some(&tart));
    let fields = kept.map(|kept| {
        let quantity = kept.r#yield().quantity().clone();
        let noun = kept.r#yield().noun().map(str::to_string);
        (kept.name().value().to_string(), quantity, noun)
    });
    assert_eq!(
        fields,
        Some((
            "Tarte exemple 1".to_string(),
            Quantity::of(8, Unit::Piece),
            Some("parts".to_string())
        ))
    );
    assert!(kept_components(&harness, tart.id()).await.is_empty());
}

async fn kept_components<H: RecipesHarness>(harness: &H, id: RecipeId) -> Vec<crate::Component> {
    let found = find(harness, id).await;
    found
        .map(|recipe| recipe.components().to_vec())
        .unwrap_or_default()
}

/// Keeps a yield in every unit, with the noun of a piece for pieces alone, and one of forty digits
/// above and below, read back exactly.
pub async fn keeps_a_yield_in_every_unit_and_one_of_forty_digits_read_back_exactly<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let mut of_every_unit: Vec<Recipe> = Unit::ALL
        .into_iter()
        .zip(0..)
        .map(|(unit, number)| {
            let noun = (unit == Unit::Piece).then_some("entremets");
            recipe(2, number)
                .named(&format!("Recette exemple 2 en {}", unit.name()))
                .yielding(Quantity::of(12, unit), noun)
                .build()
        })
        .collect();
    of_every_unit.push(
        recipe(2, 9)
            .named("Recette exemple 2 précise")
            .yielding(Quantity::of(of_forty_digits(), Unit::Litre), None)
            .build(),
    );

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &of_every_unit {
            stores.add_recipe(one).await?;
        }
        Ok(())
    })
    .await;

    for one in &of_every_unit {
        assert_eq!(find(&harness, one.id()).await.as_ref(), Some(one));
    }
    let precise = find(&harness, recipe_id(2, 9)).await;
    let read = precise.map(|precise| {
        let noun = precise.r#yield().noun().map(str::to_string);
        (noun, written(precise.r#yield().quantity().value()))
    });
    assert_eq!(
        read,
        Some((None, ("9".repeat(40), format!("1{}", "0".repeat(39)))))
    );
}

/// CPT-26.18 AC4: keeps a recipe with what a piece weighs after baking, one marked without
/// nutrition values and one whose weight has forty digits, reads each back as it was, alone and
/// for a change, then replaces the weight and the mark, and removes both.
pub async fn keeps_the_weight_after_baking_and_the_mark_replaces_them_and_removes_them<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let weighed = || recipe(95, 1).weighing_after_baking(grams(100));
    let marked = recipe(95, 2)
        .named("Infusion exemple 95")
        .without_nutrition_values()
        .build();
    let precise = recipe(95, 3)
        .named("Entremets exemple 95")
        .weighing_after_baking(Quantity::of(of_forty_digits(), Unit::Kilogram))
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&weighed().build()).await?;
        stores.add_recipe(&marked).await?;
        stores.add_recipe(&precise).await
    })
    .await;

    assert_eq!(
        find(&harness, recipe_id(95, 1)).await,
        Some(weighed().build())
    );
    assert_eq!(find(&harness, recipe_id(95, 2)).await, Some(marked.clone()));
    assert_eq!(
        find(&harness, recipe_id(95, 3)).await,
        Some(precise.clone())
    );
    assert_eq!(
        for_change(&harness, recipe_id(95, 1)).await,
        Some(weighed().build())
    );
    let read = find(&harness, recipe_id(95, 3)).await.and_then(|read| {
        read.piece_weight_after_baking()
            .map(|weight| (written(weight.value()), weight.unit()))
    });
    assert_eq!(
        read,
        Some((
            ("9".repeat(40), format!("1{}", "0".repeat(39))),
            Unit::Kilogram
        ))
    );
    let read = find(&harness, recipe_id(95, 2)).await;
    assert_eq!(
        read.map(|read| (
            read.piece_weight_after_baking().cloned(),
            read.without_nutrition_values()
        )),
        Some((None, true))
    );

    let replace = async |replacement: Recipe| {
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.replace_recipe(&replacement).await
        })
        .await
    };
    let reweighed = recipe(95, 1)
        .weighing_after_baking(grams(70))
        .without_nutrition_values()
        .build();
    let first = replace(reweighed.clone()).await;
    let after_first = find(&harness, recipe_id(95, 1)).await;
    let second = replace(recipe(95, 1).build()).await;

    assert_eq!(
        [first, second],
        [RecipeReplacement::Replaced, RecipeReplacement::Replaced]
    );
    assert_eq!(after_first, Some(reweighed));
    let removed = find(&harness, recipe_id(95, 1)).await;
    assert_eq!(removed, Some(recipe(95, 1).build()));
    assert_eq!(
        removed.map(|read| (
            read.piece_weight_after_baking().cloned(),
            read.without_nutrition_values()
        )),
        Some((None, false))
    );
}

/// CPT-07.1 AC1: refuses a second recipe under the same name in another letter case, as a value,
/// and keeps one of those added under one name at the same time.
pub async fn refuses_a_second_recipe_under_one_name_and_keeps_one_of_those_added_at_the_same_time<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let first = recipe(3, 1).build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&first).await
    })
    .await;

    let same_name = recipe(3, 2).named("TARTE EXEMPLE 3").build();
    let refused = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&same_name).await
    })
    .await;
    let same_time: Vec<Recipe> = (0..SAME_TIME_WRITES)
        .map(|n| recipe(3, n as u32 + 3).named("Flan exemple 3").build())
        .collect();
    let additions = join_all(same_time.iter().map(|one| {
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.add_recipe(one).await
        })
    }))
    .await;

    assert_eq!(refused, RecipeAddition::NameAlreadyUsed);
    let count = |kind| additions.iter().filter(|a| **a == kind).count();
    assert_eq!(
        (
            count(RecipeAddition::Added),
            count(RecipeAddition::NameAlreadyUsed)
        ),
        (1, SAME_TIME_WRITES - 1)
    );
    let mut names: Vec<String> = listed(&harness)
        .await
        .into_iter()
        .map(|one| one.name.value().to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["Flan exemple 3", "Tarte exemple 3"]);
}

/// Replaces the name and the yield of a recipe, its quantity, its unit and the noun of its pieces,
/// and leaves its components as they are.
pub async fn replaces_the_name_and_the_yield_of_a_recipe_and_leaves_its_components<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 4).await;
    let line = || {
        component(4, 1, articles.flour.id)
            .noted("pour les moules")
            .at(3)
    };
    let added = line().build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(4, 1).build()).await?;
        stores.add_component(recipe_id(4, 1), &added).await
    })
    .await;
    let in_kilograms = || {
        recipe(4, 1)
            .named("Ganache exemple 4")
            .yielding(Quantity::of(Ratio::of(5, 2), Unit::Kilogram), None)
    };
    let in_pots = || {
        recipe(4, 1)
            .named("Ganache exemple 4")
            .yielding(Quantity::of(12, Unit::Piece), Some("pots"))
    };

    let replace = async |builder: RecipeBuilder| {
        let replacement = builder.build();
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.replace_recipe(&replacement).await
        })
        .await
    };
    let first = replace(in_kilograms()).await;
    let renamed = find(&harness, recipe_id(4, 1)).await;
    let second = replace(in_pots()).await;

    assert_eq!(
        [first, second],
        [RecipeReplacement::Replaced, RecipeReplacement::Replaced]
    );
    assert_eq!(renamed, Some(in_kilograms().with([line()]).build()));
    let read = renamed.map(|renamed| {
        let quantity = written(renamed.r#yield().quantity().value());
        (quantity, renamed.r#yield().noun().map(str::to_string))
    });
    assert_eq!(read, Some((("5".to_string(), "2".to_string()), None)));
    assert_eq!(
        find(&harness, recipe_id(4, 1)).await,
        Some(in_pots().with([line()]).build())
    );
    let by_its_new_name = find_named(&harness, "GANACHE exemple 4").await;
    assert_eq!(by_its_new_name.map(|one| one.id), Some(recipe_id(4, 1)));
    assert_eq!(find_named(&harness, "Tarte exemple 4").await, None);
}

/// Says that it replaced no recipe under an identifier none has, refuses the name of another recipe
/// as a value, the unit going on, and gives one name to one of two recipes renamed at the same
/// time.
pub async fn says_unknown_refuses_the_name_of_another_and_gives_one_name_to_one_of_two_renamings<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(5, 1).build()).await?;
        stores
            .add_recipe(&recipe(5, 2).named("Flan exemple 5").build())
            .await?;
        stores
            .add_recipe(&recipe(5, 3).named("Cake exemple 5").build())
            .await
    })
    .await;

    let outcomes = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores
                .replace_recipe(&recipe(5, 9).named("Sablé exemple 5").build())
                .await?,
            stores
                .replace_recipe(&recipe(5, 1).named("FLAN exemple 5").build())
                .await?,
            stores
                .replace_recipe(&recipe(5, 1).named("Tarte exemple 5 bis").build())
                .await?,
        ])
    })
    .await;
    let renamed: Vec<Recipe> = [2, 3]
        .map(|number| recipe(5, number).named("Brioche exemple 5").build())
        .to_vec();
    let renamings = join_all(renamed.iter().map(|one| {
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.replace_recipe(one).await
        })
    }))
    .await;

    assert_eq!(
        outcomes,
        [
            RecipeReplacement::UnknownRecipe,
            RecipeReplacement::NameAlreadyUsed,
            RecipeReplacement::Replaced,
        ]
    );
    let replaced = renamings
        .iter()
        .filter(|one| **one == RecipeReplacement::Replaced)
        .count();
    assert_eq!(
        (replaced, renamings.len()),
        (1, 2),
        "the renamings: {renamings:?}"
    );
    assert!(renamings.contains(&RecipeReplacement::NameAlreadyUsed));
    let names: Vec<String> = listed(&harness)
        .await
        .into_iter()
        .map(|one| one.name.value().to_string())
        .collect();
    let brioches = names.iter().filter(|n| *n == "Brioche exemple 5").count();
    assert_eq!(brioches, 1, "the names: {names:?}");
    assert!(names.contains(&"Tarte exemple 5 bis".to_string()));
}

/// CPT-07.1 AC2: keeps the components of a recipe, each with its ingredient, its quantity, its
/// note and its position, and reads them in the order of their positions, whatever the order they
/// were kept in, outside a unit and through it.
pub async fn keeps_the_components_of_a_recipe_and_reads_them_in_the_order_of_their_positions<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 6).await;
    let flour = articles.flour.id;
    // Kept in an order that is neither the one of the positions nor its reverse.
    let at_five = component(6, 1, flour).at(5).build();
    let at_seven = component(6, 2, articles.egg.id)
        .measuring(Quantity::of(Ratio::of(3, 2), Unit::Kilogram))
        .noted("pour les moules")
        .at(7)
        .build();
    let at_two = component(6, 3, flour)
        .measuring(grams(20))
        .noted("pour le plan de travail")
        .at(2)
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(6, 1).build()).await?;
        for one in [&at_five, &at_seven, &at_two] {
            stores.add_component(recipe_id(6, 1), one).await?;
        }
        Ok(())
    })
    .await;

    let in_order = vec![at_two, at_five, at_seven.clone()];
    assert_eq!(kept_components(&harness, recipe_id(6, 1)).await, in_order);
    let last = kept_components(&harness, recipe_id(6, 1)).await.pop();
    let read = last.map(|last| {
        let quantity = last.quantity();
        (
            last.note().map(str::to_string),
            written(quantity.value()),
            quantity.unit(),
            last.position(),
            last.article_id(),
        )
    });
    assert_eq!(
        read,
        Some((
            Some("pour les moules".to_string()),
            ("3".to_string(), "2".to_string()),
            Unit::Kilogram,
            7,
            Some(articles.egg.id)
        ))
    );
    let through_the_unit = for_change(&harness, recipe_id(6, 1)).await;
    assert_eq!(
        through_the_unit.map(|recipe| recipe.components().to_vec()),
        Some(in_order)
    );
}

/// CPT-07.1 AC3: keeps a component in pieces of an article dosed in grams, and one of forty digits
/// above and below, read back exactly.
pub async fn keeps_a_component_in_pieces_of_an_article_in_grams_and_one_of_forty_digits<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 7).await;
    let flour = articles.flour.id;
    let three_pieces = component(7, 1, flour)
        .measuring(Quantity::of(3, Unit::Piece))
        .build();
    let precise = component(7, 2, flour)
        .measuring(Quantity::of(of_forty_digits(), Unit::Millilitre))
        .at(2)
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(7, 1).build()).await?;
        stores.add_component(recipe_id(7, 1), &three_pieces).await?;
        stores.add_component(recipe_id(7, 1), &precise).await
    })
    .await;

    let read = kept_components(&harness, recipe_id(7, 1)).await;
    assert_eq!(read, [three_pieces, precise]);
    assert_eq!(
        (articles.flour.unit, read[0].quantity().unit()),
        (Unit::Gram, Unit::Piece)
    );
    assert_eq!(
        written(read[1].quantity().value()),
        ("9".repeat(40), format!("1{}", "0".repeat(39)))
    );
}

/// CPT-07.1 AC5: replaces the quantity and the note of a component, removes its note, and fails
/// the unit, which keeps nothing, for a component of another recipe and for one no recipe has.
pub async fn replaces_the_quantity_and_the_note_of_a_component_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 8).await.flour.id;
    let first = component(8, 1, flour).at(4).build();
    let second = component(8, 2, flour)
        .noted("pour les moules")
        .at(6)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(8, 1).build()).await?;
        stores
            .add_recipe(&recipe(8, 2).named("Flan exemple 8").build())
            .await?;
        stores.add_component(recipe_id(8, 1), &first).await?;
        stores.add_component(recipe_id(8, 1), &second).await
    })
    .await;
    let in_litres = Quantity::of(Ratio::of(7, 4), Unit::Litre);
    let changed = component(8, 2, flour)
        .measuring(in_litres.clone())
        .noted("à part")
        .at(6)
        .build();
    let without_note = component(8, 1, flour).measuring(grams(30)).at(4).build();
    let none_has = component(8, 9, flour).build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_component(recipe_id(8, 1), &changed).await
    })
    .await;
    let of_another_recipe = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .add_recipe(&recipe(8, 3).named("Sablé exemple 8").build())
            .await?;
        stores
            .replace_component(recipe_id(8, 2), &without_note)
            .await
    })
    .await;
    let of_no_recipe = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_component(recipe_id(8, 1), &none_has).await
    })
    .await;
    let after_the_first = kept_components(&harness, recipe_id(8, 1)).await;
    let note_removed = component(8, 2, flour)
        .measuring(in_litres.clone())
        .at(6)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .replace_component(recipe_id(8, 1), &note_removed)
            .await
    })
    .await;

    failed(of_another_recipe, "a component of another recipe");
    failed(of_no_recipe, "a component no recipe has");
    assert_eq!(find(&harness, recipe_id(8, 3)).await, None);
    assert_eq!(after_the_first, [first, changed]);
    let kept = kept_components(&harness, recipe_id(8, 1)).await.pop();
    let read = kept.map(|kept| (kept.note().map(str::to_string), kept.quantity().clone()));
    assert_eq!(read, Some((None, in_litres)));
}

/// Replaces the quantity and the note of a component alone: one given with another article and
/// another position keeps its article and its position.
pub async fn replaces_the_quantity_and_the_note_of_a_component_alone<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 16).await;
    let flour = articles.flour.id;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(16, 1).build()).await?;
        let first = component(16, 1, flour).at(4).build();
        stores.add_component(recipe_id(16, 1), &first).await?;
        let second = component(16, 2, flour).at(6).build();
        stores.add_component(recipe_id(16, 1), &second).await
    })
    .await;
    let elsewhere = component(16, 2, articles.egg.id)
        .measuring(grams(30))
        .noted("à part")
        .at(2)
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_component(recipe_id(16, 1), &elsewhere).await
    })
    .await;

    assert_eq!(
        kept_components(&harness, recipe_id(16, 1)).await,
        [
            component(16, 1, flour).at(4).build(),
            component(16, 2, flour)
                .measuring(grams(30))
                .noted("à part")
                .at(6)
                .build(),
        ]
    );
}

/// The losses of the components of a recipe as they are read, in their order.
async fn losses_of<H: RecipesHarness>(harness: &H, id: RecipeId) -> Vec<Option<Ratio>> {
    let components = kept_components(harness, id).await;
    let losses = components
        .iter()
        .map(|one| one.loss().map(|loss| loss.percentage().clone()));
    losses.collect()
}

/// CPT-07.3 AC2: keeps a loss of 60 % on the second of three components, replaces it, removes it,
/// and keeps one of forty digits above and below, read back exactly.
pub async fn keeps_a_loss_replaces_it_removes_it_and_keeps_one_of_forty_digits<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 70).await.flour.id;
    let first = || component(70, 1, flour).at(2);
    let third = || component(70, 3, flour).noted("à part").at(9);
    let with_a_loss = || {
        component(70, 2, flour)
            .noted("pour les moules")
            .losing(Ratio::from(60))
            .at(4)
    };
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(70, 1).build()).await?;
        for one in [third(), with_a_loss(), first()] {
            stores.add_component(recipe_id(70, 1), &one.build()).await?;
        }
        Ok(())
    })
    .await;
    let replace = async |replacement: crate::Component| {
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores
                .replace_component(recipe_id(70, 1), &replacement)
                .await
        })
        .await;
    };

    let after_the_addition = kept_components(&harness, recipe_id(70, 1)).await;
    let lost_at_first = losses_of(&harness, recipe_id(70, 1)).await;
    let changed = component(70, 2, flour)
        .noted("pour les moules")
        .losing(Ratio::of(25, 2));
    replace(changed.build()).await;
    let lost_once_replaced = losses_of(&harness, recipe_id(70, 1)).await;
    replace(
        component(70, 2, flour)
            .noted("pour les moules")
            .at(4)
            .build(),
    )
    .await;
    let precise = Ratio::of(big(&"9".repeat(40)), big(&format!("{}7", "9".repeat(39))));
    replace(third().losing(precise.clone()).build()).await;

    assert_eq!(
        after_the_addition,
        [first().build(), with_a_loss().build(), third().build()]
    );
    assert_eq!(lost_at_first, [None, Some(Ratio::from(60)), None]);
    assert_eq!(lost_once_replaced, [None, Some(Ratio::of(25, 2)), None]);
    let at_the_end = kept_components(&harness, recipe_id(70, 1)).await;
    let read: Vec<(Option<String>, Option<Ratio>)> = at_the_end
        .iter()
        .map(|one| {
            let loss = one.loss().map(|loss| loss.percentage().clone());
            (one.note().map(str::to_string), loss)
        })
        .collect();
    assert_eq!(
        read,
        [
            (None, None),
            (Some("pour les moules".to_string()), None),
            (Some("à part".to_string()), Some(precise.clone())),
        ]
    );
    assert_eq!(
        written(&precise),
        ("9".repeat(40), format!("{}7", "9".repeat(39)))
    );
}

/// CPT-07.3 AC2: reads the loss of an ingredient in a recipe read expanded, and through the unit
/// for a change.
pub async fn reads_the_loss_of_an_ingredient_expanded_and_through_the_unit_for_a_change<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 71).await;
    let flour = articles.flour.id;
    let plain = || component(71, 1, flour).at(1);
    let with_a_loss = || component(71, 2, flour).losing(Ratio::from(20)).at(2);
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(71, 1).build()).await?;
        stores
            .add_component(recipe_id(71, 1), &with_a_loss().build())
            .await?;
        stores
            .add_component(recipe_id(71, 1), &plain().build())
            .await
    })
    .await;
    let ports = ReadRecipePorts {
        recipes: harness.unit(),
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };

    let expanded = read_expanded_recipe(ports, recipe_id(71, 1)).await;
    let for_a_change = for_change(&harness, recipe_id(71, 1)).await;

    let expanded = read(expanded, "the expanded read").map(|read| {
        let first = read.recipes.first().map(|first| first.components.clone());
        let components = first.unwrap_or_default();
        components
            .iter()
            .map(|one| one.component().clone())
            .collect::<Vec<_>>()
    });
    let in_order = vec![plain().build(), with_a_loss().build()];
    assert_eq!(expanded, Ok(in_order.clone()));
    assert_eq!(
        for_a_change.map(|recipe| recipe.components().to_vec()),
        Some(in_order)
    );
}

/// CPT-07.1 AC5: removes a component of a recipe, which leaves the others at their positions, and
/// fails the unit, which keeps nothing, the second time and for a component of another recipe.
pub async fn removes_a_component_leaving_the_others_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 9).await.flour.id;
    let at_five = || component(9, 1, flour).at(5);
    let at_seven = || component(9, 2, flour).at(7);
    let at_two = || component(9, 3, flour).at(2);
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(9, 1).build()).await?;
        stores
            .add_recipe(&recipe(9, 2).named("Flan exemple 9").build())
            .await?;
        for one in [at_five(), at_seven(), at_two()] {
            stores.add_component(recipe_id(9, 1), &one.build()).await?;
        }
        Ok(())
    })
    .await;
    let remove = async |recipe: RecipeId| {
        tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.remove_component(recipe, component_id(9, 1)).await
        })
        .await
    };

    let of_another_recipe = remove(recipe_id(9, 2)).await;
    let removed = remove(recipe_id(9, 1)).await;
    let the_second_time = remove(recipe_id(9, 1)).await;

    failed(of_another_recipe, "a component of another recipe");
    assert!(removed.is_ok(), "the removal: {removed:?}");
    failed(the_second_time, "a component removed already");
    let kept = for_change(&harness, recipe_id(9, 1)).await;
    assert_eq!(
        kept.map(|recipe| recipe.components().to_vec()),
        Some(vec![at_two().build(), at_seven().build()])
    );
}

/// CPT-07.10 AC3: removes a recipe once its components and its steps are removed, which no read
/// finds then, leaves the recipe it nested, which it held and none holds then, and fails the unit,
/// which keeps nothing, the second time and for an identifier no recipe has.
pub async fn removes_a_recipe_once_its_components_and_its_steps_are_removed_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 24).await.flour.id;
    let nested = recipe(24, 2)
        .named("Crème exemple 24")
        .yielding(Quantity::of(1, Unit::Kilogram), None)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&nested).await?;
        stores.add_recipe(&recipe(24, 1).build()).await?;
        let ingredient = component(24, 1, flour).build();
        stores.add_component(recipe_id(24, 1), &ingredient).await?;
        let nesting = a_component()
            .with_id(component_id(24, 2))
            .nesting(nested.id())
            .at(2)
            .build();
        stores.add_component(recipe_id(24, 1), &nesting).await?;
        stores
            .add_step(recipe_id(24, 1), &step(24, 1).build())
            .await
    })
    .await;
    let tart = NamedRecipe {
        id: recipe_id(24, 1),
        name: "Tarte exemple 24".to_string(),
    };
    let holding = harness.unit().recipes_holding(nested.id()).await;
    assert_eq!(
        read(holding, "the recipes holding it"),
        std::slice::from_ref(&tart)
    );
    let holding = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.recipes_holding_for_change(nested.id()).await
    })
    .await;
    assert_eq!(holding, [tart]);
    let holding = harness.unit().recipes_holding(recipe_id(24, 1)).await;
    assert_eq!(read(holding, "the recipes holding the tart"), []);

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .remove_component(recipe_id(24, 1), component_id(24, 1))
            .await?;
        stores
            .remove_component(recipe_id(24, 1), component_id(24, 2))
            .await?;
        stores.remove_step(recipe_id(24, 1), step_id(24, 1)).await?;
        stores.remove_recipe(recipe_id(24, 1)).await
    })
    .await;
    let remove = async |id: RecipeId| {
        tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.remove_recipe(id).await
        })
        .await
    };
    failed(remove(recipe_id(24, 1)).await, "a recipe removed already");
    failed(remove(recipe_id(24, 9)).await, "a recipe no one has");

    assert_eq!(find(&harness, recipe_id(24, 1)).await, None);
    assert_eq!(find_named(&harness, "Tarte exemple 24").await, None);
    let holding = harness.unit().recipes_holding(nested.id()).await;
    assert_eq!(read(holding, "the recipes holding it"), []);
    assert_eq!(find(&harness, nested.id()).await, Some(nested));
}

/// A write a valid input never makes, which the store refuses as a foreign key, a primary key or a
/// constraint of its table would.
#[derive(Debug, Clone, Copy)]
enum Fault {
    RecipeUnderTheIdentifierOfAnother,
    ComponentUnderTheIdentifierOfAnother,
    ComponentAtThePositionOfAnother,
    ComponentNestingItsOwnRecipe,
    ComponentNestingARecipeNotKept,
    RemovalOfARecipeWithAComponent,
    RemovalOfARecipeWithAStep,
    RemovalOfARecipeAnotherHolds,
}

impl Fault {
    const ALL: [Self; 8] = [
        Self::RecipeUnderTheIdentifierOfAnother,
        Self::ComponentUnderTheIdentifierOfAnother,
        Self::ComponentAtThePositionOfAnother,
        Self::ComponentNestingItsOwnRecipe,
        Self::ComponentNestingARecipeNotKept,
        Self::RemovalOfARecipeWithAComponent,
        Self::RemovalOfARecipeWithAStep,
        Self::RemovalOfARecipeAnotherHolds,
    ];

    /// The number of the TypeScript case.
    fn case(self) -> u32 {
        match self {
            Self::RecipeUnderTheIdentifierOfAnother => 10,
            Self::ComponentUnderTheIdentifierOfAnother => 11,
            Self::ComponentAtThePositionOfAnother => 12,
            Self::ComponentNestingItsOwnRecipe => 17,
            Self::ComponentNestingARecipeNotKept => 18,
            Self::RemovalOfARecipeWithAComponent => 25,
            Self::RemovalOfARecipeWithAStep => 26,
            Self::RemovalOfARecipeAnotherHolds => 27,
        }
    }

    async fn write<S: RecipeRepository>(
        self,
        stores: &mut S,
        flour: ArticleId,
    ) -> Result<(), S::Error> {
        let case = self.case();
        let holder = recipe_id(case, 1);
        let nesting = |number, nested| {
            a_component()
                .with_id(component_id(case, number))
                .nesting(nested)
                .at(2)
                .build()
        };
        match self {
            Self::RecipeUnderTheIdentifierOfAnother => {
                let same_id = recipe(case, 1).named("Flan exemple 10").build();
                stores.add_recipe(&same_id).await.map(|_| ())
            }
            Self::ComponentUnderTheIdentifierOfAnother => {
                let same_id = component(case, 1, flour).at(2).build();
                stores.add_component(holder, &same_id).await
            }
            Self::ComponentAtThePositionOfAnother => {
                let same_position = component(case, 2, flour).at(1).build();
                stores.add_component(holder, &same_position).await
            }
            Self::ComponentNestingItsOwnRecipe => {
                stores.add_component(holder, &nesting(2, holder)).await
            }
            Self::ComponentNestingARecipeNotKept => {
                let not_kept = recipe_id(case, 9);
                stores.add_component(holder, &nesting(2, not_kept)).await
            }
            Self::RemovalOfARecipeWithAComponent => stores.remove_recipe(holder).await,
            Self::RemovalOfARecipeWithAStep => {
                let other = recipe_id(case, 8);
                stores.add_step(other, &step(case, 1).build()).await?;
                stores.remove_recipe(other).await
            }
            Self::RemovalOfARecipeAnotherHolds => {
                let held = recipe(case, 9).named("Crème exemple 27").build();
                stores.add_recipe(&held).await?;
                let holds = a_component()
                    .with_id(component_id(case, 2))
                    .nesting(held.id())
                    .build();
                stores.add_component(recipe_id(case, 8), &holds).await?;
                stores.remove_recipe(held.id()).await
            }
        }
    }
}

/// Fails the unit of each write a valid input never makes, a second recipe or component under the
/// identifier of another, a component at the position of another of its recipe, one that nests
/// its own recipe or a recipe that is not kept, the removal of a recipe that still has a component
/// or a step, or that another recipe holds, as a fault and no refusal, and keeps nothing of the
/// unit.
pub async fn fails_the_unit_of_each_write_a_valid_input_never_makes_and_keeps_nothing_of_it<
    H: RecipesHarness,
>() {
    for fault in Fault::ALL {
        let case = fault.case();
        let harness = harness::<H>().await;
        let flour = articles_of(&harness, case).await.flour.id;
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.add_recipe(&recipe(case, 1).build()).await?;
            let first = component(case, 1, flour).at(1).build();
            stores.add_component(recipe_id(case, 1), &first).await
        })
        .await;

        let tried = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            let other = recipe(case, 8).named(&format!("Sablé exemple {case}"));
            stores.add_recipe(&other.build()).await?;
            fault.write(stores, flour).await
        })
        .await;

        failed(tried, &format!("{fault:?}"));
        assert_eq!(find(&harness, recipe_id(case, 8)).await, None, "{fault:?}");
        let kept = find(&harness, recipe_id(case, 1)).await;
        let read = kept.map(|kept| {
            let ids: Vec<ComponentId> = kept.components().iter().map(|c| c.id()).collect();
            (kept.name().value().to_string(), ids)
        });
        assert_eq!(
            read,
            Some((format!("Tarte exemple {case}"), vec![component_id(case, 1)])),
            "{fault:?}"
        );
    }
}

/// CPT-07.2 AC4: tells the six recipes that use an article, each once by its identifier and its
/// name as it is written, in the order of their names whatever the case of their letters and the
/// order they were kept in, not one that holds one of them, and none for an article no recipe
/// uses.
pub async fn tells_the_recipes_that_use_an_article_each_once_in_the_order_of_their_names<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 13).await;
    // Kept in an order that is neither the one told nor its reverse. The order is the one of the
    // kernel, whatever the case of the letters: "a" comes before "B", which the order of the code
    // points would put after "M", and "z" before "é", which a collation might put first. The last
    // uses the egg alone.
    let names = [
        "zeste exemple 13",
        "abricot exemple 13",
        "éclair exemple 13",
        "Mousse exemple 13",
        "Brioche exemple 13",
        "Kouign exemple 13",
        "Flan exemple 13",
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for (number, name) in (1..).zip(names) {
            stores
                .add_recipe(&recipe(13, number).named(name).build())
                .await?;
            let article = if number == 7 {
                articles.egg.id
            } else {
                articles.flour.id
            };
            let line = component(13, number, article).build();
            stores.add_component(recipe_id(13, number), &line).await?;
        }
        // The same ingredient twice in one recipe, and a recipe that holds one that uses it.
        let again = component(13, 9, articles.flour.id).at(2).build();
        stores.add_component(recipe_id(13, 2), &again).await?;
        let holder = recipe(13, 8).named("Chausson exemple 13").build();
        stores.add_recipe(&holder).await?;
        let holds = a_component()
            .with_id(component_id(13, 10))
            .nesting(recipe_id(13, 2))
            .measuring(Quantity::of(1, Unit::Piece))
            .build();
        stores.add_component(holder.id(), &holds).await
    })
    .await;

    let using = async |id: ArticleId| {
        read_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.recipes_using_article(id).await
        })
        .await
    };
    let named = |number: u32, name: &str| NamedRecipe {
        id: recipe_id(13, number),
        name: name.to_string(),
    };
    assert_eq!(
        using(articles.flour.id).await,
        [
            named(2, "abricot exemple 13"),
            named(5, "Brioche exemple 13"),
            named(6, "Kouign exemple 13"),
            named(4, "Mousse exemple 13"),
            named(1, "zeste exemple 13"),
            named(3, "éclair exemple 13"),
        ]
    );
    assert_eq!(using(articles.egg.id).await, [named(7, "Flan exemple 13")]);
    assert_eq!(using(example_id('a', 13, 9).into()).await, []);
}

/// Every field of each component of a recipe kept but its article, in the order of their
/// positions: what pointing a component at another article keeps.
fn every_field_but_the_article(recipe: Option<Recipe>) -> Vec<String> {
    let recipe = recipe.unwrap_or_else(|| panic!("the recipe is kept"));
    let components = recipe.components().iter();
    components
        .map(|c| {
            format!(
                "{} {:?} {:?} {:?} {:?} {:?} {:?} {} {}",
                c.id(),
                c.nested_recipe_id(),
                c.quantity(),
                c.note(),
                c.loss(),
                c.offer_id(),
                c.variant_id(),
                c.is_on_demand(),
                c.position()
            )
        })
        .collect()
}

/// The components of the recipes as a merge points them: those that name the article merged,
/// pointed at the article kept in a unit that keeps it, or keeps nothing, with their entries.
async fn pointed<H: RecipesHarness>(harness: &H, (from, to): (ArticleId, ArticleId), keeps: bool) {
    let work = async |stores: &mut H::Stores, entries: &mut Entries| {
        point_components_at_article(stores, entries, from, to).await?;
        Ok(if keeps {
            Outcome::Commit(())
        } else {
            Outcome::Undo(())
        })
    };
    let unit = harness.unit().run(&an_actor(), work).await;
    unit.unwrap_or_else(|e| panic!("the unit: {e}"));
}

/// CPT-15.10 AC1: points every component of the article merged at the article kept, the same
/// article twice in one recipe included, every other field of each kept, its recipe, its
/// quantity, its note, its loss, whether it is on demand and its position, an entry for each
/// holding `articleId` alone; a component of another article and a nested recipe stay as they
/// are; a unit that keeps nothing keeps no component pointed and no entry, and an article no
/// component names points none.
pub async fn points_the_components_of_an_article_at_another_every_other_field_kept_each_with_its_entry<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 90).await;
    let kept = crate::Article {
        id: example_id('a', 90, 3).into(),
        name: "Farine exemple 90 bis".to_string(),
        ..articles.flour.clone()
    };
    harness.keep_article(&kept).await;
    let flour = articles.flour.id;
    let tart = recipe(90, 1).build();
    let shortbread = recipe(90, 2).named("Sablé exemple 90").build();
    let lines = [
        (
            tart.id(),
            component(90, 1, flour)
                .measuring(grams(120))
                .noted("tamisée")
                .losing(Ratio::of(5, 1))
                .build(),
        ),
        (
            tart.id(),
            component(90, 2, articles.egg.id)
                .measuring(Quantity::of(2, Unit::Piece))
                .at(2)
                .build(),
        ),
        (tart.id(), component(90, 3, flour).at(3).build()),
        (shortbread.id(), component(90, 4, flour).on_demand().build()),
        (
            shortbread.id(),
            a_component()
                .with_id(component_id(90, 5))
                .nesting(tart.id())
                .measuring(Quantity::of(1, Unit::Kilogram))
                .at(2)
                .build(),
        ),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&tart).await?;
        stores.add_recipe(&shortbread).await?;
        for (recipe_id, line) in &lines {
            stores.add_component(*recipe_id, line).await?;
        }
        Ok(())
    })
    .await;
    let before = (
        find(&harness, tart.id()).await,
        find(&harness, shortbread.id()).await,
    );
    let recorded_before = harness.recorded().await.len();

    pointed(&harness, (flour, kept.id), false).await;
    let after_nothing = (
        find(&harness, tart.id()).await,
        find(&harness, shortbread.id()).await,
    );
    assert_eq!(after_nothing, before);
    assert_eq!(harness.recorded().await.len(), recorded_before);

    pointed(&harness, (flour, kept.id), true).await;

    let article_of = |recipe: Option<Recipe>| -> Vec<(ComponentId, Option<ArticleId>)> {
        let recipe = recipe.unwrap_or_else(|| panic!("the recipe is kept"));
        let components = recipe.components().iter();
        components.map(|c| (c.id(), c.article_id())).collect()
    };
    let (tart_after, shortbread_after) = (
        find(&harness, tart.id()).await,
        find(&harness, shortbread.id()).await,
    );
    assert_eq!(
        article_of(tart_after.clone()),
        [
            (component_id(90, 1), Some(kept.id)),
            (component_id(90, 2), Some(articles.egg.id)),
            (component_id(90, 3), Some(kept.id)),
        ]
    );
    assert_eq!(
        article_of(shortbread_after.clone()),
        [
            (component_id(90, 4), Some(kept.id)),
            (component_id(90, 5), None)
        ]
    );
    assert_eq!(
        every_field_but_the_article(tart_after),
        every_field_but_the_article(before.0.clone())
    );
    assert_eq!(
        every_field_but_the_article(shortbread_after),
        every_field_but_the_article(before.1)
    );

    let pointed_from = FieldChange::changed(
        "articleId",
        json!(flour.to_string()),
        json!(kept.id.to_string()),
    );
    let entries: Vec<(String, String, ChangeAction, Vec<FieldChange>)> = harness
        .recorded()
        .await
        .into_iter()
        .skip(recorded_before)
        .map(|recorded| {
            let entry = recorded.entry;
            (
                entry.object_kind().to_string(),
                entry.object_id().to_string(),
                entry.action(),
                entry.fields().to_vec(),
            )
        })
        .collect();
    let entry = |number| {
        (
            COMPONENT_OBJECT_KIND.to_string(),
            component_id(90, number).to_string(),
            ChangeAction::Changed,
            vec![pointed_from.clone()],
        )
    };
    assert_eq!(entries, [entry(1), entry(3), entry(4)]);

    let none = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .point_components_at_article(example_id('a', 90, 9).into(), kept.id)
            .await
    })
    .await;
    assert_eq!(none, []);

    // CPT-16.18: one component pointed back by its identifier, the others as they are, every
    // other field of it kept; an identifier no component has points none, nor a component that
    // nests a recipe.
    let pointed_back = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let one = stores
            .point_component_at_article(component_id(90, 1), flour)
            .await?;
        let unknown = stores
            .point_component_at_article(component_id(90, 9), flour)
            .await?;
        let nesting = stores
            .point_component_at_article(component_id(90, 5), flour)
            .await?;
        Ok((one, unknown, nesting))
    })
    .await;
    assert_eq!(pointed_back, (true, false, false));
    assert_eq!(
        article_of(find(&harness, shortbread.id()).await),
        [
            (component_id(90, 4), Some(kept.id)),
            (component_id(90, 5), None)
        ]
    );
    let tart_back = find(&harness, tart.id()).await;
    assert_eq!(
        article_of(tart_back.clone()),
        [
            (component_id(90, 1), Some(flour)),
            (component_id(90, 2), Some(articles.egg.id)),
            (component_id(90, 3), Some(kept.id)),
        ]
    );
    assert_eq!(
        every_field_but_the_article(tart_back),
        every_field_but_the_article(before.0)
    );
}

/// Finds no recipe by an identifier or a name no recipe has, outside a unit and through it.
pub async fn finds_no_recipe_by_an_identifier_or_a_name_no_recipe_has<H: RecipesHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(find(&harness, recipe_id(14, 1)).await, None);
    assert_eq!(find_named(&harness, "Tarte exemple 14").await, None);
    assert_eq!(for_change(&harness, recipe_id(14, 1)).await, None);
}

/// CPT-16.7: tells the recipe of a component and of a step by their identifiers, and none for an
/// identifier no component or no step has.
pub async fn tells_the_recipe_of_a_component_and_of_a_step<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 91).await;
    let tart = recipe(91, 1)
        .with([component(91, 1, articles.flour.id)])
        .with_steps([step(91, 1)])
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(91, 1).build()).await?;
        for one in tart.components() {
            stores.add_component(tart.id(), one).await?;
        }
        for one in tart.steps() {
            stores.add_step(tart.id(), one).await?;
        }
        Ok(())
    })
    .await;

    let told = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores
                .recipe_of_component_for_change(component_id(91, 1))
                .await?,
            stores.recipe_of_step_for_change(step_id(91, 1)).await?,
            stores
                .recipe_of_component_for_change(component_id(91, 9))
                .await?,
            stores.recipe_of_step_for_change(step_id(91, 9)).await?,
        ))
    })
    .await;

    assert_eq!(
        told,
        (Some(recipe_id(91, 1)), Some(recipe_id(91, 1)), None, None)
    );
}

/// The tests of every case of this suite for a harness: `recipes_contract!(Harness, #[test] with
/// at_once)` or `recipes_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! recipes_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(recipes; [$($form)*];
            keeps_a_recipe_lists_it_finds_it_by_its_name_and_reads_it_without_a_component,
            keeps_a_yield_in_every_unit_and_one_of_forty_digits_read_back_exactly,
            keeps_the_weight_after_baking_and_the_mark_replaces_them_and_removes_them,
            refuses_a_second_recipe_under_one_name_and_keeps_one_of_those_added_at_the_same_time,
            replaces_the_name_and_the_yield_of_a_recipe_and_leaves_its_components,
            says_unknown_refuses_the_name_of_another_and_gives_one_name_to_one_of_two_renamings,
            keeps_the_components_of_a_recipe_and_reads_them_in_the_order_of_their_positions,
            keeps_a_component_in_pieces_of_an_article_in_grams_and_one_of_forty_digits,
            replaces_the_quantity_and_the_note_of_a_component_and_fails_for_one_not_kept,
            replaces_the_quantity_and_the_note_of_a_component_alone,
            keeps_a_loss_replaces_it_removes_it_and_keeps_one_of_forty_digits,
            reads_the_loss_of_an_ingredient_expanded_and_through_the_unit_for_a_change,
            removes_a_component_leaving_the_others_and_fails_for_one_not_kept,
            removes_a_recipe_once_its_components_and_its_steps_are_removed_and_fails_for_one_not_kept,
            fails_the_unit_of_each_write_a_valid_input_never_makes_and_keeps_nothing_of_it,
            tells_the_recipes_that_use_an_article_each_once_in_the_order_of_their_names,
            points_the_components_of_an_article_at_another_every_other_field_kept_each_with_its_entry,
            finds_no_recipe_by_an_identifier_or_a_name_no_recipe_has,
            tells_the_recipe_of_a_component_and_of_a_step,
        );
    };
}
