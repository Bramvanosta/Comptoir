//! The operations of the suppliers: list, read, create, change and delete one, each answering the
//! JSON of the route of the TypeScript server it replaced (removed in CPT-06.20) and its refusals
//! as the typed error, with the code of the route as its kind.

use std::fmt::Display;

use comptoir_journal::WriteFailure;
use comptoir_kernel::shown_count;
use comptoir_purchasing::{
    self as purchasing, ChangeSupplierOutcome, ChangeSupplierPorts, ChangeSupplierRequest,
    CreateSupplierOutcome, CreateSupplierPorts, CreateSupplierRequest, DeleteSupplierOutcome,
    DeleteSupplierPorts, DeleteSupplierRequest, ListSuppliersWithTheirOfferCountsPorts,
    MAXIMUM_NOTE_LENGTH, ReadSupplierOutcome, SupplierWithItsOfferCount, change_supplier,
    create_supplier, delete_supplier, list_suppliers_in_french_order,
    list_suppliers_with_their_offer_counts, read_supplier,
};
use uuid::Uuid;

use super::input::{LONGEST_NAME_READ, bounded, name_refused, typed_bounded};
use super::offers::shown_pack;
use crate::contract::{
    ErrorDto, ListedSupplier, Named, OfferOfSupplier, Quantity, ShownSupplier, ShownSuppliers,
    Supplier, SupplierChange, SupplierCreation, SupplierInUse, SupplierNameAlreadyUsed, Suppliers,
    sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The longest note read: the domain trims a note and writes each line break as one character
/// before it counts, so a note whose line breaks are each written in two is read whole.
const LONGEST_NOTE_READ: usize = 2 * MAXIMUM_NOTE_LENGTH;

/// Every supplier, sorted by its name whatever the case of its letters, each with the number of
/// its offers.
pub async fn list_suppliers_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
) -> Result<Suppliers, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_suppliers_with_their_offer_counts(ListSuppliersWithTheirOfferCountsPorts {
        suppliers: ports.unit,
        offers: ports.unit,
    })
    .await
    .map_err(ErrorDto::database)?;
    Ok(suppliers_of(listed))
}

/// Every supplier, in the order of French the list of the screen shows them in, each with the
/// number of its offers written, and their number written.
pub async fn list_shown_suppliers_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
) -> Result<ShownSuppliers, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let listed = list_suppliers_in_french_order(ListSuppliersWithTheirOfferCountsPorts {
        suppliers: ports.unit,
        offers: ports.unit,
    })
    .await
    .map_err(ErrorDto::database)?;
    let count = counted(listed.len());
    let suppliers = listed.into_iter().map(|listed| {
        let Supplier { id, name, note } = supplier_of(&listed.supplier);
        ShownSupplier {
            id,
            name,
            note,
            offers_shown: shown_count(counted(listed.offer_count).into(), "offre", "offres"),
            has_offers: listed.offer_count > 0,
        }
    });
    Ok(ShownSuppliers {
        suppliers: suppliers.collect(),
        count_shown: shown_count(count.into(), "fournisseur", "fournisseurs"),
    })
}

/// A number of suppliers or of offers as the wire carries it.
fn counted(count: usize) -> u32 {
    u32::try_from(count).expect("suppliers and offers are created one by one: far fewer than 2^32")
}

/// The suppliers with their offer counts as the wire carries them, in their order.
fn suppliers_of(listed: Vec<SupplierWithItsOfferCount>) -> Suppliers {
    let suppliers = listed.into_iter().map(|listed| {
        let Supplier { id, name, note } = supplier_of(&listed.supplier);
        ListedSupplier {
            id,
            name,
            note,
            offer_count: counted(listed.offer_count),
        }
    });
    Suppliers {
        suppliers: suppliers.collect(),
    }
}

/// The supplier that has the identifier.
pub async fn read_supplier_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<Supplier, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let found = read_supplier(ports.unit, id.into())
        .await
        .map_err(ErrorDto::database)?;
    found
        .map(|supplier| supplier_of(&supplier))
        .map_err(|refusal| match refusal.outcome {
            ReadSupplierOutcome::UnknownSupplier => ErrorDto::UnknownSupplier {
                message: sentence_of(&refusal.message),
            },
        })
}

/// Creates a supplier, its creation journaled with the actor of the ports.
pub async fn create_supplier_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    creation: SupplierCreation,
) -> Result<Supplier, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    typed_bounded("name", &creation.name, LONGEST_NAME_READ)?;
    if let Some(note) = &creation.note {
        bounded("note", note, LONGEST_NOTE_READ)?;
    }
    let typed_name = creation.name.clone();
    let request = CreateSupplierRequest {
        name: creation.name,
        note: creation.note,
        actor: ports.actor.clone(),
    };
    let ports = CreateSupplierPorts {
        suppliers: ports.unit,
        writes: ports.unit,
        ids: ports.ids,
    };
    let created = create_supplier(ports, request).await.map_err(failed)?;
    created
        .map(|supplier| supplier_of(&supplier))
        .map_err(|refusal| {
            let message = sentence_of(&refusal.message);
            match refusal.outcome {
                CreateSupplierOutcome::InvalidName => {
                    name_refused("name", &typed_name, &refusal.message)
                }
                CreateSupplierOutcome::InvalidNote => {
                    ErrorDto::invalid_input("note", &refusal.message)
                }
                CreateSupplierOutcome::NameAlreadyUsed { existing } => {
                    name_already_used(message, existing)
                }
            }
        })
}

/// Changes the fields the change gives of the supplier that has the identifier, each change
/// journaled with the actor of the ports.
pub async fn change_supplier_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
    change: SupplierChange,
) -> Result<Supplier, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    if let Some(name) = &change.name {
        typed_bounded("name", name, LONGEST_NAME_READ)?;
    }
    if let Some(Some(note)) = &change.note {
        bounded("note", note, LONGEST_NOTE_READ)?;
    }
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeSupplierRequest {
        id: id.into(),
        change: purchasing::SupplierChange {
            name: change.name,
            note: change.note,
        },
        actor: ports.actor.clone(),
    };
    let ports = ChangeSupplierPorts {
        suppliers: ports.unit,
        writes: ports.unit,
    };
    let changed = change_supplier(ports, request).await.map_err(failed)?;
    changed
        .map(|changing| supplier_of(&changing.supplier))
        .map_err(|refusal| {
            let message = sentence_of(&refusal.message);
            match refusal.outcome {
                ChangeSupplierOutcome::InvalidName => {
                    name_refused("name", &typed_name, &refusal.message)
                }
                ChangeSupplierOutcome::InvalidNote => {
                    ErrorDto::invalid_input("note", &refusal.message)
                }
                ChangeSupplierOutcome::NameAlreadyUsed { existing } => {
                    name_already_used(message, existing)
                }
                ChangeSupplierOutcome::UnknownSupplier => ErrorDto::UnknownSupplier { message },
            }
        })
}

/// Deletes the supplier that has the identifier when it has no offer, its deletion journaled with
/// the actor of the ports.
pub async fn delete_supplier_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    id: Uuid,
) -> Result<(), ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let request = DeleteSupplierRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let ports = DeleteSupplierPorts { writes: ports.unit };
    let deleted = delete_supplier(ports, request).await.map_err(failed)?;
    deleted.map_err(supplier_not_deleted)
}

/// The refusal of the deletion of a supplier as the typed error.
pub(super) fn supplier_not_deleted(
    refusal: comptoir_kernel::Refusal<DeleteSupplierOutcome>,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        DeleteSupplierOutcome::SupplierInUse { offers } => ErrorDto::SupplierInUse {
            message,
            data: SupplierInUse {
                offers: offers.iter().map(offer_of_supplier).collect(),
                offers_shown: offers_shown(offers.len()),
                removal_shown: removal_shown(offers.len()).to_string(),
            },
        },
        DeleteSupplierOutcome::UnknownSupplier => ErrorDto::UnknownSupplier { message },
    }
}

/// The failure of a unit, which the database's message says.
fn failed<E: Display>(failure: WriteFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A number of offers written: `1 offre`, `2 offres`.
fn offers_shown(count: usize) -> String {
    let count = u64::try_from(count).expect("offers are added one by one: far fewer than 2^64");
    shown_count(count, "offre", "offres")
}

/// What to do of the offers of a supplier before it is deleted, agreeing with their number.
fn removal_shown(count: usize) -> &'static str {
    if count == 1 {
        "Supprime-la d'abord depuis la page de son article"
    } else {
        "Supprime-les d'abord depuis la page de leur article"
    }
}

fn name_already_used(message: String, existing: Option<purchasing::Supplier>) -> ErrorDto {
    ErrorDto::SupplierNameAlreadyUsed {
        message,
        data: SupplierNameAlreadyUsed {
            supplier: existing.map(|supplier| Named {
                id: supplier.id().to_string(),
                name: supplier.name().value().to_string(),
            }),
        },
    }
}

fn offer_of_supplier(offer: &purchasing::OfferOfSupplier) -> OfferOfSupplier {
    OfferOfSupplier {
        offer_id: offer.offer_id.to_string(),
        article_id: offer.article_id.to_string(),
        article_name: offer.article_name.clone(),
        pack: offer.pack.said(),
        pack_shown: shown_pack(&offer.pack),
        pack_size: Quantity::of(offer.pack.size()),
        pack_name: offer.pack.name().map(str::to_string),
    }
}

/// A supplier as the routes answered it.
fn supplier_of(supplier: &purchasing::Supplier) -> Supplier {
    Supplier {
        id: supplier.id().to_string(),
        name: supplier.name().value().to_string(),
        note: supplier.note().map(str::to_string),
    }
}

/// The Tauri commands of the suppliers, each its operation on the Purchasing of the application,
/// the actor of each write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, ShownSuppliers, Supplier, SupplierChange, SupplierCreation};
    use crate::purchasing::Purchasing;

    /// Every supplier, in the order of French, each with the number of its offers written.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_suppliers(
        purchasing: State<'_, Purchasing>,
    ) -> Result<ShownSuppliers, ErrorDto> {
        super::list_shown_suppliers_inner(&purchasing.ports().await).await
    }

    /// One supplier.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_supplier(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<Supplier, ErrorDto> {
        super::read_supplier_inner(&purchasing.ports().await, id).await
    }

    /// Creates a supplier.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_supplier(
        purchasing: State<'_, Purchasing>,
        creation: SupplierCreation,
    ) -> Result<Supplier, ErrorDto> {
        super::create_supplier_inner(&purchasing.ports().await, creation).await
    }

    /// Changes the fields given of a supplier.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_supplier(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
        change: SupplierChange,
    ) -> Result<Supplier, ErrorDto> {
        super::change_supplier_inner(&purchasing.ports().await, id, change).await
    }

    /// Deletes a supplier that has no offer.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_supplier(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::delete_supplier_inner(&purchasing.ports().await, id).await
    }
}
