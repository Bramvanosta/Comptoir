use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{steps_reordered, unknown_recipe_message, unknown_step_message};
use crate::domain::recipe::{RecipeId, StepMoving, StepMovingOutcome};
use crate::domain::step::{Step, StepField, StepId};

/// Why moving a step of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveStepOutcome {
    /// `invalid_step_position`: a position that is not one of the steps of the recipe.
    InvalidStepPosition,
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_step`: the recipe has no step with the identifier, one of another recipe
    /// included.
    UnknownStep,
}

impl MoveStepOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<StepField> {
        match self {
            Self::InvalidStepPosition => Some(StepField::Position),
            Self::UnknownRecipe | Self::UnknownStep => None,
        }
    }
}

/// What moving a step goes through: the write unit.
pub struct MoveStepPorts<'a, U> {
    pub writes: &'a U,
}

/// The step a person moves, the position it goes to, and who moves it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveStepRequest {
    pub recipe_id: RecipeId,
    pub step_id: StepId,
    /// The position the step goes to, from 1 to the number of steps of the recipe.
    pub position: i64,
    pub actor: Actor,
}

type Moving = Result<Vec<Step>, Refusal<MoveStepOutcome>>;

/// Moves a step of a recipe to a position: the steps between where it was and where it goes shift
/// by one. The change journal gets one entry of the recipe, whose field `stepOrder` holds the
/// order of the identifiers of its steps before and after: the order is what changed, one fact,
/// rather than one entry per step shifted. The recipe is read for a change first, so two moves
/// follow each other. A move to the position the step has keeps and records nothing. A step of
/// another recipe is unknown under this one, before its position. It answers every step of the
/// recipe in its new order.
pub async fn move_step<U>(
    ports: MoveStepPorts<'_, U>,
    request: MoveStepRequest,
) -> Result<Moving, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let MoveStepRequest {
        recipe_id,
        step_id,
        position,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        move_with_its_entry(stores, entries, recipe_id, step_id, position).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, moves the step unless it is refused, keeps
/// the steps whose position changes, and records the order before and after.
async fn move_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe_id: RecipeId,
    step_id: StepId,
    position: i64,
) -> Result<Outcome<Moving>, S::Error> {
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(MoveStepOutcome::UnknownRecipe, message));
    };
    let StepMoving { steps, moved } = match recipe.move_step(step_id, position) {
        Ok(moving) => moving,
        Err(refusal) => {
            return Ok(match refusal.outcome {
                StepMovingOutcome::NotAStepOfTheRecipe => {
                    refused(MoveStepOutcome::UnknownStep, unknown_step_message(step_id))
                }
                StepMovingOutcome::InvalidStepPosition => {
                    refused(MoveStepOutcome::InvalidStepPosition, refusal.message)
                }
            });
        }
    };
    if !moved.is_empty() {
        stores.reposition_steps(recipe_id, &moved).await?;
        entries.record(steps_reordered(recipe_id, recipe.steps(), &steps));
    }
    Ok(Outcome::Commit(Ok(steps)))
}

fn refused(outcome: MoveStepOutcome, message: String) -> Outcome<Moving> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
