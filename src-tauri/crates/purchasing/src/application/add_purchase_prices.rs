use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Refusal, StationTime};

use super::article_ports::ArticleRepository;
use super::offer_ports::OfferRepository;
use super::offer_writes::unknown_offer_message;
use super::purchase_price_ports::{PurchasePriceAddition, PurchasePriceRepository};
use super::purchase_price_writes::{
    JOURNALED_PURCHASE_PRICE, PURCHASE_PRICE_FIELDS, date_already_priced_message,
    offer_for_change_of_its_prices,
};
use super::supplier_ports::SupplierRepository;
use super::supplier_writes::unknown_supplier_message;
use crate::domain::offer::OfferId;
use crate::domain::purchase_price::{
    PurchasePrice, PurchasePriceDefinitionOutcome, PurchasePriceDescription,
};
use crate::domain::supplier::SupplierId;

/// Why a price of the list is refused, which refuses the whole list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PriceOfTheListOutcome {
    /// `invalid_amount`: the amount is below zero.
    InvalidAmount,
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
    /// `offer_of_another_supplier`: the offer is bought from another supplier.
    OfferOfAnotherSupplier,
    /// `date_already_priced`: the offer has a price for that day already.
    DateAlreadyPriced,
    /// `offer_given_twice`: the list gives the offer a second price.
    OfferGivenTwice,
}

/// Why adding the prices of a supplier is refused: nothing of the list is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddPurchasePricesOutcome {
    /// `invalid_date`: the day is before 2000-01-01, or later than the day after today at the
    /// venue.
    InvalidDate,
    /// `no_price`: the list holds no price.
    NoPrice,
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
    /// A price of the list is refused: its place in the list, counted from 0, its offer and why.
    PriceRefused {
        place: usize,
        offer_id: OfferId,
        refused: PriceOfTheListOutcome,
    },
}

/// What adding the prices of a supplier goes through: the write unit, what gives the identifier of
/// each price, and the time at the station, which today is read from.
pub struct AddPurchasePricesPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// A price of the list: the offer and the amount of its pack, excluding tax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceOfTheList {
    pub offer_id: OfferId,
    pub amount: Amount,
}

/// The prices of offers of one supplier a person adds from one day, and who adds them, as the
/// change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPurchasePricesRequest {
    pub supplier_id: SupplierId,
    /// The day each price applies from: the day after today at the venue, at the latest.
    pub date: CalendarDay,
    pub prices: Vec<PriceOfTheList>,
    pub actor: Actor,
}

type Adding = Result<Vec<PurchasePrice>, Refusal<AddPurchasePricesOutcome>>;

/// Adds the prices of offers of one supplier from one day, in one unit, each with its creation in
/// the change journal, the first price the lead of the write (CPT-16.16). The list is refused
/// whole when one of its prices is, the refusal naming its place in the list, and nothing is kept:
/// the day first, before the unit, today at the venue read once, then each price in the order of
/// the list, an offer given a second time and its amount, then the supplier, then, in the unit,
/// each offer in the order of the list, an offer none has, an offer of another supplier, and an
/// offer that has a price that day already. Each offer is read for a change with its article, as a price added
/// alone reads it. Gives the prices added, in the order of the list.
pub async fn add_purchase_prices<U>(
    ports: AddPurchasePricesPorts<'_, U>,
    request: AddPurchasePricesRequest,
) -> Result<Adding, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
{
    let AddPurchasePricesRequest {
        supplier_id,
        date,
        prices,
        actor,
    } = request;
    if prices.is_empty() {
        let message = "the list holds no price: give at least one".to_string();
        return Ok(Err(refused(AddPurchasePricesOutcome::NoPrice, message)));
    }
    let today = ports.station_time.today();
    let mut defined: Vec<PurchasePrice> = Vec::with_capacity(prices.len());
    for (place, price) in prices.iter().enumerate() {
        if prices[..place]
            .iter()
            .any(|earlier| earlier.offer_id == price.offer_id)
        {
            let message = format!(
                "the offer {} is given twice in the list: give it one price",
                price.offer_id
            );
            let outcome = PriceOfTheListOutcome::OfferGivenTwice;
            return Ok(Err(at_its_place(place, price.offer_id, outcome, &message)));
        }
        let description = PurchasePriceDescription {
            id: ports.ids.new_id().into(),
            offer_id: price.offer_id,
            date,
            amount: price.amount.clone(),
            invoice_id: None,
        };
        match PurchasePrice::entered_on(&today, description) {
            Ok(price) => defined.push(price),
            Err(refusal) => {
                let outcome = match refusal.outcome {
                    PurchasePriceDefinitionOutcome::InvalidDate => {
                        return Ok(Err(refused(
                            AddPurchasePricesOutcome::InvalidDate,
                            refusal.message,
                        )));
                    }
                    PurchasePriceDefinitionOutcome::InvalidAmount => {
                        PriceOfTheListOutcome::InvalidAmount
                    }
                };
                return Ok(Err(at_its_place(
                    place,
                    price.offer_id,
                    outcome,
                    &refusal.message,
                )));
            }
        }
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        if stores
            .find_supplier_for_change(supplier_id)
            .await?
            .is_none()
        {
            let message = unknown_supplier_message(supplier_id);
            return Ok(Outcome::Undo(Err(refused(
                AddPurchasePricesOutcome::UnknownSupplier,
                message,
            ))));
        }
        for (place, price) in defined.iter().enumerate() {
            let offer_id = price.offer_id();
            let refusal = |outcome, message: String| {
                Outcome::Undo(Err(at_its_place(place, offer_id, outcome, &message)))
            };
            let Some(offer) = offer_for_change_of_its_prices(stores, offer_id).await? else {
                let message = unknown_offer_message(offer_id);
                return Ok(refusal(PriceOfTheListOutcome::UnknownOffer, message));
            };
            if offer.supplier_id() != supplier_id {
                let message = format!("the offer {offer_id} is bought from another supplier");
                return Ok(refusal(
                    PriceOfTheListOutcome::OfferOfAnotherSupplier,
                    message,
                ));
            }
            if stores.add_purchase_price(price).await? == PurchasePriceAddition::DateAlreadyPriced {
                let message = date_already_priced_message(price.date());
                return Ok(refusal(PriceOfTheListOutcome::DateAlreadyPriced, message));
            }
            let created = JOURNALED_PURCHASE_PRICE.created(
                price.id().to_string(),
                &PURCHASE_PRICE_FIELDS,
                price,
            );
            if place == 0 {
                entries.record_lead(created);
            } else {
                entries.record(created);
            }
        }
        Ok(Outcome::Commit(Ok(defined.clone())))
    };
    ports.writes.run(&actor, work).await
}

fn refused(
    outcome: AddPurchasePricesOutcome,
    message: String,
) -> Refusal<AddPurchasePricesOutcome> {
    Refusal { outcome, message }
}

/// The refusal of the price at `place` in the list, counted from 0, its message saying it counted
/// from 1.
fn at_its_place(
    place: usize,
    offer_id: OfferId,
    refused: PriceOfTheListOutcome,
    message: &str,
) -> Refusal<AddPurchasePricesOutcome> {
    Refusal {
        outcome: AddPurchasePricesOutcome::PriceRefused {
            place,
            offer_id,
            refused,
        },
        message: format!("price {} of the list: {message}", place + 1),
    }
}
