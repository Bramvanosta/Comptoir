//! The steps of the recipes on SQLite, in the table `recipe_step` (migrations 0011 and 0025).

use std::collections::HashMap;

use comptoir_recipes::{
    NamedRecipe, RecipeId, Step, StepContent, StepDescription, StepId, StepOfARecipe,
};
use serde_json::{Value, json};
use sqlx::{Executor, Sqlite, SqliteConnection};

use super::missing;
use crate::rows::{column_id_of, corrupted, id_of};

/// The columns of a step: its identifier, its position, its text, its working time, its name
/// without an appliance or its appliance of the venue with its time, and its resting time.
type StepRow = (
    String,
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

/// The identifier and the name of the recipe of a step, then the columns of `StepRow`.
type StepOfARecipeRow = (
    String,
    String,
    String,
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

/// The columns of a step, in the order of `StepRow`.
macro_rules! step_columns {
    ($table:literal) => {
        concat!(
            $table,
            ".id, ",
            $table,
            ".position, ",
            $table,
            ".text, ",
            $table,
            ".working_time, ",
            $table,
            ".appliance, ",
            $table,
            ".appliance_id, ",
            $table,
            ".appliance_time, ",
            $table,
            ".resting_time"
        )
    };
}

/// The identifier of the recipe of a step, then the columns of `StepRow`.
type StepWithItsRecipeRow = (
    String,
    String,
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

/// The statement that reads steps with the identifier of their recipe, its columns in the order of
/// `StepWithItsRecipeRow`, followed by what it is given: a literal, so that sqlx takes it as a
/// statement written in the code.
macro_rules! select_steps_with_their_recipe {
    ($rest:literal) => {
        concat!(
            "SELECT s.recipe_id, ",
            $crate::recipes::steps::step_columns!("s"),
            " FROM recipe_step AS s ",
            $rest
        )
    };
}

pub(super) use {select_steps_with_their_recipe, step_columns};

/// The steps of recipes, by the identifier of their recipe as the table keeps it.
pub(super) type StepsByRecipe = HashMap<String, Vec<StepDescription>>;

/// What a row of a step describes.
fn description_of(row: StepRow) -> Result<StepDescription, sqlx::Error> {
    let (id, position, text, working_time, appliance, appliance_id, appliance_time, resting_time) =
        row;
    let appliance_id = appliance_id
        .map(|kept| column_id_of("recipe_step", "appliance_id", &kept))
        .transpose()?;
    Ok(StepDescription {
        id: id_of("recipe_step", &id)?.into(),
        content: StepContent {
            text,
            working_time,
            appliance,
            appliance_id: appliance_id.map(Into::into),
            appliance_time,
            resting_time,
        },
        position,
    })
}

/// What the steps of the recipe describe, their identifiers read first, in no order: the recipe
/// reads them through the domain, which puts them in the order of their positions.
pub(super) async fn of_recipe(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
) -> Result<Vec<StepDescription>, sqlx::Error> {
    let rows: Vec<StepRow> = sqlx::query_as(concat!(
        "SELECT ",
        step_columns!("recipe_step"),
        " FROM recipe_step WHERE recipe_id = ?"
    ))
    .bind(recipe_id.to_string())
    .fetch_all(connection)
    .await?;
    rows.into_iter().map(description_of).collect()
}

/// What the steps a statement reads with their recipe describe, by recipe, in no order: one
/// statement, whatever the number of recipes, the identifier it is given bound first. The recipes
/// read them through the domain, which puts them in the order of their positions.
pub(super) async fn by_recipe(
    connection: &mut SqliteConnection,
    statement: &'static str,
    bound: Option<RecipeId>,
) -> Result<StepsByRecipe, sqlx::Error> {
    let query = sqlx::query_as(statement);
    let query = match bound {
        Some(id) => query.bind(id.to_string()),
        None => query,
    };
    let rows: Vec<StepWithItsRecipeRow> = query.fetch_all(connection).await?;
    let mut by_recipe = StepsByRecipe::new();
    for (recipe_id, id, position, text, working, appliance, appliance_id, time, resting) in rows {
        let description = description_of((
            id,
            position,
            text,
            working,
            appliance,
            appliance_id,
            time,
            resting,
        ))?;
        by_recipe.entry(recipe_id).or_default().push(description);
    }
    Ok(by_recipe)
}

/// Every step that has an appliance, of the venue or a name without one, with the identifier and
/// the name of its recipe, in no order: one statement, so one snapshot. A row the domain refuses
/// is a corrupted one, its read failing naming the step.
pub(super) async fn with_an_appliance<'e>(
    executor: impl Executor<'e, Database = Sqlite>,
) -> Result<Vec<StepOfARecipe>, sqlx::Error> {
    let rows: Vec<StepOfARecipeRow> = sqlx::query_as(concat!(
        "SELECT r.id, r.name, ",
        step_columns!("s"),
        " FROM recipe_step AS s JOIN recipe AS r ON r.id = s.recipe_id \
             WHERE s.appliance IS NOT NULL OR s.appliance_id IS NOT NULL"
    ))
    .fetch_all(executor)
    .await?;
    rows.into_iter()
        .map(
            |(
                recipe_id,
                name,
                id,
                position,
                text,
                working,
                appliance,
                appliance_id,
                time,
                resting,
            )| {
                let description = description_of((
                    id,
                    position,
                    text,
                    working,
                    appliance,
                    appliance_id,
                    time,
                    resting,
                ))?;
                let said = description.id.to_string();
                let step = Step::define(&description)
                    .map_err(|refusal| corrupted("recipe_step", &said, &refusal.message))?;
                Ok(StepOfARecipe {
                    recipe: NamedRecipe {
                        id: id_of("recipe", &recipe_id)?.into(),
                        name,
                    },
                    step,
                })
            },
        )
        .collect()
}

/// The table refuses a step of a recipe that is not kept, an identifier or a position of its
/// recipe already kept.
pub(super) async fn add(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    step: &Step,
) -> Result<(), sqlx::Error> {
    let content = step.content();
    sqlx::query(
        "INSERT INTO recipe_step (id, recipe_id, position, text, working_time, appliance, \
         appliance_id, appliance_time, resting_time) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(step.id().to_string())
    .bind(recipe_id.to_string())
    .bind(step.position())
    .bind(content.text)
    .bind(content.working_time)
    .bind(content.appliance)
    .bind(content.appliance_id.map(|id| id.to_string()))
    .bind(content.appliance_time)
    .bind(content.resting_time)
    .execute(connection)
    .await
    .map(|_| ())
}

/// Writes the text, the times and the appliance alone: the position stays.
pub(super) async fn replace(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    step: &Step,
) -> Result<(), sqlx::Error> {
    let content = step.content();
    let done = sqlx::query(
        "UPDATE recipe_step SET text = ?, working_time = ?, appliance = ?, appliance_id = ?, \
         appliance_time = ?, resting_time = ? WHERE id = ? AND recipe_id = ?",
    )
    .bind(content.text)
    .bind(content.working_time)
    .bind(content.appliance)
    .bind(content.appliance_id.map(|id| id.to_string()))
    .bind(content.appliance_time)
    .bind(content.resting_time)
    .bind(step.id().to_string())
    .bind(recipe_id.to_string())
    .execute(connection)
    .await?;
    kept_one(done.rows_affected(), recipe_id, step.id())
}

/// Removes the step alone: no other moves.
pub(super) async fn remove(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    step_id: StepId,
) -> Result<(), sqlx::Error> {
    let done = sqlx::query("DELETE FROM recipe_step WHERE id = ? AND recipe_id = ?")
        .bind(step_id.to_string())
        .bind(recipe_id.to_string())
        .execute(connection)
        .await?;
    kept_one(done.rows_affected(), recipe_id, step_id)
}

/// Two statements, so that no two steps of the recipe hold one position at any moment: SQLite
/// checks the unique constraint at each row. The first lifts the steps given above every position
/// of the recipe, each to a position of its own; the second sets each at its new position, which
/// only a step lifted or removed held, unless two are given one position, which the constraint
/// refuses.
pub(super) async fn reposition(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    steps: &[Step],
) -> Result<(), sqlx::Error> {
    if steps.is_empty() {
        return Ok(());
    }
    let ids = Value::from(
        steps
            .iter()
            .map(|step| step.id().to_string())
            .collect::<Vec<_>>(),
    );
    let lifted = sqlx::query(
        "UPDATE recipe_step SET position = position \
         + (SELECT max(position) FROM recipe_step WHERE recipe_id = ?1) \
         WHERE recipe_id = ?1 AND id IN (SELECT value FROM json_each(?2))",
    )
    .bind(recipe_id.to_string())
    .bind(ids.to_string())
    .execute(&mut *connection)
    .await?;
    if lifted.rows_affected() != steps.len() as u64 {
        return Err(missing(format!(
            "a step given a position is given twice or is not a step of the recipe {recipe_id}"
        )));
    }
    let positions = Value::from(
        steps
            .iter()
            .map(|step| json!([step.id().to_string(), step.position()]))
            .collect::<Vec<_>>(),
    );
    sqlx::query(
        "UPDATE recipe_step SET position = (SELECT value ->> '$[1]' FROM json_each(?2) \
         WHERE value ->> '$[0]' = recipe_step.id) \
         WHERE recipe_id = ?1 AND id IN (SELECT value ->> '$[0]' FROM json_each(?2))",
    )
    .bind(recipe_id.to_string())
    .bind(positions.to_string())
    .execute(connection)
    .await
    .map(|_| ())
}

fn kept_one(rows: u64, recipe_id: RecipeId, step_id: StepId) -> Result<(), sqlx::Error> {
    if rows == 1 {
        Ok(())
    } else {
        Err(missing(format!(
            "the recipe {recipe_id} has no step {step_id}"
        )))
    }
}
