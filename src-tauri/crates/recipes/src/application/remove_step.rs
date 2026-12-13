use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{step_deleted, unknown_recipe_message, unknown_step_message};
use crate::domain::recipe::{RecipeId, StepRemoving, StepRemovingOutcome};
use crate::domain::step::{Step, StepId};

/// Why removing a step of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoveStepOutcome {
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_step`: the recipe has no step with the identifier, one of another recipe
    /// included.
    UnknownStep,
}

/// What removing a step goes through: the write unit.
pub struct RemoveStepPorts<'a, U> {
    pub writes: &'a U,
}

/// The step a person removes, and who removes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveStepRequest {
    pub recipe_id: RecipeId,
    pub step_id: StepId,
    pub actor: Actor,
}

pub(crate) type Removal = Result<Vec<Step>, Refusal<RemoveStepOutcome>>;

/// Removes a step of a recipe and records its deletion in the change journal with the value every
/// field had, its position among them, both as one unit, the recipe read for a change first. The
/// steps after it each come one position closer to the first, so the positions still follow each
/// other from 1; they get no entry, their order following from the deletion. A step of another
/// recipe is unknown under this one. Answers the steps the recipe keeps, in their order.
pub async fn remove_step<U>(
    ports: RemoveStepPorts<'_, U>,
    request: RemoveStepRequest,
) -> Result<Removal, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let RemoveStepRequest {
        recipe_id,
        step_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_with_its_entry(stores, entries, recipe_id, step_id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, removes the step it has, brings the steps
/// after it closer to the first, and records the value every field of the step had.
pub(crate) async fn remove_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe_id: RecipeId,
    step_id: StepId,
) -> Result<Outcome<Removal>, S::Error> {
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(RemoveStepOutcome::UnknownRecipe, message));
    };
    let StepRemoving {
        removed,
        steps,
        moved,
    } = match recipe.remove_step(step_id) {
        Ok(removing) => removing,
        Err(refusal) => {
            return Ok(match refusal.outcome {
                StepRemovingOutcome::NotAStepOfTheRecipe => refused(
                    RemoveStepOutcome::UnknownStep,
                    unknown_step_message(step_id),
                ),
            });
        }
    };
    stores.remove_step(recipe_id, step_id).await?;
    if !moved.is_empty() {
        stores.reposition_steps(recipe_id, &moved).await?;
    }
    entries.record(step_deleted(recipe_id, &removed));
    Ok(Outcome::Commit(Ok(steps)))
}

fn refused(outcome: RemoveStepOutcome, message: String) -> Outcome<Removal> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
