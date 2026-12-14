//! The venue and its settings kept in memory behind one write unit, as one database keeps them:
//! the venue, the fixed charges, the settings of the work, the appliances, the price of the kWh,
//! and the channels with the sales on them, each store as its own tests keep it,
//! so that an operation that reads or writes more than one of them runs on one unit.

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{
    DeletionReading, OwnedBy, UnitOfADeletion, WriteId, WriteToUndo, WriteToUndoReading,
};
use comptoir_kernel::Ratio;

use super::appliances::InMemoryAppliances;
use super::channels::InMemoryChannels;
use super::fixed_charges::InMemoryFixedCharges;
use super::kwh_prices::InMemoryKwhPrices;
use super::venue::InMemoryVenue;
use super::work_settings::{InMemoryWorkSettings, history_of};
use crate::{
    Appliance, ApplianceAddition, ApplianceId, ApplianceReading, ApplianceRenaming,
    ApplianceRepository, ArticleId, Channel, ChannelAddition, ChannelId, ChannelReading,
    ChannelRemoval, ChannelReplacement, ChannelRepository, Dated, DatedValueAddition, FixedCharge,
    FixedChargeAddition, FixedChargeAmount, FixedChargeAmountAddition, FixedChargeAmountId,
    FixedChargeId, FixedChargeReading, FixedChargeRenaming, FixedChargeRepository, History,
    KwhPrice, KwhPriceId, KwhPriceReading, KwhPriceRepository, Packaging, PackagingAddition,
    PackagingId, Product, ProductionHours, ProductionHoursId, Sale, SaleAddition, SaleId,
    SaleReading, SaleRepository, TargetHourlyRate, TargetHourlyRateId, Venue, VenueAddition,
    VenueReading, VenueRepository, WorkSettingReading, WorkSettingRepository,
};

/// The venue, its fixed charges, the settings of its work, its appliances, the price of its kWh and
/// its channels with their sales kept in memory, as the units committed them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryVenueSettings {
    pub venue: InMemoryVenue,
    pub charges: InMemoryFixedCharges,
    pub work: InMemoryWorkSettings,
    pub appliances: InMemoryAppliances,
    pub kwh_prices: InMemoryKwhPrices,
    pub channels: InMemoryChannels,
    /// The journal of the unit, read inside a unit by the undo of a deletion and of a write: none
    /// of the content, empty unless the stores read the journal of their unit (`reading`).
    pub journal: InMemoryJournal,
}

impl InMemoryVenueSettings {
    /// These stores, reading the journal of the unit composed on it (`InMemoryWriteUnit::on`),
    /// as the undo of a deletion and of a write read it inside a unit.
    pub fn reading(mut self, journal: InMemoryJournal) -> Self {
        self.journal = journal;
        self
    }
}

/// The journal of the unit, read inside it.
impl DeletionReading for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, InMemoryFailure> {
        self.journal
            .unit_of_the_deletion_of(object_kind, object_id)
            .await
    }
}

/// The journal of the unit, read inside it.
impl WriteToUndoReading for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        self.journal.write_to_undo(write, owned).await
    }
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

    async fn charge_of_amount_for_change(
        &mut self,
        id: FixedChargeAmountId,
    ) -> Result<Option<FixedChargeId>, InMemoryFailure> {
        self.charges.charge_of_amount_for_change(id).await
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

    async fn remove_appliance(&mut self, id: ApplianceId) -> Result<bool, InMemoryFailure> {
        self.appliances.remove_appliance(id).await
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

impl ChannelRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_channel_for_change(
        &mut self,
        id: ChannelId,
    ) -> Result<Option<Channel>, InMemoryFailure> {
        self.channels.find_channel_for_change(id).await
    }

    async fn add_channel(&mut self, channel: &Channel) -> Result<ChannelAddition, InMemoryFailure> {
        self.channels.add_channel(channel).await
    }

    async fn replace_channel(
        &mut self,
        channel: &Channel,
    ) -> Result<ChannelReplacement, InMemoryFailure> {
        self.channels.replace_channel(channel).await
    }

    async fn remove_channel(&mut self, id: ChannelId) -> Result<ChannelRemoval, InMemoryFailure> {
        self.channels.remove_channel(id).await
    }

    async fn restore_channel(
        &mut self,
        channel: &Channel,
        position: Option<i64>,
    ) -> Result<ChannelAddition, InMemoryFailure> {
        self.channels.restore_channel(channel, position).await
    }
}

impl SaleRepository for InMemoryVenueSettings {
    type Error = InMemoryFailure;

    async fn find_sale_for_change(
        &mut self,
        channel_id: ChannelId,
        product: Product,
    ) -> Result<Option<Sale>, InMemoryFailure> {
        self.channels
            .find_sale_for_change(channel_id, product)
            .await
    }

    async fn find_sale_by_id_for_change(
        &mut self,
        id: SaleId,
    ) -> Result<Option<Sale>, InMemoryFailure> {
        self.channels.find_sale_by_id_for_change(id).await
    }

    async fn sale_of_packaging_for_change(
        &mut self,
        id: PackagingId,
    ) -> Result<Option<SaleId>, InMemoryFailure> {
        self.channels.sale_of_packaging_for_change(id).await
    }

    async fn channels_selling_for_change(
        &mut self,
        product: Product,
    ) -> Result<Vec<Channel>, InMemoryFailure> {
        self.channels.channels_selling_for_change(product).await
    }

    async fn products_sold_on_for_change(
        &mut self,
        channel_id: ChannelId,
    ) -> Result<Vec<Product>, InMemoryFailure> {
        self.channels.products_sold_on_for_change(channel_id).await
    }

    async fn channels_packed_with_for_change(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Channel>, InMemoryFailure> {
        self.channels
            .channels_packed_with_for_change(article_id)
            .await
    }

    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, InMemoryFailure> {
        self.channels.add_sale(sale).await
    }

    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, InMemoryFailure> {
        self.channels.replace_sale(sale).await
    }

    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, InMemoryFailure> {
        self.channels.remove_sale(id).await
    }

    async fn add_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<PackagingAddition, InMemoryFailure> {
        self.channels.add_packaging(sale_id, packaging).await
    }

    async fn replace_packaging(
        &mut self,
        sale_id: SaleId,
        packaging: &Packaging,
    ) -> Result<bool, InMemoryFailure> {
        self.channels.replace_packaging(sale_id, packaging).await
    }

    async fn remove_packaging(
        &mut self,
        sale_id: SaleId,
        id: PackagingId,
    ) -> Result<bool, InMemoryFailure> {
        self.channels.remove_packaging(sale_id, id).await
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

/// The channels as the units committed them, read outside any unit.
impl ChannelReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn list_channels(&self) -> Result<Vec<Channel>, InMemoryFailure> {
        Ok(self.stores().channels.every_channel())
    }
}

/// The sales as the units committed them, read outside any unit.
impl SaleReading for InMemoryWriteUnit<InMemoryVenueSettings> {
    type Error = InMemoryFailure;

    async fn sales_on_channel(&self, channel_id: ChannelId) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self
            .stores()
            .channels
            .sales_where(|sale| sale.channel_id() == channel_id))
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self
            .stores()
            .channels
            .sales_where(|sale| sale.product() == product))
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<Ratio>, InMemoryFailure> {
        let mut rates: Vec<Ratio> = Vec::new();
        for sale in self.stores().channels.sales_where(|_| true) {
            if let Some(rate) = sale.vat_rate()
                && !rates.contains(rate)
            {
                rates.push(rate.clone());
            }
        }
        Ok(rates)
    }
}
