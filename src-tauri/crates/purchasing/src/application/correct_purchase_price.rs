use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, Refusal};

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::purchase_price_ports::{PurchasePriceFault, PurchasePriceRepository};
use super::purchase_price_writes::{
    JOURNALED_PURCHASE_PRICE, price_for_change, unknown_purchase_price_message,
};
use crate::domain::purchase_price::{
    PurchasePriceCorrection, PurchasePriceCorrectionOutcome, PurchasePriceField, PurchasePriceId,
};

/// Why correcting a purchase price is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CorrectPurchasePriceOutcome {
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
    /// `unknown_purchase_price`: no purchase price has the identifier.
    UnknownPurchasePrice,
}

impl CorrectPurchasePriceOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<PurchasePriceField> {
        match self {
            Self::InvalidAmount => Some(PurchasePriceField::Amount),
            Self::UnknownPurchasePrice => None,
        }
    }
}

impl From<PurchasePriceCorrectionOutcome> for CorrectPurchasePriceOutcome {
    fn from(outcome: PurchasePriceCorrectionOutcome) -> Self {
        match outcome {
            PurchasePriceCorrectionOutcome::InvalidAmount => Self::InvalidAmount,
        }
    }
}

/// What correcting a purchase price goes through: the write unit.
pub struct CorrectPurchasePricePorts<'a, U> {
    pub writes: &'a U,
}

/// The price a person corrects, its new amount, and who corrects it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectPurchasePriceRequest {
    pub id: PurchasePriceId,
    /// The amount of the pack, excluding tax: zero or more.
    pub amount: Amount,
    pub actor: Actor,
}

type Correcting = Result<PurchasePriceCorrection, Refusal<CorrectPurchasePriceOutcome>>;

/// Corrects the amount of a purchase price, and records in the change journal its value before and
/// after, both as one unit. Its date and its offer do not change: a price is moved to another day
/// by removing it and adding another. The unit reads the article of the offer of the price for a
/// change before the price, so that each correction journals the true value before. A correction
/// that gives the amount the price has keeps nothing and records nothing. Gives the price as it is
/// kept now, with the fields whose value differs.
pub async fn correct_purchase_price<U>(
    ports: CorrectPurchasePricePorts<'_, U>,
    request: CorrectPurchasePriceRequest,
) -> Result<Correcting, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let CorrectPurchasePriceRequest { id, amount, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        correct_with_its_entry(stores, entries, id, amount).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the price for a change, corrects it unless it is refused, and
/// records the field that differs.
pub(super) async fn correct_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: PurchasePriceId,
    amount: Amount,
) -> Result<Outcome<Correcting>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let Some(before) = price_for_change(stores, id).await? else {
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: CorrectPurchasePriceOutcome::UnknownPurchasePrice,
            message: unknown_purchase_price_message(id),
        })));
    };
    let correction = match before.corrected_to(amount) {
        Ok(correction) => correction,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            })));
        }
    };
    if !correction.changed_fields.is_empty() {
        let after = &correction.price;
        if !stores.replace_purchase_price(after).await? {
            return Err(stores.purchase_price_fault(PurchasePriceFault::NotReplaced(id)));
        }
        let changed = &correction.changed_fields;
        entries.record(JOURNALED_PURCHASE_PRICE.changed(id.to_string(), changed, &before, after));
    }
    Ok(Outcome::Commit(Ok(correction)))
}
