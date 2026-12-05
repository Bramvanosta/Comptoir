//! The operations of the appliances of the venue: list them in the order of their names; create an
//! appliance, rename it, and change its power or its utilisation. Each write answers the appliance
//! as it is after it. No appliance is deleted in M2 (Q-1105).

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::{Ratio, Refusal, Sign, shown_quantity_value};
use comptoir_profitability::{
    Appliance, ApplianceOutcome, AppliancePorts, ApplianceWithIdsPorts, ChangeApplianceRequest,
    CreateApplianceRequest, RenameApplianceRequest, change_appliance, create_appliance,
    read_appliances, rename_appliance,
};
use uuid::Uuid;

use super::input::{name_refused, typed_number_in};
use crate::contract::{
    ApplianceChange, ApplianceCreation, ApplianceRenaming, ErrorDto, RefusedField, ShownAppliance,
    TypedRefusal, sentence_of,
};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The unit of a rated power, after its number and a space that never breaks.
const KILOWATTS: &str = "kW";

/// The sign of a utilisation, after its number and a space that never breaks.
const PERCENT: &str = "%";

/// A number of an appliance as its field holds it (`3,5`) and as a screen writes it with its unit
/// (`3,5 kW`).
fn shown_with(value: &Ratio, unit: &str) -> (String, String) {
    let number = shown_quantity_value(value);
    (format!("{number}\u{A0}{unit}"), number)
}

fn shown_appliance(appliance: &Appliance) -> ShownAppliance {
    let (power, power_value) = shown_with(appliance.power(), KILOWATTS);
    let (utilisation, utilisation_value) = shown_with(appliance.utilisation(), PERCENT);
    ShownAppliance {
        id: appliance.id().to_string(),
        name: appliance.name().value().to_string(),
        power,
        power_value,
        utilisation,
        utilisation_value,
    }
}

/// Every appliance of the venue, in the order of their names in French.
pub async fn list_appliances_inner<U, E>(
    ports: &VenueSettingsPorts<'_, U>,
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

/// Creates an appliance, 100 % of utilisation when none is typed, its creation journaled with the
/// actor of the ports.
pub async fn create_appliance_inner<U, E>(
    ports: &VenueSettingsPorts<'_, U>,
    creation: ApplianceCreation,
) -> Result<ShownAppliance, ErrorDto>
where
    U: VenueSettingsUnit<E>,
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
    let request = CreateApplianceRequest {
        name: creation.name.clone(),
        power,
        utilisation: utilisation.clone(),
        actor: ports.actor.clone(),
    };
    let ids = ApplianceWithIdsPorts {
        writes: ports.unit,
        ids: ports.ids,
    };
    let created = create_appliance(ids, request).await;
    written(created, &creation.name, utilisation.as_ref())
}

/// Renames an appliance, journaled with the actor of the ports.
pub async fn rename_appliance_inner<U, E>(
    ports: &VenueSettingsPorts<'_, U>,
    id: Uuid,
    renaming: ApplianceRenaming,
) -> Result<ShownAppliance, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let request = RenameApplianceRequest {
        id: id.into(),
        name: renaming.name.clone(),
        actor: ports.actor.clone(),
    };
    let renamed = rename_appliance(AppliancePorts { writes: ports.unit }, request).await;
    written(renamed, &renaming.name, None)
}

/// Changes the power or the utilisation of an appliance, the field not given keeping its value,
/// journaled with the actor of the ports.
pub async fn change_appliance_inner<U, E>(
    ports: &VenueSettingsPorts<'_, U>,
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
        power,
        utilisation: utilisation.clone(),
        actor: ports.actor.clone(),
    };
    let changed = change_appliance(AppliancePorts { writes: ports.unit }, request).await;
    written(changed, "", utilisation.as_ref())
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
fn refused(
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
        ApplianceOutcome::UnknownAppliance => ErrorDto::UnknownAppliance {
            message: sentence_of(message),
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

    /// Changes the power or the utilisation of an appliance.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_appliance(
        venue: State<'_, VenueSettings>,
        id: Uuid,
        change: ApplianceChange,
    ) -> Result<ShownAppliance, ErrorDto> {
        super::change_appliance_inner(&venue.ports().await, id, change).await
    }
}
