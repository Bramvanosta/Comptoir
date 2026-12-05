//! Recipes' steps and categories on SQLite: the contract suites of the steps, of the categories and
//! of their writes with their entries, the duplication and the deletion of a recipe among them
//! (`comptoir_recipes::testing::contract`), each case on a database of its own; then what holds on
//! SQLite alone: the rows the tables refuse, the moves that never hold two rows at one place, and
//! what PostgreSQL proved by a second unit waiting for a lock where the order changes the answer,
//! proven here on two connections.

// Shared with the other tests of the database, which use what these do not.
#[allow(dead_code)]
mod holding;
mod recipes_harness;
#[allow(dead_code)]
mod support;

mod contract {
    use super::support::Sqlite;

    mod steps {
        use super::Sqlite;

        comptoir_recipes::steps_contract!(Sqlite, #[tokio::test] async);
    }

    mod categories {
        use super::Sqlite;

        comptoir_recipes::categories_contract!(Sqlite, #[tokio::test] async);
    }

    mod step_and_category_writes {
        use super::Sqlite;

        comptoir_recipes::step_and_category_writes_contract!(Sqlite, #[tokio::test] async);
    }
}

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{ChangeAction, FieldChange};
use comptoir_kernel::{Quantity, Unit};
use comptoir_recipes::testing::contract::{an_actor, example_id, in_a_unit};
use comptoir_recipes::testing::{InMemoryRecipeSales, a_category, a_recipe, a_step};
use comptoir_recipes::{
    CategoryId, CategoryReading, CategoryRepository, ChangeRecipeOutcome, ChangeRecipePorts,
    ChangeRecipeRequest, CreateRecipePorts, CreateRecipeRequest, DuplicateRecipePorts,
    DuplicateRecipeRequest, MoveCategoryPorts, MoveCategoryRequest, MoveStepPorts, MoveStepRequest,
    RecipeChange, RecipeId, RecipeReading, RecipeRepository, StepId, YieldDescription,
    change_recipe, create_recipe, duplicate_recipe, move_category, move_step,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use holding::journaled;
use serde_json::json;
use support::{Sqlite, insert_past_the_checks, refused_with, sqlite};

// The tables, written past the application.

const TART: &str = "00000000-0000-4000-8000-0000000004e1";
const FLAN: &str = "00000000-0000-4000-8000-0000000004e2";
const NO_RECIPE: &str = "00000000-0000-4000-8000-0000000004e9";
const TARTS: &str = "00000000-0000-4000-8000-0000000004c1";
const BASES: &str = "00000000-0000-4000-8000-0000000004c2";
const NO_CATEGORY: &str = "00000000-0000-4000-8000-0000000004c9";

fn recipe_id(case: u32, number: u32) -> RecipeId {
    example_id('e', case, number).into()
}

fn step_id(case: u32, number: u32) -> StepId {
    example_id('b', case, number).into()
}

fn category_id(case: u32, number: u32) -> CategoryId {
    example_id('c', case, number).into()
}

/// A row of a category: "Tartes exemple", gold, with the citrus, at the first place, unless a
/// column says otherwise.
#[derive(Clone, Copy)]
struct CategoryRow<'a> {
    id: &'a str,
    name: &'a str,
    colour: &'a str,
    icon: &'a str,
    position: i64,
}

const A_CATEGORY: CategoryRow<'static> = CategoryRow {
    id: TARTS,
    name: "Tartes exemple",
    colour: "gold",
    icon: "citrus",
    position: 1,
};

async fn insert_category(harness: &Sqlite, row: &CategoryRow<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO category (id, name, folded_name, colour, icon, position) \
         VALUES (?, ?, lower(?), ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.name)
    .bind(row.name)
    .bind(row.colour)
    .bind(row.icon)
    .bind(row.position)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

async fn insert_recipe(
    harness: &Sqlite,
    id: &str,
    name: &str,
    category: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
         yield_unit, yield_noun, category_id) VALUES (?, ?, lower(?), '8', '1', 'piece', \
         'parts', ?)",
    )
    .bind(id)
    .bind(name)
    .bind(name)
    .bind(category)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A row of a step of the tart: "Cuire." without a time at the first position, unless a column
/// says otherwise.
#[derive(Clone, Copy)]
struct StepRow<'a> {
    id: &'a str,
    recipe: &'a str,
    position: i64,
    text: &'a str,
    working_time: Option<i64>,
    appliance: Option<&'a str>,
    appliance_time: Option<i64>,
    resting_time: Option<i64>,
}

const A_STEP: StepRow<'static> = StepRow {
    id: "00000000-0000-4000-8000-0000000004b1",
    recipe: TART,
    position: 1,
    text: "Cuire.",
    working_time: None,
    appliance: None,
    appliance_time: None,
    resting_time: None,
};

/// The identifier of the step of a number.
fn step_row_id(number: u32) -> String {
    format!("00000000-0000-4000-8000-0000000004b{number:x}")
}

async fn insert_step(harness: &Sqlite, row: &StepRow<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recipe_step (id, recipe_id, position, text, working_time, appliance, \
         appliance_time, resting_time) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.recipe)
    .bind(row.position)
    .bind(row.text)
    .bind(row.working_time)
    .bind(row.appliance)
    .bind(row.appliance_time)
    .bind(row.resting_time)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A database with the tart and the flan kept, in no category.
async fn with_a_tart_and_a_flan() -> Sqlite {
    let harness = sqlite().await;
    insert_recipe(&harness, TART, "Tarte exemple", None)
        .await
        .expect("the tart");
    insert_recipe(&harness, FLAN, "Flan exemple", None)
        .await
        .expect("the flan");
    harness
}

/// AC3: a colour or an icon outside their sets, written past the application, the table refuses,
/// as it refuses a place of zero, an identifier spelled otherwise than the application writes it,
/// a second category at one place and a second one under one folded name.
#[tokio::test]
async fn the_table_of_the_categories_refuses_a_colour_or_an_icon_outside_their_sets_and_two_at_one_place()
 {
    let harness = sqlite().await;
    let wrong = [
        (
            "a colour outside the set",
            CategoryRow {
                colour: "plum",
                ..A_CATEGORY
            },
            "category_colour_known",
        ),
        (
            "a place of zero",
            CategoryRow {
                position: 0,
                ..A_CATEGORY
            },
            "category_position_above_zero",
        ),
        (
            "an identifier in upper case",
            CategoryRow {
                id: "00000000-0000-4000-8000-0000000004C1",
                ..A_CATEGORY
            },
            "category_id_a_uuid",
        ),
    ];
    for (what, row, constraint) in wrong {
        let refused = insert_category(&harness, &row).await;
        assert_eq!(
            refused_with(refused, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    insert_category(&harness, &A_CATEGORY)
        .await
        .expect("the tarts");
    let bases = CategoryRow {
        id: BASES,
        name: "Bases exemple",
        ..A_CATEGORY
    };
    let at_one_place = insert_category(&harness, &bases).await;
    assert_eq!(
        refused_with(at_one_place, "two categories at one place"),
        "UNIQUE constraint failed: category.position"
    );
    let same_name = CategoryRow {
        id: BASES,
        name: "TARTES exemple",
        position: 2,
        ..A_CATEGORY
    };
    let same_name = insert_category(&harness, &same_name).await;
    assert_eq!(
        refused_with(same_name, "a name used"),
        "UNIQUE constraint failed: category.folded_name"
    );
}

/// CPT-07.4 AC2: the category of a recipe, added with its foreign key, is refused when no category
/// has it or when it is spelled otherwise than the application writes it, and keeps the category a
/// recipe is in from deletion.
#[tokio::test]
async fn the_category_of_a_recipe_is_one_kept_and_keeps_it_from_deletion() {
    let harness = sqlite().await;
    insert_category(&harness, &A_CATEGORY)
        .await
        .expect("the tarts");

    let nowhere = insert_recipe(&harness, TART, "Tarte exemple", Some(NO_CATEGORY)).await;
    assert_eq!(
        refused_with(nowhere, "a category no one has"),
        "FOREIGN KEY constraint failed"
    );
    let spelled = "00000000-0000-4000-8000-0000000004C1";
    let spelled = insert_recipe(&harness, TART, "Tarte exemple", Some(spelled)).await;
    assert_eq!(
        refused_with(spelled, "a category in upper case"),
        "CHECK constraint failed: recipe_category_id_a_uuid"
    );
    insert_recipe(&harness, TART, "Tarte exemple", Some(TARTS))
        .await
        .expect("a recipe in the tarts");
    let deletion = sqlx::query("DELETE FROM category WHERE id = ?")
        .bind(TARTS)
        .execute(harness.database.pool())
        .await
        .map(|_| ());
    assert_eq!(
        refused_with(deletion, "the deletion of a category a recipe is in"),
        "FOREIGN KEY constraint failed"
    );
}

/// CPT-07.8 AC1: what the domain refuses of a step, written past the application, the table
/// refuses too, each by the constraint the TypeScript names, and an identifier spelled otherwise
/// than the application writes it.
#[tokio::test]
async fn the_table_of_the_steps_refuses_what_the_domain_refuses() {
    let harness = with_a_tart_and_a_flan().await;
    let long_text = "a".repeat(2001);
    let long_appliance = "a".repeat(121);
    let wrong = [
        (
            "an empty text",
            StepRow { text: "", ..A_STEP },
            "recipe_step_text_length",
        ),
        (
            "a text of 2001 characters",
            StepRow {
                text: &long_text,
                ..A_STEP
            },
            "recipe_step_text_length",
        ),
        (
            "a working time of zero",
            StepRow {
                working_time: Some(0),
                ..A_STEP
            },
            "recipe_step_working_time_in_bounds",
        ),
        (
            "a working time below zero",
            StepRow {
                working_time: Some(-1),
                ..A_STEP
            },
            "recipe_step_working_time_in_bounds",
        ),
        (
            "a working time of one minute more than 30 days",
            StepRow {
                working_time: Some(43_201),
                ..A_STEP
            },
            "recipe_step_working_time_in_bounds",
        ),
        (
            "a resting time of zero",
            StepRow {
                resting_time: Some(0),
                ..A_STEP
            },
            "recipe_step_resting_time_in_bounds",
        ),
        (
            "a resting time of one minute more than 30 days",
            StepRow {
                resting_time: Some(43_201),
                ..A_STEP
            },
            "recipe_step_resting_time_in_bounds",
        ),
        (
            "a time of an appliance of zero",
            StepRow {
                appliance: Some("Four exemple"),
                appliance_time: Some(0),
                ..A_STEP
            },
            "recipe_step_appliance_time_in_bounds",
        ),
        (
            "a time of an appliance of one minute more than 30 days, without its appliance too",
            StepRow {
                appliance_time: Some(43_201),
                ..A_STEP
            },
            "recipe_step_appliance_time_in_bounds",
        ),
        (
            "an empty appliance",
            StepRow {
                appliance: Some(""),
                appliance_time: Some(25),
                ..A_STEP
            },
            "recipe_step_appliance_length",
        ),
        (
            "an appliance of 121 characters",
            StepRow {
                appliance: Some(&long_appliance),
                appliance_time: Some(25),
                ..A_STEP
            },
            "recipe_step_appliance_length",
        ),
        (
            "an appliance without its time",
            StepRow {
                appliance: Some("Four exemple"),
                ..A_STEP
            },
            "recipe_step_appliance_with_its_time",
        ),
        (
            "a time of an appliance without the appliance",
            StepRow {
                appliance_time: Some(25),
                ..A_STEP
            },
            "recipe_step_appliance_with_its_time",
        ),
        (
            "a position of zero",
            StepRow {
                position: 0,
                ..A_STEP
            },
            "recipe_step_position_above_zero",
        ),
        (
            "a position below zero",
            StepRow {
                position: -1,
                ..A_STEP
            },
            "recipe_step_position_above_zero",
        ),
        (
            "an identifier in upper case",
            StepRow {
                id: "00000000-0000-4000-8000-0000000004B1",
                ..A_STEP
            },
            "recipe_step_id_a_uuid",
        ),
    ];
    for (what, row, constraint) in wrong {
        let refused = insert_step(&harness, &row).await;
        assert_eq!(
            refused_with(refused, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
}

/// CPT-07.8 AC1: the table takes a step with every time at its bounds, a second step at a position
/// another recipe takes, and refuses a second step at one position of a recipe; it refuses a step
/// of a recipe that is not kept, and the deletion of a recipe that has a step.
#[tokio::test]
async fn the_table_takes_one_step_per_position_of_a_recipe_and_keeps_its_recipe() {
    let harness = with_a_tart_and_a_flan().await;
    let (text, appliance) = ("a".repeat(2000), "a".repeat(120));
    let at_its_bounds = StepRow {
        text: &text,
        working_time: Some(1),
        appliance: Some(&appliance),
        appliance_time: Some(43_200),
        resting_time: Some(43_200),
        ..A_STEP
    };
    insert_step(&harness, &at_its_bounds)
        .await
        .expect("a step at its bounds");
    let of_the_flan = step_row_id(2);
    let of_the_flan = StepRow {
        id: &of_the_flan,
        recipe: FLAN,
        ..A_STEP
    };
    insert_step(&harness, &of_the_flan)
        .await
        .expect("a step of the flan at the same position");

    let again = step_row_id(3);
    let again = insert_step(
        &harness,
        &StepRow {
            id: &again,
            ..A_STEP
        },
    )
    .await;
    assert_eq!(
        refused_with(again, "a second step at one position"),
        "UNIQUE constraint failed: recipe_step.recipe_id, recipe_step.position"
    );
    let lost = step_row_id(4);
    let lost = insert_step(
        &harness,
        &StepRow {
            id: &lost,
            recipe: NO_RECIPE,
            ..A_STEP
        },
    )
    .await;
    assert_eq!(
        refused_with(lost, "a step of a recipe not kept"),
        "FOREIGN KEY constraint failed"
    );
    let deletion = sqlx::query("DELETE FROM recipe WHERE id = ?")
        .bind(TART)
        .execute(harness.database.pool())
        .await
        .map(|_| ());
    assert_eq!(
        refused_with(deletion, "the deletion of a recipe that has a step"),
        "FOREIGN KEY constraint failed"
    );
}

/// What PostgreSQL took, two steps swapped in one statement, SQLite refuses, since it checks a
/// unique constraint at each row: why a move lifts the steps it moves before it sets them at their
/// places (`reposition_steps`, AC2).
#[tokio::test]
async fn a_swap_of_two_steps_in_one_statement_is_refused_as_the_constraint_is_checked_at_each_row()
{
    let harness = with_a_tart_and_a_flan().await;
    insert_step(
        &harness,
        &StepRow {
            text: "Foncer.",
            ..A_STEP
        },
    )
    .await
    .expect("the first step");
    let second = step_row_id(2);
    insert_step(
        &harness,
        &StepRow {
            id: &second,
            position: 2,
            ..A_STEP
        },
    )
    .await
    .expect("the second step");

    let swap = sqlx::query("UPDATE recipe_step SET position = 3 - position WHERE recipe_id = ?")
        .bind(TART)
        .execute(harness.database.pool())
        .await
        .map(|_| ());

    assert_eq!(
        refused_with(swap, "a swap in one statement"),
        "UNIQUE constraint failed: recipe_step.recipe_id, recipe_step.position"
    );
}

/// The message of a read that must fail.
fn failure_of<T: std::fmt::Debug>(result: Result<T, sqlx::Error>, read: &str) -> String {
    match result {
        Ok(value) => panic!("{read} gave a value: {value:?}"),
        Err(e) => e.to_string(),
    }
}

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

/// A category or a step kept past the checks of its table, which the domain refuses, makes its
/// read fail, naming the category or the recipe and never a value of the row: a colour outside the
/// set; an empty text; an identifier in upper case, of a step and of the category of a recipe.
#[tokio::test]
async fn a_row_kept_past_the_checks_makes_the_read_of_its_category_or_its_recipe_fail() {
    let harness = sqlite().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO category (id, name, folded_name, colour, icon, position) \
         VALUES (?, 'Tartes exemple', 'tartes exemple', 'plum', 'citrus', 1)",
        &[TARTS],
    )
    .await;
    let message = failure_of(harness.unit.list_categories().await, "the categories");
    assert!(
        message.contains(&format!(
            "the category {TARTS} is kept in a row the domain refuses"
        )),
        "the categories fail otherwise: {message}"
    );
    assert!(
        !message.contains("plum"),
        "the read repeats the colour: {message}"
    );

    let harness = with_a_tart_and_a_flan().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO recipe_step (id, recipe_id, position, text) VALUES (?, ?, 1, '')",
        &[A_STEP.id, TART],
    )
    .await;
    let message = failure_of(
        harness.unit.find_recipe(uuid(TART).into()).await,
        "the read",
    );
    assert!(
        message.contains(&format!(
            "the recipe {TART} is kept in a row the domain refuses"
        )),
        "the read fails otherwise: {message}"
    );

    let harness = with_a_tart_and_a_flan().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO recipe_step (id, recipe_id, position, text) VALUES (?, ?, 1, 'Cuire.')",
        &["00000000-0000-4000-8000-0000000004B1", TART],
    )
    .await;
    let message = failure_of(
        harness.unit.find_recipe(uuid(TART).into()).await,
        "the read",
    );
    assert!(
        message.contains("a row of the table recipe_step is one the domain refuses"),
        "the read fails otherwise: {message}"
    );
    assert!(
        !message.contains("4B1"),
        "the read repeats the identifier: {message}"
    );

    let harness = with_a_tart_and_a_flan().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO category (id, name, folded_name, colour, icon, position) \
         VALUES (?, 'Tartes exemple', 'tartes exemple', 'gold', 'citrus', 1)",
        &["00000000-0000-4000-8000-0000000004C1"],
    )
    .await;
    insert_past_the_checks(
        &harness,
        "UPDATE recipe SET category_id = ? WHERE id = ?",
        &["00000000-0000-4000-8000-0000000004C1", TART],
    )
    .await;
    let message = failure_of(
        harness.unit.find_recipe(uuid(TART).into()).await,
        "the read",
    );
    assert!(
        message.contains("a row of the table recipe is one the domain refuses: its category_id"),
        "the read fails otherwise: {message}"
    );
    assert!(
        !message.contains("4C1"),
        "the read repeats the identifier: {message}"
    );
}

// What PostgreSQL proved by a second unit waiting for a lock, where the order changes the answer.

/// The tart of a case with three steps, "Foncer.", "Cuire." and "Garnir.", kept.
async fn a_tart_with_three_steps(case: u32) -> Sqlite {
    let harness = sqlite().await;
    let tart = a_recipe()
        .with_id(recipe_id(case, 1))
        .named(&format!("Tarte exemple {case}"))
        .build();
    in_a_unit(&harness, async |stores: &mut SqliteStores| {
        stores.add_recipe(&tart).await?;
        for (number, text) in (1..).zip(["Foncer.", "Cuire.", "Garnir."]) {
            let step = a_step()
                .with_id(step_id(case, number))
                .saying(text)
                .at(i64::from(number));
            stores.add_step(tart.id(), &step.build()).await?;
        }
        Ok(())
    })
    .await;
    harness
}

/// CPT-07.8 AC4 on PostgreSQL, "applies two moves of the steps of one recipe one after the other":
/// the second move, asked while the first holds the lock, moves from the order the first kept, and
/// its entry holds that order as the order before.
#[tokio::test]
async fn a_move_of_a_step_asked_while_another_holds_the_lock_moves_from_the_order_it_kept() {
    let harness = a_tart_with_three_steps(45).await;
    let [first, second, third] = [1, 2, 3].map(|number| step_id(45, number));
    let request = |id: StepId| MoveStepRequest {
        recipe_id: recipe_id(45, 1),
        step_id: id,
        position: 1,
        actor: an_actor(),
    };

    let (one, other) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            move_step(MoveStepPorts { writes: holding }, request(third)).await
        },
        async || {
            move_step(
                MoveStepPorts {
                    writes: &*harness.unit,
                },
                request(second),
            )
            .await
        },
    )
    .await;

    assert!(matches!(one, Ok(Ok(_))), "the first move: {one:?}");
    assert!(matches!(other, Ok(Ok(_))), "the second move: {other:?}");
    let said = |ids: [StepId; 3]| json!(ids.map(|id| id.to_string()));
    let orders: Vec<Vec<FieldChange>> = journaled(&harness, &recipe_id(45, 1).to_string())
        .await
        .into_iter()
        .filter(|(action, _)| *action == ChangeAction::Changed)
        .map(|(_, fields)| fields)
        .collect();
    assert_eq!(
        orders,
        [
            vec![FieldChange::changed(
                "stepOrder",
                said([first, second, third]),
                said([third, first, second])
            )],
            vec![FieldChange::changed(
                "stepOrder",
                said([third, first, second]),
                said([second, third, first])
            )],
        ]
    );
    let tart = harness
        .unit
        .find_recipe(recipe_id(45, 1))
        .await
        .expect("the read");
    let kept: Vec<(StepId, i64)> = tart
        .map(|tart| {
            tart.steps()
                .iter()
                .map(|s| (s.id(), s.position()))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(kept, [(second, 1), (third, 2), (first, 3)]);
}

/// CPT-07.4 AC4 on PostgreSQL, "applies two moves one after the other": the second move, asked
/// while the first holds the lock, moves from the order the first kept, the places following each
/// other without a hole, and the place of the first category is journaled by each move in turn.
#[tokio::test]
async fn a_move_of_a_category_asked_while_another_holds_the_lock_moves_from_the_order_it_kept() {
    let harness = sqlite().await;
    let categories: Vec<_> = (1..=3)
        .zip([
            "Tartes exemple 10",
            "Bases exemple 10",
            "Biscuits exemple 10",
        ])
        .map(|(number, name)| {
            a_category()
                .with_id(category_id(10, number))
                .named(name)
                .at(i64::from(number))
                .build()
        })
        .collect();
    in_a_unit(&harness, async |stores: &mut SqliteStores| {
        for one in &categories {
            stores.add_category(one).await?;
        }
        Ok(())
    })
    .await;
    let request = |number: u32, position: i64| MoveCategoryRequest {
        id: category_id(10, number),
        position,
        actor: an_actor(),
    };

    let (one, other) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            move_category(MoveCategoryPorts { writes: holding }, request(3, 1)).await
        },
        async || {
            let ports = MoveCategoryPorts {
                writes: &*harness.unit,
            };
            move_category(ports, request(1, 3)).await
        },
    )
    .await;

    assert!(matches!(one, Ok(Ok(_))), "the first move: {one:?}");
    assert!(matches!(other, Ok(Ok(_))), "the second move: {other:?}");
    let kept = harness
        .unit
        .list_categories()
        .await
        .expect("the categories");
    let kept: Vec<(CategoryId, i64)> = kept.iter().map(|c| (c.id(), c.position())).collect();
    assert_eq!(
        kept,
        [
            (category_id(10, 3), 1),
            (category_id(10, 2), 2),
            (category_id(10, 1), 3)
        ]
    );
    let of_the_first = journaled(&harness, &category_id(10, 1).to_string()).await;
    assert_eq!(
        of_the_first,
        [
            (
                ChangeAction::Changed,
                vec![FieldChange::changed("position", json!(1), json!(2))]
            ),
            (
                ChangeAction::Changed,
                vec![FieldChange::changed("position", json!(2), json!(3))]
            ),
        ]
    );
}

fn eight_parts() -> YieldDescription {
    YieldDescription {
        quantity: Quantity::of(8, Unit::Piece),
        noun: Some("parts".to_string()),
    }
}

/// The tart of a case, "Tarte exemple <case>", kept.
async fn a_tart(case: u32) -> Sqlite {
    let harness = sqlite().await;
    let tart = a_recipe()
        .with_id(recipe_id(case, 1))
        .named(&format!("Tarte exemple {case}"))
        .build();
    in_a_unit(&harness, async |stores: &mut SqliteStores| {
        stores.add_recipe(&tart).await.map(|_| ())
    })
    .await;
    harness
}

/// CPT-07.10 AC2 on PostgreSQL, "lets the unique constraint of the names decide": a copy asked
/// while a creation that keeps its name holds the lock takes the next name.
#[tokio::test]
async fn a_copy_asked_while_a_creation_of_its_name_holds_the_lock_takes_the_next_name() {
    let harness = a_tart(52).await;
    let created = recipe_id(52, 2);
    let creation_ids = TheseIds::new([created.into()]);
    let copy_ids = TheseIds::new([recipe_id(52, 3).into()]);

    let (creation, duplication) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            let ports = CreateRecipePorts {
                recipes: &*harness.unit,
                writes: holding,
                ids: &creation_ids,
            };
            let request = CreateRecipeRequest {
                name: "TARTE exemple 52 (Copie)".to_string(),
                r#yield: eight_parts(),
                category_id: None,
                icon: None,
                actor: an_actor(),
            };
            create_recipe(ports, request).await
        },
        async || {
            let ports = DuplicateRecipePorts {
                writes: &*harness.unit,
                sales: &InMemoryRecipeSales::default(),
                ids: &copy_ids,
            };
            let request = DuplicateRecipeRequest {
                id: recipe_id(52, 1),
                actor: an_actor(),
            };
            duplicate_recipe(ports, request).await
        },
    )
    .await;

    let creation = creation
        .expect("the creation's unit")
        .map_err(|r| r.outcome);
    assert!(creation.is_ok(), "the creation: {creation:?}");
    let copy = duplication.expect("the copy's unit").expect("the copy");
    assert_eq!(
        (copy.id(), copy.name().value()),
        (recipe_id(52, 3), "Tarte exemple 52 (copie 2)")
    );
    let kept = harness.unit.find_recipe(created).await.expect("the read");
    assert_eq!(
        kept.map(|recipe| recipe.name().value().to_string()),
        Some("TARTE exemple 52 (Copie)".to_string())
    );
}

/// CPT-07.10 AC1 on PostgreSQL, "holds back a change of the recipe until its copy is kept": the copy
/// is named after the recipe as it was read, and a renaming to that name, asked while the copy
/// holds the lock, is then refused.
#[tokio::test]
async fn a_renaming_asked_while_a_copy_holds_the_lock_is_refused_the_name_of_the_copy() {
    let harness = a_tart(53).await;
    let copy_ids = TheseIds::new([recipe_id(53, 2).into()]);

    let (duplication, renaming) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            let ports = DuplicateRecipePorts {
                writes: holding,
                sales: &InMemoryRecipeSales::default(),
                ids: &copy_ids,
            };
            let request = DuplicateRecipeRequest {
                id: recipe_id(53, 1),
                actor: an_actor(),
            };
            duplicate_recipe(ports, request).await
        },
        async || {
            let ports = ChangeRecipePorts {
                recipes: &*harness.unit,
                writes: &*harness.unit,
                sales: &InMemoryRecipeSales::default(),
            };
            let request = ChangeRecipeRequest {
                id: recipe_id(53, 1),
                change: RecipeChange {
                    name: Some("Tarte exemple 53 (copie)".to_string()),
                    ..RecipeChange::default()
                },
                actor: an_actor(),
            };
            change_recipe(ports, request).await
        },
    )
    .await;

    let copy = duplication.expect("the copy's unit").expect("the copy");
    assert_eq!(copy.name().value(), "Tarte exemple 53 (copie)");
    let refusal = renaming
        .expect("the renaming's unit")
        .expect_err("the renaming is refused");
    assert!(
        matches!(refusal.outcome, ChangeRecipeOutcome::NameAlreadyUsed { .. }),
        "{refusal:?}"
    );
    assert_eq!(
        refusal.message,
        "the name is already used by the recipe \"Tarte exemple 53 (copie)\""
    );
    let tart = harness
        .unit
        .find_recipe(recipe_id(53, 1))
        .await
        .expect("the read");
    assert_eq!(
        tart.map(|recipe| recipe.name().value().to_string()),
        Some("Tarte exemple 53".to_string())
    );
}
