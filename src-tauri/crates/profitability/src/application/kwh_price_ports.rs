use std::future::Future;

use super::work_setting_ports::DatedValueAddition;
use crate::domain::kwh_price::{KwhPrice, KwhPriceId};
use crate::domain::work_settings::{Dated, History};

/// The price of the kWh of the venue with its history, as a use case reads it outside any write
/// unit. It offers no write, so that a write made without its entry in the change journal does
/// not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Dated, KwhPrice, KwhPriceReading};
/// async fn adds(prices: &impl KwhPriceReading, price: &Dated<KwhPrice>) {
///     let _ = prices.add_kwh_price(price).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{KwhPriceId, KwhPriceReading};
/// async fn removes(prices: &impl KwhPriceReading, id: KwhPriceId) {
///     let _ = prices.remove_kwh_price(id).await;
/// }
/// ```
pub trait KwhPriceReading {
    type Error;

    /// The history of the price of the kWh, empty while none is typed.
    fn kwh_price_history(&self) -> impl Future<Output = Result<History<KwhPrice>, Self::Error>>;
}

/// The price of the kWh as a use case writes it, a port of the stores of a write unit, where a
/// write is kept with its entry in the change journal. Its methods name the price, so that one
/// type of stores implements the ports of every object. Every write reads the history before
/// through it, so that it journals the true value before.
pub trait KwhPriceRepository {
    type Error;

    /// The history of the price of the kWh as it is now, kept from any other change until the
    /// unit ends.
    fn find_kwh_price_history_for_change(
        &mut self,
    ) -> impl Future<Output = Result<History<KwhPrice>, Self::Error>>;

    /// Keeps a dated price, unless the price has a value from its date already: the stores hold
    /// that the price has one value per day, and answer it as a value. An identifier another
    /// value has already is a fault, an error of the stores.
    fn add_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> impl Future<Output = Result<DatedValueAddition, Self::Error>>;

    /// Keeps the dated price in the place of the one that has its identifier, and says whether it
    /// did: `false` when none has it.
    fn replace_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the dated price, and says whether it did: `false` when none has the identifier.
    fn remove_kwh_price(
        &mut self,
        id: KwhPriceId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}
