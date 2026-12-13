use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{component_deleted, unknown_component_message, unknown_recipe_message};
use crate::domain::component::ComponentId;
use crate::domain::recipe::RecipeId;

/// Why removing a component of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoveComponentOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_component`: the recipe has no component with the identifier, one of another
    /// recipe included.
    UnknownComponent,
}

/// What removing a component goes through: the write unit.
pub struct RemoveComponentPorts<'a, U> {
    pub writes: &'a U,
}

/// The component a person removes, and who removes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveComponentRequest {
    pub recipe_id: RecipeId,
    pub component_id: ComponentId,
    pub actor: Actor,
}

pub(crate) type Removal = Result<(), Refusal<RemoveComponentOutcome>>;

/// Removes a component of a recipe, and records its deletion in the change journal with the value
/// every field had, both as one unit, the recipe read for a change first. The other components
/// keep their positions: nothing else is written, and nothing else journaled. A component of
/// another recipe is unknown under this one.
pub async fn remove_component<U>(
    ports: RemoveComponentPorts<'_, U>,
    request: RemoveComponentRequest,
) -> Result<Removal, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let RemoveComponentRequest {
        recipe_id,
        component_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_with_its_entry(stores, entries, recipe_id, component_id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, removes the component it has, and
/// records the value every field had.
pub(crate) async fn remove_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe_id: RecipeId,
    component_id: ComponentId,
) -> Result<Outcome<Removal>, S::Error> {
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(RemoveComponentOutcome::UnknownRecipe, message));
    };
    let Ok(removed) = recipe.remove_component(component_id) else {
        let message = unknown_component_message(component_id);
        return Ok(refused(RemoveComponentOutcome::UnknownComponent, message));
    };
    stores.remove_component(recipe_id, component_id).await?;
    entries.record(component_deleted(recipe_id, &removed));
    Ok(Outcome::Commit(Ok(())))
}

fn refused(outcome: RemoveComponentOutcome, message: String) -> Outcome<Removal> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
