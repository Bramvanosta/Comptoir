//! The use cases of the VAT rate of a product on a channel: give the product a rate of its own
//! there, remove it so that it takes the default of the channel again (Q-1005), and read its rate
//! with where it comes from and its price excluding tax; and read the choices of VAT of a product
//! on a channel, the rates already typed at the venue. The tool decides no rate (Q-311). Each
//! write is journaled as a change of the `sale`, its field `vatRate` before and after, in percent
//! in the exact wire form of a ratio, `null` when the product has no rate of its own.

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, Ratio, Refusal};

use super::channel_ports::ChannelReading;
use super::sale_ports::{SaleReading, SaleRepository};
use super::sales::{JOURNALED_SALE, SalePorts, Written, not_sold};
use super::venue::NO_VENUE_MESSAGE;
use super::venue_ports::VenueReading;
use crate::domain::channel::{Channel, ChannelId, unknown_channel_message};
use crate::domain::sale::{Product, Sale, SaleField, SaleOutcome};
use crate::domain::vat_rate::{MissingVatRate, VatRateChoices, VatRateOnAChannel};

/// The rate of its own a person gives a product on a channel, in percent, and who gives it, as the
/// change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetProductVatRateRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub vat_rate: Ratio,
    pub actor: Actor,
}

/// Gives a product a VAT rate of its own on a channel, in the place of the default of the channel
/// or of the rate it had, and records in the change journal the rate before and after, both as one
/// unit. A rate below zero, or of 100 % or more, is refused on the rate; a product without a price
/// on the channel is refused as not sold there. The rate it has, however it is written, keeps
/// nothing and records nothing. The rate is kept at a venue not subject to VAT too, and used once
/// the venue is subject to it again (Q-1103). Gives the sale after.
pub async fn set_product_vat_rate<U>(
    ports: SalePorts<'_, U>,
    request: SetProductVatRateRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let SetProductVatRateRequest {
        channel_id,
        product,
        vat_rate,
        actor,
    } = request;
    change_vat_rate(ports, channel_id, product, Some(vat_rate), actor).await
}

/// The product whose rate of its own a person removes on a channel, and who removes it, as the
/// change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveProductVatRateRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub actor: Actor,
}

/// Removes the VAT rate of its own of a product on a channel, so that it takes the default of the
/// channel again (Q-1005), and records in the change journal the rate before and `null` after,
/// both as one unit. A product without a price on the channel is refused as not sold there; one
/// without a rate of its own keeps nothing and records nothing. Gives the sale after.
pub async fn remove_product_vat_rate<U>(
    ports: SalePorts<'_, U>,
    request: RemoveProductVatRateRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let RemoveProductVatRateRequest {
        channel_id,
        product,
        actor,
    } = request;
    change_vat_rate(ports, channel_id, product, None, actor).await
}

/// The work of both writes: the sale read for a change, given the rate, kept, and journaled.
async fn change_vat_rate<U>(
    ports: SalePorts<'_, U>,
    channel_id: ChannelId,
    product: Product,
    vat_rate: Option<Ratio>,
    actor: Actor,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        vat_rate_with_its_entry(stores, entries, channel_id, product, vat_rate.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Gives a product on a channel a rate of its own, or none, and records it before and after,
/// through the stores of a unit.
pub(super) async fn vat_rate_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    channel_id: ChannelId,
    product: Product,
    vat_rate: Option<Ratio>,
) -> Result<Outcome<Written<Sale>>, S::Error>
where
    S: SaleRepository,
{
    let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    };
    let after = match before.with_vat_rate(vat_rate) {
        Ok(Some(after)) => after,
        Ok(None) => return Ok(Outcome::Commit(Ok(before))),
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !stores.replace_sale(&after).await? {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    }
    let (id, fields) = (after.id().to_string(), [SaleField::VatRate]);
    entries.record(JOURNALED_SALE.changed(id, &fields, &before, &after));
    Ok(Outcome::Commit(Ok(after)))
}

/// The VAT rate of a product on a channel, as it is read: its sale there, the channel, and the
/// rate with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatRateOfAProduct {
    pub sale: Sale,
    pub channel: Channel,
    pub rate: VatRateOnAChannel,
}

impl VatRateOfAProduct {
    /// The price excluding tax of the product on the channel: its price including tax divided by
    /// one plus its rate, exact; the price typed at a venue not subject to VAT; or what makes it
    /// missing, naming the channel without a rate.
    pub fn price_excluding_tax(&self) -> Result<Amount, MissingVatRate> {
        self.rate.price_excluding_tax(self.sale.price())
    }
}

/// What the VAT rate of a product is read through: the venue, the channels, and the sales.
pub struct VatRatePorts<'a, V, C, R> {
    pub venue: &'a V,
    pub channels: &'a C,
    pub sales: &'a R,
}

/// The VAT rate of a product on a channel, read outside any unit: its rate of its own when it has
/// one, else the default of the channel, said to come from the channel, else missing, naming the
/// channel; none applies at a venue not subject to VAT (Q-1103). A product without a price on the
/// channel is refused as not sold there, and a station without a venue yet as such, since whether
/// VAT applies is not known.
pub async fn read_product_vat_rate<V, C, R>(
    ports: VatRatePorts<'_, V, C, R>,
    channel_id: ChannelId,
    product: Product,
) -> Result<Result<VatRateOfAProduct, Refusal<SaleOutcome>>, V::Error>
where
    V: VenueReading,
    C: ChannelReading<Error = V::Error>,
    R: SaleReading<Error = V::Error>,
{
    let sales = ports.sales.sales_of_product(product).await?;
    let Some(sale) = sales
        .into_iter()
        .find(|sale| sale.channel_id() == channel_id)
    else {
        return Ok(Err(not_sold(channel_id, product)));
    };
    let channels = ports.channels.list_channels().await?;
    let Some(channel) = channels
        .into_iter()
        .find(|channel| channel.id() == channel_id)
    else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(channel_id),
        }));
    };
    let Some(venue) = ports.venue.find_venue().await? else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::NoVenue,
            message: NO_VENUE_MESSAGE.to_string(),
        }));
    };
    let rate = VatRateOnAChannel::of(&sale, &channel, &venue);
    Ok(Ok(VatRateOfAProduct {
        sale,
        channel,
        rate,
    }))
}

/// The choices of VAT of a product on a channel, read outside any unit (CPT-13.11): the default
/// rate of the channel, then every other rate typed at the venue, on a channel or on a sale, each
/// once, and the rate of its own of the product when it is sold there with one; none at a venue not
/// subject to VAT (Q-1103), for which neither the sales nor their rates are read. A product not
/// sold on the channel takes its rate. A channel none has is refused, and a station without a venue
/// yet, since whether VAT applies is not known. Four reads, whatever the number of channels and
/// sales.
pub async fn read_vat_rate_choices<V, C, R>(
    ports: VatRatePorts<'_, V, C, R>,
    channel_id: ChannelId,
    product: Product,
) -> Result<Result<Option<VatRateChoices>, Refusal<SaleOutcome>>, V::Error>
where
    V: VenueReading,
    C: ChannelReading<Error = V::Error>,
    R: SaleReading<Error = V::Error>,
{
    let channels = ports.channels.list_channels().await?;
    let Some(channel) = channels.iter().find(|channel| channel.id() == channel_id) else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(channel_id),
        }));
    };
    let Some(venue) = ports.venue.find_venue().await? else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::NoVenue,
            message: NO_VENUE_MESSAGE.to_string(),
        }));
    };
    if !venue.is_subject_to_vat() {
        return Ok(Ok(None));
    }
    let sales = ports.sales.sales_of_product(product).await?;
    let sale = sales.iter().find(|sale| sale.channel_id() == channel_id);
    let rates = ports.sales.vat_rates_of_their_own().await?;
    Ok(Ok(VatRateChoices::of(
        channel, &channels, &rates, sale, &venue,
    )))
}
