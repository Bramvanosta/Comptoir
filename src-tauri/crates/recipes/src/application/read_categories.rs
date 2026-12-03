use super::category_ports::CategoryReading;
use super::recipe_ports::{ListedRecipe, RecipeReading};
use crate::domain::category::Category;

/// What listing the recipes by category goes through: the recipes and the categories, read outside
/// any unit.
pub struct ListRecipesByCategoryPorts<'a, R, C> {
    pub recipes: &'a R,
    pub categories: &'a C,
}

/// One category with its recipes, sorted by their names whatever the case of their letters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryWithRecipes {
    pub category: Category,
    pub recipes: Vec<ListedRecipe>,
}

/// The recipes listed by category: every category in its order, each with its recipes, none for a
/// category no recipe is in, then the recipes in no category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipesByCategory {
    pub categories: Vec<CategoryWithRecipes>,
    pub without_category: Vec<ListedRecipe>,
}

/// Every category, in its order.
pub async fn list_categories<C: CategoryReading>(
    categories: &C,
) -> Result<Vec<Category>, C::Error> {
    categories.list_categories().await
}

/// Every recipe under its category, the categories in their order and the recipes of each sorted
/// by their names whatever the case of their letters, then the recipes in no category, sorted the
/// same way. The recipes are read before the categories, in no unit: no category is deleted, so a
/// category a recipe is in is among those read after it.
///
/// # Panics
///
/// When a recipe is in a category that is not listed: a fault.
pub async fn list_recipes_by_category<R, C>(
    ports: ListRecipesByCategoryPorts<'_, R, C>,
) -> Result<RecipesByCategory, R::Error>
where
    R: RecipeReading,
    C: CategoryReading<Error = R::Error>,
{
    let mut recipes = ports.recipes.list_recipes().await?;
    recipes.sort_by(|first, second| first.name.compare(&second.name).into());
    let categories = ports.categories.list_categories().await?;
    let unlisted = recipes.iter().find(|recipe| {
        recipe.category_id.is_some_and(|category_id| {
            !categories
                .iter()
                .any(|category| category.id() == category_id)
        })
    });
    if let Some(unlisted) = unlisted {
        panic!(
            "The recipe {} is in a category that is not listed.",
            unlisted.id
        );
    }
    let of_category = |category_id| {
        recipes
            .iter()
            .filter(|recipe| recipe.category_id == category_id)
            .cloned()
            .collect::<Vec<_>>()
    };
    let without_category = of_category(None);
    let categories = categories
        .into_iter()
        .map(|category| CategoryWithRecipes {
            recipes: of_category(Some(category.id())),
            category,
        })
        .collect();
    Ok(RecipesByCategory {
        categories,
        without_category,
    })
}
