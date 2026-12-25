use std::collections::{HashMap, HashSet};
use std::future::Future;

use comptoir_kernel::Refusal;

use super::appliance_ports::ApplianceReading;
use super::components_read::{
    ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe, ComponentWithNestedRecipeId,
    ExpandedComponent, ExpandedRecipe, RecipeAmongExpanded, RecipeWithComponents,
};
use super::ingredient_ports::{Ingredient, IngredientReading};
use super::recipe_ports::{ListedRecipe, RecipeReading};
use super::recipe_writes::unknown_recipe_message;
use crate::domain::appliance::{Appliance, ApplianceId};
use crate::domain::component::{Component, ComponentHeldContent};
use crate::domain::ingredient::ArticleId;
use crate::domain::nesting::NamedRecipe;
use crate::domain::recipe::{NestedRecipe, Recipe, RecipeId};
use crate::domain::step::Step;

/// Why reading a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadRecipeOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
}

/// What reading a recipe goes through: the recipes read outside any unit, the articles of
/// Purchasing, which name the ingredients, and the appliances of the venue, which name the
/// appliances of the steps. A read expanded, which carries no step, reads no appliance.
pub struct ReadRecipePorts<'a, R, I, A> {
    pub recipes: &'a R,
    pub ingredients: &'a I,
    pub appliances: &'a A,
}

/// Every recipe with its name, its yield and its category, without its components, sorted by its
/// name whatever the case of its letters.
pub async fn list_recipes<R: RecipeReading>(recipes: &R) -> Result<Vec<ListedRecipe>, R::Error> {
    let mut listed = recipes.list_recipes().await?;
    listed.sort_by(|first, second| first.name.compare(&second.name).into());
    Ok(listed)
}

/// A recipe as it is read to be shown: the recipe with its components and its steps in their
/// order, the ingredients its components are quantities of, the recipes they nest and the
/// appliances of the venue its steps use, each once, in no order that is promised.
#[derive(Debug, Clone)]
pub struct RecipeAndWhatItHolds {
    pub recipe: Recipe,
    pub ingredients: Vec<Ingredient>,
    pub nested_recipes: Vec<NestedRecipe>,
    pub appliances: Vec<Appliance>,
}

/// The recipe that has an identifier and what its components hold, read outside any write unit at
/// one time, so that a write between its reads is never seen half: a component never lacks the
/// article or the recipe it names because they were removed after the recipe was read. The reads
/// of `ReadRecipePorts` answer it one after the other, which the stores in memory, written by one
/// unit at a time, read as one; on SQLite the app crate composes it in one read transaction, as it
/// reads Purchasing too (CPT-10.3).
pub trait RecipeAndWhatItHoldsReading {
    type Error;

    /// The recipe with its components and its steps, the ingredients asked in one read and the
    /// nested recipes in another, each once however many components are of it. None when no
    /// recipe has the identifier. It fails when an article or a nested recipe a component names
    /// is not kept: a component keeps them from deletion, so only a store kept corrupted meets it.
    fn find_recipe_and_what_it_holds(
        &self,
        id: RecipeId,
    ) -> impl Future<Output = Result<Option<RecipeAndWhatItHolds>, Self::Error>>;
}

impl<T: RecipeAndWhatItHoldsReading> RecipeAndWhatItHoldsReading for &T {
    type Error = T::Error;

    async fn find_recipe_and_what_it_holds(
        &self,
        id: RecipeId,
    ) -> Result<Option<RecipeAndWhatItHolds>, T::Error> {
        (**self).find_recipe_and_what_it_holds(id).await
    }
}

/// The recipe, then its ingredients asked of Purchasing, then the recipes it nests, then the
/// appliances of its steps: four reads one after the other.
impl<R, I, A> RecipeAndWhatItHoldsReading for ReadRecipePorts<'_, R, I, A>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    A: ApplianceReading<Error = R::Error>,
{
    type Error = R::Error;

    async fn find_recipe_and_what_it_holds(
        &self,
        id: RecipeId,
    ) -> Result<Option<RecipeAndWhatItHolds>, R::Error> {
        let Some(recipe) = self.recipes.find_recipe(id).await? else {
            return Ok(None);
        };
        let ingredients = self
            .ingredients
            .ingredients_of_components(&article_ids_of(&recipe))
            .await?;
        let nested_recipes = self
            .recipes
            .nested_recipes_of_components(&nested_recipe_ids_of(&recipe))
            .await?;
        let appliances = self
            .appliances
            .appliances_of_steps(&appliance_ids_of(&recipe))
            .await?;
        Ok(Some(RecipeAndWhatItHolds {
            recipe,
            ingredients,
            nested_recipes,
            appliances,
        }))
    }
}

/// The appliances of the venue the steps of a recipe use, by their identifiers, in the order of
/// the steps; a name without an appliance is none of them.
pub fn appliance_ids_of(recipe: &Recipe) -> Vec<ApplianceId> {
    recipe
        .steps()
        .iter()
        .filter_map(Step::appliance)
        .filter_map(|used| used.appliance.appliance_id())
        .collect()
}

/// The articles the components of a recipe are quantities of, by their identifiers, in the order
/// of the components.
pub fn article_ids_of(recipe: &Recipe) -> Vec<ArticleId> {
    recipe
        .components()
        .iter()
        .filter_map(Component::article_id)
        .collect()
}

/// The recipes the components of a recipe nest, by their identifiers, in the order of the
/// components.
pub fn nested_recipe_ids_of(recipe: &Recipe) -> Vec<RecipeId> {
    recipe
        .components()
        .iter()
        .filter_map(Component::nested_recipe_id)
        .collect()
}

/// The recipe that has an identifier, with its components in their order, each with the
/// identifier, the name and the unit of its ingredient, asked of Purchasing, or with the recipe it
/// nests, and with its steps in their order and the appliances of the venue they use, each with its
/// name now, all read at one time (`RecipeAndWhatItHoldsReading`).
pub async fn read_recipe<P: RecipeAndWhatItHoldsReading>(
    ports: P,
    id: RecipeId,
) -> Result<Result<RecipeWithComponents, Refusal<ReadRecipeOutcome>>, P::Error> {
    let Some(read) = ports.find_recipe_and_what_it_holds(id).await? else {
        return Ok(Err(unknown_recipe(id)));
    };
    let RecipeAndWhatItHolds {
        recipe,
        ingredients,
        nested_recipes,
        appliances,
    } = read;
    let ingredients: HashMap<ArticleId, Ingredient> = ingredients
        .into_iter()
        .map(|ingredient| (ingredient.id, ingredient))
        .collect();
    let nested_recipes: HashMap<RecipeId, NestedRecipe> = nested_recipes
        .into_iter()
        .map(|nested| (nested.id, nested))
        .collect();
    let components = recipe
        .components()
        .iter()
        .map(|component| read_with(component, &ingredients, &nested_recipes))
        .collect();
    Ok(Ok(RecipeWithComponents {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
        piece_weight_after_baking: recipe.piece_weight_after_baking().cloned(),
        without_nutrition_values: recipe.without_nutrition_values(),
        components,
        steps: recipe.steps().to_vec(),
        appliances,
    }))
}

/// A component with what it is a quantity of, among what was read with it. The ports answer every
/// identifier asked or fail: one missing is a fault of an adapter, not of the data.
fn read_with(
    component: &Component,
    ingredients: &HashMap<ArticleId, Ingredient>,
    nested_recipes: &HashMap<RecipeId, NestedRecipe>,
) -> ComponentRead {
    let component = component.clone();
    match *component.content() {
        ComponentHeldContent::Ingredient { article_id, .. } => {
            let ingredient = ingredient_among(ingredients, article_id);
            ComponentRead::WithIngredient(ComponentWithIngredient {
                component,
                ingredient,
            })
        }
        ComponentHeldContent::Recipe { nested_recipe_id } => {
            let Some(nested_recipe) = nested_recipes.get(&nested_recipe_id).cloned() else {
                panic!("the port of the recipes answered no nested recipe {nested_recipe_id}");
            };
            ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
                component,
                nested_recipe,
            })
        }
    }
}

fn unknown_recipe(id: RecipeId) -> Refusal<ReadRecipeOutcome> {
    Refusal {
        outcome: ReadRecipeOutcome::UnknownRecipe,
        message: unknown_recipe_message(id),
    }
}

/// The recipe that has an identifier, expanded: that recipe and every recipe it contains, at any
/// depth, each once with its components and its steps in the order of their positions, an
/// ingredient with its identifier, its name and its unit, asked of Purchasing, a nested recipe by
/// its identifier, the quantities and the times as they are written. Nothing is computed. The recipes are asked in one read and
/// their ingredients in another, each walked once, so the read ends and stays as large as the
/// number of recipes, however many paths lead to one.
pub async fn read_expanded_recipe<R, I, A>(
    ports: ReadRecipePorts<'_, R, I, A>,
    id: RecipeId,
) -> Result<Result<ExpandedRecipe, Refusal<ReadRecipeOutcome>>, R::Error>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
{
    let all = ports.recipes.find_recipe_and_every_recipe_below(id).await?;
    let by_id: HashMap<RecipeId, &Recipe> =
        all.iter().map(|recipe| (recipe.id(), recipe)).collect();
    let Some(&first) = by_id.get(&id) else {
        return Ok(Err(unknown_recipe(id)));
    };
    let ingredients = ingredients_of(ports.ingredients, &all).await?;
    let mut met: Vec<&Recipe> = vec![first];
    let mut seen: HashSet<RecipeId> = HashSet::from([id]);
    let mut index = 0;
    while let Some(&recipe) = met.get(index) {
        index += 1;
        let nested_ids = recipe
            .components()
            .iter()
            .filter_map(Component::nested_recipe_id);
        for nested_id in nested_ids {
            if seen.insert(nested_id) {
                met.push(nested_among(&by_id, nested_id));
            }
        }
    }
    let recipes = met
        .into_iter()
        .map(|recipe| expanded_once(recipe, &ingredients))
        .collect();
    Ok(Ok(ExpandedRecipe {
        recipe_id: id,
        recipes,
    }))
}

/// Every recipe, each once with its components and its steps in the order of their positions, as a
/// recipe read expanded holds them: a nested recipe named by its identifier, found among the
/// others, the quantities and the times as they are written, in no order that is promised. The recipes are asked in one
/// read and their ingredients in another, whatever the number of recipes. Nothing is computed.
pub async fn list_expanded_recipes<R, I, A>(
    ports: ReadRecipePorts<'_, R, I, A>,
) -> Result<Vec<RecipeAmongExpanded>, R::Error>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
{
    let all = ports.recipes.list_recipes_with_components().await?;
    let by_id: HashMap<RecipeId, &Recipe> =
        all.iter().map(|recipe| (recipe.id(), recipe)).collect();
    let nested_ids = all.iter().flat_map(|recipe| {
        recipe
            .components()
            .iter()
            .filter_map(Component::nested_recipe_id)
    });
    for nested_id in nested_ids {
        nested_among(&by_id, nested_id);
    }
    let ingredients = ingredients_of(ports.ingredients, &all).await?;
    Ok(all
        .iter()
        .map(|recipe| expanded_once(recipe, &ingredients))
        .collect())
}

/// Where the recipe that has an identifier is used: the recipes that hold it as a component,
/// directly, each once by its identifier and its name as it is written, in the order of their
/// names whatever the case of their letters. None when no recipe holds it.
pub async fn read_recipe_uses<R: RecipeReading>(
    recipes: &R,
    id: RecipeId,
) -> Result<Result<Vec<NamedRecipe>, Refusal<ReadRecipeOutcome>>, R::Error> {
    if recipes.find_recipe(id).await?.is_none() {
        return Ok(Err(unknown_recipe(id)));
    }
    Ok(Ok(recipes.recipes_holding(id).await?))
}

/// The ingredients the components of the recipes are quantities of, asked in one read, by the
/// identifier of their article.
async fn ingredients_of<I: IngredientReading>(
    ingredients: &I,
    recipes: &[Recipe],
) -> Result<HashMap<ArticleId, Ingredient>, I::Error> {
    let article_ids: Vec<ArticleId> = recipes
        .iter()
        .flat_map(|recipe| recipe.components().iter().filter_map(Component::article_id))
        .collect();
    let read = ingredients.ingredients_of_components(&article_ids).await?;
    Ok(read
        .into_iter()
        .map(|ingredient| (ingredient.id, ingredient))
        .collect())
}

/// The recipe a component nests, among those read. The port answers every recipe below the one
/// asked or fails: one missing is a fault of an adapter, not of the data.
fn nested_among<'a>(by_id: &HashMap<RecipeId, &'a Recipe>, nested_id: RecipeId) -> &'a Recipe {
    let Some(&nested) = by_id.get(&nested_id) else {
        panic!("the port of the recipes answered no nested recipe {nested_id}");
    };
    nested
}

/// A recipe as a recipe read expanded holds it: each ingredient with what Purchasing names of it,
/// each nested recipe by its identifier, its steps as they are kept.
fn expanded_once(
    recipe: &Recipe,
    ingredients: &HashMap<ArticleId, Ingredient>,
) -> RecipeAmongExpanded {
    let components = recipe
        .components()
        .iter()
        .map(|component| {
            let component = component.clone();
            match *component.content() {
                ComponentHeldContent::Ingredient { article_id, .. } => {
                    let ingredient = ingredient_among(ingredients, article_id);
                    ExpandedComponent::WithIngredient(ComponentWithIngredient {
                        component,
                        ingredient,
                    })
                }
                ComponentHeldContent::Recipe { nested_recipe_id } => {
                    ExpandedComponent::WithNestedRecipeId(ComponentWithNestedRecipeId {
                        component,
                        nested_recipe_id,
                    })
                }
            }
        })
        .collect();
    RecipeAmongExpanded {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
        piece_weight_after_baking: recipe.piece_weight_after_baking().cloned(),
        without_nutrition_values: recipe.without_nutrition_values(),
        components,
        steps: recipe.steps().to_vec(),
    }
}

/// The ingredient of an article among those read. The port answers every identifier asked or
/// fails: one missing is a fault of an adapter, not of the data.
fn ingredient_among(ingredients: &HashMap<ArticleId, Ingredient>, id: ArticleId) -> Ingredient {
    let Some(ingredient) = ingredients.get(&id).cloned() else {
        panic!("the port of the ingredients answered no article {id}");
    };
    ingredient
}
