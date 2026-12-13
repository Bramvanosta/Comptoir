use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, said_in_use, said_sold_on};

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{
    component_deleted, recipe_deleted, step_deleted, unknown_recipe_message,
};
use super::sale_ports::RecipeSales;
use crate::domain::channel::{NamedChannel, in_the_order_of_their_names, said_channels};
use crate::domain::nesting::NamedRecipe;
use crate::domain::recipe::{Recipe, RecipeId};

/// Why deleting a recipe is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteRecipeOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `recipe_in_use`: other recipes hold the recipe as a component, directly; they are named
    /// each once, in the order of their names whatever the case of their letters.
    RecipeInUse { uses: Vec<NamedRecipe> },
    /// `recipe_sold`: the recipe has a price on these channels; they are named each once, in the
    /// order of their names in French.
    RecipeSold { channels: Vec<NamedChannel> },
}

/// What deleting a recipe goes through: the write unit, and where a recipe is sold, asked through
/// the stores of the unit.
pub struct DeleteRecipePorts<'a, U, C> {
    pub writes: &'a U,
    pub sales: &'a C,
}

/// The recipe a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteRecipeRequest {
    pub id: RecipeId,
    pub actor: Actor,
}

pub(crate) type Deletion = Result<(), Refusal<DeleteRecipeOutcome>>;

/// Deletes a recipe no other recipe holds as a component, with its components and its steps, and
/// records the deletion of each in the change journal with the value every field had: each
/// component in its order, each step from the last to the first, so that none moves, then the
/// recipe, all as one unit. A recipe other recipes hold is refused, and the refusal names them.
///
/// The recipe is read for a change, then what holds it is asked under that lock: an addition of
/// the recipe to another reads it kept from deletion, which this lock waits for and holds back, so
/// the addition either is kept first and the deletion refused, or meets no recipe.
pub async fn delete_recipe<U, C>(
    ports: DeleteRecipePorts<'_, U, C>,
    request: DeleteRecipeRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    C: RecipeSales<U::Stores, Error = U::Error>,
{
    let DeleteRecipeRequest { id, actor } = request;
    let sales = ports.sales;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entries(stores, entries, sales, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, asks what holds it and where it is sold,
/// then removes its components, its steps from the last, then the recipe, each with the entry of
/// its deletion.
pub(crate) async fn delete_with_its_entries<S, C>(
    stores: &mut S,
    entries: &mut Entries,
    sales: &C,
    id: RecipeId,
) -> Result<Outcome<Deletion>, S::Error>
where
    S: RecipeRepository,
    C: RecipeSales<S, Error = S::Error>,
{
    let Some(recipe) = stores.find_recipe_for_change(id).await? else {
        let refusal = Refusal {
            outcome: DeleteRecipeOutcome::UnknownRecipe,
            message: unknown_recipe_message(id),
        };
        return Ok(Outcome::Undo(Err(refusal)));
    };
    let uses = stores.recipes_holding_for_change(id).await?;
    if !uses.is_empty() {
        return Ok(Outcome::Undo(Err(recipe_in_use(&recipe, uses))));
    }
    let channels = sales.channels_selling_recipe(stores, id).await?;
    if !channels.is_empty() {
        return Ok(Outcome::Undo(Err(recipe_sold(&recipe, channels))));
    }
    for component in recipe.components() {
        stores.remove_component(id, component.id()).await?;
        entries.record(component_deleted(id, component));
    }
    for step in recipe.steps().iter().rev() {
        stores.remove_step(id, step.id()).await?;
        entries.record(step_deleted(id, step));
    }
    stores.remove_recipe(id).await?;
    entries.record_lead(recipe_deleted(&recipe));
    Ok(Outcome::Commit(Ok(())))
}

fn recipe_in_use(recipe: &Recipe, uses: Vec<NamedRecipe>) -> Refusal<DeleteRecipeOutcome> {
    let said: Vec<String> = uses
        .iter()
        .map(|use_of| format!("the recipe \"{}\"", use_of.name))
        .collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let object = format!("the recipe \"{}\"", recipe.name().value());
    Refusal {
        message: said_in_use(&object, &said),
        outcome: DeleteRecipeOutcome::RecipeInUse { uses },
    }
}

fn recipe_sold(recipe: &Recipe, channels: Vec<NamedChannel>) -> Refusal<DeleteRecipeOutcome> {
    let channels = in_the_order_of_their_names(channels);
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let refused = format!("the recipe \"{}\" cannot be deleted", recipe.name().value());
    Refusal {
        message: said_sold_on(&refused, &said),
        outcome: DeleteRecipeOutcome::RecipeSold { channels },
    }
}
