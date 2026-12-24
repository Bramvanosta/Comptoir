//! The categories of the recipes on SQLite, in the table `category` (migration 0010), read and
//! written through the transaction of a unit, and read outside any unit on the pool of the write
//! unit. A unit holds the lock of writing from its first statement, so two writes of the order, two
//! creations or two moves, follow each other, and the second reads the order the first kept.

use comptoir_kernel::Name;
use comptoir_recipes::{
    Category, CategoryAddition, CategoryDescription, CategoryId, CategoryReading,
    CategoryReplacement, CategoryRepository, NamedRecipe,
};
use serde_json::{Value, json};
use sqlx::{Executor, Sqlite};

use super::{RecipeRow, missing, named_in_order};
use crate::rows::{corrupted, id_of};
use crate::{SqliteStores, SqliteWriteUnit};

/// The statement that reads categories, its columns in the order of `CategoryRow`, followed by
/// what it is given.
macro_rules! select_categories {
    ($rest:literal) => {
        concat!(
            "SELECT id, name, colour, icon, position FROM category ",
            $rest
        )
    };
}

type CategoryRow = (String, String, String, String, i64);

/// The category a row holds, through the domain, its identifier read first, so that no failure
/// repeats a value of the row.
fn category_of(row: CategoryRow) -> Result<Category, sqlx::Error> {
    let (id, name, colour, icon, position) = row;
    let id: CategoryId = id_of("category", &id)?.into();
    let description = CategoryDescription {
        id,
        name,
        colour,
        icon,
        position,
    };
    Category::define(&description)
        .map_err(|refusal| corrupted("category", &id.to_string(), &refusal.message))
}

async fn in_order<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Category>, sqlx::Error> {
    let rows: Vec<CategoryRow> = sqlx::query_as(select_categories!("ORDER BY position"))
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(category_of).collect()
}

async fn find<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: CategoryId,
) -> Result<Option<Category>, sqlx::Error> {
    let row: Option<CategoryRow> = sqlx::query_as(select_categories!("WHERE id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    row.map(category_of).transpose()
}

impl CategoryReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_categories(&self) -> Result<Vec<Category>, sqlx::Error> {
        in_order(self.pool()).await
    }

    async fn find_category_by_name(&self, name: &Name) -> Result<Option<Category>, sqlx::Error> {
        let row: Option<CategoryRow> = sqlx::query_as(select_categories!("WHERE folded_name = ?"))
            .bind(name.folded())
            .fetch_optional(self.pool())
            .await?;
        row.map(category_of).transpose()
    }
}

/// The write lock of the unit keeps the categories from any other write until it ends.
impl CategoryRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn list_categories_for_change(&mut self) -> Result<Vec<Category>, sqlx::Error> {
        in_order(self.connection()).await
    }

    async fn find_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> Result<Option<Category>, sqlx::Error> {
        find(self.connection(), id).await
    }

    async fn find_category_kept_from_deletion(
        &mut self,
        id: CategoryId,
    ) -> Result<Option<Category>, sqlx::Error> {
        find(self.connection(), id).await
    }

    /// A name already used is answered by the unique constraint as a value, the statement doing
    /// nothing (`ON CONFLICT DO NOTHING`, checked before the other constraints). An identifier or
    /// a place already kept is a fault, which the primary key or the unique constraint of the
    /// places refuses.
    async fn add_category(&mut self, category: &Category) -> Result<CategoryAddition, sqlx::Error> {
        let done = sqlx::query(
            "INSERT INTO category (id, name, folded_name, colour, icon, position) \
             VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(category.id().to_string())
        .bind(category.name().value())
        .bind(category.name().folded())
        .bind(category.colour().name())
        .bind(category.icon().name())
        .bind(category.position())
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            CategoryAddition::Added
        } else {
            CategoryAddition::NameAlreadyUsed
        })
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends; the unique constraint stays the last word, as an error. The place is
    /// never written.
    async fn replace_category(
        &mut self,
        category: &Category,
    ) -> Result<CategoryReplacement, sqlx::Error> {
        let id = category.id().to_string();
        let done = sqlx::query(
            "UPDATE category SET name = ?, folded_name = ?, colour = ?, icon = ? WHERE id = ? \
             AND NOT EXISTS (SELECT 1 FROM category AS other WHERE other.folded_name = ? \
             AND other.id <> ?)",
        )
        .bind(category.name().value())
        .bind(category.name().folded())
        .bind(category.colour().name())
        .bind(category.icon().name())
        .bind(&id)
        .bind(category.name().folded())
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(CategoryReplacement::Replaced);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM category WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            CategoryReplacement::NameAlreadyUsed
        } else {
            CategoryReplacement::UnknownCategory
        })
    }

    async fn recipes_in_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> Result<Vec<NamedRecipe>, sqlx::Error> {
        let rows: Vec<RecipeRow> = sqlx::query_as(concat!(
            "SELECT r.id, r.name, r.yield_numerator, r.yield_denominator, r.yield_unit, ",
            "r.yield_noun, r.category_id, r.icon, r.piece_weight_after_baking_numerator, ",
            "r.piece_weight_after_baking_denominator, r.piece_weight_after_baking_unit, ",
            "r.without_nutrition_values FROM recipe AS r WHERE r.category_id = ?"
        ))
        .bind(id.to_string())
        .fetch_all(self.connection())
        .await?;
        named_in_order(rows)
    }

    /// The foreign key of the recipes, which has no cascade, refuses the deletion of a category a
    /// recipe is in.
    async fn remove_category(&mut self, id: CategoryId) -> Result<(), sqlx::Error> {
        let done = sqlx::query("DELETE FROM category WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        if done.rows_affected() == 1 {
            Ok(())
        } else {
            Err(missing(format!("the category {id} is not kept")))
        }
    }

    /// Two statements, so that no two categories hold one place at any moment: SQLite checks the
    /// unique constraint at each row. The first lifts the categories given above every place kept,
    /// each to a place of its own; the second sets each at its new place, which only a category
    /// lifted held, unless two are given one place, which the constraint refuses.
    async fn reposition_categories(&mut self, categories: &[Category]) -> Result<(), sqlx::Error> {
        if categories.is_empty() {
            return Ok(());
        }
        let ids = Value::from(
            categories
                .iter()
                .map(|category| category.id().to_string())
                .collect::<Vec<_>>(),
        );
        let lifted = sqlx::query(
            "UPDATE category SET position = position + (SELECT max(position) FROM category) \
             WHERE id IN (SELECT value FROM json_each(?))",
        )
        .bind(ids.to_string())
        .execute(self.connection())
        .await?;
        if lifted.rows_affected() != categories.len() as u64 {
            return Err(missing(
                "a category given a place is given twice or not kept".to_string(),
            ));
        }
        let places = Value::from(
            categories
                .iter()
                .map(|category| json!([category.id().to_string(), category.position()]))
                .collect::<Vec<_>>(),
        );
        sqlx::query(
            "UPDATE category SET position = (SELECT value ->> '$[1]' FROM json_each(?1) \
             WHERE value ->> '$[0]' = category.id) \
             WHERE id IN (SELECT value ->> '$[0]' FROM json_each(?1))",
        )
        .bind(places.to_string())
        .execute(self.connection())
        .await
        .map(|_| ())
    }
}
