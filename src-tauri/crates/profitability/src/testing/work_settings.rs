//! The builders of the dated settings of the work and their store in memory, written through the
//! in-memory write unit of the journal.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use uuid::Uuid;

use crate::{
    Dated, DatedValueAddition, History, ProductionHours, ProductionHoursId, TargetHourlyRate,
    TargetHourlyRateId, WorkSettingReading, WorkSettingRepository, WorkSettingValue,
};

/// The identifier of an example dated rate: `0x…0d00` plus `number`.
pub fn a_target_hourly_rate_id(number: u16) -> TargetHourlyRateId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d00 + u128::from(number)).into()
}

/// The identifier of example dated production hours: `0x…0b00` plus `number`.
pub fn a_production_hours_id(number: u16) -> ProductionHoursId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b00 + u128::from(number)).into()
}

pub(super) fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// An example rate of `cents` an hour from a day written `2026-09-01`, under the identifier
/// `a_target_hourly_rate_id(number)`, or a panic: a builder builds no rate the domain refuses.
pub fn target_hourly_rate_from(number: u16, date: &str, cents: i64) -> Dated<TargetHourlyRate> {
    let rate = TargetHourlyRate::of(Amount::of_cents(cents))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    Dated::new(a_target_hourly_rate_id(number), day(date), rate)
}

/// Example production hours of `hours_per_week` and `weeks_per_year` from a day written
/// `2026-09-01`, under the identifier `a_production_hours_id(number)`, or a panic.
pub fn production_hours_from(
    number: u16,
    date: &str,
    hours_per_week: Ratio,
    weeks_per_year: u32,
) -> Dated<ProductionHours> {
    let hours = ProductionHours::of(hours_per_week, weeks_per_year)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    Dated::new(a_production_hours_id(number), day(date), hours)
}

/// The settings of the work kept in memory, as the units committed them: the dated values of each
/// setting in the order they were kept, as a database keeps rows, read as a history.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryWorkSettings {
    pub(super) rates: Vec<Dated<TargetHourlyRate>>,
    pub(super) hours: Vec<Dated<ProductionHours>>,
}

impl InMemoryWorkSettings {
    /// The store holding dated values, as if units had added them.
    pub fn holding(rates: &[Dated<TargetHourlyRate>], hours: &[Dated<ProductionHours>]) -> Self {
        Self {
            rates: rates.to_vec(),
            hours: hours.to_vec(),
        }
    }
}

/// The dated values of a setting read as its history; two on one day fail the read, as a
/// corrupted row does.
pub(super) fn history_of<V: WorkSettingValue>(
    values: &[Dated<V>],
) -> Result<History<V>, InMemoryFailure> {
    History::of(values.to_vec()).map_err(|refusal| InMemoryFailure(refusal.message))
}

pub(super) fn add<V: WorkSettingValue>(
    values: &mut Vec<Dated<V>>,
    value: &Dated<V>,
) -> Result<DatedValueAddition, InMemoryFailure> {
    if values.iter().any(|kept| kept.id() == value.id()) {
        return Err(InMemoryFailure(format!(
            "a dated value has the identifier {} already",
            value.id()
        )));
    }
    if values.iter().any(|kept| kept.date() == value.date()) {
        return Ok(DatedValueAddition::DateAlreadyHasAValue);
    }
    values.push(value.clone());
    Ok(DatedValueAddition::Added)
}

pub(super) fn replace<V: WorkSettingValue>(values: &mut [Dated<V>], value: &Dated<V>) -> bool {
    match values.iter_mut().find(|kept| kept.id() == value.id()) {
        Some(kept) => {
            *kept = value.clone();
            true
        }
        None => false,
    }
}

pub(super) fn remove<V: WorkSettingValue>(values: &mut Vec<Dated<V>>, id: V::Id) -> bool {
    let before = values.len();
    values.retain(|kept| kept.id() != id);
    values.len() != before
}

impl WorkSettingRepository for InMemoryWorkSettings {
    type Error = InMemoryFailure;

    async fn find_target_hourly_rate_history_for_change(
        &mut self,
    ) -> Result<History<TargetHourlyRate>, InMemoryFailure> {
        history_of(&self.rates)
    }

    async fn add_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        add(&mut self.rates, rate)
    }

    async fn replace_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<bool, InMemoryFailure> {
        Ok(replace(&mut self.rates, rate))
    }

    async fn remove_target_hourly_rate(
        &mut self,
        id: TargetHourlyRateId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(remove(&mut self.rates, id))
    }

    async fn find_production_hours_history_for_change(
        &mut self,
    ) -> Result<History<ProductionHours>, InMemoryFailure> {
        history_of(&self.hours)
    }

    async fn add_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        add(&mut self.hours, hours)
    }

    async fn replace_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<bool, InMemoryFailure> {
        Ok(replace(&mut self.hours, hours))
    }

    async fn remove_production_hours(
        &mut self,
        id: ProductionHoursId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(remove(&mut self.hours, id))
    }
}

/// The settings as the units committed them, read outside any unit.
impl WorkSettingReading for InMemoryWriteUnit<InMemoryWorkSettings> {
    type Error = InMemoryFailure;

    async fn target_hourly_rate_history(
        &self,
    ) -> Result<History<TargetHourlyRate>, InMemoryFailure> {
        history_of(&self.stores().rates)
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, InMemoryFailure> {
        history_of(&self.stores().hours)
    }
}
