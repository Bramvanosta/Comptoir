use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Refusal, StationTime};

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::unknown_offer_message;
use super::purchase_price_ports::{PurchasePriceAddition, PurchasePriceRepository};
use super::purchase_price_writes::{
    JOURNALED_PURCHASE_PRICE, date_already_priced_message, fields_of,
    offer_for_change_of_its_prices,
};
use crate::domain::offer::OfferId;
use crate::domain::purchase_price::{
    PurchasePrice, PurchasePriceDefinitionOutcome, PurchasePriceDescription, PurchasePriceField,
};

/// Why adding a purchase price is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddPurchasePriceOutcome {
    /// `invalid_date`: the date is before 2000-01-01, or later than the day after today at the
    /// venue.
    InvalidDate,
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
    /// `date_already_priced`: the offer has a price for that date already, the date it names.
    DateAlreadyPriced { date: CalendarDay },
}

impl AddPurchasePriceOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<PurchasePriceField> {
        match self {
            Self::InvalidDate => Some(PurchasePriceField::Date),
            Self::InvalidAmount => Some(PurchasePriceField::Amount),
            Self::UnknownOffer | Self::DateAlreadyPriced { .. } => None,
        }
    }
}

impl From<PurchasePriceDefinitionOutcome> for AddPurchasePriceOutcome {
    fn from(outcome: PurchasePriceDefinitionOutcome) -> Self {
        match outcome {
            PurchasePriceDefinitionOutcome::InvalidDate => Self::InvalidDate,
            PurchasePriceDefinitionOutcome::InvalidAmount => Self::InvalidAmount,
        }
    }
}

/// What adding a purchase price goes through: the write unit, what gives the identifier of the
/// price, and the time at the station, which today is read from.
pub struct AddPurchasePricePorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// The price a person adds to an offer, and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPurchasePriceRequest {
    pub offer_id: OfferId,
    /// The day the price applies from: the day after today at the venue, at the latest.
    pub date: CalendarDay,
    /// The amount of the pack, excluding tax: zero or more.
    pub amount: Amount,
    pub actor: Actor,
}

type Adding = Result<PurchasePrice, Refusal<AddPurchasePriceOutcome>>;

/// Adds a dated price to an offer, and records its creation in the change journal with the value
/// of every field, both as one unit. The unit reads the article of the offer for a change first,
/// so that a price is never added to an offer that is being deleted. An offer has one price per
/// day: a second one for a date that has one is refused, and the refusal names the date. When two
/// refusals could apply, the date and the amount are judged first, before the unit starts, today
/// at the venue read once, then the offer, then the date among the prices kept. Gives the price
/// added.
pub async fn add_purchase_price<U>(
    ports: AddPurchasePricePorts<'_, U>,
    request: AddPurchasePriceRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let AddPurchasePriceRequest {
        offer_id,
        date,
        amount,
        actor,
    } = request;
    let description = PurchasePriceDescription {
        id: ports.ids.new_id().into(),
        offer_id,
        date,
        amount,
        invoice_id: None,
    };
    let price = match PurchasePrice::entered_on(&ports.station_time.today(), description) {
        Ok(price) => price,
        Err(refusal) => {
            return Ok(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            }));
        }
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_with_its_entry(stores, entries, &price).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the offer for a change, keeps the price unless its date has one,
/// and records its creation.
pub(super) async fn add_with_its_entry<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    price: &PurchasePrice,
) -> Result<Outcome<Adding>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let offer_id = price.offer_id();
    if offer_for_change_of_its_prices(stores, offer_id)
        .await?
        .is_none()
    {
        return Ok(undone(
            AddPurchasePriceOutcome::UnknownOffer,
            unknown_offer_message(offer_id),
        ));
    }
    match stores.add_purchase_price(price).await? {
        PurchasePriceAddition::Added => {}
        PurchasePriceAddition::DateAlreadyPriced => {
            let date = *price.date();
            return Ok(undone(
                AddPurchasePriceOutcome::DateAlreadyPriced { date },
                date_already_priced_message(&date),
            ));
        }
    }
    let id = price.id().to_string();
    entries.record(JOURNALED_PURCHASE_PRICE.created(id, fields_of(price), price));
    Ok(Outcome::Commit(Ok(price.clone())))
}

fn undone(outcome: AddPurchasePriceOutcome, message: String) -> Outcome<Adding> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}
