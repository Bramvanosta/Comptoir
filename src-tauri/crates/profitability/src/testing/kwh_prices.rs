//! The builder of a dated price of the kWh and its store in memory, written through the in-memory
//! write unit of the journal.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::Amount;
use uuid::Uuid;

use super::work_settings::{add, day, history_of, remove, replace};
use crate::{
    Dated, DatedValueAddition, History, KwhPrice, KwhPriceId, KwhPriceReading, KwhPriceRepository,
};

/// The identifier of an example dated price of the kWh: `0x…0e00` plus `number`.
pub fn a_kwh_price_id(number: u16) -> KwhPriceId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e00 + u128::from(number)).into()
}

/// An example price of `cents` a kWh from a day written `2026-03-01`, under the identifier
/// `a_kwh_price_id(number)`, or a panic: a builder builds no price the domain refuses.
pub fn kwh_price_from(number: u16, date: &str, cents: i64) -> Dated<KwhPrice> {
    kwh_price_of(number, date, Amount::of_cents(cents))
}

/// An example price of `amount` a kWh, with as many decimals as a bill gives, from a day written
/// `2026-03-01`, under the identifier `a_kwh_price_id(number)`, or a panic.
pub fn kwh_price_of(number: u16, date: &str, amount: Amount) -> Dated<KwhPrice> {
    let price = KwhPrice::of(amount).unwrap_or_else(|refusal| panic!("{}", refusal.message));
    Dated::new(a_kwh_price_id(number), day(date), price)
}

/// The price of the kWh kept in memory, as the units committed it: its dated values in the order
/// they were kept, as a database keeps rows, read as a history.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryKwhPrices {
    pub(super) prices: Vec<Dated<KwhPrice>>,
}

impl InMemoryKwhPrices {
    /// The store holding dated prices, as if units had added them.
    pub fn holding(prices: &[Dated<KwhPrice>]) -> Self {
        Self {
            prices: prices.to_vec(),
        }
    }
}

impl KwhPriceRepository for InMemoryKwhPrices {
    type Error = InMemoryFailure;

    async fn find_kwh_price_history_for_change(
        &mut self,
    ) -> Result<History<KwhPrice>, InMemoryFailure> {
        history_of(&self.prices)
    }

    async fn add_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        add(&mut self.prices, price)
    }

    async fn replace_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> Result<bool, InMemoryFailure> {
        Ok(replace(&mut self.prices, price))
    }

    async fn remove_kwh_price(&mut self, id: KwhPriceId) -> Result<bool, InMemoryFailure> {
        Ok(remove(&mut self.prices, id))
    }
}

/// The price of the kWh as the units committed it, read outside any unit.
impl KwhPriceReading for InMemoryWriteUnit<InMemoryKwhPrices> {
    type Error = InMemoryFailure;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, InMemoryFailure> {
        history_of(&self.stores().prices)
    }
}
