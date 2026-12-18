use comptoir_journal::{Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Refusal, Sign, StationTime};

use super::add_offer::{self, AddOfferOutcome, AddOfferRequest};
use super::add_purchase_price::{self, AddPurchasePriceOutcome};
use super::article_ports::ArticleRepository;
use super::offer_ports::{OfferOfArticle, OfferRepository};
use super::purchase_price_ports::PurchasePriceRepository;
use super::supplier_ports::SupplierRepository;
use crate::domain::offer::Offer;
use crate::domain::purchase_price::{PurchasePrice, PurchasePriceDescription};

/// Why adding an offer with its first price is refused: a refusal of the offer, or of its price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddOfferWithItsPriceOutcome {
    Offer(AddOfferOutcome),
    Price(AddPurchasePriceOutcome),
}

/// What adding an offer with its first price goes through: the write unit, what gives the
/// identifiers, and the time at the station, which today is read from.
pub struct AddOfferWithItsPricePorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// The first price of an offer added with it: the day it applies from, the day after today at the
/// venue at the latest, and the amount of the pack, excluding tax, zero or more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstPrice {
    pub date: CalendarDay,
    pub amount: Amount,
}

type Adding = Result<OfferOfArticle, Refusal<AddOfferWithItsPriceOutcome>>;

/// Adds an offer of a supplier to an article with its first price, and records both creations in
/// the change journal, the offer first, which names the write: one unit, so that they are kept
/// together, said as one on Activité and undone as one; or nothing. The offer is judged first,
/// then the price, today at the venue read once, both before the unit starts; then, in the unit,
/// as `add_offer` and `add_purchase_price` judge them. Gives the offer added with the name of its
/// supplier, and its price as its current price unless it waits for tomorrow.
pub async fn add_offer_with_its_price<U>(
    ports: AddOfferWithItsPricePorts<'_, U>,
    request: AddOfferRequest,
    price: FirstPrice,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let (offer, actor) = match add_offer::defined(request, ports.ids) {
        Ok(defined) => defined,
        Err(refusal) => return Ok(Err(of_the_offer(refusal))),
    };
    let today = ports.station_time.today();
    let description = PurchasePriceDescription {
        id: ports.ids.new_id().into(),
        offer_id: offer.id(),
        date: price.date,
        amount: price.amount,
        invoice_id: None,
    };
    let price = match PurchasePrice::entered_on(&today, description) {
        Ok(price) => price,
        Err(refusal) => {
            return Ok(Err(of_the_price(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            })));
        }
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_both(stores, entries, (&offer, &price), &today).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: keeps the offer, then its price, each with its entry; undoes both at the
/// first refusal.
async fn add_both<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    (offer, price): (&Offer, &PurchasePrice),
    today: &CalendarDay,
) -> Result<Outcome<Adding>, E>
where
    S: ArticleRepository<Error = E>
        + SupplierRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let added = match add_offer::add_with_its_entry(stores, entries, offer).await? {
        Outcome::Commit(Ok(added)) => added,
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            return Ok(Outcome::Undo(Err(of_the_offer(refusal))));
        }
        Outcome::Undo(Ok(added)) => return Ok(Outcome::Undo(Ok(added))),
    };
    if let Outcome::Undo(Err(refusal)) | Outcome::Commit(Err(refusal)) =
        add_purchase_price::add_with_its_entry(stores, entries, price).await?
    {
        return Ok(Outcome::Undo(Err(of_the_price(refusal))));
    }
    let is_current = price.date().compare(today) != Sign::Positive;
    Ok(Outcome::Commit(Ok(OfferOfArticle {
        current_price: is_current.then(|| price.clone()),
        ..added
    })))
}

fn of_the_offer(refusal: Refusal<AddOfferOutcome>) -> Refusal<AddOfferWithItsPriceOutcome> {
    Refusal {
        outcome: AddOfferWithItsPriceOutcome::Offer(refusal.outcome),
        message: refusal.message,
    }
}

fn of_the_price(refusal: Refusal<AddPurchasePriceOutcome>) -> Refusal<AddOfferWithItsPriceOutcome> {
    Refusal {
        outcome: AddOfferWithItsPriceOutcome::Price(refusal.outcome),
        message: refusal.message,
    }
}
