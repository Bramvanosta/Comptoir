use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::appliance_ports::Appliances;
use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{step_created, unknown_appliance_message, unknown_recipe_message};
use super::step_appliances::with_its_appliance_found;
use crate::domain::appliance::ApplianceId;
use crate::domain::recipe::{Recipe, RecipeId, StepAddition};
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
    /// `unknown_appliance`, about the appliance: no appliance of the venue has the identifier.
    UnknownAppliance,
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
            Self::UnknownAppliance => Some(StepField::Appliance),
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

/// What adding a step goes through: the write unit, what gives the identifier of the step, and the
/// appliances of the venue read inside the unit.
pub struct AddStepPorts<'a, U, A> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub appliances: &'a A,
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
/// its own. An unknown recipe is refused before what the step is written with. The name of an
/// appliance that matches an appliance of the venue, without regard to its accents or the case of
/// its letters, is that appliance; an appliance given by an identifier the port does not know is
/// refused once the rest of the step is judged.
pub async fn add_step<U, A>(
    ports: AddStepPorts<'_, U, A>,
    request: AddStepRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    A: Appliances<U::Stores, Error = U::Error>,
{
    let id: StepId = ports.ids.new_id().into();
    let AddStepRequest {
        recipe_id,
        content,
        actor,
    } = request;
    let addition = StepAddition { id, content };
    let appliances = ports.appliances;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, appliances, recipe_id, &addition).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the recipe for a change, adds the step last unless it is refused,
/// and records its creation.
async fn add_with_its_entry<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    appliances: &A,
    recipe_id: RecipeId,
    addition: &StepAddition,
) -> Result<Outcome<Adding>, S::Error>
where
    S: RecipeRepository,
    A: Appliances<S, Error = S::Error>,
{
    let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
        let message = unknown_recipe_message(recipe_id);
        return Ok(refused(AddStepOutcome::UnknownRecipe, message));
    };
    match add_step_in_a_unit(stores, entries, appliances, &recipe, addition).await? {
        Ok(added) => Ok(Outcome::Commit(Ok(added))),
        Err(StepNotAdded::Step(refusal)) => Ok(refused(refusal.outcome.into(), refusal.message)),
        Err(StepNotAdded::UnknownAppliance(id)) => Ok(refused(
            AddStepOutcome::UnknownAppliance,
            unknown_appliance_message(id),
        )),
    }
}

/// Why a step is not added to the recipe read for a change: the step is refused, or the appliance
/// it gives by its identifier is one the port does not know.
pub(crate) enum StepNotAdded {
    Step(Refusal<StepOutcome>),
    UnknownAppliance(ApplianceId),
}

/// Adds a step last to the recipe the unit read for a change, its appliance looked up among those
/// of the venue (`with_its_appliance_found`), keeps it and records its creation: the one path of a
/// step typed by hand, by the assistant, and read from the photo of a sheet (CPT-24.6).
pub(crate) async fn add_step_in_a_unit<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    appliances: &A,
    recipe: &Recipe,
    addition: &StepAddition,
) -> Result<Result<Step, StepNotAdded>, S::Error>
where
    S: RecipeRepository,
    A: Appliances<S, Error = S::Error>,
{
    let added = match recipe.add_step(addition) {
        Ok(added) => added,
        Err(refusal) => return Ok(Err(StepNotAdded::Step(refusal))),
    };
    let added = match with_its_appliance_found(stores, appliances, added).await? {
        Ok(added) => added,
        Err(id) => return Ok(Err(StepNotAdded::UnknownAppliance(id))),
    };
    stores.add_step(recipe.id(), &added).await?;
    entries.record(step_created(recipe.id(), &added));
    Ok(Ok(added))
}

fn refused(outcome: AddStepOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
