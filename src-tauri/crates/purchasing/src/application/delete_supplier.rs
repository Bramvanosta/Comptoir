use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Refusal, said_in_use};

use super::supplier_ports::{OfferOfSupplier, SupplierRepository, SupplierUses};
use super::supplier_writes::{JOURNALED_SUPPLIER, unknown_supplier_message};
use crate::domain::supplier::{Supplier, SupplierField, SupplierId};

/// Why deleting a supplier is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteSupplierOutcome {
    /// `supplier_in_use`: the supplier has these offers.
    SupplierInUse { offers: Vec<OfferOfSupplier> },
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
}

/// What deleting a supplier goes through: the write unit, whose stores tell the offers of a
/// supplier.
pub struct DeleteSupplierPorts<'a, U> {
    pub writes: &'a U,
}

/// The supplier a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteSupplierRequest {
    pub id: SupplierId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteSupplierOutcome>>;

/// Deletes a supplier that has no offer, and records its deletion in the change journal with the
/// value every field had, both as one unit. Its offers are asked through the stores of the unit,
/// the supplier kept from any other change until it ends; a supplier that has offers is refused,
/// and the refusal names them.
pub async fn delete_supplier<U>(
    ports: DeleteSupplierPorts<'_, U>,
    request: DeleteSupplierRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SupplierRepository<Error = U::Error> + SupplierUses<Error = U::Error>,
{
    let DeleteSupplierRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        delete_with_its_entry(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the supplier for a change, deletes it unless it has offers, and
/// records the value every field had.
pub(super) async fn delete_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: SupplierId,
) -> Result<Outcome<Deletion>, E>
where
    S: SupplierRepository<Error = E> + SupplierUses<Error = E>,
{
    let Some(before) = stores.find_supplier_for_change(id).await? else {
        return Ok(Outcome::Undo(Err(unknown_supplier(id))));
    };
    let offers = stores.offers_of_supplier(id).await?;
    if !offers.is_empty() {
        return Ok(Outcome::Undo(Err(supplier_in_use(&before, offers))));
    }
    if !stores.remove_supplier(id).await? {
        return Ok(Outcome::Undo(Err(unknown_supplier(id))));
    }
    let fields = &SupplierField::ALL;
    entries.record(JOURNALED_SUPPLIER.deleted(id.to_string(), fields, &before));
    Ok(Outcome::Commit(Ok(())))
}

fn unknown_supplier(id: SupplierId) -> Refusal<DeleteSupplierOutcome> {
    Refusal {
        outcome: DeleteSupplierOutcome::UnknownSupplier,
        message: unknown_supplier_message(id),
    }
}

fn supplier_in_use(
    supplier: &Supplier,
    offers: Vec<OfferOfSupplier>,
) -> Refusal<DeleteSupplierOutcome> {
    let said: Vec<String> = offers.iter().map(OfferOfSupplier::said).collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let object = format!("the supplier \"{}\"", supplier.name().value());
    Refusal {
        message: said_in_use(&object, &said),
        outcome: DeleteSupplierOutcome::SupplierInUse { offers },
    }
}
