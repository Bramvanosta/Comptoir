use std::collections::HashMap;

use super::components_read::{ExpandedComponent, RecipeAmongExpanded};
use crate::domain::nesting::{NamedRecipe, Nesting, nesting_of};
use crate::domain::recipe::RecipeId;

fn named_of(recipe: &RecipeAmongExpanded) -> NamedRecipe {
    NamedRecipe {
        id: recipe.id,
        name: recipe.name.value().to_string(),
    }
}

/// Every nesting among the recipes: one for each recipe a recipe holds, however many times.
fn nestings_among(recipes: &[RecipeAmongExpanded]) -> Vec<Nesting> {
    let by_id: HashMap<RecipeId, &RecipeAmongExpanded> =
        recipes.iter().map(|recipe| (recipe.id, recipe)).collect();
    let mut nestings = Vec::new();
    for holder in recipes {
        let mut nested_ids: Vec<RecipeId> = Vec::new();
        for component in &holder.components {
            if let ExpandedComponent::WithNestedRecipeId(nested) = component
                && !nested_ids.contains(&nested.nested_recipe_id)
            {
                nested_ids.push(nested.nested_recipe_id);
            }
        }
        let nested = nested_ids.iter().filter_map(|id| by_id.get(id));
        nestings.extend(nested.map(|nested| Nesting {
            holder: named_of(holder),
            nested: named_of(nested),
        }));
    }
    nestings
}

/// The recipes the recipe that has an identifier may hold as a component, among every recipe as
/// the expanded read gives them (`list_expanded_recipes`): each but itself and those that contain
/// it at any depth, by the rule an addition is decided by (`nesting_of`), in the order they are
/// given. None when no recipe among them has the identifier.
pub fn recipes_nestable_in(
    recipe_id: RecipeId,
    recipes: &[RecipeAmongExpanded],
) -> Option<Vec<RecipeAmongExpanded>> {
    let recipe = recipes.iter().find(|recipe| recipe.id == recipe_id)?;
    let (named, below) = (named_of(recipe), nestings_among(recipes));
    let nestable = recipes
        .iter()
        .filter(|candidate| nesting_of(&named, candidate.id, &below).is_ok());
    Some(nestable.cloned().collect())
}
