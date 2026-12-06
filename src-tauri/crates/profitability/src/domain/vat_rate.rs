//! The VAT rate of a product on a channel and its price excluding tax (Q-311, Q-1005, Q-1103): the
//! rate of its own when it has one, else the default of the channel, else none, missing; and its
//! price including tax divided by one plus that rate, exact. At a venue not subject to VAT no rate
//! applies, and the price excluding tax is the price typed. The tool decides no rate: every rate
//! is one a person typed. Pure: the sale, its channel and the venue are given.

use comptoir_kernel::{Amount, Ratio};

use super::channel::{Channel, ChannelId};
use super::sale::Sale;
use super::venue::Venue;

/// The percent a rate is said in: a rate of 10 is a tenth of the price excluding tax.
const PERCENT: i32 = 100;

/// Why the VAT rate of a product on a channel is missing: the product has none of its own, and
/// its channel has no default rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingVatRate {
    pub channel_id: ChannelId,
    /// The name of the channel without a rate, as it is written.
    pub channel_name: String,
}

impl MissingVatRate {
    /// What a person reads of it, naming the channel without a rate.
    pub fn message(&self) -> String {
        format!(
            "the channel \"{}\" has no default VAT rate and the product none of its own: type \
             one on the channel or on the product",
            self.channel_name
        )
    }
}

/// The VAT rate of a product on a channel, in percent, and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VatRateOnAChannel {
    /// The rate of the product of its own on the channel (Q-1005).
    OfItsOwn(Ratio),
    /// The default rate of the channel, which the product takes without a rate of its own.
    FromTheChannel(Ratio),
    /// Neither the product nor its channel has a rate.
    Missing(MissingVatRate),
    /// The venue is not subject to VAT: no rate applies, whatever the rates typed (Q-1103).
    NotSubjectToVat,
}

impl VatRateOnAChannel {
    /// The rate of the product of the sale on its channel at the venue: its rate of its own when
    /// it has one, else the default of the channel, else missing, naming the channel; at a venue
    /// not subject to VAT, none applies. The channel is the one of the sale.
    pub fn of(sale: &Sale, channel: &Channel, venue: &Venue) -> Self {
        if !venue.is_subject_to_vat() {
            return Self::NotSubjectToVat;
        }
        if let Some(rate) = sale.vat_rate() {
            return Self::OfItsOwn(rate.clone());
        }
        match channel.default_vat_rate_at(venue) {
            Some(rate) => Self::FromTheChannel(rate.clone()),
            None => Self::Missing(MissingVatRate {
                channel_id: channel.id(),
                channel_name: channel.name().value().to_string(),
            }),
        }
    }

    /// The rate in percent, as it was typed; none when it is missing or none applies.
    pub fn rate(&self) -> Option<&Ratio> {
        match self {
            Self::OfItsOwn(rate) | Self::FromTheChannel(rate) => Some(rate),
            Self::Missing(_) | Self::NotSubjectToVat => None,
        }
    }

    /// The price excluding tax of a price including tax at this rate: the price divided by one
    /// plus the rate, exact and never rounded; the price itself when no rate applies; or what
    /// makes it missing.
    pub fn price_excluding_tax(
        &self,
        price_including_tax: &Amount,
    ) -> Result<Amount, MissingVatRate> {
        match self {
            Self::OfItsOwn(rate) | Self::FromTheChannel(rate) => {
                Ok(excluding_tax(price_including_tax, rate))
            }
            Self::NotSubjectToVat => Ok(price_including_tax.clone()),
            Self::Missing(missing) => Err(missing.clone()),
        }
    }

    /// The price including tax of a price excluding tax at this rate: the price times one plus the
    /// rate, exact and never rounded; the price itself when no rate applies; or what makes it
    /// missing.
    pub fn price_including_tax(
        &self,
        price_excluding_tax: &Amount,
    ) -> Result<Amount, MissingVatRate> {
        match self {
            Self::OfItsOwn(rate) | Self::FromTheChannel(rate) => {
                Ok(price_excluding_tax.times(&one_plus(rate)))
            }
            Self::NotSubjectToVat => Ok(price_excluding_tax.clone()),
            Self::Missing(missing) => Err(missing.clone()),
        }
    }
}

/// The choices of VAT of a product on a channel, as a pop-up offers them (CPT-13.11): the default
/// rate of the channel first, then every other rate typed at the venue, on another channel or on a
/// sale, each once, from the lowest; and the rate of its own the product has there, none when it
/// takes the channel's. The tool decides no rate (Q-311): each is one a person typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatRateChoices {
    /// The default rate of the channel, none until it is typed.
    pub of_the_channel: Option<Ratio>,
    /// The other rates typed at the venue, each once, from the lowest, the channel's left out.
    pub others: Vec<Ratio>,
    /// The rate of its own of the product on the channel, none when it takes the channel's.
    pub of_its_own: Option<Ratio>,
}

impl VatRateChoices {
    /// The choices of a product on `channel`, among the `channels` of the venue and the rates of
    /// their own the sales of the venue hold (`rates_of_the_sales`), its sale there given when it
    /// is sold; none at a venue not subject to VAT, where no rate applies (Q-1103).
    pub fn of(
        channel: &Channel,
        channels: &[Channel],
        rates_of_the_sales: &[Ratio],
        sale: Option<&Sale>,
        venue: &Venue,
    ) -> Option<Self> {
        if !venue.is_subject_to_vat() {
            return None;
        }
        let of_the_channel = channel.default_vat_rate().cloned();
        let mut others: Vec<Ratio> = Vec::new();
        let typed = channels
            .iter()
            .filter_map(Channel::default_vat_rate)
            .chain(rates_of_the_sales);
        for rate in typed {
            if of_the_channel.as_ref() != Some(rate) && !others.contains(rate) {
                others.push(rate.clone());
            }
        }
        others.sort_by(|first, second| first.compare(second).into());
        Some(Self {
            of_the_channel,
            others,
            of_its_own: sale.and_then(Sale::vat_rate).cloned(),
        })
    }
}

/// The price including tax divided by one plus the rate in percent. A rate is 0 % or more, as
/// a sale and a channel hold, so the divisor is one or more.
fn excluding_tax(price_including_tax: &Amount, rate: &Ratio) -> Amount {
    price_including_tax
        .divided_by(&one_plus(rate))
        .expect("one plus a rate of 0 % or more is not zero")
}

/// One plus a rate in percent: 1,1 for 10 %.
fn one_plus(rate: &Ratio) -> Ratio {
    let share = rate
        .divided_by(&Ratio::from(PERCENT))
        .expect("a hundred is not zero");
    Ratio::one().plus(&share)
}
