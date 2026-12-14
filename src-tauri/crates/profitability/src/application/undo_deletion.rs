use comptoir_journal::{
    Actor, ChangeEntry, DeletionReading, Entries, Outcome, UndoOutcome, ValuesBefore, WriteFailure,
    WriteToUndoReading, WriteUnit, nothing_to_undo, unless_it_wrote_nothing,
};
use comptoir_kernel::Refusal;

use super::appliance_ports::ApplianceRepository;
use super::appliances::{self, APPLIANCE_OBJECT_KIND};
use super::channel_ports::ChannelRepository;
use super::channels::{self, CHANNEL_OBJECT_KIND};
use super::fixed_charge_ports::FixedChargeRepository;
use super::fixed_charges::{
    FIXED_CHARGE_AMOUNT_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND, restore_amount, restore_fixed_charge,
};
use super::kwh_price::KWH_PRICE_OBJECT_KIND;
use super::kwh_price_ports::KwhPriceRepository;
use super::packaging::restore_packaging;
use super::sale_ports::{ProductsToSell, SaleRepository};
use super::sales::{SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, restore_sale};
use super::undo_write::{UndoProfitabilityWriteOutcome, undo_with_their_entries};
use super::venue_ports::VenueRepository;
use super::work_setting_ports::WorkSettingRepository;
use super::work_settings::{
    PRODUCTION_HOURS_OBJECT_KIND, TARGET_HOURLY_RATE_OBJECT_KIND, restore_dated,
};
use crate::domain::appliance::ApplianceId;
use crate::domain::channel::ChannelId;
use crate::domain::fixed_charge::{FixedChargeAmountId, FixedChargeId};
use crate::domain::kwh_price::{KwhPrice, KwhPriceId};
use crate::domain::sale::{PackagingId, SaleId};
use crate::domain::work_settings::{
    ProductionHours, ProductionHoursId, TargetHourlyRate, TargetHourlyRateId,
};

/// What of Profitability a person deleted and wants back, by its identifier: a fixed charge, or
/// the sale of a product on a channel, which stopping selling it removed; an amount of a fixed
/// charge, a dated value of the target hourly rate, of the production hours or of the price of the
/// kWh, and a packaging of a product on a channel, each removed alone (CPT-16.8); a channel and
/// an appliance (CPT-16.20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeletedProfitabilityObject {
    FixedCharge(FixedChargeId),
    Sale(SaleId),
    FixedChargeAmount(FixedChargeAmountId),
    TargetHourlyRate(TargetHourlyRateId),
    ProductionHours(ProductionHoursId),
    KwhPrice(KwhPriceId),
    Packaging(PackagingId),
    Channel(ChannelId),
    Appliance(ApplianceId),
}

impl DeletedProfitabilityObject {
    /// Whether an entry of the write that deleted it is about it, or about what goes with it: an
    /// amount of the charge, a packaging of the sale.
    fn holds(self, entry: &ChangeEntry) -> bool {
        let (kind, id) = self.journaled();
        let owned_by = |owner_kind: &str, field: &str| {
            entry.object_kind() == owner_kind
                && ValuesBefore::of_the_entry(entry)
                    .text(field)
                    .is_ok_and(|owner| owner == id)
        };
        (entry.object_kind() == kind && entry.object_id() == id)
            || match self {
                Self::FixedCharge(_) => owned_by(FIXED_CHARGE_AMOUNT_OBJECT_KIND, "chargeId"),
                Self::Sale(_) => owned_by(SALE_PACKAGING_OBJECT_KIND, "saleId"),
                _ => false,
            }
    }

    /// The kind and the identifier the change journal names it by.
    fn journaled(self) -> (&'static str, String) {
        match self {
            Self::FixedCharge(id) => (FIXED_CHARGE_OBJECT_KIND, id.to_string()),
            Self::Sale(id) => (SALE_OBJECT_KIND, id.to_string()),
            Self::FixedChargeAmount(id) => (FIXED_CHARGE_AMOUNT_OBJECT_KIND, id.to_string()),
            Self::TargetHourlyRate(id) => (TARGET_HOURLY_RATE_OBJECT_KIND, id.to_string()),
            Self::ProductionHours(id) => (PRODUCTION_HOURS_OBJECT_KIND, id.to_string()),
            Self::KwhPrice(id) => (KWH_PRICE_OBJECT_KIND, id.to_string()),
            Self::Packaging(id) => (SALE_PACKAGING_OBJECT_KIND, id.to_string()),
            Self::Channel(id) => (CHANNEL_OBJECT_KIND, id.to_string()),
            Self::Appliance(id) => (APPLIANCE_OBJECT_KIND, id.to_string()),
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

pub(super) type Undoing = Result<(), Refusal<UndoOutcome>>;

/// Undoes the deletion of a fixed charge or of a sale from the change journal (decisions.md, "A
/// deletion written at once, undone from the journal"), and the removal of an amount of a charge,
/// of a dated value of a setting or of a packaging (CPT-16.8), and the deletion of a channel or of
/// an appliance (CPT-16.20): what the unit that deleted it
/// removed comes back under its identifiers with the value every field had, a charge with its
/// amounts and a sale with its packaging, and the creation of each is recorded in the change
/// journal with the value of every field, all as one unit. The deletion is read inside the unit:
/// it must be the latest entry of the object, or there is nothing to undo. A dated value or an
/// amount comes back on its own date, refused as `place_taken` when that date has one since; a
/// channel back at its position, a channel or an appliance refused as `name_taken` when another
/// has its name since; a packaging after those its sale has, refused as `place_taken` when its
/// article packs the sale
/// since, and as `gone` when its sale or its article is gone, or the article is no longer
/// packaging. When the write that deleted it did more, a packaging chosen that removed the others,
/// the whole write is undone, as `undo_profitability_write` undoes it.
pub async fn undo_profitability_deletion<U, P>(
    ports: UndoProfitabilityDeletionPorts<'_, U, P>,
    request: UndoProfitabilityDeletionRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: VenueRepository<Error = U::Error>
        + FixedChargeRepository<Error = U::Error>
        + ApplianceRepository<Error = U::Error>
        + ChannelRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + WorkSettingRepository<Error = U::Error>
        + KwhPriceRepository<Error = U::Error>
        + DeletionReading<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let UndoProfitabilityDeletionRequest { object, actor } = request;
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        undo_with_its_entries(stores, entries, products, object).await
    };
    ports.writes.run(&actor, work).await
}

async fn undo_with_its_entries<S, P, E>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    object: DeletedProfitabilityObject,
) -> Result<Outcome<Undoing>, E>
where
    S: VenueRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>
        + WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + DeletionReading<Error = E>
        + WriteToUndoReading<Error = E>,
    P: ProductsToSell<S, Error = E>,
{
    let (kind, id) = object.journaled();
    let Some(unit) = stores.unit_of_the_deletion_of(kind, &id).await? else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    let Some(before) = unit.deletion_of(kind, &id) else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    // A write that did more than delete the object with what it carries, a packaging chosen
    // that removed the others, is undone whole, so that the journal never tells a write undone
    // that is undone in part.
    if !unit.entries().iter().all(|entry| object.holds(entry)) {
        let write = unit.write();
        let done = match undo_with_their_entries(stores, entries, products, write).await? {
            Outcome::Commit(done) => Outcome::Commit(done.map_err(as_an_undo)),
            Outcome::Undo(done) => Outcome::Undo(done.map_err(as_an_undo)),
        };
        return Ok(unless_it_wrote_nothing(entries, done, |refusal| refusal));
    }
    // The restore is journaled as the undo of the deletion's write (CPT-16.6).
    entries.undoing(unit.write());
    let restored = match object {
        DeletedProfitabilityObject::FixedCharge(_) => {
            restore_fixed_charge(stores, entries, &unit, before).await?
        }
        DeletedProfitabilityObject::Sale(_) => {
            restore_sale(stores, entries, products, &unit, before).await?
        }
        DeletedProfitabilityObject::FixedChargeAmount(_) => {
            restore_amount(stores, entries, before).await?
        }
        DeletedProfitabilityObject::TargetHourlyRate(_) => {
            restore_dated::<_, TargetHourlyRate>(stores, entries, before).await?
        }
        DeletedProfitabilityObject::ProductionHours(_) => {
            restore_dated::<_, ProductionHours>(stores, entries, before).await?
        }
        DeletedProfitabilityObject::KwhPrice(_) => {
            restore_dated::<_, KwhPrice>(stores, entries, before).await?
        }
        DeletedProfitabilityObject::Packaging(_) => {
            restore_packaging(stores, entries, products, before).await?
        }
        DeletedProfitabilityObject::Channel(_) => {
            channels::restore_with_its_entry(stores, entries, before).await?
        }
        DeletedProfitabilityObject::Appliance(_) => {
            appliances::restore_with_its_entry(stores, entries, before).await?
        }
    };
    Ok(match restored {
        Ok(()) => Outcome::Commit(Ok(())),
        Err(refusal) => Outcome::Undo(Err(refusal)),
    })
}

/// The refusal of the undo of a whole write as the undo of a deletion says it: a refusal of the
/// undo as it is; a refusal by the rules of a use case, which only meets what is gone since, as
/// `gone`, its message kept.
fn as_an_undo(refusal: Refusal<UndoProfitabilityWriteOutcome>) -> Refusal<UndoOutcome> {
    let outcome = match refusal.outcome {
        UndoProfitabilityWriteOutcome::Undo(outcome) => outcome,
        _ => UndoOutcome::Gone,
    };
    Refusal {
        outcome,
        message: refusal.message,
    }
}
