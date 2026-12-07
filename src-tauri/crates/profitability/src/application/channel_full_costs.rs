//! The full costs of the products on the channels, today at the venue: of one product on every
//! channel it is sold on, and of every product sold on one channel. The sales and the channels are
//! read through their ports, the products sold and the articles of their packaging through the port
//! of the products to sell, the recipes, the articles to cost and the settings of the venue through
//! the ports of the full costs. And the full cost the products not sold on a channel would have
//! there, among those given (CPT-13.11).

use comptoir_kernel::Refusal;

use super::channel_ports::ChannelReading;
use super::fixed_charge_ports::FixedChargeReading;
use super::full_costs::{FullCostPorts, settings_to_cost};
use super::kwh_price_ports::KwhPriceReading;
use super::recipe_costs::{ArticlesToCost, CostReadFailure, RecipesToCost};
use super::sale_ports::{ProductToSellReading, SaleReading};
use super::sales::in_the_order_of_products;
use super::work_setting_ports::WorkSettingReading;
use crate::domain::RecipeId;
use crate::domain::channel::{Channel, ChannelId, unknown_channel_message};
use crate::domain::channel_full_cost::{
    ChannelFullCost, FullCostToSell, channel_full_costs_of, full_costs_to_sell_on,
};
use crate::domain::full_cost::full_costs_of;
use crate::domain::material_cost::RecipeToCost;
use crate::domain::sale::{ArticleToSell, Product, ProductToSell, Sale, SaleOutcome};

/// What the full costs on the channels are read through: the ports of the full costs of the
/// recipes, the channels, the sales, and the products to sell, which give the unit an article sold
/// or packing is dosed in.
pub struct ChannelFullCostPorts<'a, R, A, C, S, K, H, L, P> {
    pub costs: FullCostPorts<'a, R, A, C, S, K>,
    pub channels: &'a H,
    pub sales: &'a L,
    pub products: &'a P,
}

/// Which recipes are read to cost the recipes sold: every recipe, for the products of a channel,
/// so that the reads do not grow with them; or one recipe with every recipe it holds.
pub(super) enum RecipesToRead {
    Every,
    Below(RecipeId),
}

/// The full cost of each sale given, today at the venue, in their order. Nothing more is read for
/// no sale; neither the recipes nor the settings of the venue when no recipe is sold.
pub(super) async fn full_costs_of_the_sales<R, A, C, S, K, H, L, P>(
    ports: &ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    sales: &[Sale],
    channels: &[Channel],
    recipes: RecipesToRead,
) -> Result<(Vec<ChannelFullCost>, Vec<ProductToSell>), CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
{
    if sales.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let day = ports.costs.station_time.today();
    let mut named: Vec<Product> = Vec::new();
    for sale in sales {
        let packing = sale
            .packaging()
            .iter()
            .map(|packaging| Product::Article(packaging.article_id));
        for product in std::iter::once(sale.product()).chain(packing) {
            if !named.contains(&product) {
                named.push(product);
            }
        }
    }
    let products = ports.products.products_to_sell(&named);
    let products = products.await.map_err(CostReadFailure::Reading)?;
    let prices = ports.costs.articles.every_article_to_cost();
    let prices = prices.await.map_err(CostReadFailure::Reading)?;
    let full_costs = if sales
        .iter()
        .any(|sale| matches!(sale.product(), Product::Recipe(_)))
    {
        let recipes = recipes_to_cost(&ports.costs, recipes).await?;
        let settings = settings_to_cost(&ports.costs).await?;
        full_costs_of(&recipes, &prices, &settings, &day).map_err(CostReadFailure::Fault)?
    } else {
        Vec::new()
    };
    let articles: Vec<ArticleToSell> = products
        .iter()
        .filter_map(|product| match product {
            ProductToSell::Article(article) => Some(article.clone()),
            ProductToSell::Recipe(_) => None,
        })
        .collect();
    let costs = channel_full_costs_of(sales, channels, &full_costs, &articles, &prices, &day)
        .map_err(CostReadFailure::Fault)?;
    Ok((costs, products))
}

async fn recipes_to_cost<R, A, C, S, K>(
    ports: &FullCostPorts<'_, R, A, C, S, K>,
    recipes: RecipesToRead,
) -> Result<Vec<RecipeToCost>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
{
    match recipes {
        RecipesToRead::Every => {
            let read = ports.recipes.every_recipe_to_cost();
            read.await.map_err(CostReadFailure::Reading)
        }
        RecipesToRead::Below(id) => {
            let read = ports.recipes.recipe_to_cost_with_every_recipe_below(id);
            Ok(read
                .await
                .map_err(CostReadFailure::Reading)?
                .unwrap_or_default())
        }
    }
}

/// The full cost of one piece of a product on every channel it is sold on, today at the venue, in
/// the order the channels were created, each with and without labour and with what it misses;
/// none for a product sold nowhere, for which nothing else is read. A recipe is costed once
/// whatever the channels.
pub async fn read_full_costs_of_product<R, A, C, S, K, H, L, P>(
    ports: ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    product: Product,
) -> Result<Vec<ChannelFullCost>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
{
    let (costs, _, _) = full_costs_of_product_with_their_sales(&ports, product).await?;
    Ok(costs)
}

/// What a full cost of a product on a channel is computed from and its result: the full costs of
/// the sales, the sales and the channels read for them.
pub(super) type FullCostsWithTheirSales = (Vec<ChannelFullCost>, Vec<Sale>, Vec<Channel>);

/// The full costs of `read_full_costs_of_product`, with the sales and the channels read for them;
/// none of either for a product sold nowhere.
pub(super) async fn full_costs_of_product_with_their_sales<R, A, C, S, K, H, L, P>(
    ports: &ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    product: Product,
) -> Result<FullCostsWithTheirSales, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
{
    let sales = ports.sales.sales_of_product(product);
    let mut sales = sales.await.map_err(CostReadFailure::Reading)?;
    if sales.is_empty() {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    let channels = ports.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    sales.sort_by_key(|sale| {
        channels
            .iter()
            .position(|channel| channel.id() == sale.channel_id())
    });
    let recipes = match product {
        Product::Recipe(id) => RecipesToRead::Below(id),
        Product::Article(_) => RecipesToRead::Every,
    };
    let (costs, _) = full_costs_of_the_sales(ports, &sales, &channels, recipes).await?;
    Ok((costs, sales, channels))
}

/// The full cost of one piece of every product sold on a channel, today at the venue, in the order
/// the products of a channel are listed (`read_products_of_channel`), each with and without labour
/// and with what it misses; none for a channel nothing is sold on. A channel none has is refused.
/// Every recipe is read once, so that the reads do not grow with the products.
pub async fn read_full_costs_on_channel<R, A, C, S, K, H, L, P>(
    ports: ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    channel_id: ChannelId,
) -> Result<Result<Vec<ChannelFullCost>, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
{
    let read = full_costs_on_channel_with_their_sales(&ports, channel_id).await?;
    Ok(read.map(|(costs, _, _)| costs))
}

/// The full costs of `read_full_costs_on_channel`, in its order, with the sales and the channels
/// read for them.
pub(super) async fn full_costs_on_channel_with_their_sales<R, A, C, S, K, H, L, P>(
    ports: &ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    channel_id: ChannelId,
) -> Result<Result<FullCostsWithTheirSales, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
{
    let channels = ports.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    if !channels.iter().any(|channel| channel.id() == channel_id) {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(channel_id),
        }));
    }
    let sales = ports.sales.sales_on_channel(channel_id);
    let sales = sales.await.map_err(CostReadFailure::Reading)?;
    let (costs, products) =
        full_costs_of_the_sales(ports, &sales, &channels, RecipesToRead::Every).await?;
    let mut listed: Vec<(Option<&ProductToSell>, ChannelFullCost)> = costs
        .into_iter()
        .map(|cost| {
            let product = products
                .iter()
                .find(|product| product.product() == cost.product);
            (product, cost)
        })
        .collect();
    listed.sort_by(|(first, _), (second, _)| match (first, second) {
        (Some(first), Some(second)) => in_the_order_of_products(first, second),
        (first, second) => first.is_none().cmp(&second.is_none()),
    });
    let costs = listed.into_iter().map(|(_, cost)| cost).collect();
    Ok(Ok((costs, sales, channels)))
}

/// What the full costs of the products to sell on a channel are read through: the ports of the
/// full costs of the recipes, the channels, and the sales.
pub struct FullCostsToSellPorts<'a, R, A, C, S, K, H, L> {
    pub costs: FullCostPorts<'a, R, A, C, S, K>,
    pub channels: &'a H,
    pub sales: &'a L,
}

/// The products given that may be sold on the channel and are not sold there yet, each with the
/// full cost one piece would have there today at the venue, sold without packaging, with and
/// without labour and with what it misses, in the order given (CPT-13.11): a recipe whose yield is
/// a number of pieces, or an article dosed in pieces that is not packaging (Q-1102). A channel none
/// has is refused. Nothing more is read when none is left; neither the recipes nor the settings of
/// the venue when no recipe is; otherwise every recipe and every article once, whatever their
/// number.
pub async fn read_full_costs_to_sell_on<R, A, C, S, K, H, L>(
    ports: FullCostsToSellPorts<'_, R, A, C, S, K, H, L>,
    channel_id: ChannelId,
    products: &[ProductToSell],
) -> Result<Result<Vec<FullCostToSell>, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
{
    let channels = ports.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    let Some(channel) = channels.iter().find(|channel| channel.id() == channel_id) else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(channel_id),
        }));
    };
    let sales = ports.sales.sales_on_channel(channel_id);
    let sales = sales.await.map_err(CostReadFailure::Reading)?;
    let to_sell: Vec<ProductToSell> = products
        .iter()
        .filter(|product| product.may_be_sold().is_ok())
        .filter(|product| !sales.iter().any(|sale| sale.product() == product.product()))
        .cloned()
        .collect();
    if to_sell.is_empty() {
        return Ok(Ok(Vec::new()));
    }
    let day = ports.costs.station_time.today();
    let prices = ports.costs.articles.every_article_to_cost();
    let prices = prices.await.map_err(CostReadFailure::Reading)?;
    let full_costs = if to_sell
        .iter()
        .any(|product| matches!(product, ProductToSell::Recipe(_)))
    {
        let recipes = recipes_to_cost(&ports.costs, RecipesToRead::Every).await?;
        let settings = settings_to_cost(&ports.costs).await?;
        full_costs_of(&recipes, &prices, &settings, &day).map_err(CostReadFailure::Fault)?
    } else {
        Vec::new()
    };
    let costs = full_costs_to_sell_on(channel, &to_sell, &full_costs, &prices, &day)
        .map_err(CostReadFailure::Fault)?;
    Ok(Ok(costs))
}
