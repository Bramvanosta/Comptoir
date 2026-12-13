//! The undo of a deletion (decisions.md, "A deletion written at once, undone from the journal"):
//! a screen writes a deletion at once and its banner's "Annuler" asks the core to bring back what
//! it removed, from the change journal. One operation per context, each on its own ports; the
//! command reads the kind of what was removed and gives it to the context that keeps it.

use std::fmt::Display;

use comptoir_journal::{DeletionReading, UndoOutcome, WriteFailure, WriteToUndoReading};
use comptoir_kernel::Refusal;
use comptoir_profitability::{
    DeletedProfitabilityObject, ProductsToSell, UndoProfitabilityDeletionPorts,
    UndoProfitabilityDeletionRequest, undo_profitability_deletion,
};
use comptoir_purchasing::{
    DeletedPurchasingObject, UndoPurchasingDeletionPorts, UndoPurchasingDeletionRequest,
    undo_purchasing_deletion,
};
use comptoir_recipes::{
    DeletedRecipesObject, Ingredients, UndoRecipesDeletionPorts, UndoRecipesDeletionRequest,
    undo_recipes_deletion,
};

use crate::contract::{
    DeletedKind, DeletionNotUndone, DeletionToUndo, ErrorDto, UndoReason, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};
use crate::recipes::{RecipesPorts, RecipesUnit};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// A deletion to undo, given to the context that keeps what it removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletionOf {
    Purchasing(DeletedPurchasingObject),
    Recipes(DeletedRecipesObject),
    Profitability(DeletedProfitabilityObject),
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
    }
}

/// Undoes the deletion of an article, a variant, an offer, a purchase price or a supplier, the
/// undo journaled with the actor of the ports.
pub async fn undo_purchasing_deletion_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    object: DeletedPurchasingObject,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    U::Stores: DeletionReading<Error = E>,
    E: Display,
{
    let request = UndoPurchasingDeletionRequest {
        object,
        actor: ports.actor.clone(),
    };
    let undo_ports = UndoPurchasingDeletionPorts { writes: ports.unit };
    answered(undo_purchasing_deletion(undo_ports, request).await)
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
    E: Display,
{
    let request = UndoRecipesDeletionRequest {
        object,
        actor: ports.actor.clone(),
    };
    let undo_ports = UndoRecipesDeletionPorts {
        writes: ports.unit,
        ingredients: ports.ingredients,
    };
    answered(undo_recipes_deletion(undo_ports, request).await)
}

/// Undoes the deletion of a fixed charge or of a sale, the undo journaled with the actor of the
/// ports.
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

/// What an undo answers: nothing once done, or why it was not.
fn answered<E: Display>(
    undone: Result<Result<(), Refusal<UndoOutcome>>, WriteFailure<E>>,
) -> Result<(), ErrorDto> {
    let undone = undone.map_err(ErrorDto::database)?;
    undone.map_err(|refusal| ErrorDto::DeletionNotUndone {
        message: sentence_of(&refusal.message),
        data: DeletionNotUndone {
            reason: match refusal.outcome {
                UndoOutcome::NothingToUndo => UndoReason::NothingToUndo,
                UndoOutcome::NameTaken => UndoReason::NameTaken,
                UndoOutcome::Gone => UndoReason::Gone,
                UndoOutcome::PlaceTaken => UndoReason::PlaceTaken,
                UndoOutcome::Unreadable => UndoReason::Unreadable,
                // The undo of a deletion reads the latest entry of its object, never the rule of
                // a later write, the actor of the write nor its contexts (CPT-16.1): none of these
                // refusals reaches the banner, and the reasons of the undo of a write come with
                // its command (CPT-16.9).
                UndoOutcome::ChangedSince(_)
                | UndoOutcome::NotUndoable
                | UndoOutcome::AcrossContexts => UndoReason::NothingToUndo,
            },
        },
    })
}

/// The Tauri command of the undo of a deletion, on the contexts of the application, the actor of
/// the undo the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use super::{DeletionOf, deletion_of};
    use crate::contract::{DeletionToUndo, ErrorDto};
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
        }
    }
}
