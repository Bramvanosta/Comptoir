use comptoir_journal::{
    Actor, DeletionReading, Entries, Outcome, UndoOutcome, WriteFailure, WriteUnit, nothing_to_undo,
};
use comptoir_kernel::Refusal;

use super::channel_ports::ChannelRepository;
use super::fixed_charge_ports::FixedChargeRepository;
use super::fixed_charges::{FIXED_CHARGE_OBJECT_KIND, restore_fixed_charge};
use super::sale_ports::{ProductsToSell, SaleRepository};
use super::sales::{SALE_OBJECT_KIND, restore_sale};
use crate::domain::fixed_charge::FixedChargeId;
use crate::domain::sale::SaleId;

/// What of Profitability a person deleted and wants back, by its identifier: a fixed charge, or
/// the sale of a product on a channel, which stopping selling it removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeletedProfitabilityObject {
    FixedCharge(FixedChargeId),
    Sale(SaleId),
}

impl DeletedProfitabilityObject {
    /// The kind and the identifier the change journal names it by.
    fn journaled(self) -> (&'static str, String) {
        match self {
            Self::FixedCharge(id) => (FIXED_CHARGE_OBJECT_KIND, id.to_string()),
            Self::Sale(id) => (SALE_OBJECT_KIND, id.to_string()),
        }
    }
}

/// What undoing a deletion of Profitability goes through: the write unit, and the products a
/// sale sells and is packed with, read through its stores.
pub struct UndoProfitabilityDeletionPorts<'a, U, P> {
    pub writes: &'a U,
    pub products: &'a P,
}

/// The deletion a person undoes, and who undoes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoProfitabilityDeletionRequest {
    pub object: DeletedProfitabilityObject,
    pub actor: Actor,
}

type Undoing = Result<(), Refusal<UndoOutcome>>;

/// Undoes the deletion of a fixed charge or of a sale from the change journal (decisions.md, "A
/// deletion written at once, undone from the journal"): what the unit that deleted it removed
/// comes back under its identifiers with the value every field had, a charge with its amounts and
/// a sale with its packaging, and the creation of each is recorded in the change journal with the
/// value of every field, all as one unit. The deletion is read inside the unit: it must be the
/// latest entry of the object, or there is nothing to undo.
pub async fn undo_profitability_deletion<U, P>(
    ports: UndoProfitabilityDeletionPorts<'_, U, P>,
    request: UndoProfitabilityDeletionRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: FixedChargeRepository<Error = U::Error>
        + ChannelRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + DeletionReading<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let UndoProfitabilityDeletionRequest { object, actor } = request;
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let (kind, id) = object.journaled();
        let Some(unit) = stores.unit_of_the_deletion_of(kind, &id).await? else {
            return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
        };
        let Some(before) = unit.deletion_of(kind, &id) else {
            return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
        };
        // The restore is journaled as the undo of the deletion's write (CPT-16.6).
        entries.undoing(unit.write());
        let restored = match object {
            DeletedProfitabilityObject::FixedCharge(_) => {
                restore_fixed_charge(stores, entries, &unit, before).await?
            }
            DeletedProfitabilityObject::Sale(_) => {
                restore_sale(stores, entries, products, &unit, before).await?
            }
        };
        Ok(match restored {
            Ok(()) => Outcome::Commit(Ok(())),
            Err(refusal) => Outcome::Undo(Err(refusal)),
        })
    };
    ports.writes.run(&actor, work).await
}
