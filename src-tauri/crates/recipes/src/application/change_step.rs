use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{step_changed, unknown_recipe_message, unknown_step_message};
use crate::domain::recipe::{RecipeId, StepChanged, StepChangedOutcome};
use crate::domain::step::{
    ApplianceField, StepChange, StepChanging, StepField, StepId, StepOutcome, TimeField,
};

/// Why changing a step of a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeStepOutcome {
    /// `invalid_text`: the text shows nothing, or is longer than 2000 characters.
    InvalidText,
    /// `invalid_time`: a time that is not a whole number of minutes from 1 to 30 days.
    InvalidTime { field: TimeField },
    /// `invalid_appliance`: the name of the appliance is not one line of 1 to 120 characters.
    InvalidAppliance,
    /// `incomplete_appliance`: an appliance without its time or a time without its appliance,
    /// about the one that is missing.
    IncompleteAppliance { field: ApplianceField },
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_step`: the recipe has no step with the identifier, one of another recipe
    /// included.
    UnknownStep,
}

impl ChangeStepOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<StepField> {
        match self {
            Self::InvalidText => Some(StepField::Text),
            Self::InvalidTime { field } => Some(field.into()),
            Self::InvalidAppliance => Some(StepField::Appliance),
            Self::IncompleteAppliance { field } => Some(field.into()),
            Self::UnknownRecipe | Self::UnknownStep => None,
        }
    }
}

impl From<StepOutcome> for ChangeStepOutcome {
    fn from(outcome: StepOutcome) -> Self {
        match outcome {
            StepOutcome::InvalidText => Self::InvalidText,
            StepOutcome::InvalidTime { field } => Self::InvalidTime { field },
            StepOutcome::InvalidAppliance => Self::InvalidAppliance,
            StepOutcome::IncompleteAppliance { field } => Self::IncompleteAppliance { field },
        }
    }
}

/// What changing a step goes through: the write unit.
pub struct ChangeStepPorts<'a, U> {
    pub writes: &'a U,
}

/// The step a person changes, what changes of it, and who changes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeStepRequest {
    pub recipe_id: RecipeId,
    pub step_id: StepId,
    /// Only the fields given change; a time or an appliance given as `Some(None)` is removed.
    pub change: StepChange,
    pub actor: Actor,
}

type Changing = Result<StepChanging, Refusal<ChangeStepOutcome>>;

/// Changes the text and the times of a step of a recipe, where it is, and records in the change
/// journal the fields whose value differs, each with its value before and after, both as one unit.
/// The unit reads the recipe for a change first, so that two changes of one step follow each other
/// and each journals the true value before. A step of another recipe is unknown under this one. A
/// change that gives every field the value it had keeps nothing and records nothing. It answers
/// the step as it is kept now, with the fields whose value differs.
pub async fn change_step<U>(
    ports: ChangeStepPorts<'_, U>,
    request: ChangeStepRequest,
) -> Result<Changing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let actor = request.actor.clone();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, &request).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, changes the step unless it is refused, and
/// records the fields that differ.
async fn change_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    request: &ChangeStepRequest,
) -> Result<Outcome<Changing>, S::Error> {
    let ChangeStepRequest {
        recipe_id,
        step_id,
        change,
        actor: _,
    } = request;
    let (recipe_id, step_id) = (*recipe_id, *step_id);
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(ChangeStepOutcome::UnknownRecipe, message));
    };
    let StepChanged {
        before,
        after,
        changed_fields,
    } = match recipe.change_step(step_id, change) {
        Ok(changed) => changed,
        Err(refusal) => return Ok(refusal_of(refusal, step_id)),
    };
    if !changed_fields.is_empty() {
        stores.replace_step(recipe_id, &after).await?;
        entries.record(step_changed(recipe_id, &before, &after, &changed_fields));
    }
    Ok(Outcome::Commit(Ok(StepChanging {
        step: after,
        changed_fields,
    })))
}

fn refused(outcome: ChangeStepOutcome, message: String) -> Outcome<Changing> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

/// The refusal of the recipe, as the outcome of this use case.
fn refusal_of(refusal: Refusal<StepChangedOutcome>, id: StepId) -> Outcome<Changing> {
    match refusal.outcome {
        StepChangedOutcome::NotAStepOfTheRecipe => {
            refused(ChangeStepOutcome::UnknownStep, unknown_step_message(id))
        }
        StepChangedOutcome::Step(outcome) => refused(outcome.into(), refusal.message),
    }
}
