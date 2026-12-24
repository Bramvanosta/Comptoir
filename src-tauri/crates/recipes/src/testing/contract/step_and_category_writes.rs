//! The contract of the writes of the category of a recipe, of its steps, of its duplication and of
//! its deletion with their entries (the TypeScript, removed in CPT-07.27), each through its use
//! case on the stores of the harness, its entries read back from the store; then the order of five
//! categories and of five steps, each moved to every other place (AC2 of CPT-07.20). A case of
//! PostgreSQL where a second write waited for the lock of the first is a case at the same time when
//! both orders give one answer; where the order changes the answer, the SQLite crate proves it on
//! two connections.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{ChangeAction, FieldChange};
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use futures_util::future::join_all;
use serde_json::{Value, json};
use uuid::Uuid;

use super::categories::{categories_of, category_id, order_of, places_of};
use super::recipe_writes::{
    chain, change, changes_journaled, component_id, entry, find, given_a_tart, grams, journaled,
    kept, ratio_kept, recipe_id,
};
use super::recipes::{harness, step_id};
use super::{RecipesHarness, ToldAppliances, an_actor, articles_of, in_a_unit};
use crate::testing::{InMemoryRecipeSales, a_category, a_component, a_recipe, a_step};
use crate::{
    AddStepOutcome, AddStepPorts, AddStepRequest, ArticleId, CategoryId, ChangeRecipeOutcome,
    ChangeStepOutcome, ChangeStepPorts, ChangeStepRequest, ComponentId, DeleteRecipeOutcome,
    DeleteRecipePorts, DeleteRecipeRequest, DuplicateRecipePorts, DuplicateRecipeRequest,
    MoveCategoryPorts, MoveCategoryRequest, MoveStepOutcome, MoveStepPorts, MoveStepRequest,
    Recipe, RecipeChange, RecipeId, RecipeReading, RecipeRepository, RemoveStepOutcome,
    RemoveStepPorts, RemoveStepRequest, Step, StepChange, StepContent, StepId, add_step,
    change_step, delete_recipe, duplicate_recipe, move_category, move_step, remove_step,
};
use crate::{CategoryRepository, Component};

/// How many categories and steps the cases of AC2 move.
const FIVE: u32 = 5;

/// What a step of a case says, with no time unless given.
fn saying(text: &str) -> StepContent {
    StepContent {
        text: text.to_string(),
        working_time: None,
        appliance: None,
        appliance_id: None,
        appliance_time: None,
        resting_time: None,
    }
}

/// The identifiers the steps of a case get, 1 then 2 and so on.
fn step_ids(case: u32, count: u32) -> TheseIds {
    TheseIds::new((1..=count).map(|number| Uuid::from(step_id(case, number))))
}

async fn add<H: RecipesHarness>(
    harness: &H,
    ids: &TheseIds,
    case: u32,
    content: StepContent,
) -> Result<Step, Refusal<AddStepOutcome>> {
    let ports = AddStepPorts {
        writes: harness.unit(),
        ids,
        appliances: &ToldAppliances::<H>::none(),
    };
    let request = AddStepRequest {
        recipe_id: recipe_id(case, 1),
        content,
        actor: an_actor(),
    };
    let added = add_step(ports, request).await;
    added.unwrap_or_else(|e| panic!("the addition: {e}"))
}

async fn change_a_step<H: RecipesHarness>(
    harness: &H,
    case: u32,
    number: u32,
    change: StepChange,
) -> Result<(), Refusal<ChangeStepOutcome>> {
    let ports = ChangeStepPorts {
        writes: harness.unit(),
        appliances: &ToldAppliances::<H>::none(),
    };
    let request = ChangeStepRequest {
        recipe_id: recipe_id(case, 1),
        step_id: step_id(case, number),
        change,
        actor: an_actor(),
    };
    let changed = change_step(ports, request).await;
    changed
        .unwrap_or_else(|e| panic!("the change: {e}"))
        .map(|_| ())
}

async fn move_a_step<H: RecipesHarness>(
    harness: &H,
    case: u32,
    id: StepId,
    position: i64,
) -> Result<Vec<Step>, Refusal<MoveStepOutcome>> {
    let ports = MoveStepPorts {
        writes: harness.unit(),
    };
    let request = MoveStepRequest {
        recipe_id: recipe_id(case, 1),
        step_id: id,
        position,
        actor: an_actor(),
    };
    let moved = move_step(ports, request).await;
    moved.unwrap_or_else(|e| panic!("the move: {e}"))
}

/// Each step of the tart of a case with its position, in their order.
async fn steps_kept<H: RecipesHarness>(harness: &H, case: u32) -> Vec<(StepId, i64)> {
    let tart = find(harness, recipe_id(case, 1)).await;
    let tart = tart.unwrap_or_else(|| panic!("the tart of the case {case}"));
    tart.steps()
        .iter()
        .map(|step| (step.id(), step.position()))
        .collect()
}

/// The ids of the objects whose entries were kept, those of the identifiers given alone, each with
/// its kind and its action, in the order of their recording.
async fn recorded_for<H: RecipesHarness>(
    harness: &H,
    ids: &[String],
) -> Vec<(String, String, ChangeAction)> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .filter(|r| ids.contains(&r.entry.object_id().to_string()))
        .map(|r| {
            let entry = r.entry;
            let (kind, id) = (entry.object_kind(), entry.object_id());
            (kind.to_string(), id.to_string(), entry.action())
        })
        .collect()
}

/// CPT-07.4 AC2: keeps the category of a recipe and the entry of its change together, and refuses
/// a category no one has as a value, the unit ending, journaling nothing.
pub async fn keeps_the_category_of_a_recipe_and_the_entry_of_its_change_together<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 40).await;
    let tarts = a_category()
        .with_id(category_id(40, 1))
        .named("Tartes exemple 40")
        .at(1)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_category(&tarts).await.map(|_| ())
    })
    .await;
    let putting = |id: CategoryId| RecipeChange {
        category_id: Some(Some(id)),
        ..RecipeChange::default()
    };

    let put = change(&harness, recipe_id(40, 1), putting(tarts.id())).await;
    let unknown = change(&harness, recipe_id(40, 1), putting(category_id(40, 9))).await;

    assert!(put.is_ok(), "the change: {put:?}");
    assert_eq!(
        unknown.map(|_| ()).map_err(|refusal| refusal.outcome),
        Err(ChangeRecipeOutcome::UnknownCategory)
    );
    let read = find(&harness, recipe_id(40, 1)).await;
    assert_eq!(read.and_then(|tart| tart.category_id()), Some(tarts.id()));
    let entries = journaled(&harness, recipe_id(40, 1)).await;
    assert_eq!(
        entries.get(1..),
        Some(
            &[entry(
                "recipe",
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "categoryId",
                    Value::Null,
                    json!(tarts.id().to_string())
                )],
            )][..]
        )
    );
}

/// CPT-07.8 AC1: keeps a step added with a text and no time last, and its entry with every field,
/// the change of a time with an entry of that field alone.
pub async fn keeps_a_step_added_last_with_the_entry_of_every_field_and_a_change_of_one_time<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 43).await;
    let ids = step_ids(43, 2);
    let lining = StepContent {
        working_time: Some(15),
        ..saying("Foncer.")
    };
    let first = add(&harness, &ids, 43, lining).await;
    assert!(first.is_ok(), "the first step: {first:?}");

    let added = add(&harness, &ids, 43, saying("Zester le citron.")).await;
    let five_minutes = StepChange {
        working_time: Some(Some(5)),
        ..StepChange::default()
    };
    let changed = change_a_step(&harness, 43, 2, five_minutes).await;

    assert_eq!(added.map(|step| step.position()), Ok(2));
    assert_eq!(changed, Ok(()));
    assert_eq!(
        steps_kept(&harness, 43).await,
        [(step_id(43, 1), 1), (step_id(43, 2), 2)]
    );
    assert_eq!(
        journaled(&harness, step_id(43, 2)).await,
        [
            entry(
                "recipe-step",
                ChangeAction::Created,
                vec![
                    FieldChange::created("recipeId", json!(recipe_id(43, 1).to_string())),
                    FieldChange::created("text", json!("Zester le citron.")),
                    FieldChange::created("workingTime", Value::Null),
                    FieldChange::created("appliance", Value::Null),
                    FieldChange::created("applianceId", Value::Null),
                    FieldChange::created("applianceTime", Value::Null),
                    FieldChange::created("restingTime", Value::Null),
                    FieldChange::created("position", json!(2)),
                ],
            ),
            entry(
                "recipe-step",
                ChangeAction::Changed,
                vec![FieldChange::changed("workingTime", Value::Null, json!(5))],
            ),
        ]
    );
}

/// CPT-07.8 AC4: moves the third of three steps first, read as the third, the first, the second,
/// with one entry of the recipe that holds the order before and after; then removes the second, the
/// third coming second, with the entry of its deletion alone.
pub async fn moves_the_third_step_first_then_removes_one_journaling_the_order_and_the_deletion<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 44).await;
    let ids = step_ids(44, 3);
    for text in ["Foncer.", "Cuire.", "Garnir."] {
        let added = add(&harness, &ids, 44, saying(text)).await;
        assert!(added.is_ok(), "the step: {added:?}");
    }
    let [first, second, third] = [1, 2, 3].map(|number| step_id(44, number));

    let moved = move_a_step(&harness, 44, third, 1).await;
    let after_the_move = steps_kept(&harness, 44).await;
    let ports = RemoveStepPorts {
        writes: harness.unit(),
    };
    let request = RemoveStepRequest {
        recipe_id: recipe_id(44, 1),
        step_id: first,
        actor: an_actor(),
    };
    let removed: Result<Vec<Step>, Refusal<RemoveStepOutcome>> = remove_step(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the removal: {e}"));

    assert!(moved.is_ok(), "the move: {moved:?}");
    let answered: Option<Vec<StepId>> = removed
        .ok()
        .map(|steps| steps.iter().map(Step::id).collect());
    assert_eq!(answered, Some(vec![third, second]));
    assert_eq!(after_the_move, [(third, 1), (first, 2), (second, 3)]);
    assert_eq!(steps_kept(&harness, 44).await, [(third, 1), (second, 2)]);
    let said = |ids: [StepId; 3]| json!(ids.map(|id| id.to_string()));
    assert_eq!(
        journaled(&harness, recipe_id(44, 1)).await.last(),
        Some(&entry(
            "recipe",
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "stepOrder",
                said([first, second, third]),
                said([third, first, second])
            )],
        ))
    );
    let of_the_first = journaled(&harness, first).await;
    let deleted = of_the_first.last().filter(|(_, action, fields)| {
        *action == ChangeAction::Deleted
            && fields.contains(&FieldChange::deleted("position", json!(2)))
    });
    assert!(deleted.is_some(), "the deletion: {of_the_first:?}");
    assert_eq!(journaled(&harness, second).await.len(), 1);
    assert_eq!(journaled(&harness, third).await.len(), 1);
}

/// CPT-07.8 AC1, at the same time: applies two additions of a step to one recipe one after the
/// other, each at a position of its own, the second last.
pub async fn applies_two_additions_of_a_step_to_one_recipe_one_after_the_other<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 41).await;
    let ids = step_ids(41, 2);

    let additions =
        join_all(["Foncer.", "Cuire."].map(|text| add(&harness, &ids, 41, saying(text)))).await;

    let mut answered: Vec<(StepId, i64)> = additions
        .iter()
        .map(|addition| match addition {
            Ok(added) => (added.id(), added.position()),
            Err(refusal) => panic!("an addition was refused: {}", refusal.message),
        })
        .collect();
    answered.sort_by_key(|(_, position)| *position);
    let kept = steps_kept(&harness, 41).await;
    assert_eq!(kept, answered);
    let positions: Vec<i64> = kept.iter().map(|(_, position)| *position).collect();
    assert_eq!(positions, [1, 2]);
}

/// At the same time: applies two changes of one step one after the other, the entry of the second
/// holding as its value before the value the first kept.
pub async fn applies_two_changes_of_one_step_one_after_the_other<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 42).await;
    let resting = StepContent {
        resting_time: Some(120),
        ..saying("Laisser prendre.")
    };
    let added = add(&harness, &step_ids(42, 1), 42, resting).await;
    assert!(added.is_ok(), "the step: {added:?}");

    let changes = join_all([90, 60].map(|minutes| {
        let change = StepChange {
            resting_time: Some(Some(minutes)),
            ..StepChange::default()
        };
        change_a_step(&harness, 42, 1, change)
    }))
    .await;

    assert_eq!(changes, [Ok(()), Ok(())]);
    let journaled = changes_journaled(&harness, step_id(42, 1), "restingTime").await;
    assert!(
        chain(&journaled, &json!(120), &json!(90), &json!(60)),
        "the entries do not chain: {journaled:?}"
    );
}

/// The order a list takes once the item at `from` (from 0) is moved to `to`.
fn moved_in<T: Copy>(order: &[T], from: usize, to: usize) -> Vec<T> {
    let mut moved = order.to_vec();
    let item = moved.remove(from);
    moved.insert(to, item);
    moved
}

/// AC2 of CPT-07.20: five categories, each moved to every other place in turn: each move is kept,
/// none refused by the unique constraint of the places, and the places stay dense from 1, in the
/// order the moves give.
pub async fn moves_each_of_five_categories_to_every_other_place_the_places_dense_from_1<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 90, FIVE).await;
    let mut expected: Vec<CategoryId> = (1..=FIVE).map(|number| category_id(90, number)).collect();

    for number in 1..=FIVE {
        let id = category_id(90, number);
        for to in 0..expected.len() {
            let Some(from) = expected.iter().position(|one| *one == id) else {
                panic!("the category {number}");
            };
            if from == to {
                continue;
            }
            let ports = MoveCategoryPorts {
                writes: harness.unit(),
            };
            let position = i64::try_from(to + 1).unwrap_or(i64::MAX);
            let request = MoveCategoryRequest {
                id,
                position,
                actor: an_actor(),
            };
            let moved = move_category(ports, request).await;
            let moved = moved.unwrap_or_else(|e| panic!("the move of {number} to {position}: {e}"));
            assert!(
                moved.is_ok(),
                "the move of {number} to {position}: {moved:?}"
            );
            expected = moved_in(&expected, from, to);
            assert_eq!(order_of(&harness).await, expected, "{number} to {position}");
            assert_eq!(places_of(&harness).await, [1, 2, 3, 4, 5]);
        }
    }
}

/// AC2 of CPT-07.20: five steps of a recipe, each moved to every other position in turn: each move
/// is kept, none refused by the unique constraint of the positions, and the positions stay dense
/// from 1, in the order the moves give.
pub async fn moves_each_of_five_steps_to_every_other_position_the_positions_dense_from_1<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 91).await;
    let ids = step_ids(91, FIVE);
    for number in 1..=FIVE {
        let added = add(
            &harness,
            &ids,
            91,
            saying(&format!("Étape exemple {number}.")),
        )
        .await;
        assert!(added.is_ok(), "the step {number}: {added:?}");
    }
    let mut expected: Vec<StepId> = (1..=FIVE).map(|number| step_id(91, number)).collect();

    for number in 1..=FIVE {
        let id = step_id(91, number);
        for to in 0..expected.len() {
            let Some(from) = expected.iter().position(|one| *one == id) else {
                panic!("the step {number}");
            };
            if from == to {
                continue;
            }
            let position = i64::try_from(to + 1).unwrap_or(i64::MAX);
            let moved = move_a_step(&harness, 91, id, position).await;
            assert!(
                moved.is_ok(),
                "the move of {number} to {position}: {moved:?}"
            );
            expected = moved_in(&expected, from, to);
            let kept = steps_kept(&harness, 91).await;
            let order: Vec<StepId> = kept.iter().map(|(id, _)| *id).collect();
            let positions: Vec<i64> = kept.iter().map(|(_, position)| *position).collect();
            assert_eq!(order, expected, "{number} to {position}");
            assert_eq!(positions, [1, 2, 3, 4, 5]);
        }
    }
}

/// A whole tart of a case, kept: in the category "Tartes exemple <case>", with 250 g of the flour
/// "pour les moules" losing 20 %, then 300 g of "Crème exemple <case>" as an "abaisse", then the
/// steps "Foncer." of 15 minutes and "Cuire." in the "Four exemple" for 25 minutes, resting 120.
struct WholeTart {
    tart: Recipe,
    flour: ArticleId,
    cream: RecipeId,
    category: CategoryId,
}

async fn given_a_whole_tart<H: RecipesHarness>(harness: &H, case: u32) -> WholeTart {
    let flour = articles_of(harness, case).await.flour.id;
    let category = a_category()
        .with_id(category_id(case, 1))
        .named(&format!("Tartes exemple {case}"))
        .at(1)
        .build();
    let cream = a_recipe()
        .with_id(recipe_id(case, 2))
        .named(&format!("Crème exemple {case}"))
        .yielding(Quantity::of(1, Unit::Kilogram), None)
        .build();
    let tart = a_recipe()
        .with_id(recipe_id(case, 1))
        .named(&format!("Tarte exemple {case}"))
        .in_category(category.id())
        .with([
            a_component()
                .with_id(component_id(case, 1))
                .of(flour)
                .noted("pour les moules")
                .losing(Ratio::from(20))
                .at(1),
            a_component()
                .with_id(component_id(case, 2))
                .nesting(cream.id())
                .measuring(grams(300))
                .noted("abaisse")
                .at(2),
        ])
        .with_steps([
            a_step()
                .with_id(step_id(case, 1))
                .saying("Foncer.")
                .working(15)
                .at(1),
            a_step()
                .with_id(step_id(case, 2))
                .saying("Cuire.")
                .using("Four exemple", 25)
                .resting(120)
                .at(2),
        ])
        .build();
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_category(&category).await?;
        stores.add_recipe(&cream).await?;
        let alone = a_recipe()
            .with_id(tart.id())
            .named(tart.name().value())
            .in_category(category.id())
            .build();
        stores.add_recipe(&alone).await?;
        for component in tart.components() {
            stores.add_component(tart.id(), component).await?;
        }
        for step in tart.steps() {
            stores.add_step(tart.id(), step).await?;
        }
        Ok(())
    })
    .await;
    WholeTart {
        flour,
        cream: cream.id(),
        category: category.id(),
        tart,
    }
}

/// The components of a recipe, each with what it is of, its quantity, its note, its loss and its
/// position.
type ComponentRead = (
    ComponentId,
    Option<ArticleId>,
    Option<RecipeId>,
    Quantity,
    Option<String>,
    Option<Ratio>,
    i64,
);

fn components_of(recipe: &Recipe) -> Vec<ComponentRead> {
    recipe
        .components()
        .iter()
        .map(|component: &Component| {
            (
                component.id(),
                component.article_id(),
                component.nested_recipe_id(),
                component.quantity().clone(),
                component.note().map(str::to_string),
                component.loss().map(|loss| loss.percentage().clone()),
                component.position(),
            )
        })
        .collect()
}

fn step_contents_of(recipe: &Recipe) -> Vec<(StepId, StepContent, i64)> {
    recipe
        .steps()
        .iter()
        .map(|step| (step.id(), step.content(), step.position()))
        .collect()
}

/// CPT-07.10 AC1: keeps a copy named after the recipe with "(copie)", in its category, with its
/// yield, its components with their notes and losses, the nested recipe among them, and its steps
/// with their times, in their order, under identifiers of its own, and the entry of the creation
/// of each, the recipe first.
pub async fn keeps_a_whole_copy_of_a_recipe_and_the_entry_of_the_creation_of_each<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let whole = given_a_whole_tart(&harness, 50).await;
    let copy_id = recipe_id(50, 3);
    let (copied_flour, copied_cream) = (component_id(50, 5), component_id(50, 6));
    let (copied_lining, copied_baking) = (step_id(50, 7), step_id(50, 8));
    let ids = TheseIds::new([
        Uuid::from(copy_id),
        copied_flour.into(),
        copied_cream.into(),
        copied_lining.into(),
        copied_baking.into(),
    ]);

    let ports = DuplicateRecipePorts {
        writes: harness.unit(),
        sales: &InMemoryRecipeSales::default(),
        ids: &ids,
    };
    let request = DuplicateRecipeRequest {
        id: whole.tart.id(),
        actor: an_actor(),
    };
    let duplicated = duplicate_recipe(ports, request).await;
    let duplicated = duplicated.unwrap_or_else(|e| panic!("the duplication: {e}"));

    let copy = duplicated
        .map(|copy| (copy.id(), copy.name().value().to_string()))
        .map_err(|refusal| refusal.outcome);
    assert_eq!(copy, Ok((copy_id, "Tarte exemple 50 (copie)".to_string())));
    let copy = find(&harness, copy_id).await.expect("the copy");
    assert_eq!(
        (
            copy.name().value(),
            copy.r#yield().quantity(),
            copy.r#yield().noun(),
            copy.category_id()
        ),
        (
            "Tarte exemple 50 (copie)",
            &Quantity::of(8, Unit::Piece),
            Some("parts"),
            Some(whole.category)
        )
    );
    let twenty = Some(Ratio::from(20));
    let pour_les_moules = Some("pour les moules".to_string());
    let abaisse = Some("abaisse".to_string());
    assert_eq!(
        components_of(&copy),
        [
            (
                copied_flour,
                Some(whole.flour),
                None,
                grams(250),
                pour_les_moules,
                twenty,
                1
            ),
            (
                copied_cream,
                None,
                Some(whole.cream),
                grams(300),
                abaisse,
                None,
                2
            ),
        ]
    );
    let original = find(&harness, whole.tart.id()).await;
    assert_eq!(original.as_ref(), Some(&whole.tart));
    let lining = StepContent {
        working_time: Some(15),
        ..saying("Foncer.")
    };
    let baking = StepContent {
        appliance: Some("Four exemple".to_string()),
        appliance_time: Some(25),
        resting_time: Some(120),
        ..saying("Cuire.")
    };
    assert_eq!(
        step_contents_of(&copy),
        [(copied_lining, lining, 1), (copied_baking, baking, 2)]
    );
    let copied: Vec<String> = [
        copy_id.to_string(),
        copied_flour.to_string(),
        copied_cream.to_string(),
        copied_lining.to_string(),
        copied_baking.to_string(),
    ]
    .to_vec();
    let created = |kind: &str, id: &str| (kind.to_string(), id.to_string(), ChangeAction::Created);
    assert_eq!(
        recorded_for(&harness, &copied).await,
        [
            created("recipe", &copied[0]),
            created("recipe-component", &copied[1]),
            created("recipe-component", &copied[2]),
            created("recipe-step", &copied[3]),
            created("recipe-step", &copied[4]),
        ]
    );
    assert_eq!(
        journaled(&harness, copy_id).await,
        [entry(
            "recipe",
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Tarte exemple 50 (copie)")),
                FieldChange::created("yield", kept("8", "piece")),
                FieldChange::created("yieldNoun", json!("parts")),
                FieldChange::created("categoryId", json!(whole.category.to_string())),
                FieldChange::created("icon", json!("tarte")),
            ],
        )]
    );
    assert_eq!(
        journaled(&harness, copied_flour).await,
        [entry(
            "recipe-component",
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(copy_id.to_string())),
                FieldChange::created("articleId", json!(whole.flour.to_string())),
                FieldChange::created("nestedRecipeId", Value::Null),
                FieldChange::created("quantity", kept("250", "gram")),
                FieldChange::created("note", json!("pour les moules")),
                FieldChange::created("loss", ratio_kept("20", "1")),
                FieldChange::created("position", json!(1)),
            ],
        )]
    );
    assert_eq!(
        journaled(&harness, copied_baking).await,
        [entry(
            "recipe-step",
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(copy_id.to_string())),
                FieldChange::created("text", json!("Cuire.")),
                FieldChange::created("workingTime", Value::Null),
                FieldChange::created("appliance", json!("Four exemple")),
                FieldChange::created("applianceId", Value::Null),
                FieldChange::created("applianceTime", json!(25)),
                FieldChange::created("restingTime", json!(120)),
                FieldChange::created("position", json!(2)),
            ],
        )]
    );
}

/// CPT-07.10 AC2, at the same time: gives distinct names to two copies of one recipe.
pub async fn gives_distinct_names_to_two_copies_of_one_recipe_made_at_the_same_time<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    given_a_tart(&harness, 51).await;
    let ids = TheseIds::new((3..=4).map(|number| Uuid::from(recipe_id(51, number))));
    let sales = InMemoryRecipeSales::default();
    let duplicating = || {
        let ports = DuplicateRecipePorts {
            writes: harness.unit(),
            sales: &sales,
            ids: &ids,
        };
        let request = DuplicateRecipeRequest {
            id: recipe_id(51, 1),
            actor: an_actor(),
        };
        duplicate_recipe(ports, request)
    };

    let copies = join_all([duplicating(), duplicating()]).await;

    let mut names: Vec<String> = copies
        .into_iter()
        .map(
            |copy| match copy.unwrap_or_else(|e| panic!("the copy: {e}")) {
                Ok(copy) => copy.name().value().to_string(),
                Err(refusal) => panic!("a copy was refused: {}", refusal.message),
            },
        )
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["Tarte exemple 51 (copie 2)", "Tarte exemple 51 (copie)"]
    );
    let listed = harness.unit().list_recipes().await;
    let listed = listed.unwrap_or_else(|e| panic!("the list: {e}"));
    let mut kept: Vec<String> = listed
        .iter()
        .map(|recipe| recipe.name.value().to_string())
        .collect();
    kept.sort();
    assert_eq!(
        kept,
        [
            "Tarte exemple 51",
            "Tarte exemple 51 (copie 2)",
            "Tarte exemple 51 (copie)"
        ]
    );
}

/// CPT-07.10 AC3: deletes a recipe no recipe holds, with its components and its steps, and keeps
/// the entry of the deletion of each with what it was, the components, the steps from the last,
/// then the recipe; the recipe it nested stays.
pub async fn deletes_a_whole_recipe_with_the_entry_of_the_deletion_of_each_the_steps_from_the_last<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let whole = given_a_whole_tart(&harness, 54).await;
    let tart_id = whole.tart.id();
    let (flour, cream) = (component_id(54, 1), component_id(54, 2));
    let (lining, baking) = (step_id(54, 1), step_id(54, 2));

    let ports = DeleteRecipePorts {
        writes: harness.unit(),
        sales: &InMemoryRecipeSales::default(),
    };
    let request = DeleteRecipeRequest {
        id: tart_id,
        actor: an_actor(),
    };
    let deleted = delete_recipe(ports, request).await;
    let deleted = deleted.unwrap_or_else(|e| panic!("the deletion: {e}"));

    assert_eq!(
        deleted.map_err(|refusal| refusal.outcome),
        Ok::<(), DeleteRecipeOutcome>(())
    );
    assert_eq!(find(&harness, tart_id).await, None);
    let kept_cream = find(&harness, whole.cream).await;
    assert_eq!(
        kept_cream.map(|recipe| recipe.name().value().to_string()),
        Some("Crème exemple 54".to_string())
    );
    let objects: Vec<String> = [flour.to_string(), cream.to_string(), baking.to_string()]
        .into_iter()
        .chain([lining.to_string(), tart_id.to_string()])
        .collect();
    let deleted = |kind: &str, id: &String| (kind.to_string(), id.clone(), ChangeAction::Deleted);
    assert_eq!(
        recorded_for(&harness, &objects).await,
        [
            deleted("recipe-component", &objects[0]),
            deleted("recipe-component", &objects[1]),
            deleted("recipe-step", &objects[2]),
            deleted("recipe-step", &objects[3]),
            deleted("recipe", &objects[4]),
        ]
    );
    assert_eq!(
        journaled(&harness, tart_id).await,
        [entry(
            "recipe",
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Tarte exemple 54")),
                FieldChange::deleted("yield", kept("8", "piece")),
                FieldChange::deleted("yieldNoun", json!("parts")),
                FieldChange::deleted("categoryId", json!(whole.category.to_string())),
                FieldChange::deleted("icon", json!("tarte")),
                FieldChange::deleted("pieceWeightAfterBaking", json!(null)),
                FieldChange::deleted("withoutNutritionValues", json!(false)),
            ],
        )]
    );
    assert_eq!(
        journaled(&harness, flour).await,
        [entry(
            "recipe-component",
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("recipeId", json!(tart_id.to_string())),
                FieldChange::deleted("articleId", json!(whole.flour.to_string())),
                FieldChange::deleted("nestedRecipeId", Value::Null),
                FieldChange::deleted("quantity", kept("250", "gram")),
                FieldChange::deleted("note", json!("pour les moules")),
                FieldChange::deleted("loss", ratio_kept("20", "1")),
                FieldChange::deleted("position", json!(1)),
            ],
        )]
    );
    assert_eq!(
        journaled(&harness, baking).await,
        [entry(
            "recipe-step",
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("recipeId", json!(tart_id.to_string())),
                FieldChange::deleted("text", json!("Cuire.")),
                FieldChange::deleted("workingTime", Value::Null),
                FieldChange::deleted("appliance", json!("Four exemple")),
                FieldChange::deleted("applianceId", Value::Null),
                FieldChange::deleted("applianceTime", json!(25)),
                FieldChange::deleted("restingTime", json!(120)),
                FieldChange::deleted("position", json!(2)),
            ],
        )]
    );
}

/// The tests of every case of this suite for a harness: `step_and_category_writes_contract!(
/// Harness, #[test] with at_once)` or `step_and_category_writes_contract!(Harness,
/// #[tokio::test] async)`.
#[macro_export]
macro_rules! step_and_category_writes_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(step_and_category_writes; [$($form)*];
            keeps_the_category_of_a_recipe_and_the_entry_of_its_change_together,
            keeps_a_step_added_last_with_the_entry_of_every_field_and_a_change_of_one_time,
            moves_the_third_step_first_then_removes_one_journaling_the_order_and_the_deletion,
            applies_two_additions_of_a_step_to_one_recipe_one_after_the_other,
            applies_two_changes_of_one_step_one_after_the_other,
            moves_each_of_five_categories_to_every_other_place_the_places_dense_from_1,
            moves_each_of_five_steps_to_every_other_position_the_positions_dense_from_1,
            keeps_a_whole_copy_of_a_recipe_and_the_entry_of_the_creation_of_each,
            gives_distinct_names_to_two_copies_of_one_recipe_made_at_the_same_time,
            deletes_a_whole_recipe_with_the_entry_of_the_deletion_of_each_the_steps_from_the_last,
        );
    };
}
