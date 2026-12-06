//! The full cost of a product on a channel, per piece, exact and never rounded (Q-310): for a
//! recipe, its full cost per piece of its yield, with or without labour; for an article resold as
//! it is, the unit price of its preferred offer for one piece, with no labour, energy or share of
//! the workshop; then, for both, the costs of the channel for one piece, its packaging and its flat
//! amount. What is missing gathers the causes of the full cost of the recipe, or the purchase
//! price the article lacks, then each packaging left out (Q-407). Pure: the sales, the channels,
//! the full costs of the recipes and the articles are given.

use std::collections::HashMap;
use std::sync::Arc;

use comptoir_kernel::{Amount, CalendarDay, Quantity, Unit};

use super::ArticleId;
use super::channel::{Channel, ChannelId};
use super::channel_costs::{
    ChannelCosts, MissingPackaging, channel_costs_with, channel_costs_without_packaging,
};
use super::full_cost::{FullCost, FullCostCause};
use super::incomplete_cost::{MissingItemReason, NamedToCost};
use super::labour_cost::Labour;
use super::material_cost::{ArticleToCost, CostFault, MissingCost, PricedCost, cost_at, reason_of};
use super::sale::{ArticleToSell, Product, ProductToSell, Sale, SaleId};

/// The purchase price of one piece of an article resold as it is: its article, the piece, and what
/// the piece costs at the unit price of its preferred offer, or why it has no cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasePricePart {
    pub article: NamedToCost<ArticleId>,
    /// One piece, in the unit the article is dosed in.
    pub quantity: Quantity,
    pub priced: Result<PricedCost, MissingItemReason>,
}

impl PurchasePricePart {
    /// What one piece costs; zero when it has no cost.
    pub fn cost(&self) -> Amount {
        self.priced
            .as_ref()
            .map_or_else(|_| Amount::zero(), |priced| priced.cost.clone())
    }
}

/// What a product costs per piece before the costs of a channel: the full cost of a recipe, shared
/// by every channel it is sold on, or the purchase price of an article resold as it is, boxed as it
/// is far larger than a shared pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostBeforeTheChannel {
    Recipe(Arc<FullCost>),
    Article(Box<PurchasePricePart>),
}

impl CostBeforeTheChannel {
    /// What one piece costs before the costs of the channel, with labour or without it, exact.
    fn per_piece(&self, labour: Labour) -> Amount {
        match self {
            Self::Recipe(cost) => cost.total(labour).per_unit.amount().clone(),
            Self::Article(part) => part.cost(),
        }
    }

    /// What it misses, with labour or without it, in the order of its parts.
    fn missing(&self, labour: Labour) -> Vec<ChannelFullCostCause> {
        match self {
            Self::Recipe(cost) => cost
                .total(labour)
                .missing
                .iter()
                .cloned()
                .map(ChannelFullCostCause::Recipe)
                .collect(),
            Self::Article(part) => part
                .priced
                .as_ref()
                .err()
                .map(|reason| ChannelFullCostCause::PurchasePrice {
                    article: part.article.clone(),
                    reason: *reason,
                })
                .into_iter()
                .collect(),
        }
    }
}

/// What makes the full cost of a product on a channel incomplete, with where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelFullCostCause {
    /// A cause of the full cost of the recipe, as it gives it.
    Recipe(FullCostCause),
    /// The article resold as it is has no cost for a piece, for its reason.
    PurchasePrice {
        article: NamedToCost<ArticleId>,
        reason: MissingItemReason,
    },
    /// A packaging the costs of the channel leave out.
    Packaging(MissingPackaging),
}

/// The full cost of one piece on a channel, with labour or without it, and what it misses: empty
/// when it is complete, otherwise it is what the piece costs at least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelFullCostTotal {
    /// The cost of the piece before the channel plus the costs of the channel, exact.
    pub per_piece: Amount,
    /// The causes of the cost before the channel, then each packaging left out.
    pub missing: Vec<ChannelFullCostCause>,
}

impl ChannelFullCostTotal {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

/// The full cost of one piece of a product on a channel, on a day, exact: a screen rounds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelFullCost {
    pub sale_id: SaleId,
    pub product: Product,
    pub channel_id: ChannelId,
    /// The day whose prices and settings it is computed with.
    pub day: CalendarDay,
    pub before_the_channel: CostBeforeTheChannel,
    pub channel_costs: ChannelCosts,
    /// The cost before the channel with its labour, plus the costs of the channel.
    pub with_labour: ChannelFullCostTotal,
    /// The same without the labour of a recipe, its share of the workshop kept; the same as with
    /// labour for an article.
    pub without_labour: ChannelFullCostTotal,
}

impl ChannelFullCost {
    /// The total with labour or without it, as the labour switch says (Q-1006).
    pub fn total(&self, labour: Labour) -> &ChannelFullCostTotal {
        match labour {
            Labour::Included => &self.with_labour,
            Labour::LeftOut => &self.without_labour,
        }
    }
}

/// The full cost of each sale given, in their order, on a day: the full cost per piece of its
/// recipe (`full_costs`, computed on that day, each shared by the sales of its recipe), or the
/// purchase price of one piece of its article at the unit price of its preferred offer
/// (`articles`, as Purchasing gives them to sell, and `prices`, as it gives them to cost, priced
/// that day); plus the costs of its channel for one piece (`channel_costs_of`), with and without
/// labour. A fault when the product, its channel or the article of a packaging is not given, or
/// when the product does not count in pieces, which a sale never holds.
pub fn channel_full_costs_of(
    sales: &[Sale],
    channels: &[Channel],
    full_costs: &[FullCost],
    articles: &[ArticleToSell],
    prices: &[ArticleToCost],
    day: &CalendarDay,
) -> Result<Vec<ChannelFullCost>, CostFault> {
    let channels: HashMap<ChannelId, &Channel> = channels
        .iter()
        .map(|channel| (channel.id(), channel))
        .collect();
    let full_costs: HashMap<_, Arc<FullCost>> = full_costs
        .iter()
        .map(|cost| (cost.recipe_id, Arc::new(cost.clone())))
        .collect();
    let articles: HashMap<ArticleId, &ArticleToSell> = articles
        .iter()
        .map(|article| (article.id, article))
        .collect();
    let prices: HashMap<ArticleId, &ArticleToCost> =
        prices.iter().map(|price| (price.id, price)).collect();
    sales
        .iter()
        .map(|sale| {
            let Some(channel) = channels.get(&sale.channel_id()) else {
                return Err(CostFault::SaleChannelNotGiven { sale: sale.id() });
            };
            let before = match sale.product() {
                Product::Recipe(id) => {
                    let Some(cost) = full_costs.get(&id) else {
                        return Err(CostFault::SoldProductNotGiven { sale: sale.id() });
                    };
                    if cost.with_labour.per_unit.unit() != Unit::Piece {
                        return Err(CostFault::SoldProductNotInPieces { sale: sale.id() });
                    }
                    CostBeforeTheChannel::Recipe(Arc::clone(cost))
                }
                Product::Article(id) => {
                    let (Some(article), Some(price)) = (articles.get(&id), prices.get(&id)) else {
                        return Err(CostFault::SoldProductNotGiven { sale: sale.id() });
                    };
                    if article.unit != Unit::Piece {
                        return Err(CostFault::SoldProductNotInPieces { sale: sale.id() });
                    }
                    CostBeforeTheChannel::Article(Box::new(purchase_price_of(article, price)))
                }
            };
            let channel_costs = channel_costs_with(sale, channel, &articles, &prices)?;
            let (with_labour, without_labour) = (
                total_of(&before, &channel_costs, Labour::Included),
                total_of(&before, &channel_costs, Labour::LeftOut),
            );
            Ok(ChannelFullCost {
                sale_id: sale.id(),
                product: sale.product(),
                channel_id: sale.channel_id(),
                day: *day,
                before_the_channel: before,
                channel_costs,
                with_labour,
                without_labour,
            })
        })
        .collect()
}

/// The full cost of one piece with labour or without it: the cost before the channel plus the
/// costs of the channel, and what both miss, those of the cost before the channel first.
fn total_of(
    before: &CostBeforeTheChannel,
    channel_costs: &ChannelCosts,
    labour: Labour,
) -> ChannelFullCostTotal {
    ChannelFullCostTotal {
        per_piece: before.per_piece(labour).plus(&channel_costs.total),
        missing: before
            .missing(labour)
            .into_iter()
            .chain(
                channel_costs
                    .missing
                    .iter()
                    .cloned()
                    .map(ChannelFullCostCause::Packaging),
            )
            .collect(),
    }
}

/// The full cost one piece of a product not sold on a channel would have there, sold without
/// packaging, on a day, exact (CPT-13.11): what it costs before the channel, plus the flat amount
/// of the channel when one is typed, with and without labour, and what it misses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullCostToSell {
    pub product: Product,
    pub channel_id: ChannelId,
    /// The day whose prices and settings it is computed with.
    pub day: CalendarDay,
    pub before_the_channel: CostBeforeTheChannel,
    /// The flat amount of the channel alone, no packaging being chosen yet.
    pub channel_costs: ChannelCosts,
    pub with_labour: ChannelFullCostTotal,
    /// The same without the labour of a recipe, its share of the workshop kept; the same as with
    /// labour for an article.
    pub without_labour: ChannelFullCostTotal,
}

impl FullCostToSell {
    /// The total with labour or without it, as the labour switch says (Q-1006).
    pub fn total(&self, labour: Labour) -> &ChannelFullCostTotal {
        match labour {
            Labour::Included => &self.with_labour,
            Labour::LeftOut => &self.without_labour,
        }
    }
}

/// The full cost each product given would have on the channel, in their order, on a day, sold
/// there without packaging: the full cost per piece of its recipe (`full_costs`, computed on that
/// day), or the purchase price of one piece of its article (`prices`, priced that day), plus the
/// flat amount of the channel, with and without labour. A fault when the full cost of a recipe or
/// the price of an article is not given, or when a product does not count in pieces, which a
/// product to sell never does.
pub fn full_costs_to_sell_on(
    channel: &Channel,
    products: &[ProductToSell],
    full_costs: &[FullCost],
    prices: &[ArticleToCost],
    day: &CalendarDay,
) -> Result<Vec<FullCostToSell>, CostFault> {
    let full_costs: HashMap<_, Arc<FullCost>> = full_costs
        .iter()
        .map(|cost| (cost.recipe_id, Arc::new(cost.clone())))
        .collect();
    let prices: HashMap<ArticleId, &ArticleToCost> =
        prices.iter().map(|price| (price.id, price)).collect();
    let channel_costs = channel_costs_without_packaging(channel);
    products
        .iter()
        .map(|to_sell| {
            let product = to_sell.product();
            let not_in_pieces = CostFault::ProductToSellNotInPieces { product };
            let before = match to_sell {
                ProductToSell::Recipe(recipe) => {
                    let Some(cost) = full_costs.get(&recipe.id) else {
                        return Err(CostFault::ProductToSellNotGiven { product });
                    };
                    if cost.with_labour.per_unit.unit() != Unit::Piece {
                        return Err(not_in_pieces);
                    }
                    CostBeforeTheChannel::Recipe(Arc::clone(cost))
                }
                ProductToSell::Article(article) => {
                    let Some(price) = prices.get(&article.id) else {
                        return Err(CostFault::ProductToSellNotGiven { product });
                    };
                    if article.unit != Unit::Piece {
                        return Err(not_in_pieces);
                    }
                    CostBeforeTheChannel::Article(Box::new(purchase_price_of(article, price)))
                }
            };
            Ok(FullCostToSell {
                product,
                channel_id: channel.id(),
                day: *day,
                with_labour: total_of(&before, &channel_costs, Labour::Included),
                without_labour: total_of(&before, &channel_costs, Labour::LeftOut),
                before_the_channel: before,
                channel_costs: channel_costs.clone(),
            })
        })
        .collect()
}

/// The purchase price of one piece of an article dosed in pieces, at the unit price of its
/// preferred offer, or why it has none.
fn purchase_price_of(article: &ArticleToSell, price: &ArticleToCost) -> PurchasePricePart {
    let quantity = Quantity::of(1, article.unit);
    let cost = match &price.price {
        Err(reason) => Err(MissingCost::NoUnitPrice(*reason)),
        Ok(unit_price) => cost_at(&quantity, unit_price, &price.conversions),
    };
    PurchasePricePart {
        article: NamedToCost {
            id: article.id,
            name: article.name.clone(),
        },
        quantity,
        priced: cost.map_err(reason_of),
    }
}
