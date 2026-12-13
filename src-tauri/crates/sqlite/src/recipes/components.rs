//! The components of the recipes on SQLite, in the table `recipe_component` (migrations 0008,
//! 0016 and 0029).

use comptoir_kernel::{QuantityWireForm, RatioWireForm};
use comptoir_recipes::{
    ArticleId, Component, ComponentContent, ComponentDescription, ComponentHeldContent,
    ComponentId, RecipeId,
};
use sqlx::SqliteConnection;

use super::{missing, quantity_columns};
use crate::rows::{corrupted, id_of};

/// The columns of a component: its identifier, its article, its nested recipe, its position, its
/// quantity, its note, its loss, its offer, its variant and whether it is on demand; null together
/// when a recipe read with its components has none.
pub(super) type ComponentColumns = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
);

/// What the columns of a component of the recipe describe, its identifiers read first; none when
/// they are null together. A failure names the recipe, never a value of the row.
pub(super) fn component_of(
    recipe_id: &str,
    columns: ComponentColumns,
) -> Result<Option<ComponentDescription>, sqlx::Error> {
    let (
        id,
        article_id,
        nested_recipe_id,
        position,
        numerator,
        denominator,
        unit,
        note,
        ln,
        ld,
        offer_id,
        variant_id,
        on_demand,
    ) = columns;
    let Some(id) = id else {
        return Ok(None);
    };
    let said = |why: &str| corrupted("recipe", recipe_id, why);
    let id: ComponentId = id_of("recipe_component", &id)?.into();
    let content = match (article_id, nested_recipe_id) {
        (Some(article_id), None) => ComponentContent::Ingredient {
            article_id: id_of("recipe_component", &article_id)?.into(),
        },
        (None, Some(nested_recipe_id)) => ComponentContent::Recipe {
            nested_recipe_id: id_of("recipe_component", &nested_recipe_id)?.into(),
        },
        _ => {
            return Err(said(
                "a component is not exactly one of an ingredient and a nested recipe",
            ));
        }
    };
    let (Some(position), Some(numerator), Some(denominator), Some(unit)) =
        (position, numerator, denominator, unit)
    else {
        return Err(said("a component is half read"));
    };
    let quantity = QuantityWireForm {
        value: RatioWireForm {
            numerator,
            denominator,
        },
        unit,
    }
    .read()
    .map_err(|refusal| said(&format!("the quantity of a component: {}", refusal.message)))?;
    let loss = match (ln, ld) {
        (None, None) => None,
        (Some(numerator), Some(denominator)) => Some(
            RatioWireForm {
                numerator,
                denominator,
            }
            .read()
            .map_err(|refusal| said(&format!("the loss of a component: {}", refusal.message)))?,
        ),
        _ => return Err(said("the loss of a component is half kept")),
    };
    let offer_id = offer_id
        .map(|offer_id| id_of("recipe_component", &offer_id).map(Into::into))
        .transpose()?;
    let variant_id = variant_id
        .map(|variant_id| id_of("recipe_component", &variant_id).map(Into::into))
        .transpose()?;
    let on_demand = match on_demand {
        Some(0) => false,
        Some(1) => true,
        _ => return Err(said("whether a component is on demand is not a flag")),
    };
    Ok(Some(ComponentDescription {
        id,
        content,
        quantity,
        note,
        loss,
        position,
        offer_id,
        variant_id,
        on_demand,
    }))
}

/// The columns of the loss of a component: null together when it has none.
fn loss_columns(component: &Component) -> (Option<String>, Option<String>) {
    match component.loss() {
        Some(loss) => {
            let RatioWireForm {
                numerator,
                denominator,
            } = RatioWireForm::of(loss.percentage());
            (Some(numerator), Some(denominator))
        }
        None => (None, None),
    }
}

/// The table refuses a component of a recipe or of an article that is not kept, one that nests a
/// recipe that is not kept or its own, an identifier or a position of its recipe already kept.
pub(super) async fn add(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    component: &Component,
) -> Result<(), sqlx::Error> {
    let (article_id, nested_recipe_id) = match component.content() {
        ComponentHeldContent::Ingredient { article_id, .. } => (Some(article_id.to_string()), None),
        ComponentHeldContent::Recipe { nested_recipe_id } => {
            (None, Some(nested_recipe_id.to_string()))
        }
    };
    let (numerator, denominator, unit) = quantity_columns(component.quantity());
    let (loss_numerator, loss_denominator) = loss_columns(component);
    sqlx::query(
        "INSERT INTO recipe_component (id, recipe_id, article_id, nested_recipe_id, position, \
         quantity_numerator, quantity_denominator, quantity_unit, note, loss_numerator, \
         loss_denominator, offer_id, variant_id, on_demand) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(component.id().to_string())
    .bind(recipe_id.to_string())
    .bind(article_id)
    .bind(nested_recipe_id)
    .bind(component.position())
    .bind(numerator)
    .bind(denominator)
    .bind(unit)
    .bind(component.note())
    .bind(loss_numerator)
    .bind(loss_denominator)
    .bind(component.offer_id().map(|id| id.to_string()))
    .bind(component.variant_id().map(|id| id.to_string()))
    .bind(component.is_on_demand())
    .execute(connection)
    .await
    .map(|_| ())
}

/// Writes the quantity, the note, the loss, the offer, the variant and whether it is on demand
/// alone: what the component is a quantity of and its position stay.
pub(super) async fn replace(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    component: &Component,
) -> Result<(), sqlx::Error> {
    let (numerator, denominator, unit) = quantity_columns(component.quantity());
    let (loss_numerator, loss_denominator) = loss_columns(component);
    let done = sqlx::query(
        "UPDATE recipe_component SET quantity_numerator = ?, quantity_denominator = ?, \
         quantity_unit = ?, note = ?, loss_numerator = ?, loss_denominator = ?, offer_id = ?, \
         variant_id = ?, on_demand = ? \
         WHERE id = ? AND recipe_id = ?",
    )
    .bind(numerator)
    .bind(denominator)
    .bind(unit)
    .bind(component.note())
    .bind(loss_numerator)
    .bind(loss_denominator)
    .bind(component.offer_id().map(|id| id.to_string()))
    .bind(component.variant_id().map(|id| id.to_string()))
    .bind(component.is_on_demand())
    .bind(component.id().to_string())
    .bind(recipe_id.to_string())
    .execute(connection)
    .await?;
    kept_one(done.rows_affected(), recipe_id, component.id())
}

/// Writes the article of every component that names `from`, and nothing else of it: the
/// components written, in the order of their identifiers.
pub(super) async fn point_at_article(
    connection: &mut SqliteConnection,
    from: ArticleId,
    to: ArticleId,
) -> Result<Vec<ComponentId>, sqlx::Error> {
    let written: Vec<String> = sqlx::query_scalar(
        "UPDATE recipe_component SET article_id = ? WHERE article_id = ? RETURNING id",
    )
    .bind(to.to_string())
    .bind(from.to_string())
    .fetch_all(connection)
    .await?;
    let mut ids = written
        .iter()
        .map(|id| id_of("recipe_component", id))
        .collect::<Result<Vec<_>, _>>()?;
    ids.sort();
    Ok(ids.into_iter().map(ComponentId::from).collect())
}

/// Points the component at the article `to`, its other columns kept: false when no component has
/// the identifier or the component nests a recipe, which has no article to point.
pub(super) async fn point_one_at_article(
    connection: &mut SqliteConnection,
    id: ComponentId,
    to: ArticleId,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE recipe_component SET article_id = ? WHERE id = ? AND article_id IS NOT NULL",
    )
    .bind(to.to_string())
    .bind(id.to_string())
    .execute(connection)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Removes the component alone: no other moves.
pub(super) async fn remove(
    connection: &mut SqliteConnection,
    recipe_id: RecipeId,
    component_id: ComponentId,
) -> Result<(), sqlx::Error> {
    let done = sqlx::query("DELETE FROM recipe_component WHERE id = ? AND recipe_id = ?")
        .bind(component_id.to_string())
        .bind(recipe_id.to_string())
        .execute(connection)
        .await?;
    kept_one(done.rows_affected(), recipe_id, component_id)
}

fn kept_one(rows: u64, recipe_id: RecipeId, component_id: ComponentId) -> Result<(), sqlx::Error> {
    if rows == 1 {
        Ok(())
    } else {
        Err(missing(format!(
            "the recipe {recipe_id} has no component {component_id}"
        )))
    }
}
