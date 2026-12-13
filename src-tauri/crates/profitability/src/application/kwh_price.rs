//! The use cases of the price of the kWh of the venue, dated as the settings of the work are: set
//! a price from a day, correct it, remove it, and read the price with its history on a day. They
//! share the body of the use cases of the settings of the work. Each write is journaled as
//! `kwh-price` with its fields `date` and `amount`.

use comptoir_journal::{
    Actor, UndoOutcome, ValuesBefore, WriteFailure, WriteUnit, journaled_ratio,
};
use comptoir_kernel::{Amount, CalendarDay, Refusal};
use serde_json::Value;

use super::kwh_price_ports::{KwhPriceReading, KwhPriceRepository};
use super::work_setting_ports::DatedValueAddition;
use super::work_settings::{
    JournaledSetting, ReadWorkSettingPorts, SettingStores, WorkSettingOnADay, WorkSettingPorts,
    WorkSettingWithIdsPorts, Written, correct, held_or_now, on_a_day, remove, set,
    unreadable_value,
};
use crate::domain::kwh_price::{KwhPrice, KwhPriceId};
use crate::domain::work_settings::{Dated, History, WorkSettingField};

/// The kind of object a dated price of the kWh is in the change journal.
pub const KWH_PRICE_OBJECT_KIND: &str = "kwh-price";

impl JournaledSetting for KwhPrice {
    const OBJECT_KIND: &'static str = KWH_PRICE_OBJECT_KIND;
    const FIELDS: &'static [WorkSettingField] = &[WorkSettingField::Date, WorkSettingField::Amount];

    /// Its amount, a number of euros in the exact wire form of a ratio.
    fn value_of(&self, field: WorkSettingField) -> Value {
        match field {
            WorkSettingField::Amount => journaled_ratio(Some(self.amount().euros())),
            WorkSettingField::Date
            | WorkSettingField::HoursPerWeek
            | WorkSettingField::WeeksPerYear => Value::Null,
        }
    }

    fn read_back(
        before: &ValuesBefore<'_>,
        now: Option<&Self>,
    ) -> Result<Self, Refusal<UndoOutcome>> {
        let now = now.map(|now| now.amount().euros().clone());
        let euros = held_or_now(before, "amount", |b| b.ratio("amount"), now)?;
        Self::of(Amount::of_euros(euros)).map_err(unreadable_value)
    }
}

impl<S: KwhPriceRepository> SettingStores<KwhPrice> for S {
    type Error = S::Error;

    async fn history_for_change(&mut self) -> Result<History<KwhPrice>, S::Error> {
        self.find_kwh_price_history_for_change().await
    }

    async fn add(&mut self, value: &Dated<KwhPrice>) -> Result<DatedValueAddition, S::Error> {
        self.add_kwh_price(value).await
    }

    async fn replace(&mut self, value: &Dated<KwhPrice>) -> Result<bool, S::Error> {
        self.replace_kwh_price(value).await
    }

    async fn remove(&mut self, id: KwhPriceId) -> Result<bool, S::Error> {
        self.remove_kwh_price(id).await
    }
}

/// The price of the kWh a person sets from a day, the days before keeping theirs, and who sets
/// it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetKwhPriceRequest {
    pub date: CalendarDay,
    /// The price of a kWh excluding tax.
    pub amount: Amount,
    pub actor: Actor,
}

/// Sets the price of the kWh from a day, the days before keeping theirs, and records its creation
/// in the change journal with its date and its amount, both as one unit. An amount of zero or
/// below is refused on the amount; a second price from a day that has one on the date, naming it;
/// nothing is written then. Gives the dated price.
pub async fn set_kwh_price<U>(
    ports: WorkSettingWithIdsPorts<'_, U>,
    request: SetKwhPriceRequest,
) -> Result<Written<Dated<KwhPrice>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: KwhPriceRepository<Error = U::Error>,
{
    let SetKwhPriceRequest {
        date,
        amount,
        actor,
    } = request;
    set(ports, date, KwhPrice::of(amount), actor).await
}

/// A dated price of the kWh a person corrects to another amount, its date kept, and who corrects
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectKwhPriceRequest {
    pub id: KwhPriceId,
    pub amount: Amount,
    pub actor: Actor,
}

/// Corrects the amount of a dated price of the kWh, its date kept, and records it before and
/// after in the change journal, both as one unit. The amount it had keeps and records nothing; an
/// amount of zero or below is refused on the amount, and nothing is written. Gives the dated
/// price after.
pub async fn correct_kwh_price<U>(
    ports: WorkSettingPorts<'_, U>,
    request: CorrectKwhPriceRequest,
) -> Result<Written<Dated<KwhPrice>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: KwhPriceRepository<Error = U::Error>,
{
    let CorrectKwhPriceRequest { id, amount, actor } = request;
    correct(ports, id, KwhPrice::of(amount), actor).await
}

/// A dated price of the kWh a person removes from the history, and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveKwhPriceRequest {
    pub id: KwhPriceId,
    pub actor: Actor,
}

/// Removes a dated price of the kWh from the history, the days it held taking the price before it
/// or none, and records its deletion in the change journal with the value each field had, both as
/// one unit.
pub async fn remove_kwh_price<U>(
    ports: WorkSettingPorts<'_, U>,
    request: RemoveKwhPriceRequest,
) -> Result<Written<()>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: KwhPriceRepository<Error = U::Error>,
{
    remove::<U, KwhPrice>(ports, request.id, request.actor).await
}

/// The price of the kWh on the day given, or today at the venue when none is, or the price
/// missing that day, with its history.
pub async fn read_kwh_price<R: KwhPriceReading>(
    ports: ReadWorkSettingPorts<'_, R>,
    day: Option<CalendarDay>,
) -> Result<WorkSettingOnADay<KwhPrice>, R::Error> {
    let history = ports.settings.kwh_price_history().await?;
    Ok(on_a_day(history, day, ports.station_time))
}
