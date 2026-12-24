//! Recipes on SQLite: the recipes, their components, their steps and their categories, in the
//! tables `recipe`, `recipe_component`, `recipe_step` and `category` (migrations 0007, 0008, 0010,
//! 0011, 0016, 0018 and 0025),
//! read and written through the transaction of a unit (`SqliteStores`), and read outside any unit
//! on the pool of the write unit (`SqliteWriteUnit`). A unit holds the lock of writing from its
//! first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read: no other unit writes
//! until it ends. A row is read back through the domain: a row the domain refuses is a corrupted
//! one, and its read fails naming the recipe rather than give a value half read.
//!
//! What a recipe contains is walked by SQLite itself: the recipes below a recipe, read expanded,
//! and the nestings below it are one recursive query each (`WITH RECURSIVE`), whose `UNION` reads
//! each recipe once however many paths lead to it, so a read asks as many queries whatever the
//! number of recipes it reaches. A recipe read expanded, or among every recipe with its
//! components, is read with its steps, all of them in a second statement of the same read
//! transaction, so that the costs read the times of every recipe in as many statements whatever
//! their number (CPT-11.3).

mod categories;
mod components;
mod steps;

use comptoir_kernel::{Name, Quantity, QuantityWireForm, RatioWireForm};
use comptoir_recipes::{
    ArticleId, CategoryIcon, CategoryId, ComponentDescription, ComponentId, ListedRecipe,
    NamedRecipe, NestedRecipe, Nesting, OfferId, Recipe, RecipeAddition, RecipeDescription,
    RecipeId, RecipeReading, RecipeReplacement, RecipeRepository, Step, StepDescription, StepId,
    StepOfARecipe, VariantId, YieldDescription, icon_suggested_for_a_recipe,
};
use serde_json::Value;
use sqlx::sqlite::SqliteRow;
use sqlx::{Executor, Row, Sqlite, SqliteConnection};

use crate::rows::{column_id_of, corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

use components::{ComponentColumns, component_of};

/// The statement that reads recipes alone, its columns in the order of `RecipeRow`, followed by
/// what it is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_recipes {
    ($rest:literal) => {
        concat!(
            "SELECT r.id, r.name, r.yield_numerator, r.yield_denominator, r.yield_unit, ",
            "r.yield_noun, r.category_id, r.icon, r.piece_weight_after_baking_numerator, ",
            "r.piece_weight_after_baking_denominator, r.piece_weight_after_baking_unit, ",
            "r.without_nutrition_values FROM recipe AS r ",
            $rest
        )
    };
}

/// The statement that reads recipes with their components, one row per component and one for a
/// recipe without any, its columns those of `RecipeRow` then those of `ComponentColumns`.
macro_rules! select_recipes_with_components {
    ($rest:literal) => {
        concat!(
            "SELECT r.id, r.name, r.yield_numerator, r.yield_denominator, r.yield_unit, ",
            "r.yield_noun, r.category_id, r.icon, r.piece_weight_after_baking_numerator, ",
            "r.piece_weight_after_baking_denominator, r.piece_weight_after_baking_unit, ",
            "r.without_nutrition_values, c.id, c.article_id, c.nested_recipe_id, c.position, ",
            "c.quantity_numerator, c.quantity_denominator, c.quantity_unit, c.note, ",
            "c.loss_numerator, c.loss_denominator, c.offer_id, c.variant_id, c.on_demand ",
            "FROM recipe AS r LEFT JOIN recipe_component AS c ON c.recipe_id = r.id ",
            $rest
        )
    };
}

/// The recipes below a recipe, the recipe bound first: the recipe itself, then every recipe a
/// component of one of them nests, at any depth, each once (`UNION`, not `UNION ALL`), so the walk
/// ends however many paths lead to a recipe. An ingredient adds a null, which matches no
/// identifier and so leads nowhere. Followed by the statement that reads them.
macro_rules! below_a_recipe {
    ($statement:expr) => {
        concat!(
            "WITH RECURSIVE below (id) AS (SELECT ? UNION SELECT c.nested_recipe_id ",
            "FROM recipe_component AS c JOIN below ON c.recipe_id = below.id) ",
            $statement
        )
    };
}

type RecipeRow = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    bool,
);

/// A nesting: the identifier and the name of the recipe that holds, then of the one it holds, each
/// name null when its recipe is not kept.
type NestingRow = (String, Option<String>, String, Option<String>);

/// A recipe and one of its components, the columns of the component null together when it has
/// none: more columns than sqlx reads into a tuple, so read by `with_component_row`.
type RecipeWithComponentRow = (RecipeRow, ComponentColumns);

/// The row of a recipe and one of its components, its columns in the order of
/// `select_recipes_with_components!`.
fn with_component_row(row: SqliteRow) -> Result<RecipeWithComponentRow, sqlx::Error> {
    let recipe = (
        row.try_get(0)?,
        row.try_get(1)?,
        row.try_get(2)?,
        row.try_get(3)?,
        row.try_get(4)?,
        row.try_get(5)?,
        row.try_get(6)?,
        row.try_get(7)?,
        row.try_get(8)?,
        row.try_get(9)?,
        row.try_get(10)?,
        row.try_get(11)?,
    );
    let component = (
        row.try_get(12)?,
        row.try_get(13)?,
        row.try_get(14)?,
        row.try_get(15)?,
        row.try_get(16)?,
        row.try_get(17)?,
        row.try_get(18)?,
        row.try_get(19)?,
        row.try_get(20)?,
        row.try_get(21)?,
        row.try_get(22)?,
        row.try_get(23)?,
        row.try_get(24)?,
    );
    Ok((recipe, component))
}

/// The failure of a write of what the unit read under its lock and does not find: a fault of the
/// code, not of the driver, so a `Decode` error.
fn missing(what: String) -> sqlx::Error {
    sqlx::Error::Decode(what.into())
}

/// A quantity as its three columns keep it.
fn quantity_columns(quantity: &Quantity) -> (String, String, &'static str) {
    let RatioWireForm {
        numerator,
        denominator,
    } = RatioWireForm::of(quantity.value());
    (numerator, denominator, quantity.unit().name())
}

/// What a recipe row describes: its identifier first, so that no failure repeats the text of one.
fn description_of(row: RecipeRow) -> Result<RecipeDescription, sqlx::Error> {
    let (
        id,
        name,
        numerator,
        denominator,
        unit,
        noun,
        category_id,
        icon,
        weight_numerator,
        weight_denominator,
        weight_unit,
        without_nutrition_values,
    ) = row;
    let id: RecipeId = id_of("recipe", &id)?.into();
    let category_id = category_id
        .map(|category_id| {
            column_id_of("recipe", "category_id", &category_id).map(CategoryId::from)
        })
        .transpose()?;
    let quantity = QuantityWireForm {
        value: RatioWireForm {
            numerator,
            denominator,
        },
        unit,
    }
    .read()
    .map_err(|refusal| {
        corrupted(
            "recipe",
            &id.to_string(),
            &format!("its yield: {}", refusal.message),
        )
    })?;
    let piece_weight_after_baking = match (weight_numerator, weight_denominator, weight_unit) {
        (Some(numerator), Some(denominator), Some(unit)) => Some(
            QuantityWireForm {
                value: RatioWireForm {
                    numerator,
                    denominator,
                },
                unit,
            }
            .read()
            .map_err(|refusal| {
                corrupted(
                    "recipe",
                    &id.to_string(),
                    &format!("its weight of a piece after baking: {}", refusal.message),
                )
            })?,
        ),
        _ => None,
    };
    Ok(RecipeDescription {
        id,
        name,
        r#yield: YieldDescription { quantity, noun },
        category_id,
        icon,
        category_icon: None,
        piece_weight_after_baking,
        without_nutrition_values,
    })
}

/// The recipe a row holds without its components, through the domain.
fn recipe_alone(row: RecipeRow) -> Result<Recipe, sqlx::Error> {
    let description = description_of(row)?;
    Recipe::define(&description)
        .map_err(|refusal| corrupted("recipe", &description.id.to_string(), &refusal.message))
}

fn listed(rows: Vec<RecipeRow>) -> Result<Vec<ListedRecipe>, sqlx::Error> {
    rows.into_iter()
        .map(|row| recipe_alone(row).map(|recipe| ListedRecipe::from(&recipe)))
        .collect()
}

/// The recipe the rows of one recipe hold with its components, and the steps given, through the
/// domain; none for no row.
fn recipe_of(
    rows: Vec<RecipeWithComponentRow>,
    steps: &[StepDescription],
) -> Result<Option<Recipe>, sqlx::Error> {
    let Some((first, _)) = rows.first() else {
        return Ok(None);
    };
    let description = description_of(first.clone())?;
    let said_id = description.id.to_string();
    let mut components: Vec<ComponentDescription> = Vec::with_capacity(rows.len());
    for (_, columns) in rows {
        if let Some(component) = component_of(&said_id, columns)? {
            components.push(component);
        }
    }
    Recipe::of(&description, &components, steps)
        .map(Some)
        .map_err(|refusal| corrupted("recipe", &said_id, &refusal.message))
}

/// The recipes the rows hold with their components and the steps read with them, the rows of one
/// recipe following each other, each through the domain.
fn recipes_of(
    rows: Vec<RecipeWithComponentRow>,
    steps: &steps::StepsByRecipe,
) -> Result<Vec<Recipe>, sqlx::Error> {
    let with_its_steps = |of_one: Vec<RecipeWithComponentRow>| {
        let its_steps = of_one
            .first()
            .and_then(|first| steps.get(&first.0.0))
            .map_or(&[][..], Vec::as_slice);
        recipe_of(of_one, its_steps)
    };
    let mut recipes = Vec::new();
    let mut of_one: Vec<RecipeWithComponentRow> = Vec::new();
    for row in rows {
        if of_one.first().is_some_and(|first| first.0.0 != row.0.0) {
            recipes.extend(with_its_steps(std::mem::take(&mut of_one))?);
        }
        of_one.push(row);
    }
    recipes.extend(with_its_steps(of_one)?);
    Ok(recipes)
}

/// The recipes, once every recipe a component of one of them nests is among them: a read of
/// recipes with all those they nest fails, as a corrupted store, rather than answer a component
/// whose recipe it lacks.
fn with_every_recipe_nested(recipes: Vec<Recipe>) -> Result<Vec<Recipe>, sqlx::Error> {
    let mut nested = recipes.iter().flat_map(|recipe| {
        let components = recipe.components().iter();
        components.filter_map(comptoir_recipes::Component::nested_recipe_id)
    });
    let lost = nested.find(|&id| !recipes.iter().any(|recipe| recipe.id() == id));
    match lost {
        Some(id) => Err(nested_recipe_not_kept(id)),
        None => Ok(recipes),
    }
}

/// A recipe as another reads it before it holds it: its name and its yield.
fn nested_recipe_of(recipe: &Recipe) -> NestedRecipe {
    NestedRecipe {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
    }
}

/// The recipe that has the identifier, without its components, as another reads it before it
/// holds it.
async fn find_nested<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: RecipeId,
) -> Result<Option<NestedRecipe>, sqlx::Error> {
    let row: Option<RecipeRow> = sqlx::query_as(select_recipes!("WHERE r.id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    let recipe = row.map(recipe_alone).transpose()?;
    Ok(recipe.as_ref().map(nested_recipe_of))
}

/// The recipes components nest, by their identifiers, in one statement, so one snapshot: the
/// identifiers travel as one JSON list, and each recipe is answered once. It fails when an
/// identifier has no recipe, which only a store kept corrupted meets.
async fn nested_recipes_by_ids<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    ids: &[RecipeId],
) -> Result<Vec<NestedRecipe>, sqlx::Error> {
    let said = Value::from(ids.iter().map(ToString::to_string).collect::<Vec<_>>());
    let rows: Vec<RecipeRow> = sqlx::query_as(select_recipes!(
        "WHERE r.id IN (SELECT value FROM json_each(?))"
    ))
    .bind(said.to_string())
    .fetch_all(executor)
    .await?;
    let recipes = rows
        .into_iter()
        .map(|row| recipe_alone(row).map(|recipe| nested_recipe_of(&recipe)))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(&lost) = ids
        .iter()
        .find(|&&id| !recipes.iter().any(|recipe| recipe.id == id))
    {
        return Err(nested_recipe_not_kept(lost));
    }
    Ok(recipes)
}

/// The failure of a read of a recipe a component nests and no row keeps: only a store kept
/// corrupted meets it, since the foreign key of the component keeps the recipe from deletion.
fn nested_recipe_not_kept(id: RecipeId) -> sqlx::Error {
    missing(format!(
        "a component nests the recipe {id}, which is not kept"
    ))
}

/// A recipe of a nesting as a path names it, its identifier read first and its name through the
/// domain; a recipe not kept fails, saying how the component refers to it.
fn named_of(id: &str, name: Option<String>, referred: &str) -> Result<NamedRecipe, sqlx::Error> {
    let id: RecipeId = id_of("recipe", id)?.into();
    let said = id.to_string();
    let Some(name) = name else {
        return Err(corrupted(
            "recipe",
            &said,
            &format!("{referred}, and it is not kept"),
        ));
    };
    let name = Name::parse(&name, "the name of a recipe")
        .map_err(|refusal| corrupted("recipe", &said, &refusal.message))?;
    Ok(NamedRecipe {
        id,
        name: name.value().to_string(),
    })
}

/// Every nesting below the recipe, each once however many components make it, in one recursive
/// query.
async fn nestings_below<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: RecipeId,
) -> Result<Vec<Nesting>, sqlx::Error> {
    let rows: Vec<NestingRow> = sqlx::query_as(below_a_recipe!(concat!(
        "SELECT DISTINCT c.recipe_id, h.name, c.nested_recipe_id, n.name ",
        "FROM recipe_component AS c LEFT JOIN recipe AS h ON h.id = c.recipe_id ",
        "LEFT JOIN recipe AS n ON n.id = c.nested_recipe_id ",
        "WHERE c.recipe_id IN (SELECT id FROM below) AND c.nested_recipe_id IS NOT NULL"
    )))
    .bind(id.to_string())
    .fetch_all(executor)
    .await?;
    rows.into_iter()
        .map(|(holder_id, holder_name, nested_id, nested_name)| {
            Ok(Nesting {
                holder: named_of(&holder_id, holder_name, "a component is of it")?,
                nested: named_of(&nested_id, nested_name, "a component nests it")?,
            })
        })
        .collect()
}

/// The recipe with its components, then its steps: two statements, which the caller runs in one
/// transaction so that they read the database at one time.
async fn find_by_id(
    connection: &mut SqliteConnection,
    id: RecipeId,
) -> Result<Option<Recipe>, sqlx::Error> {
    let rows: Vec<RecipeWithComponentRow> =
        sqlx::query(select_recipes_with_components!("WHERE r.id = ?"))
            .bind(id.to_string())
            .try_map(with_component_row)
            .fetch_all(&mut *connection)
            .await?;
    if rows.is_empty() {
        return Ok(None);
    }
    let steps = steps::of_recipe(connection, id).await?;
    recipe_of(rows, &steps)
}

/// The recipes named by the rows, in the order of their names whatever the case of their letters,
/// each read through the domain.
fn named_in_order(rows: Vec<RecipeRow>) -> Result<Vec<NamedRecipe>, sqlx::Error> {
    let mut recipes = rows
        .into_iter()
        .map(recipe_alone)
        .collect::<Result<Vec<_>, _>>()?;
    recipes.sort_by(|first, second| first.name().compare(second.name()).into());
    let named = recipes.iter().map(|recipe| NamedRecipe {
        id: recipe.id(),
        name: recipe.name().value().to_string(),
    });
    Ok(named.collect())
}

/// The recipes that hold the recipe as a component, directly, each once.
async fn holding<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: RecipeId,
) -> Result<Vec<NamedRecipe>, sqlx::Error> {
    let rows = sqlx::query_as(select_recipes!(
        "WHERE r.id IN (SELECT recipe_id FROM recipe_component WHERE nested_recipe_id = ?)"
    ))
    .bind(id.to_string())
    .fetch_all(executor)
    .await?;
    named_in_order(rows)
}

impl RecipeReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the recipe and its components, then its steps.
    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .read(async |stores| find_by_id(stores.connection(), id).await)
            .await
    }

    async fn find_recipe_by_name(&self, name: &Name) -> Result<Option<ListedRecipe>, sqlx::Error> {
        let row: Option<RecipeRow> = sqlx::query_as(select_recipes!("WHERE r.folded_name = ?"))
            .bind(name.folded())
            .fetch_optional(self.pool())
            .await?;
        row.map(|row| recipe_alone(row).map(|recipe| ListedRecipe::from(&recipe)))
            .transpose()
    }

    async fn list_recipes(&self) -> Result<Vec<ListedRecipe>, sqlx::Error> {
        let rows = sqlx::query_as(select_recipes!(""))
            .fetch_all(self.pool())
            .await?;
        listed(rows)
    }

    /// One statement, so one snapshot: the identifiers travel as one JSON list, and each recipe
    /// is answered once.
    async fn nested_recipes_of_components(
        &self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, sqlx::Error> {
        nested_recipes_by_ids(self.pool(), ids).await
    }

    /// One read transaction, so one snapshot: one recursive statement for the recipe and every
    /// recipe below it, each once with its components, then one for their steps, whatever the
    /// number of recipes and of paths.
    async fn find_recipe_and_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Vec<Recipe>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .read(async |stores| {
                let rows = sqlx::query(below_a_recipe!(select_recipes_with_components!(
                    // The rows of a recipe follow each other; `Recipe::of` orders its components.
                    "WHERE r.id IN (SELECT id FROM below) ORDER BY r.id"
                )))
                .bind(id.to_string())
                .try_map(with_component_row)
                .fetch_all(stores.connection())
                .await?;
                let steps = steps::by_recipe(
                    stores.connection(),
                    below_a_recipe!(steps::select_steps_with_their_recipe!(
                        "WHERE s.recipe_id IN (SELECT id FROM below)"
                    )),
                    Some(id),
                )
                .await?;
                with_every_recipe_nested(recipes_of(rows, &steps)?)
            })
            .await
    }

    /// One read transaction, so one snapshot: one statement for every recipe with its
    /// components, then one for every step.
    async fn list_recipes_with_components(&self) -> Result<Vec<Recipe>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone())
            .read(async |stores| {
                // The rows of a recipe follow each other; `Recipe::of` orders its components.
                let rows = sqlx::query(select_recipes_with_components!("ORDER BY r.id"))
                    .try_map(with_component_row)
                    .fetch_all(stores.connection())
                    .await?;
                let steps = steps::by_recipe(
                    stores.connection(),
                    steps::select_steps_with_their_recipe!(""),
                    None,
                )
                .await?;
                with_every_recipe_nested(recipes_of(rows, &steps)?)
            })
            .await
    }

    async fn recipes_holding(&self, id: RecipeId) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        holding(self.pool(), id).await
    }

    /// One statement, so one snapshot.
    async fn steps_with_an_appliance(&self) -> Result<Vec<StepOfARecipe>, sqlx::Error> {
        steps::with_an_appliance(self.pool()).await
    }
}

/// The write lock of the unit keeps the recipe from any other change and from deletion.
impl RecipeRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_recipe_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<Option<Recipe>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    async fn nested_recipe_of_component_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<NestedRecipe, sqlx::Error> {
        let found = find_nested(self.connection(), id).await?;
        found.ok_or_else(|| nested_recipe_not_kept(id))
    }

    async fn find_nested_recipe_kept_from_deletion(
        &mut self,
        id: RecipeId,
    ) -> Result<Option<NestedRecipe>, sqlx::Error> {
        find_nested(self.connection(), id).await
    }

    /// One statement, read through the transaction of the unit.
    async fn nested_recipes_of_components_for_change(
        &mut self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, sqlx::Error> {
        nested_recipes_by_ids(self.connection(), ids).await
    }

    /// Read inside the unit, which holds the lock of writing: the nestings another unit kept are
    /// read whole, and none is kept until this unit ends.
    async fn nestings_below(&mut self, id: RecipeId) -> Result<Vec<Nesting>, sqlx::Error> {
        nestings_below(self.connection(), id).await
    }

    async fn recipes_holding_for_change(
        &mut self,
        id: RecipeId,
    ) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        holding(self.connection(), id).await
    }

    async fn recipes_using_article(
        &mut self,
        id: ArticleId,
    ) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        let rows = sqlx::query_as(select_recipes!(
            "WHERE r.id IN (SELECT recipe_id FROM recipe_component WHERE article_id = ?)"
        ))
        .bind(id.to_string())
        .fetch_all(self.connection())
        .await?;
        named_in_order(rows)
    }

    async fn recipes_asking_for_variant(
        &mut self,
        id: VariantId,
    ) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        let rows = sqlx::query_as(select_recipes!(
            "WHERE r.id IN (SELECT recipe_id FROM recipe_component WHERE variant_id = ?)"
        ))
        .bind(id.to_string())
        .fetch_all(self.connection())
        .await?;
        named_in_order(rows)
    }

    async fn recipes_pinned_on_offer(
        &mut self,
        id: OfferId,
    ) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        let rows = sqlx::query_as(select_recipes!(
            "WHERE r.id IN (SELECT recipe_id FROM recipe_component WHERE offer_id = ?)"
        ))
        .bind(id.to_string())
        .fetch_all(self.connection())
        .await?;
        named_in_order(rows)
    }

    /// One statement, which writes the article alone and gives the components it wrote; the
    /// foreign key of the column refuses a component pointed at an article `to` that is not kept.
    async fn point_components_at_article(
        &mut self,
        from: ArticleId,
        to: ArticleId,
    ) -> Result<Vec<ComponentId>, sqlx::Error> {
        components::point_at_article(self.connection(), from, to).await
    }

    /// One statement, which writes the article of the component alone; the foreign key of the
    /// column refuses an article `to` that is not kept.
    async fn point_component_at_article(
        &mut self,
        id: ComponentId,
        to: ArticleId,
    ) -> Result<bool, sqlx::Error> {
        components::point_one_at_article(self.connection(), id, to).await
    }

    async fn steps_with_an_appliance_for_change(
        &mut self,
    ) -> Result<Vec<StepOfARecipe>, sqlx::Error> {
        steps::with_an_appliance(self.connection()).await
    }

    /// A name already used is answered by the unique constraint as a value, the statement doing
    /// nothing (`ON CONFLICT DO NOTHING`), so the unit goes on. An identifier already kept is a
    /// fault, which the primary key refuses, and so is a category that is not kept, which the
    /// foreign key refuses.
    async fn add_recipe(&mut self, recipe: &Recipe) -> Result<RecipeAddition, sqlx::Error> {
        let (numerator, denominator, unit) = quantity_columns(recipe.r#yield().quantity());
        let weight = recipe.piece_weight_after_baking().map(quantity_columns);
        let done = sqlx::query(
            "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
             yield_unit, yield_noun, category_id, icon, piece_weight_after_baking_numerator, \
             piece_weight_after_baking_denominator, piece_weight_after_baking_unit, \
             without_nutrition_values) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(recipe.id().to_string())
        .bind(recipe.name().value())
        .bind(recipe.name().folded())
        .bind(numerator)
        .bind(denominator)
        .bind(unit)
        .bind(recipe.r#yield().noun())
        .bind(recipe.category_id().map(|id| id.to_string()))
        .bind(recipe.icon().name())
        .bind(weight.as_ref().map(|(numerator, _, _)| numerator.clone()))
        .bind(
            weight
                .as_ref()
                .map(|(_, denominator, _)| denominator.clone()),
        )
        .bind(weight.as_ref().map(|(_, _, unit)| *unit))
        .bind(recipe.without_nutrition_values())
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            RecipeAddition::Added
        } else {
            RecipeAddition::NameAlreadyUsed
        })
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends, so a name used is answered as a value. The unique constraint stays the
    /// last word, as an error: it fails the unit only when the guard is at fault. A category that
    /// is not kept is refused by the foreign key, and only for a recipe kept, as in memory: an
    /// update of no row checks no key.
    async fn replace_recipe(&mut self, recipe: &Recipe) -> Result<RecipeReplacement, sqlx::Error> {
        let id = recipe.id().to_string();
        let (numerator, denominator, unit) = quantity_columns(recipe.r#yield().quantity());
        let weight = recipe.piece_weight_after_baking().map(quantity_columns);
        let done = sqlx::query(
            "UPDATE recipe SET name = ?, folded_name = ?, yield_numerator = ?, \
             yield_denominator = ?, yield_unit = ?, yield_noun = ?, category_id = ?, icon = ?, \
             piece_weight_after_baking_numerator = ?, piece_weight_after_baking_denominator = ?, \
             piece_weight_after_baking_unit = ?, without_nutrition_values = ? \
             WHERE id = ? \
             AND NOT EXISTS (SELECT 1 FROM recipe AS other WHERE other.folded_name = ? \
             AND other.id <> ?)",
        )
        .bind(recipe.name().value())
        .bind(recipe.name().folded())
        .bind(numerator)
        .bind(denominator)
        .bind(unit)
        .bind(recipe.r#yield().noun())
        .bind(recipe.category_id().map(|id| id.to_string()))
        .bind(recipe.icon().name())
        .bind(weight.as_ref().map(|(numerator, _, _)| numerator.clone()))
        .bind(
            weight
                .as_ref()
                .map(|(_, denominator, _)| denominator.clone()),
        )
        .bind(weight.as_ref().map(|(_, _, unit)| *unit))
        .bind(recipe.without_nutrition_values())
        .bind(&id)
        .bind(recipe.name().folded())
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(RecipeReplacement::Replaced);
        }
        Ok(if recipe_exists(self, &id).await? {
            RecipeReplacement::NameAlreadyUsed
        } else {
            RecipeReplacement::UnknownRecipe
        })
    }

    async fn recipe_of_component_for_change(
        &mut self,
        id: ComponentId,
    ) -> Result<Option<RecipeId>, sqlx::Error> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT recipe_id FROM recipe_component WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(self.connection())
                .await?;
        row.map(|(recipe_id,)| id_of("recipe", &recipe_id).map(Into::into))
            .transpose()
    }

    async fn recipe_of_step_for_change(
        &mut self,
        id: StepId,
    ) -> Result<Option<RecipeId>, sqlx::Error> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT recipe_id FROM recipe_step WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(self.connection())
                .await?;
        row.map(|(recipe_id,)| id_of("recipe", &recipe_id).map(Into::into))
            .transpose()
    }

    /// The foreign keys of the components and of the steps, which have no cascade, refuse the
    /// deletion of a recipe that still has a component or a step, or that another recipe holds.
    async fn remove_recipe(&mut self, id: RecipeId) -> Result<(), sqlx::Error> {
        let done = sqlx::query("DELETE FROM recipe WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        if done.rows_affected() == 1 {
            Ok(())
        } else {
            Err(missing(format!("the recipe {id} is not kept")))
        }
    }

    async fn add_component(
        &mut self,
        recipe_id: RecipeId,
        component: &comptoir_recipes::Component,
    ) -> Result<(), sqlx::Error> {
        components::add(self.connection(), recipe_id, component).await
    }

    async fn replace_component(
        &mut self,
        recipe_id: RecipeId,
        component: &comptoir_recipes::Component,
    ) -> Result<(), sqlx::Error> {
        components::replace(self.connection(), recipe_id, component).await
    }

    async fn remove_component(
        &mut self,
        recipe_id: RecipeId,
        component_id: comptoir_recipes::ComponentId,
    ) -> Result<(), sqlx::Error> {
        components::remove(self.connection(), recipe_id, component_id).await
    }

    async fn add_step(&mut self, recipe_id: RecipeId, step: &Step) -> Result<(), sqlx::Error> {
        steps::add(self.connection(), recipe_id, step).await
    }

    async fn replace_step(&mut self, recipe_id: RecipeId, step: &Step) -> Result<(), sqlx::Error> {
        steps::replace(self.connection(), recipe_id, step).await
    }

    async fn remove_step(
        &mut self,
        recipe_id: RecipeId,
        step_id: StepId,
    ) -> Result<(), sqlx::Error> {
        steps::remove(self.connection(), recipe_id, step_id).await
    }

    async fn reposition_steps(
        &mut self,
        recipe_id: RecipeId,
        steps: &[Step],
    ) -> Result<(), sqlx::Error> {
        steps::reposition(self.connection(), recipe_id, steps).await
    }
}

async fn recipe_exists(stores: &mut SqliteStores, id: &str) -> Result<bool, sqlx::Error> {
    let (exists,): (bool,) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM recipe WHERE id = ?)")
        .bind(id)
        .fetch_one(stores.connection())
        .await?;
    Ok(exists)
}

/// Gives each recipe kept without an icon, one kept before its column (migration 15), the icon its
/// name suggests, or its category's, or the chef's hat, in one unit: run as the database opens
/// after its migrations and as an import brings an export to the current schema. Changes nothing of
/// a recipe that has one, and journals nothing: no person changed the recipe. Does nothing when the
/// table has no such column, as under the migrations of a test.
pub(crate) async fn give_each_recipe_its_icon(
    connection: &mut SqliteConnection,
) -> Result<(), sqlx::Error> {
    use sqlx::Connection;

    let mut unit = connection.begin().await?;
    let has_the_column: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('recipe') WHERE name = 'icon')",
    )
    .fetch_one(&mut *unit)
    .await?;
    if !has_the_column {
        return Ok(());
    }
    let without: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT r.id, r.name, c.icon FROM recipe AS r \
         LEFT JOIN category AS c ON c.id = r.category_id WHERE r.icon IS NULL",
    )
    .fetch_all(&mut *unit)
    .await?;
    for (id, name, category_icon) in without {
        let category_icon = category_icon.as_deref().and_then(CategoryIcon::of);
        let icon = icon_suggested_for_a_recipe(&name, category_icon);
        sqlx::query("UPDATE recipe SET icon = ? WHERE id = ?")
            .bind(icon.name())
            .bind(&id)
            .execute(&mut *unit)
            .await?;
    }
    unit.commit().await
}
