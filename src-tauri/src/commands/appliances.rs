//! The operations of the appliances of the venue: list them in the order of their names; create an
//! appliance, rename it, and change its power, its utilisation or its icon. Each write answers the appliance
//! as it is after it. An appliance created or renamed links the steps of its name in its unit
//! (CPT-11.9). An appliance no step uses is deleted, refused while steps use it, naming their
//! recipes (CPT-16.20).

use std::fmt::Display;

use comptoir_journal::{Entries, Outcome, WriteFailure};
use comptoir_kernel::{Ratio, Refusal, Sign, shown_quantity_value};
use comptoir_profitability::{
    APPLIANCE_NAME_ALREADY_USED_MESSAGE, Appliance, ApplianceAddition, ApplianceDescription,
    ApplianceFieldsGiven, ApplianceOutcome, AppliancePorts, ChangeApplianceRequest,
    DeleteApplianceOutcome, DeleteAppliancePorts, DeleteApplianceRequest, RecipesUsingAnAppliance,
    change_appliance, create_appliance_in_a_unit, delete_appliance, read_appliances,
    rename_appliance_in_a_unit,
};
use uuid::Uuid;

use super::input::{name_refused, typed_number_in};
use crate::contract::{
    ApplianceChange, ApplianceCreation, ApplianceRenaming, ErrorDto, Named,
    RecipesUsingTheAppliance, RefusedField, ShownAppliance, TypedRefusal, sentence_of,
};
use crate::venue::{StepsNamingAnAppliance, VenueSettingsPorts, VenueSettingsUnit};

/// The unit of a rated power, after its number and a space that never breaks.
pub(super) const KILOWATTS: &str = "kW";

/// The sign of a utilisation, after its number and a space that never breaks.
pub(super) const PERCENT: &str = "%";

/// A number of an appliance as its field holds it (`3,5`) and as a screen writes it with its unit
/// (`3,5 kW`).
pub(super) fn shown_with(value: &Ratio, unit: &str) -> (String, String) {
    let number = shown_quantity_value(value);
    (format!("{number}\u{A0}{unit}"), number)
}

pub(super) fn shown_appliance(appliance: &Appliance) -> ShownAppliance {
    let (power, power_value) = shown_with(appliance.power(), KILOWATTS);
    let (utilisation, utilisation_value) = shown_with(appliance.utilisation(), PERCENT);
    ShownAppliance {
        id: appliance.id().to_string(),
        name: appliance.name().value().to_string(),
        power,
        power_value,
        utilisation,
        utilisation_value,
        icon: appliance.icon().as_str().to_string(),
    }
}

/// Every appliance of the venue, in the order of their names in French.
pub async fn list_appliances_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<Vec<ShownAppliance>, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let appliances = read_appliances(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    Ok(appliances.iter().map(shown_appliance).collect())
}

/// Creates an appliance, 100 % of utilisation when none is typed, and links to it every step whose
/// name without an appliance is its name, whatever its accents and case, in one unit: the
/// appliance and each step journaled with the actor of the ports, or nothing kept.
pub async fn create_appliance_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    creation: ApplianceCreation,
) -> Result<ShownAppliance, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: StepsNamingAnAppliance<U::Stores, Error = E>,
    E: Display,
{
    let power = typed_number_in("power", &creation.power, KILOWATTS)?;
    let utilisation = if creation.utilisation.trim().is_empty() {
        None
    } else {
        Some(typed_number_in(
            "utilisation",
            &creation.utilisation,
            PERCENT,
        )?)
    };
    let description = ApplianceDescription {
        id: ports.ids.new_id().into(),
        name: creation.name.clone(),
        power,
        utilisation: utilisation.clone(),
        icon: None,
    };
    let appliance = Appliance::define(description)
        .map_err(|refusal| refused(&refusal, &creation.name, utilisation.as_ref()))?;
    let steps = ports.contexts;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        if create_appliance_in_a_unit(stores, entries, &appliance).await?
            == ApplianceAddition::NameAlreadyUsed
        {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: ApplianceOutcome::NameAlreadyUsed,
                message: APPLIANCE_NAME_ALREADY_USED_MESSAGE.to_string(),
            })));
        }
        steps
            .link_steps_named_as(stores, entries, &appliance)
            .await?;
        Ok(Outcome::Commit(Ok(appliance.clone())))
    };
    let created = ports.unit.run(ports.actor, work).await;
    written(created, &creation.name, utilisation.as_ref())
}

/// Renames an appliance and links to it every step whose name without an appliance is its new
/// name, whatever its accents and case, in one unit: the name before and after and each step
/// journaled with the actor of the ports, or nothing kept.
pub async fn rename_appliance_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    renaming: ApplianceRenaming,
) -> Result<ShownAppliance, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: StepsNamingAnAppliance<U::Stores, Error = E>,
    E: Display,
{
    let steps = ports.contexts;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let renamed =
            match rename_appliance_in_a_unit(stores, entries, id.into(), &renaming.name).await? {
                Ok(renamed) => renamed,
                Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
            };
        steps.link_steps_named_as(stores, entries, &renamed).await?;
        Ok(Outcome::Commit(Ok(renamed)))
    };
    let renamed = ports.unit.run(ports.actor, work).await;
    written(renamed, &renaming.name, None)
}

/// Changes the power, the utilisation or the icon of an appliance, each field not given keeping its
/// value, journaled with the actor of the ports.
pub async fn change_appliance_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
    change: ApplianceChange,
) -> Result<ShownAppliance, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let power = change
        .power
        .as_deref()
        .map(|power| typed_number_in("power", power, KILOWATTS))
        .transpose()?;
    let utilisation = change
        .utilisation
        .as_deref()
        .map(|utilisation| typed_number_in("utilisation", utilisation, PERCENT))
        .transpose()?;
    let request = ChangeApplianceRequest {
        id: id.into(),
        given: ApplianceFieldsGiven {
            power,
            utilisation: utilisation.clone(),
            icon: change.icon,
        },
        actor: ports.actor.clone(),
    };
    let changed = change_appliance(AppliancePorts { writes: ports.unit }, request).await;
    written(changed, "", utilisation.as_ref())
}

/// Deletes an appliance no step uses, journaled with the actor of the ports; one steps use is
/// refused as `appliance_in_use`, naming their recipes, and one none has as unknown on `id`.
pub async fn delete_appliance_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: VenueSettingsUnit<E>,
    L: RecipesUsingAnAppliance<U::Stores, Error = E>,
    E: Display,
{
    let request = DeleteApplianceRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let deletion_ports = DeleteAppliancePorts {
        writes: ports.unit,
        recipes: ports.contexts,
    };
    let deleted = delete_appliance(deletion_ports, request)
        .await
        .map_err(ErrorDto::database)?;
    deleted.map_err(appliance_not_deleted)
}

/// The refusal of the deletion of an appliance as the typed error.
pub(super) fn appliance_not_deleted(refusal: Refusal<DeleteApplianceOutcome>) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        DeleteApplianceOutcome::ApplianceInUse { recipes } => ErrorDto::ApplianceInUse {
            message,
            data: RecipesUsingTheAppliance::of(
                recipes
                    .into_iter()
                    .map(|recipe| Named {
                        id: recipe.id.to_string(),
                        name: recipe.name,
                    })
                    .collect(),
            ),
        },
        DeleteApplianceOutcome::UnknownAppliance => ErrorDto::UnknownAppliance {
            message,
            data: RefusedField {
                field: "id".to_string(),
            },
        },
    }
}

/// The appliance a write gives, or its refusal as the typed error, the name and the utilisation
/// typed telling why they are refused.
fn written<E: Display>(
    done: Result<Result<Appliance, Refusal<ApplianceOutcome>>, WriteFailure<E>>,
    typed_name: &str,
    utilisation: Option<&Ratio>,
) -> Result<ShownAppliance, ErrorDto> {
    let done = done.map_err(ErrorDto::database)?;
    done.map(|appliance| shown_appliance(&appliance))
        .map_err(|refusal| refused(&refusal, typed_name, utilisation))
}

/// A refusal of an appliance as the typed error, on its field: a utilisation not above zero, or
/// above 100 %, told apart by the utilisation typed, the domain saying one message for both.
pub(super) fn refused(
    refusal: &Refusal<ApplianceOutcome>,
    typed_name: &str,
    utilisation: Option<&Ratio>,
) -> ErrorDto {
    let message = &refusal.message;
    match refusal.outcome {
        ApplianceOutcome::InvalidName => name_refused("name", typed_name, message),
        ApplianceOutcome::NameAlreadyUsed => ErrorDto::ApplianceNameAlreadyUsed {
            message: sentence_of(message),
            data: RefusedField {
                field: "name".to_string(),
            },
        },
        ApplianceOutcome::InvalidPower => {
            ErrorDto::refused_as_typed("power", TypedRefusal::NotAboveZero, message)
        }
        ApplianceOutcome::InvalidUtilisation => {
            let reason = if utilisation.is_some_and(|typed| typed.sign() != Sign::Positive) {
                TypedRefusal::NotAboveZero
            } else {
                TypedRefusal::OutOfRange
            };
            ErrorDto::refused_as_typed("utilisation", reason, message)
        }
        ApplianceOutcome::InvalidIcon => ErrorDto::invalid_input("icon", message),
        ApplianceOutcome::UnknownAppliance => ErrorDto::UnknownAppliance {
            message: sentence_of(message),
            data: RefusedField {
                field: "id".to_string(),
            },
        },
    }
}

/// The Tauri commands of the appliances, each its operation on the venue settings of the
/// application, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ApplianceChange, ApplianceCreation, ApplianceRenaming, ErrorDto, ShownAppliance,
    };
    use crate::venue::VenueSettings;

    /// Every appliance of the venue, in the order of their names.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_appliances(
        venue: State<'_, VenueSettings>,
    ) -> Result<Vec<ShownAppliance>, ErrorDto> {
        super::list_appliances_inner(&venue.ports().await).await
    }

    /// Creates an appliance.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_appliance(
        venue: State<'_, VenueSettings>,
        creation: ApplianceCreation,
    ) -> Result<ShownAppliance, ErrorDto> {
        super::create_appliance_inner(&venue.ports().await, creation).await
    }

    /// Renames an appliance.
    #[tauri::command]
    #[specta::specta]
    pub async fn rename_appliance(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        renaming: ApplianceRenaming,
    ) -> Result<ShownAppliance, ErrorDto> {
        super::rename_appliance_inner(&venue.ports().await, id, renaming).await
    }

    /// Changes the power, the utilisation or the icon of an appliance.

    #[tauri::command]
    #[specta::specta]
    pub async fn change_appliance(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        change: ApplianceChange,
    ) -> Result<ShownAppliance, ErrorDto> {
        super::change_appliance_inner(&venue.ports().await, id, change).await
    }

    /// Deletes an appliance no step uses.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_appliance(
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::delete_appliance_inner(&venue.ports().await, id).await
    }
}
