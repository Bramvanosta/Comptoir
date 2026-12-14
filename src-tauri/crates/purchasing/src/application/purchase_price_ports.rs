use std::fmt;
use std::future::Future;

use crate::domain::offer::OfferId;
use crate::domain::purchase_price::{PurchasePrice, PurchasePriceId};

/// What keeping a purchase price gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurchasePriceAddition {
    Added,
    /// `date_already_priced`: the offer has a price for that date already.
    DateAlreadyPriced,
}

/// The purchase prices as a use case reads them outside any write unit: those of an offer. It
/// offers no write, so that a write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_purchasing::{PurchasePrice, PurchasePriceReading};
/// async fn adds(prices: &impl PurchasePriceReading, price: &PurchasePrice) {
///     let _ = prices.add_purchase_price(price).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{PurchasePrice, PurchasePriceReading};
/// async fn replaces(prices: &impl PurchasePriceReading, price: &PurchasePrice) {
///     let _ = prices.replace_purchase_price(price).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{PurchasePriceId, PurchasePriceReading};
/// async fn removes(prices: &impl PurchasePriceReading, id: PurchasePriceId) {
///     let _ = prices.remove_purchase_price(id).await;
/// }
/// ```
pub trait PurchasePriceReading {
    type Error;

    /// Every price of the offer, in no order that is promised.
    fn purchase_prices_of_offer(
        &self,
        offer_id: OfferId,
    ) -> impl Future<Output = Result<Vec<PurchasePrice>, Self::Error>>;

    /// The price that has the identifier, as it is now; nothing when no price has it.
    fn find_purchase_price(
        &self,
        id: PurchasePriceId,
    ) -> impl Future<Output = Result<Option<PurchasePrice>, Self::Error>>;
}

/// Every purchase price as a use case reads them outside any write unit, for the supplier report:
/// one read whatever the number of offers and of their prices. A read-only port of its own, as
/// `OfferCounts` is; the stores of the database implement it in CPT-15.8. It offers no write.
pub trait EveryPurchasePrice {
    type Error;

    /// Every price of every offer, those dated after today included, in no order that is promised.
    fn every_purchase_price(&self)
    -> impl Future<Output = Result<Vec<PurchasePrice>, Self::Error>>;
}

/// The purchase prices as a use case writes them, a port of the stores of a write unit, where a
/// write is kept with its entry in the change journal. Every use case that adds, corrects or
/// removes a price first reads the article of its offer for a change, through the one place the
/// offers use, so that the writes of the prices and of the offers of one article follow each
/// other: no method here keeps anything from a change of its own.
pub trait PurchasePriceRepository {
    type Error;

    /// The price as it is now, read to learn its offer, then read again once the article of that
    /// offer is read for a change.
    fn find_purchase_price_for_change(
        &mut self,
        id: PurchasePriceId,
    ) -> impl Future<Output = Result<Option<PurchasePrice>, Self::Error>>;

    /// Every price of the offer, in no order that is promised.
    fn list_purchase_prices_of_offer(
        &mut self,
        offer_id: OfferId,
    ) -> impl Future<Output = Result<Vec<PurchasePrice>, Self::Error>>;

    /// Keeps the price, unless its offer has one for its date already: the stores hold that an
    /// offer has one price per day, and answer it as a value. Its offer is read by the unit before.
    /// An identifier another price has already is a fault, an error of the stores.
    fn add_purchase_price(
        &mut self,
        price: &PurchasePrice,
    ) -> impl Future<Output = Result<PurchasePriceAddition, Self::Error>>;

    /// Keeps the price in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, which a unit that read the price takes for a fault
    /// (`PurchasePriceFault::NotReplaced`, made an error by `purchase_price_fault`).
    fn replace_purchase_price(
        &mut self,
        price: &PurchasePrice,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the price, and says whether it did: `false` when none has the identifier.
    fn remove_purchase_price(
        &mut self,
        id: PurchasePriceId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// The error of these stores that tells a fault of the code met by a write of a price, so that
    /// the unit fails and keeps nothing. Each adapter makes its own error of it: a use case
    /// cannot, being generic over the stores.
    fn purchase_price_fault(&self, fault: PurchasePriceFault) -> Self::Error;
}

/// A fault of the code met by a write of a purchase price, which no person can cause: no refusal,
/// but an error of the stores, so that the unit keeps nothing of what it wrote before. The stores
/// make their error of it (`PurchasePriceRepository::purchase_price_fault`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurchasePriceFault {
    /// The store answered that it replaced nothing, although the price was just read in the unit.
    NotReplaced(PurchasePriceId),
    /// The store answered that it removed nothing, although the price was just read in the unit.
    NotRemoved(PurchasePriceId),
}

impl fmt::Display for PurchasePriceFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotReplaced(id) => {
                write!(
                    f,
                    "the purchase price {id}, read in the same unit, was not replaced"
                )
            }
            Self::NotRemoved(id) => {
                write!(
                    f,
                    "the purchase price {id}, read in the same unit, was not removed"
                )
            }
        }
    }
}

impl std::error::Error for PurchasePriceFault {}
