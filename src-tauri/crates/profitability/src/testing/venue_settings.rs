//! The venue and its settings kept in memory behind one write unit, as one database keeps them:
//! the venue, the fixed charges and the settings of the work, each store as its own tests keep it,
//! so that an operation that reads or writes more than one of them runs on one unit.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};

use super::fixed_charges::InMemoryFixedCharges;
use super::venue::InMemoryVenue;
use super::work_settings::{InMemoryWorkSettings, history_of};
use crate::{
    Dated, DatedValueAddition, FixedCharge, FixedChargeAddition, FixedChargeAmount,
    FixedChargeAmountAddition, FixedChargeAmountId, FixedChargeId, FixedChargeReading,
    FixedChargeRenaming, FixedChargeRepository, History, ProductionHours, ProductionHoursId,
    TargetHourlyRate, TargetHourlyRateId, Venue, VenueAddition, VenueReading, VenueRepository,
    WorkSettingReading, WorkSettingRepository,
};

/// The venue, its fixed charges and the settings of its work kept in memory, as the units
/// committed them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryVenueSettings {
    pub venue: InMemoryVenue,
    pub charges: InMemoryFixedCharges,
    pub work: InMemoryWorkSettings,
}

impl VenueRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_venue_for_change(&mut self) -> Result<Option<Venue>, InMemoryFailure> {
        self.venue.find_venue_for_change().await
    }

    async fn add_venue(&mut self, venue: &Venue) -> Result<VenueAddition, InMemoryFailure> {
        self.venue.add_venue(venue).await
    }

    async fn replace_venue(&mut self, venue: &Venue) -> Result<bool, InMemoryFailure> {
        self.venue.replace_venue(venue).await
    }
}

impl FixedChargeRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_fixed_charge_for_change(
        &mut self,
        id: FixedChargeId,
    ) -> Result<Option<FixedCharge>, InMemoryFailure> {
        self.charges.find_fixed_charge_for_change(id).await
    }

    async fn add_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeAddition, InMemoryFailure> {
        self.charges.add_fixed_charge(charge).await
    }

    async fn rename_fixed_charge(
        &mut self,
        charge: &FixedCharge,
    ) -> Result<FixedChargeRenaming, InMemoryFailure> {
        self.charges.rename_fixed_charge(charge).await
    }

    async fn remove_fixed_charge(&mut self, id: FixedChargeId) -> Result<bool, InMemoryFailure> {
        self.charges.remove_fixed_charge(id).await
    }

    async fn add_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<FixedChargeAmountAddition, InMemoryFailure> {
        self.charges.add_fixed_charge_amount(amount).await
    }

    async fn replace_fixed_charge_amount(
        &mut self,
        amount: &FixedChargeAmount,
    ) -> Result<bool, InMemoryFailure> {
        self.charges.replace_fixed_charge_amount(amount).await
    }

    async fn remove_fixed_charge_amount(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<bool, InMemoryFailure> {
        self.charges.remove_fixed_charge_amount(id).await
    }
}

impl WorkSettingRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_target_hourly_rate_history_for_change(
        &mut self,
    ) -> Result<History<TargetHourlyRate>, InMemoryFailure> {
        self.work.find_target_hourly_rate_history_for_change().await
    }

    async fn add_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        self.work.add_target_hourly_rate(rate).await
    }

    async fn replace_target_hourly_rate(
        &mut self,
        rate: &Dated<TargetHourlyRate>,
    ) -> Result<bool, InMemoryFailure> {
        self.work.replace_target_hourly_rate(rate).await
    }

    async fn remove_target_hourly_rate(
        &mut self,
        id: TargetHourlyRateId,
    ) -> Result<bool, InMemoryFailure> {
        self.work.remove_target_hourly_rate(id).await
    }

    async fn find_production_hours_history_for_change(
        &mut self,
    ) -> Result<History<ProductionHours>, InMemoryFailure> {
        self.work.find_production_hours_history_for_change().await
    }

    async fn add_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        self.work.add_production_hours(hours).await
    }

    async fn replace_production_hours(
        &mut self,
        hours: &Dated<ProductionHours>,
    ) -> Result<bool, InMemoryFailure> {
        self.work.replace_production_hours(hours).await
    }

    async fn remove_production_hours(
        &mut self,
        id: ProductionHoursId,
    ) -> Result<bool, InMemoryFailure> {
        self.work.remove_production_hours(id).await
    }
}

/// The venue as the units committed it, read outside any unit.
impl VenueReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn find_venue(&self) -> Result<Option<Venue>, InMemoryFailure> {
        Ok(self.stores().venue.venue)
    }
}

/// The fixed charges as the units committed them, read outside any unit.
impl FixedChargeReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, InMemoryFailure> {
        self.stores().charges.every_charge()
    }
}

/// The settings of the work as the units committed them, read outside any unit.
impl WorkSettingReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn target_hourly_rate_history(
        &self,
    ) -> Result<History<TargetHourlyRate>, InMemoryFailure> {
        history_of(&self.stores().work.rates)
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, InMemoryFailure> {
        history_of(&self.stores().work.hours)
    }
}
