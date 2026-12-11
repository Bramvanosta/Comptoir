use std::cmp::Ordering;
use std::fmt;

use comptoir_kernel::compare_texts;
use uuid::Uuid;

/// The identifier of a recipe, as Recipes gives it: Purchasing knows a recipe that uses an article
/// by it, and the app crate converts the one of Recipes into it where it composes the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecipeId(Uuid);

impl From<Uuid> for RecipeId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<RecipeId> for Uuid {
    fn from(id: RecipeId) -> Self {
        id.0
    }
}

impl fmt::Display for RecipeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A recipe by its identifier, so that a screen names it its own way, and by its name, which a
/// person knows it by: what Recipes answers of a recipe one of whose components names an article.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamedRecipe {
    pub id: RecipeId,
    pub name: String,
}

/// The recipes each once, in the order of their names, then of their identifiers as they are
/// written; texts compared by UTF-16 code unit (`compare_texts`), as the uses of an article are.
pub fn recipes_in_the_order_of_their_names(mut recipes: Vec<NamedRecipe>) -> Vec<NamedRecipe> {
    recipes.sort_by(|first, second| {
        let by_id = || compare_texts(&first.id.to_string(), &second.id.to_string());
        Ordering::from(compare_texts(&first.name, &second.name)).then_with(|| by_id().into())
    });
    recipes.dedup_by(|first, second| first.id == second.id);
    recipes
}
