//! The steps of the recipes on SQLite, in the table `recipe_step` (migration 0011).

use comptoir_recipes::{RecipeId, Step, StepContent, StepDescription, StepId};
use serde_json::{Value, json};
use sqlx::SqliteConnection;

use super::missing;
use crate::rows::id_of;

/// The columns of a step: its identifier, its position, its text, its working time, its
/// appliance with its time, and its resting time.
type StepRow = (
    String,
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

/// What the steps of the recipe describe, their identifiers read first, in no order: the recipe
/// reads them through the domain, which puts them in the order of their positions.
pub(super) async fn of_recipe(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
) -> Result<Vec<StepDescription>, sqlx::Error> {
    let rows: Vec<StepRow> = sqlx::query_as(
        "SELECT id, position, text, working_time, appliance, appliance_time, resting_time \
         FROM recipe_step WHERE recipe_id = ?",
    )
    .bind(recipe_id.to_string())
    .fetch_all(connection)
    .await?;
    rows.into_iter()
        .map(
            |(id, position, text, working_time, appliance, appliance_time, resting_time)| {
                Ok(StepDescription {
                    id: id_of("recipe_step", &id)?.into(),
                    content: StepContent {
                        text,
                        working_time,
                        appliance,
                        appliance_time,
                        resting_time,
                    },
                    position,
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
         appliance_time, resting_time) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(step.id().to_string())
    .bind(recipe_id.to_string())
    .bind(step.position())
    .bind(content.text)
    .bind(content.working_time)
    .bind(content.appliance)
    .bind(content.appliance_time)
    .bind(content.resting_time)
    .execute(connection)
    .await
    .map(|_| ())
}

/// Writes the text and the times alone: the position stays.
pub(super) async fn replace(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    step: &Step,
) -> Result<(), sqlx::Error> {
    let content = step.content();
    let done = sqlx::query(
        "UPDATE recipe_step SET text = ?, working_time = ?, appliance = ?, appliance_time = ?, \
         resting_time = ? WHERE id = ? AND recipe_id = ?",
    )
    .bind(content.text)
    .bind(content.working_time)
    .bind(content.appliance)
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
