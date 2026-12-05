//! The venue and its settings kept in memory behind one write unit, as one database keeps them:
//! the venue, the fixed charges, the settings of the work, the appliances and the price of the kWh,
//! each store as its own tests keep it,
//! so that an operation that reads or writes more than one of them runs on one unit.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};

use super::appliances::InMemoryAppliances;
use super::fixed_charges::InMemoryFixedCharges;
use super::kwh_prices::InMemoryKwhPrices;
use super::venue::InMemoryVenue;
use super::work_settings::{InMemoryWorkSettings, history_of};
use crate::{
    Appliance, ApplianceAddition, ApplianceId, ApplianceReading, ApplianceRenaming,
    ApplianceRepository, Dated, DatedValueAddition, FixedCharge, FixedChargeAddition,
    FixedChargeAmount, FixedChargeAmountAddition, FixedChargeAmountId, FixedChargeId,
    FixedChargeReading, FixedChargeRenaming, FixedChargeRepository, History, KwhPrice, KwhPriceId,
    KwhPriceReading, KwhPriceRepository, ProductionHours, ProductionHoursId, TargetHourlyRate,
    TargetHourlyRateId, Venue, VenueAddition, VenueReading, VenueRepository, WorkSettingReading,
    WorkSettingRepository,
};

/// The venue, its fixed charges, the settings of its work, its appliances and the price of its kWh
/// kept in memory, as the units committed them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryVenueSettings {
    pub venue: InMemoryVenue,
    pub charges: InMemoryFixedCharges,
    pub work: InMemoryWorkSettings,
    pub appliances: InMemoryAppliances,
    pub kwh_prices: InMemoryKwhPrices,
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

impl ApplianceRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_appliance_for_change(
        &mut self,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, InMemoryFailure> {
        self.appliances.find_appliance_for_change(id).await
    }

    async fn every_appliance_for_change(&mut self) -> Result<Vec<Appliance>, InMemoryFailure> {
        self.appliances.every_appliance_for_change().await
    }

    async fn add_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceAddition, InMemoryFailure> {
        self.appliances.add_appliance(appliance).await
    }

    async fn rename_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceRenaming, InMemoryFailure> {
        self.appliances.rename_appliance(appliance).await
    }

    async fn replace_appliance(&mut self, appliance: &Appliance) -> Result<bool, InMemoryFailure> {
        self.appliances.replace_appliance(appliance).await
    }
}

impl KwhPriceRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_kwh_price_history_for_change(
        &mut self,
    ) -> Result<History<KwhPrice>, InMemoryFailure> {
        self.kwh_prices.find_kwh_price_history_for_change().await
    }

    async fn add_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> Result<DatedValueAddition, InMemoryFailure> {
        self.kwh_prices.add_kwh_price(price).await
    }

    async fn replace_kwh_price(
        &mut self,
        price: &Dated<KwhPrice>,
    ) -> Result<bool, InMemoryFailure> {
        self.kwh_prices.replace_kwh_price(price).await
    }

    async fn remove_kwh_price(&mut self, id: KwhPriceId) -> Result<bool, InMemoryFailure> {
        self.kwh_prices.remove_kwh_price(id).await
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

/// The appliances as the units committed them, read outside any unit.
impl ApplianceReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn list_appliances(&self) -> Result<Vec<Appliance>, InMemoryFailure> {
        Ok(self.stores().appliances.every_appliance())
    }
}

/// The price of the kWh as the units committed it, read outside any unit.
impl KwhPriceReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, InMemoryFailure> {
        history_of(&self.stores().kwh_prices.prices)
    }
}
