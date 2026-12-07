//! The costs of a channel for one piece of a product sold there: its packaging at the unit prices
//! of its articles, plus the flat amount of the channel (Q-310). Pure: the sale, the channel and
//! the articles are given, as Profitability and Purchasing read them.

use std::collections::HashMap;

use comptoir_kernel::{Amount, Quantity};

use super::ArticleId;
use super::channel::Channel;
use super::incomplete_cost::{MissingItemReason, NamedToCost};
use super::material_cost::{ArticleToCost, CostFault, MissingCost, PricedCost, cost_at, reason_of};
use super::sale::{ArticleToSell, Packaging, Sale};

/// A packaging that has a cost for one piece: its article, the quantity of it a piece takes, in
/// the unit the article is dosed in, and what that quantity costs at the unit price of the article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagingPart {
    pub packaging: Packaging,
    pub article: NamedToCost<ArticleId>,
    pub quantity: Quantity,
    pub priced: PricedCost,
}

/// A part of the costs of a channel for one piece, each named: a packaging by its article, boxed
/// as it is far larger than an amount, or the flat amount of the channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelCostPart {
    Packaging(Box<PackagingPart>),
    /// The flat amount per piece of the channel, excluding tax, as it was typed.
    FlatAmount(Amount),
}

impl ChannelCostPart {
    /// What the part costs for one piece, exact.
    pub fn cost(&self) -> &Amount {
        match self {
            Self::Packaging(part) => &part.priced.cost,
            Self::FlatAmount(amount) => amount,
        }
    }
}

/// A packaging the costs leave out, as they name it: its article and why it has no cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingPackaging {
    pub article: NamedToCost<ArticleId>,
    pub reason: MissingItemReason,
}

/// The costs of a channel for one piece of a product, exact: a screen rounds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelCosts {
    /// The packaging that has a cost, in the order it was added, then the flat amount of the
    /// channel when one is typed.
    pub parts: Vec<ChannelCostPart>,
    /// The sum of the parts.
    pub total: Amount,
    /// The packaging left out, each once, in its order: empty when the costs are complete,
    /// otherwise they are incomplete and the total is an "at least".
    pub missing: Vec<MissingPackaging>,
}

impl ChannelCosts {
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

/// The costs of the channel for one piece of the product of the sale: each packaging, its quantity
/// per piece counted in the unit its article is dosed in (`articles`, as Purchasing gives them to
/// sell), at the unit price of its article today (`prices`, as Purchasing gives them to cost),
/// converted with the conversions the article holds; then the flat amount of the channel, when one
/// is typed. A packaging whose article has no unit price, or whose quantity does not convert to
/// the unit of the price, is left out and named with its reason, the costs incomplete. A fault
/// when the article of a packaging is not given among either, which Purchasing never reads: a
/// packaging keeps its article from deletion.
pub fn channel_costs_of(
    sale: &Sale,
    channel: &Channel,
    articles: &[ArticleToSell],
    prices: &[ArticleToCost],
) -> Result<ChannelCosts, CostFault> {
    let articles: HashMap<ArticleId, &ArticleToSell> = articles
        .iter()
        .map(|article| (article.id, article))
        .collect();
    let prices: HashMap<ArticleId, &ArticleToCost> =
        prices.iter().map(|price| (price.id, price)).collect();
    channel_costs_with(sale, channel, &articles, &prices)
}

/// The costs of the channel for one piece of the product of the sale, as `channel_costs_of` gives
/// them, the articles and their prices found by their identifiers, so that the costs of many sales
/// find them once.
pub(crate) fn channel_costs_with(
    sale: &Sale,
    channel: &Channel,
    articles: &HashMap<ArticleId, &ArticleToSell>,
    prices: &HashMap<ArticleId, &ArticleToCost>,
) -> Result<ChannelCosts, CostFault> {
    let mut parts = Vec::new();
    let mut missing = Vec::new();
    for packaging in sale.packaging() {
        let not_given = CostFault::PackagingArticleNotGiven {
            sale: sale.id(),
            article: packaging.article_id,
        };
        let (Some(article), Some(price)) = (
            articles.get(&packaging.article_id),
            prices.get(&packaging.article_id),
        ) else {
            return Err(not_given);
        };
        let named = NamedToCost {
            id: article.id,
            name: article.name.clone(),
        };
        let quantity = Quantity::of(packaging.quantity_per_piece.clone(), article.unit);
        let cost = match &price.price {
            Err(reason) => Err(MissingCost::NoUnitPrice(*reason)),
            Ok(unit_price) => cost_at(&quantity, unit_price, &price.conversions),
        };
        match cost {
            Ok(priced) => parts.push(ChannelCostPart::Packaging(Box::new(PackagingPart {
                packaging: packaging.clone(),
                article: named,
                quantity,
                priced,
            }))),
            Err(why) => missing.push(MissingPackaging {
                article: named,
                reason: reason_of(why),
            }),
        }
    }
    Ok(with_the_flat_amount(parts, missing, channel))
}

/// The costs of the channel for one piece of a product sold there without packaging: its flat
/// amount alone, none until it is typed.
pub(crate) fn channel_costs_without_packaging(channel: &Channel) -> ChannelCosts {
    with_the_flat_amount(Vec::new(), Vec::new(), channel)
}

/// The costs of the packaging given, then the flat amount of the channel when one is typed, and
/// their sum.
fn with_the_flat_amount(
    mut parts: Vec<ChannelCostPart>,
    missing: Vec<MissingPackaging>,
    channel: &Channel,
) -> ChannelCosts {
    if let Some(amount) = channel.flat_amount_per_piece() {
        parts.push(ChannelCostPart::FlatAmount(amount.clone()));
    }
    let total = parts
        .iter()
        .fold(Amount::zero(), |sum, part| sum.plus(part.cost()));
    ChannelCosts {
        parts,
        total,
        missing,
    }
}
