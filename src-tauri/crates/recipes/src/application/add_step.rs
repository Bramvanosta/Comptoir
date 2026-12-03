use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{step_created, unknown_recipe_message};
use crate::domain::recipe::{RecipeId, StepAddition};
use crate::domain::step::{
    ApplianceField, Step, StepContent, StepField, StepId, StepOutcome, TimeField,
};

/// Why adding a step to a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddStepOutcome {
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
}

impl AddStepOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<StepField> {
        match self {
            Self::InvalidText => Some(StepField::Text),
            Self::InvalidTime { field } => Some(field.into()),
            Self::InvalidAppliance => Some(StepField::Appliance),
            Self::IncompleteAppliance { field } => Some(field.into()),
            Self::UnknownRecipe => None,
        }
    }
}

impl From<StepOutcome> for AddStepOutcome {
    fn from(outcome: StepOutcome) -> Self {
        match outcome {
            StepOutcome::InvalidText => Self::InvalidText,
            StepOutcome::InvalidTime { field } => Self::InvalidTime { field },
            StepOutcome::InvalidAppliance => Self::InvalidAppliance,
            StepOutcome::IncompleteAppliance { field } => Self::IncompleteAppliance { field },
        }
    }
}

/// What adding a step goes through: the write unit, and what gives the identifier of the step.
pub struct AddStepPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// The step a person adds to a recipe, its text and its times, and who adds it, as the change
/// journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddStepRequest {
    pub recipe_id: RecipeId,
    pub content: StepContent,
    pub actor: Actor,
}

type Adding = Result<Step, Refusal<AddStepOutcome>>;

/// Adds a step to a recipe, after the steps it has, and records the creation of the step in the
/// change journal with the value of every field, both as one unit. The unit reads the recipe for a
/// change first, so that of two steps added to one recipe at the same time each gets a position of
/// its own. An unknown recipe is refused before what the step is written with.
pub async fn add_step<U>(
    ports: AddStepPorts<'_, U>,
    request: AddStepRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
{
    let id: StepId = ports.ids.new_id().into();
    let AddStepRequest {
        recipe_id,
        content,
        actor,
    } = request;
    let addition = StepAddition { id, content };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, recipe_id, &addition).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, adds the step last unless it is refused,
/// and records its creation.
async fn add_with_its_entry<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    recipe_id: RecipeId,
    addition: &StepAddition,
) -> Result<Outcome<Adding>, S::Error> {
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(AddStepOutcome::UnknownRecipe, message));
    };
    let added = match recipe.add_step(addition) {
        Ok(added) => added,
        Err(refusal) => return Ok(refused(refusal.outcome.into(), refusal.message)),
    };
    stores.add_step(recipe_id, &added).await?;
    entries.record(step_created(recipe_id, &added));
    Ok(Outcome::Commit(Ok(added)))
}

fn refused(outcome: AddStepOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
