//! The appliance of a step (CPT-11.5): a name written on a step is linked to the appliance of the
//! venue it matches, read through the port of the appliances; every step of a name is linked to an
//! appliance at once; and the reads of the names without an appliance and of the number of recipes
//! that use each appliance, and of every step that uses one (CPT-11.10).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Duration, Name, Refusal, folded_for_a_search, in_french_order};

use super::appliance_ports::Appliances;
use super::recipe_ports::{RecipeReading, RecipeRepository, StepOfARecipe};
use super::recipe_writes::{step_changed, unknown_appliance_message};
use crate::domain::appliance::ApplianceId;
use crate::domain::nesting::NamedRecipe;
use crate::domain::recipe::RecipeId;
use crate::domain::step::{ApplianceOfAStep, Step, StepField, StepId};

/// A step as it is written, its appliance looked up among those of the venue: a name that matches
/// an appliance, without regard to its accents or the case of its letters, becomes that appliance,
/// a name that matches none stays a name without an appliance, and an appliance given by its
/// identifier is the identifier the port does not know (`Err`) unless the port has it.
pub(crate) async fn with_its_appliance_found<S, A: Appliances<S>>(
    stores: &mut S,
    appliances: &A,
    step: Step,
) -> Result<Result<Step, ApplianceId>, A::Error> {
    let Some(used) = step.appliance().map(|used| used.appliance.clone()) else {
        return Ok(Ok(step));
    };
    match used {
        ApplianceOfAStep::Appliance(id) => {
            let found = appliances.find_appliance(stores, id).await?;
            Ok(found.map(|_| step).ok_or(id))
        }
        ApplianceOfAStep::NameWithoutAnAppliance(name) => {
            let found = appliances.find_appliance_named(stores, &name).await?;
            Ok(Ok(found.map_or(step.clone(), |appliance| {
                step.using(appliance.id)
            })))
        }
    }
}

/// Why linking the steps of a name to an appliance is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkStepsOutcome {
    /// `invalid_appliance`, about the name: not one line of 1 to 120 characters.
    InvalidName,
    /// `unknown_appliance`, about the appliance: no appliance of the venue has the identifier.
    UnknownAppliance,
}

/// What linking the steps of a name goes through: the write unit, and the appliances of the venue
/// read inside it.
pub struct LinkStepsPorts<'a, U, A> {
    pub writes: &'a U,
    pub appliances: &'a A,
}

/// The name without an appliance whose steps a person links, the appliance of the venue they use
/// from now on, and who links them, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkStepsRequest {
    pub name: String,
    pub appliance_id: ApplianceId,
    pub actor: Actor,
}

/// The steps linked, or why they are not.
pub type Linking = Result<Vec<StepOfARecipe>, Refusal<LinkStepsOutcome>>;

/// Links every step whose name without an appliance is the name given, without regard to its
/// accents or the case of its letters, whatever its recipe, to the appliance of the venue: each
/// keeps its time and uses the appliance from now on, and the change journal holds one entry per
/// step, its name before and the appliance after, all as one unit. A step of another name, and a
/// step that already uses an appliance, stay as they are. An appliance the port does not know is
/// refused, and nothing is written. It answers the steps linked, in the order of the names of
/// their recipes, then of their positions: none when no step holds the name.
pub async fn link_steps_to_appliance<U, A>(
    ports: LinkStepsPorts<'_, U, A>,
    request: LinkStepsRequest,
) -> Result<Linking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error>,
    A: Appliances<U::Stores, Error = U::Error>,
{
    let LinkStepsRequest {
        name,
        appliance_id,
        actor,
    } = request;
    let name = match Name::parse(&name, "the appliance of a step") {
        Ok(name) => name,
        Err(refusal) => {
            return Ok(Err(Refusal {
                outcome: LinkStepsOutcome::InvalidName,
                message: refusal.message,
            }));
        }
    };
    let appliances = ports.appliances;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(
            match link_steps_in_a_unit(stores, entries, appliances, &name, appliance_id).await? {
                Ok(linked) => Outcome::Commit(Ok(linked)),
                Err(refusal) => Outcome::Undo(Err(refusal)),
            },
        )
    };
    ports.writes.run(&actor, work).await
}

/// Links every step of the name to the appliance as `link_steps_to_appliance` does, one entry per
/// step, through the stores of a unit the caller runs beside writes of its own, such as the
/// appliance of that name created or renamed in the same unit (CPT-11.9). Gives the steps linked,
/// or the appliance the port does not know, which writes nothing: the caller then undoes the unit.
pub async fn link_steps_in_a_unit<S, A>(
    stores: &mut S,
    entries: &mut Entries,
    appliances: &A,
    name: &Name,
    appliance_id: ApplianceId,
) -> Result<Linking, S::Error>
where
    S: RecipeRepository,
    A: Appliances<S, Error = S::Error>,
{
    if appliances
        .find_appliance(stores, appliance_id)
        .await?
        .is_none()
    {
        return Ok(Err(Refusal {
            outcome: LinkStepsOutcome::UnknownAppliance,
            message: unknown_appliance_message(appliance_id),
        }));
    }
    let folded = folded_for_a_search(name.value());
    let mut named: Vec<StepOfARecipe> = stores
        .steps_with_an_appliance_for_change()
        .await?
        .into_iter()
        .filter(|of_a_recipe| {
            of_a_recipe
                .step
                .name_without_an_appliance()
                .is_some_and(|held| folded_for_a_search(held.value()) == folded)
        })
        .collect();
    named.sort_by(in_the_order_of_their_recipes);
    let mut linked = Vec::with_capacity(named.len());
    for StepOfARecipe { recipe, step } in named {
        let after = step.using(appliance_id);
        stores.replace_step(recipe.id, &after).await?;
        entries.record(step_changed(
            recipe.id,
            &step,
            &after,
            &[StepField::Appliance],
        ));
        linked.push(StepOfARecipe {
            recipe,
            step: after,
        });
    }
    Ok(Ok(linked))
}

/// The order of steps of several recipes: by the names of their recipes in French, then by the
/// identifiers of their recipes, then by their positions.
fn in_the_order_of_their_recipes(first: &StepOfARecipe, second: &StepOfARecipe) -> Ordering {
    Ordering::from(in_french_order(&first.recipe.name, &second.recipe.name))
        .then_with(|| uuid::Uuid::from(first.recipe.id).cmp(&uuid::Uuid::from(second.recipe.id)))
        .then_with(|| first.step.position().cmp(&second.step.position()))
}

/// A step that holds a name without an appliance, as the list of those names shows it: its
/// recipe, its identifier, its position among the steps of its recipe and the time of its
/// appliance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepHoldingAName {
    pub recipe: NamedRecipe,
    pub step_id: StepId,
    pub position: i64,
    pub time: Duration,
}

/// A name without an appliance, as the first of its steps writes it, with the steps that hold it,
/// whatever its accents and the case of its letters. Equal to another when its name is, as
/// written, and its steps.
#[derive(Debug, Clone)]
pub struct NameWithoutAnAppliance {
    pub name: Name,
    pub steps: Vec<StepHoldingAName>,
}

impl PartialEq for NameWithoutAnAppliance {
    fn eq(&self, other: &Self) -> bool {
        self.name.value() == other.name.value() && self.steps == other.steps
    }
}

impl Eq for NameWithoutAnAppliance {}

/// The names without an appliance the steps hold, each once whatever its accents and the case of
/// its letters, in the order of the names in French, each with its steps in the order of the
/// names of their recipes, then of their positions: what makes their recipes incomplete, and
/// what a person links to an appliance. None when every step uses an appliance of the venue or
/// none.
pub async fn list_names_without_an_appliance<R: RecipeReading>(
    recipes: &R,
) -> Result<Vec<NameWithoutAnAppliance>, R::Error> {
    Ok(names_without_an_appliance_among(
        recipes.steps_with_an_appliance().await?,
    ))
}

/// The names without an appliance among the steps given, as `list_names_without_an_appliance`
/// answers them.
fn names_without_an_appliance_among(steps: Vec<StepOfARecipe>) -> Vec<NameWithoutAnAppliance> {
    let mut holding: Vec<StepOfARecipe> = steps
        .into_iter()
        .filter(|of_a_recipe| of_a_recipe.step.name_without_an_appliance().is_some())
        .collect();
    holding.sort_by(in_the_order_of_their_recipes);
    let mut names: Vec<(String, NameWithoutAnAppliance)> = Vec::new();
    for StepOfARecipe { recipe, step } in holding {
        let (Some(name), Some(used)) = (step.name_without_an_appliance(), step.appliance()) else {
            continue;
        };
        let held = StepHoldingAName {
            recipe,
            step_id: step.id(),
            position: step.position(),
            time: used.time,
        };
        let folded = folded_for_a_search(name.value());
        match names.iter_mut().find(|(kept, _)| *kept == folded) {
            Some((_, kept)) => kept.steps.push(held),
            None => names.push((
                folded,
                NameWithoutAnAppliance {
                    name: name.clone(),
                    steps: vec![held],
                },
            )),
        }
    }
    let mut names: Vec<NameWithoutAnAppliance> = names.into_iter().map(|(_, name)| name).collect();
    names.sort_by(|first, second| {
        Ordering::from(in_french_order(first.name.value(), second.name.value()))
    });
    names
}

/// The number of recipes that use each appliance of the venue in one of their steps, a recipe
/// counted once however many of its steps use it, by the identifier of the appliance: an
/// appliance no step uses is not among them.
pub async fn count_recipes_using_appliances<R: RecipeReading>(
    recipes: &R,
) -> Result<HashMap<ApplianceId, usize>, R::Error> {
    Ok(recipes_using_appliances_among(
        &recipes.steps_with_an_appliance().await?,
    ))
}

/// The number of recipes that use each appliance among the steps given, as
/// `count_recipes_using_appliances` answers them.
fn recipes_using_appliances_among(steps: &[StepOfARecipe]) -> HashMap<ApplianceId, usize> {
    let mut using: HashMap<ApplianceId, HashSet<RecipeId>> = HashMap::new();
    for StepOfARecipe { recipe, step } in steps {
        if let Some(id) = step
            .appliance()
            .and_then(|used| used.appliance.appliance_id())
        {
            using.entry(id).or_default().insert(recipe.id);
        }
    }
    using
        .into_iter()
        .map(|(id, recipes)| (id, recipes.len()))
        .collect()
}

/// A step that uses an appliance of the venue: its recipe, its position among the steps of its
/// recipe, the appliance by its identifier and its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepUsingAnAppliance {
    pub recipe: NamedRecipe,
    pub position: i64,
    pub appliance_id: ApplianceId,
    pub time: Duration,
}

/// The steps of every recipe that use an appliance, read at once (CPT-11.10): the names without
/// an appliance with their steps, as `list_names_without_an_appliance` answers them; the number of
/// recipes using each appliance of the venue, as `count_recipes_using_appliances` answers it; and
/// the steps that use an appliance of the venue, in the order of the names of their recipes, then
/// of their positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepsWithAnAppliance {
    pub names_without_an_appliance: Vec<NameWithoutAnAppliance>,
    pub recipes_using: HashMap<ApplianceId, usize>,
    pub using_an_appliance: Vec<StepUsingAnAppliance>,
}

/// The steps of every recipe that use an appliance, in one read of the recipes whatever their
/// number.
pub async fn read_steps_with_an_appliance<R: RecipeReading>(
    recipes: &R,
) -> Result<StepsWithAnAppliance, R::Error> {
    let mut steps = recipes.steps_with_an_appliance().await?;
    steps.sort_by(in_the_order_of_their_recipes);
    let recipes_using = recipes_using_appliances_among(&steps);
    let using_an_appliance = steps
        .iter()
        .filter_map(|StepOfARecipe { recipe, step }| {
            let used = step.appliance()?;
            Some(StepUsingAnAppliance {
                recipe: recipe.clone(),
                position: step.position(),
                appliance_id: used.appliance.appliance_id()?,
                time: used.time,
            })
        })
        .collect();
    Ok(StepsWithAnAppliance {
        names_without_an_appliance: names_without_an_appliance_among(steps),
        recipes_using,
        using_an_appliance,
    })
}
