use comptoir_kernel::{CalendarDay, Refusal, StationTime};

use super::offer_ports::OfferReading;
use super::offer_writes::unknown_offer_message;
use super::purchase_price_ports::PurchasePriceReading;
use crate::domain::offer::OfferId;
use crate::domain::purchase_price::{PurchasePrice, current_price_among, from_the_latest};

/// Why listing the prices of an offer is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListPurchasePricesOutcome {
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
}

/// What the list of the prices of an offer reads, outside any unit: the offers, the prices, and
/// the time at the station, which today is read from.
pub struct ListPurchasePricesOfOfferPorts<'a, O, P> {
    pub offers: &'a O,
    pub prices: &'a P,
    pub station_time: &'a dyn StationTime,
}

/// The prices of an offer, and which one is its current price today at the venue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasePricesOfOffer {
    /// Every price of the offer, from the latest to the earliest, a price that waits included.
    pub prices: Vec<PurchasePrice>,
    /// The price with the latest date up to today at the venue; none without a price, or with
    /// prices dated after today alone.
    pub current_price: Option<PurchasePrice>,
    /// Today at the venue, which the current price is read for: a screen dates a new price with
    /// it, and draws the current price up to it.
    pub today: CalendarDay,
}

/// The prices of an offer from the latest to the earliest, and which one is its current price.
pub async fn list_purchase_prices_of_offer<O, P>(
    ports: ListPurchasePricesOfOfferPorts<'_, O, P>,
    offer_id: OfferId,
) -> Result<Result<PurchasePricesOfOffer, Refusal<ListPurchasePricesOutcome>>, O::Error>
where
    O: OfferReading,
    P: PurchasePriceReading<Error = O::Error>,
{
    if ports.offers.find_offer(offer_id).await?.is_none() {
        return Ok(Err(Refusal {
            outcome: ListPurchasePricesOutcome::UnknownOffer,
            message: unknown_offer_message(offer_id),
        }));
    }
    let prices = ports.prices.purchase_prices_of_offer(offer_id).await?;
    let today = ports.station_time.today();
    Ok(Ok(PurchasePricesOfOffer {
        current_price: current_price_among(&prices, &today).cloned(),
        prices: from_the_latest(&prices).into_iter().cloned().collect(),
        today,
    }))
}
