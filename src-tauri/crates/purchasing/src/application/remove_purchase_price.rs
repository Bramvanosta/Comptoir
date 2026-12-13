use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::purchase_price_ports::PurchasePriceRepository;
use super::purchase_price_writes::{
    price_for_change, remove_price_with_its_entry, unknown_purchase_price_message,
};
use crate::domain::purchase_price::PurchasePriceId;

/// Why removing a purchase price is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemovePurchasePriceOutcome {
    /// `unknown_purchase_price`: no purchase price has the identifier.
    UnknownPurchasePrice,
}

/// What removing a purchase price goes through: the write unit.
pub struct RemovePurchasePricePorts<'a, U> {
    pub writes: &'a U,
}

/// The price a person removes, and who removes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovePurchasePriceRequest {
    pub id: PurchasePriceId,
    pub actor: Actor,
}

type Removal = Result<(), Refusal<RemovePurchasePriceOutcome>>;

/// Removes a purchase price, and records its deletion in the change journal with the value every
/// field had, both as one unit. The unit reads the article of the offer of the price for a change
/// before the price, so that a correction made at the same time comes wholly before or wholly
/// after, and the entry holds the value the price had last.
pub async fn remove_purchase_price<U>(
    ports: RemovePurchasePricePorts<'_, U>,
    request: RemovePurchasePriceRequest,
) -> Result<Removal, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let RemovePurchasePriceRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_with_its_entry(stores, entries, id).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the price for a change, and removes it with its entry.
pub(super) async fn remove_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    id: PurchasePriceId,
) -> Result<Outcome<Removal>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let Some(removed) = price_for_change(stores, id).await? else {
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: RemovePurchasePriceOutcome::UnknownPurchasePrice,
            message: unknown_purchase_price_message(id),
        })));
    };
    remove_price_with_its_entry(stores, entries, &removed).await?;
    Ok(Outcome::Commit(Ok(())))
}
