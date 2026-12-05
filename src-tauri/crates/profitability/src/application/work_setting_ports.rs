use std::future::Future;

use crate::domain::work_settings::{
    Dated, History, ProductionHours, ProductionHoursId, TargetHourlyRate, TargetHourlyRateId,
};

/// What adding a dated value of a setting of the work gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DatedValueAddition {
    Added,
    /// `date_already_has_a_value`: the setting has a value from that date already.
    DateAlreadyHasAValue,
}

/// The target hourly rate and the production hours of the venue, each with its history, as a use
/// case reads them outside any write unit. It offers no write, so that a write made without its
/// entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Dated, TargetHourlyRate, WorkSettingReading};
/// async fn adds(settings: &impl WorkSettingReading, rate: &Dated<TargetHourlyRate>) {
///     let _ = settings.add_target_hourly_rate(rate).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{ProductionHoursId, WorkSettingReading};
/// async fn removes(settings: &impl WorkSettingReading, id: ProductionHoursId) {
///     let _ = settings.remove_production_hours(id).await;
/// }
/// ```
pub trait WorkSettingReading {
    type Error;

    /// The history of the target hourly rate, empty while none is typed.
    fn target_hourly_rate_history(
        &self,
    ) -> impl Future<Output = Result<History<TargetHourlyRate>, Self::Error>>;

    /// The history of the production hours, empty while none are typed.
    fn production_hours_history(
        &self,
    ) -> impl Future<Output = Result<History<ProductionHours>, Self::Error>>;
}

/// The target hourly rate and the production hours as a use case writes them, a port of the
/// stores of a write unit, where a write is kept with its entry in the change journal. Its methods
/// name the setting, so that one type of stores implements the ports of every object. Every write
/// reads the history before through it, so that it journals the true value before.
pub trait WorkSettingRepository {
    type Error;

    /// The history of the target hourly rate as it is now, kept from any other change until the
    /// unit ends.
    fn find_target_hourly_rate_history_for_change(
        &mut self,
    ) -> impl Future<Output = Result<History<TargetHourlyRate>, Self::Error>>;

    /// Keeps a dated rate, unless the rate has a value from its date already: the stores hold that
    /// the setting has one value per day, and answer it as a value. An identifier another value
    /// has already is a fault, an error of the stores.
    fn add_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> impl Future<Output = Result<DatedValueAddition, Self::Error>>;

    /// Keeps the dated rate in the place of the one that has its identifier, and says whether it
    /// did: `false` when none has it.
    fn replace_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the dated rate, and says whether it did: `false` when none has the identifier.
    fn remove_target_hourly_rate(
        &mut self,
        id: TargetHourlyRateId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// The history of the production hours as it is now, kept from any other change until the
    /// unit ends.
    fn find_production_hours_history_for_change(
        &mut self,
    ) -> impl Future<Output = Result<History<ProductionHours>, Self::Error>>;

    /// Keeps dated production hours, unless they have a value from their date already, answered as
    /// a value. An identifier another value has already is a fault, an error of the stores.
    fn add_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> impl Future<Output = Result<DatedValueAddition, Self::Error>>;

    /// Keeps the dated production hours in the place of those that have their identifier, and
    /// says whether it did: `false` when none have it.
    fn replace_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the dated production hours, and says whether it did: `false` when none have the
    /// identifier.
    fn remove_production_hours(
        &mut self,
        id: ProductionHoursId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}
