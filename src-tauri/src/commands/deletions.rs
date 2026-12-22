//! The undo of a deletion (decisions.md, "A deletion written at once, undone from the journal"):
//! a screen writes a deletion at once and its banner's "Annuler" asks the core to bring back what
//! it removed, from the change journal. One operation per context, each on its own ports; the
//! command reads the kind of what was removed and gives it to the context that keeps it.

use std::fmt::Display;

use comptoir_forecast::DeletedForecastObject;
use comptoir_journal::{DeletionReading, UndoOutcome, WriteFailure, WriteToUndoReading};
use comptoir_kernel::Refusal;
use comptoir_profitability::{
    DeletedProfitabilityObject, ProductsToSell, UndoProfitabilityDeletionPorts,
    UndoProfitabilityDeletionRequest, undo_profitability_deletion,
};
use comptoir_purchasing::DeletedPurchasingObject;
use comptoir_recipes::{
    Appliances, DeletedRecipesObject, Ingredients, UndoRecipesDeletionPorts,
    UndoRecipesDeletionRequest, undo_recipes_deletion,
};

use comptoir_sqlite::SqliteWriteUnit;

use super::undo::{deletion_reason_said, reason_of_a_write, reason_of_the_undo};
use crate::contract::{
    DeletedKind, DeletionNotUndone, DeletionToUndo, ErrorDto, UndoReason, sentence_of,
};
use crate::purchasing::PurchasingPorts;
use crate::recipes::{RecipesPorts, RecipesUnit};
use crate::undo::undo_purchasing_deletion;
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// A deletion to undo, given to the context that keeps what it removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletionOf {
    Purchasing(DeletedPurchasingObject),
    Recipes(DeletedRecipesObject),
    Profitability(DeletedProfitabilityObject),
    /// A sale, a charge, a person of the staff, an investment, or a loan or an aid of the
    /// forecast.
    Forecast(DeletedForecastObject),
}

/// The context a deletion to undo belongs to, with what it removed.
pub fn deletion_of(deletion: DeletionToUndo) -> DeletionOf {
    let id = deletion.id;
    match deletion.kind {
        DeletedKind::Article => DeletionOf::Purchasing(DeletedPurchasingObject::Article(id.into())),
        DeletedKind::Variant => DeletionOf::Purchasing(DeletedPurchasingObject::Variant(id.into())),
        DeletedKind::Offer => DeletionOf::Purchasing(DeletedPurchasingObject::Offer(id.into())),
        DeletedKind::PurchasePrice => {
            DeletionOf::Purchasing(DeletedPurchasingObject::PurchasePrice(id.into()))
        }
        DeletedKind::Supplier => {
            DeletionOf::Purchasing(DeletedPurchasingObject::Supplier(id.into()))
        }
        DeletedKind::Recipe => DeletionOf::Recipes(DeletedRecipesObject::Recipe(id.into())),
        DeletedKind::Component => DeletionOf::Recipes(DeletedRecipesObject::Component(id.into())),
        DeletedKind::Step => DeletionOf::Recipes(DeletedRecipesObject::Step(id.into())),
        DeletedKind::FixedCharge => {
            DeletionOf::Profitability(DeletedProfitabilityObject::FixedCharge(id.into()))
        }
        DeletedKind::Sale => DeletionOf::Profitability(DeletedProfitabilityObject::Sale(id.into())),
        DeletedKind::FixedChargeAmount => {
            DeletionOf::Profitability(DeletedProfitabilityObject::FixedChargeAmount(id.into()))
        }
        DeletedKind::TargetHourlyRate => {
            DeletionOf::Profitability(DeletedProfitabilityObject::TargetHourlyRate(id.into()))
        }
        DeletedKind::ProductionHours => {
            DeletionOf::Profitability(DeletedProfitabilityObject::ProductionHours(id.into()))
        }
        DeletedKind::KwhPrice => {
            DeletionOf::Profitability(DeletedProfitabilityObject::KwhPrice(id.into()))
        }
        DeletedKind::Packaging => {
            DeletionOf::Profitability(DeletedProfitabilityObject::Packaging(id.into()))
        }
        DeletedKind::Channel => {
            DeletionOf::Profitability(DeletedProfitabilityObject::Channel(id.into()))
        }
        DeletedKind::Appliance => {
            DeletionOf::Profitability(DeletedProfitabilityObject::Appliance(id.into()))
        }
        DeletedKind::ForecastSale => DeletionOf::Forecast(DeletedForecastObject::Sale(id.into())),
        DeletedKind::ForecastCharge => {
            DeletionOf::Forecast(DeletedForecastObject::Charge(id.into()))
        }
        DeletedKind::ForecastStaffMember => {
            DeletionOf::Forecast(DeletedForecastObject::StaffMember(id.into()))
        }
        DeletedKind::ForecastInvestment => {
            DeletionOf::Forecast(DeletedForecastObject::Investment(id.into()))
        }
        DeletedKind::ForecastFinancing => {
            DeletionOf::Forecast(DeletedForecastObject::Financing(id.into()))
        }
        DeletedKind::ForecastScenario => {
            DeletionOf::Forecast(DeletedForecastObject::Scenario(id.into()))
        }
        DeletedKind::ForecastScenarioChange => {
            DeletionOf::Forecast(DeletedForecastObject::ScenarioChange(id.into()))
        }
    }
}

/// Undoes the deletion of an article, a variant, an offer, a purchase price or a supplier, the
/// undo journaled with the actor of the ports: the whole write that deleted it when that write did
/// more than delete it with what it carries, a merge, a variant deleted beside a change of the
/// others (CPT-16.9).
pub async fn undo_purchasing_deletion_inner<A, R, C>(
    ports: &PurchasingPorts<'_, SqliteWriteUnit, A, R, C>,
    object: DeletedPurchasingObject,
) -> Result<(), ErrorDto> {
    let undone = undo_purchasing_deletion(ports.unit, object, ports.actor.clone())
        .await
        .map_err(ErrorDto::database)?;
    undone.map_err(|refusal| not_undone(&refusal.message, reason_of_a_write(&refusal.outcome)))
}

/// Undoes the deletion of a recipe, a component or a step, the undo journaled with the actor of
/// the ports.
pub async fn undo_recipes_deletion_inner<U, I, R, S, A, C, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    object: DeletedRecipesObject,
) -> Result<(), ErrorDto>
where
    U: RecipesUnit<E>,
    U::Stores: DeletionReading<Error = E>,
    I: Ingredients<U::Stores, Error = E>,
    A: Appliances<U::Stores, Error = E>,
    E: Display,
{
    let request = UndoRecipesDeletionRequest {
        object,
        actor: ports.actor.clone(),
    };
    let undo_ports = UndoRecipesDeletionPorts {
        writes: ports.unit,
        ingredients: ports.ingredients,
        appliances: &ports.appliances,
    };
    answered(undo_recipes_deletion(undo_ports, request).await)
}

/// Undoes the deletion of a fixed charge, a sale, a channel or an appliance, or the removal of an
/// amount, a dated value or a packaging, the undo journaled with the actor of the ports.
pub async fn undo_profitability_deletion_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    object: DeletedProfitabilityObject,
) -> Result<(), ErrorDto>
where
    U: VenueSettingsUnit<E>,
    U::Stores: DeletionReading<Error = E> + WriteToUndoReading<Error = E>,
    L: ProductsToSell<U::Stores, Error = E>,
    E: Display,
{
    let request = UndoProfitabilityDeletionRequest {
        object,
        actor: ports.actor.clone(),
    };
    let undo_ports = UndoProfitabilityDeletionPorts {
        writes: ports.unit,
        products: ports.contexts,
    };
    answered(undo_profitability_deletion(undo_ports, request).await)
}

/// What an undo answers: nothing once done, or why it was not, by the reason the undo of a write
/// answers too (CPT-16.9).
fn answered<E: Display>(
    undone: Result<Result<(), Refusal<UndoOutcome>>, WriteFailure<E>>,
) -> Result<(), ErrorDto> {
    let undone = undone.map_err(ErrorDto::database)?;
    undone.map_err(|refusal| not_undone(&refusal.message, reason_of_the_undo(&refusal.outcome)))
}

pub(super) fn not_undone(message: &str, reason: UndoReason) -> ErrorDto {
    ErrorDto::DeletionNotUndone {
        message: sentence_of(message),
        data: DeletionNotUndone {
            reason,
            said: deletion_reason_said(reason).to_string(),
        },
    }
}

/// The Tauri command of the undo of a deletion, on the contexts of the application, the actor of
/// the undo the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use super::{DeletionOf, deletion_of};
    use crate::contract::{DeletionToUndo, ErrorDto};
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// Brings back what a deletion removed, from the change journal.
    #[tauri::command]
    #[specta::specta]
    pub async fn undo_deletion(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        deletion: DeletionToUndo,
    ) -> Result<(), ErrorDto> {
        match deletion_of(deletion) {
            DeletionOf::Purchasing(object) => {
                super::undo_purchasing_deletion_inner(&purchasing.ports().await, object).await
            }
            DeletionOf::Recipes(object) => {
                super::undo_recipes_deletion_inner(&recipes.ports(), object).await
            }
            DeletionOf::Profitability(object) => {
                super::undo_profitability_deletion_inner(&venue.ports().await, object).await
            }
            DeletionOf::Forecast(object) => {
                let ports = forecast.ports().await;
                crate::commands::undo_forecast_deletion_inner(ports.unit, ports.actor, object).await
            }
        }
    }
}
