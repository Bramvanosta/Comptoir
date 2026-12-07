//! The operation that links a name without an appliance to an appliance of the venue (CPT-11.9):
//! every step whose name it is, whatever its accents and case, uses the appliance from then on,
//! each step journaled with the actor of the ports, all in one unit. "Relier à un appareil" of the
//! screen Appareils (CPT-11.6) sends it; "Créer cet appareil" creates the appliance, which links
//! the steps of its name itself (`create_appliance_inner`).

use std::fmt::Display;

use comptoir_kernel::{MAXIMUM_NAME_LENGTH, shown_number};
use comptoir_recipes::{
    ApplianceReading, Appliances, LinkStepsOutcome, LinkStepsPorts, LinkStepsRequest,
    StepOfARecipe, link_steps_to_appliance,
};

use super::input::{line_refused, typed_bounded};
use super::recipes::failed;
use super::steps::{LONGEST_APPLIANCE_READ, unknown_appliance};
use crate::contract::{ErrorDto, LinkedStep, NameLinking, StepsLinked};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// A step linked, as the answer names it.
fn linked_step(linked: &StepOfARecipe) -> LinkedStep {
    let position = u64::try_from(linked.step.position()).expect("a position is from 1");
    LinkedStep {
        recipe_id: linked.recipe.id.to_string(),
        recipe: linked.recipe.name.clone(),
        id: linked.step.id().to_string(),
        number: shown_number(position),
    }
}

/// Links every step whose name without an appliance is the name given to the appliance, and
/// answers the appliance by its name with the steps linked. A name that is no name is refused on
/// `name` with why, an appliance none has on `applianceId`, and nothing is written.
pub async fn link_name_to_appliance_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    linking: NameLinking,
) -> Result<StepsLinked, ErrorDto>
where
    U: RecipesUnit<E>,
    A: Appliances<U::Stores, Error = E> + ApplianceReading<Error = E>,
    E: Display,
{
    typed_bounded("name", &linking.name, LONGEST_APPLIANCE_READ)?;
    let appliance_id = linking.appliance_id.into();
    let request = LinkStepsRequest {
        name: linking.name.clone(),
        appliance_id,
        actor: ports.actor.clone(),
    };
    let link_ports = LinkStepsPorts {
        writes: ports.unit,
        appliances: &ports.appliances,
    };
    let linked = link_steps_to_appliance(link_ports, request)
        .await
        .map_err(failed)?;
    let steps = linked.map_err(|refusal| match refusal.outcome {
        LinkStepsOutcome::InvalidName => {
            line_refused("name", &linking.name, MAXIMUM_NAME_LENGTH, &refusal.message)
        }
        LinkStepsOutcome::UnknownAppliance => unknown_appliance(&refusal.message),
    })?;
    let appliances = ports
        .appliances
        .appliances_of_steps(&[appliance_id])
        .await
        .map_err(ErrorDto::database)?;
    let appliance = appliances
        .first()
        .map(|appliance| appliance.name.value().to_string())
        .unwrap_or_default();
    Ok(StepsLinked {
        appliance,
        steps: steps.iter().map(linked_step).collect(),
    })
}

/// The Tauri command of the link, its operation on the Recipes of the application, the actor of
/// each write the one Recipes is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use crate::contract::{ErrorDto, NameLinking, StepsLinked};
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// Links every step of a name without an appliance to an appliance of the venue, and answers
    /// the steps linked.
    #[tauri::command]
    #[specta::specta]
    pub async fn link_name_to_appliance(
        recipes: State<'_, RecipesOfTheStation>,
        linking: NameLinking,
    ) -> Result<StepsLinked, ErrorDto> {
        super::link_name_to_appliance_inner(&recipes.ports(), linking).await
    }
}
