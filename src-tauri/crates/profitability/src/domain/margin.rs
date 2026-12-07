//! The margin of a product on a channel, per piece, exact and never rounded but for its minimum
//! price (Q-311, Q-312, Q-1004, Q-1009, Q-1103): the price excluding tax minus the full cost on the
//! channel, in euros; the margin rate, that margin over the price excluding tax, in percent; its
//! state against the target margin rate of the channel, reached at the target or above, under it
//! below, incomplete when the cost misses something, whatever its rate; and the minimum price, the
//! price including tax that reaches the target, rounded up to the cent. An incomplete cost is what
//! the piece costs at least, so its margin and its rate are at most and no minimum price is given.
//! At a venue not subject to VAT the price excluding tax is the price typed. Pure: the full costs,
//! the sales, the channels and the venue are given.

use std::collections::HashMap;

use comptoir_kernel::{Amount, Ratio, Sign};

use super::channel::{Channel, ChannelId};
use super::channel_full_cost::{ChannelFullCost, ChannelFullCostTotal};
use super::labour_cost::Labour;
use super::material_cost::CostFault;
use super::sale::{Product, Sale, SaleId};
use super::vat_rate::{MissingVatRate, VatRateOnAChannel};
use super::venue::Venue;

/// The percent a rate is said in: a margin rate of 40 is two fifths of the price excluding tax.
const PERCENT: i32 = 100;

/// Where the margin rate stands against the target margin rate of the channel (Q-1009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarginState {
    /// The rate is at the target or above it.
    Reached,
    /// The rate is below the target.
    Under,
    /// The cost misses something: the rate is at most what it says, whatever it is.
    Incomplete,
    /// The channel has no target margin rate yet, and the cost misses nothing.
    NoTarget,
}

/// The margin of one piece on a channel, with labour or without it: exact, at most when the cost
/// is incomplete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginTotal {
    /// The price excluding tax minus the full cost on the channel, in euros; below zero when the
    /// product sells under its cost.
    pub margin: Amount,
    /// The margin over the price excluding tax, in percent.
    pub rate: Ratio,
    pub state: MarginState,
    /// The price including tax that reaches the target, rounded up to the cent, the price itself at
    /// a venue not subject to VAT; none when the cost is incomplete or the channel has no target.
    pub minimum_price: Option<Amount>,
}

impl MarginTotal {
    /// Whether the cost misses nothing, so that the margin is the margin itself and not at most.
    pub fn is_complete(&self) -> bool {
        self.state != MarginState::Incomplete
    }

    /// Whether the product is to look at on this total: under the target, or its cost incomplete.
    pub fn is_to_look_at(&self) -> bool {
        matches!(self.state, MarginState::Under | MarginState::Incomplete)
    }
}

/// The figures of a margin once the price excluding tax is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginFigures {
    /// The price including tax divided by one plus the VAT rate, exact; the price typed at a venue
    /// not subject to VAT.
    pub price_excluding_tax: Amount,
    /// On the full cost on the channel with labour.
    pub with_labour: MarginTotal,
    /// On the full cost on the channel without labour.
    pub without_labour: MarginTotal,
}

/// The margin of a product on a channel, on the day of its full cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Margin {
    /// The full cost of one piece on the channel the margin is computed on, with its parts.
    pub full_cost: ChannelFullCost,
    /// The price of the product on the channel, as it was typed.
    pub price_including_tax: Amount,
    /// The VAT rate of the product on the channel and where it comes from.
    pub vat_rate: VatRateOnAChannel,
    /// The target margin rate of the channel, in percent; none until it is typed.
    pub target: Option<Ratio>,
    /// The figures, or the VAT rate missing, without which there is no price excluding tax.
    pub figures: Result<MarginFigures, MissingVatRate>,
}

impl Margin {
    pub fn sale_id(&self) -> SaleId {
        self.full_cost.sale_id
    }

    pub fn product(&self) -> Product {
        self.full_cost.product
    }

    pub fn channel_id(&self) -> ChannelId {
        self.full_cost.channel_id
    }

    /// The margin with labour or without it, as the labour switch says (Q-1006), or the VAT rate
    /// missing.
    pub fn total(&self, labour: Labour) -> Result<&MarginTotal, &MissingVatRate> {
        self.figures.as_ref().map(|figures| match labour {
            Labour::Included => &figures.with_labour,
            Labour::LeftOut => &figures.without_labour,
        })
    }

    /// Whether the product is to look at on the channel, with labour or without it: under the
    /// target, its cost incomplete, or its VAT rate missing, so that its margin is not known.
    pub fn is_to_look_at(&self, labour: Labour) -> bool {
        self.total(labour).map_or(true, MarginTotal::is_to_look_at)
    }
}

/// The margin of each full cost on a channel given, in their order: its sale (`sales`) gives its
/// price and its VAT rate of its own, its channel (`channels`) its default VAT rate and its target,
/// and the venue whether VAT applies. A fault when the sale or its channel is not given.
pub fn margins_of(
    full_costs: Vec<ChannelFullCost>,
    sales: &[Sale],
    channels: &[Channel],
    venue: &Venue,
) -> Result<Vec<Margin>, CostFault> {
    let sales: HashMap<SaleId, &Sale> = sales.iter().map(|sale| (sale.id(), sale)).collect();
    let channels: HashMap<ChannelId, &Channel> = channels
        .iter()
        .map(|channel| (channel.id(), channel))
        .collect();
    full_costs
        .into_iter()
        .map(|full_cost| {
            let Some(sale) = sales.get(&full_cost.sale_id) else {
                return Err(CostFault::MarginSaleNotGiven {
                    sale: full_cost.sale_id,
                });
            };
            let Some(channel) = channels.get(&sale.channel_id()) else {
                return Err(CostFault::SaleChannelNotGiven { sale: sale.id() });
            };
            Ok(margin_of(full_cost, sale, channel, venue))
        })
        .collect()
}

fn margin_of(full_cost: ChannelFullCost, sale: &Sale, channel: &Channel, venue: &Venue) -> Margin {
    let vat_rate = VatRateOnAChannel::of(sale, channel, venue);
    let target = channel.target_margin_rate().cloned();
    let figures = vat_rate
        .price_excluding_tax(sale.price())
        .map(|price_excluding_tax| {
            let total = |cost: &ChannelFullCostTotal| {
                total_of(cost, &price_excluding_tax, target.as_ref(), &vat_rate)
            };
            MarginFigures {
                with_labour: total(&full_cost.with_labour),
                without_labour: total(&full_cost.without_labour),
                price_excluding_tax,
            }
        });
    Margin {
        full_cost,
        price_including_tax: sale.price().clone(),
        vat_rate,
        target,
        figures,
    }
}

/// The margin on one total of the full cost: the margin, its rate, its state and the minimum
/// price. The price excluding tax is above zero, as a sale holds a price above zero.
fn total_of(
    cost: &ChannelFullCostTotal,
    price_excluding_tax: &Amount,
    target: Option<&Ratio>,
    vat_rate: &VatRateOnAChannel,
) -> MarginTotal {
    let margin = price_excluding_tax.minus(&cost.per_piece);
    let rate = margin
        .euros()
        .divided_by(price_excluding_tax.euros())
        .expect("a price excluding tax is above zero")
        .times(&Ratio::from(PERCENT));
    let state = match target {
        _ if !cost.is_complete() => MarginState::Incomplete,
        None => MarginState::NoTarget,
        Some(target) if rate.compare(target) == Sign::Negative => MarginState::Under,
        Some(_) => MarginState::Reached,
    };
    let minimum_price = match target {
        Some(target) if cost.is_complete() => Some(minimum_price_of(cost, target, vat_rate)),
        _ => None,
    };
    MarginTotal {
        margin,
        rate,
        state,
        minimum_price,
    }
}

/// The price including tax that reaches the target: the full cost on the channel divided by one
/// minus the target, so that its margin over it is the target, times one plus the VAT rate,
/// rounded up to the cent so that the price typed reaches it. A target is below 100 %, as a
/// channel holds, and the rate applies, as the price excluding tax was found with it.
fn minimum_price_of(
    cost: &ChannelFullCostTotal,
    target: &Ratio,
    vat_rate: &VatRateOnAChannel,
) -> Amount {
    let share = target
        .divided_by(&Ratio::from(PERCENT))
        .expect("a hundred is not zero");
    let excluding_tax = cost
        .per_piece
        .divided_by(&Ratio::one().minus(&share))
        .expect("one minus a target below 100 % is not zero");
    let including_tax = vat_rate
        .price_including_tax(&excluding_tax)
        .expect("the VAT rate gave the price excluding tax");
    Amount::of_cents(including_tax.rounded_up_to_cents())
}
