//! The margins of the products on the channels, today at the venue: of one product on every
//! channel it is sold on, and of every product sold on one channel, those to look at first. The
//! full costs are read as `channel_full_costs` reads them, with the sales and the channels they
//! were read with, and the venue, which says whether VAT applies, through its port.

use comptoir_kernel::Refusal;

use super::channel_full_costs::{
    ChannelFullCostPorts, FullCostsWithTheirSales, RecipesToRead,
    full_costs_of_product_with_their_sales, full_costs_of_the_sales,
    full_costs_on_channel_with_their_sales,
};
use super::channel_ports::ChannelReading;
use super::fixed_charge_ports::FixedChargeReading;
use super::kwh_price_ports::KwhPriceReading;
use super::recipe_costs::{ArticlesToCost, CostReadFailure, RecipesToCost};
use super::sale_ports::{ProductToSellReading, SaleReading};
use super::venue::NO_VENUE_MESSAGE;
use super::venue_ports::VenueReading;
use super::work_setting_ports::WorkSettingReading;
use crate::domain::channel::{ChannelId, unknown_channel_message};
use crate::domain::counted_parts::CountedParts;
use crate::domain::margin::{Margin, margins_of};
use crate::domain::material_cost::CostFault;
use crate::domain::sale::{Product, ProductToSell, Sale, SaleOutcome};

/// What the margins are read through: the ports of the full costs on the channels, and the venue.
pub struct MarginPorts<'a, R, A, C, S, K, H, L, P, V> {
    pub full_costs: ChannelFullCostPorts<'a, R, A, C, S, K, H, L, P>,
    pub venue: &'a V,
}

/// The margin of each full cost read, at the venue; none read for no full cost, and a station
/// without a venue yet refused as such, since whether VAT applies is not known.
async fn margins_with<V>(
    venue: &V,
    (costs, sales, channels): FullCostsWithTheirSales,
) -> Result<Result<Vec<Margin>, Refusal<SaleOutcome>>, CostReadFailure<V::Error>>
where
    V: VenueReading,
{
    if costs.is_empty() {
        return Ok(Ok(Vec::new()));
    }
    let Some(venue) = venue.find_venue().await.map_err(CostReadFailure::Reading)? else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::NoVenue,
            message: NO_VENUE_MESSAGE.to_string(),
        }));
    };
    let margins = margins_of(costs, &sales, &channels, &venue).map_err(CostReadFailure::Fault)?;
    Ok(Ok(margins))
}

/// The margin of one piece of a product on every channel it is sold on, today at the venue, in the
/// order the channels were created, each on any parts counted; none for a product sold
/// nowhere. A station without a venue yet is refused as such.
pub async fn read_margins_of_product<R, A, C, S, K, H, L, P, V>(
    ports: MarginPorts<'_, R, A, C, S, K, H, L, P, V>,
    product: Product,
) -> Result<Result<Vec<Margin>, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
    V: VenueReading<Error = R::Error>,
{
    let read = full_costs_of_product_with_their_sales(&ports.full_costs, product).await?;
    margins_with(ports.venue, read).await
}

/// The margin of one piece of every product sold on a channel, today at the venue, each with and
/// on the parts counted chosen when its total is asked: first those to look at on the parts
/// counted given (under the target, their cost incomplete, or their VAT rate missing), then the others, each in
/// the order the products of a channel are listed; none for a channel nothing is sold on. A
/// channel none has is refused, and a station without a venue yet.
pub async fn read_margins_on_channel<R, A, C, S, K, H, L, P, V>(
    ports: MarginPorts<'_, R, A, C, S, K, H, L, P, V>,
    channel_id: ChannelId,
    counted: CountedParts,
) -> Result<Result<Vec<Margin>, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
    V: VenueReading<Error = R::Error>,
{
    let read = match full_costs_on_channel_with_their_sales(&ports.full_costs, channel_id).await? {
        Ok(read) => read,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let margins = match margins_with(ports.venue, read).await? {
        Ok(margins) => margins,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let (mut to_look_at, others): (Vec<Margin>, Vec<Margin>) = margins
        .into_iter()
        .partition(|margin| margin.is_to_look_at(counted));
    to_look_at.extend(others);
    Ok(Ok(to_look_at))
}

/// The margin one piece of a product would have on a channel sold as the sale given says, today at
/// the venue, on any parts counted, the sale kept nowhere: what a person types before
/// selling or changing a sale (CPT-14.7). Its price, its VAT rate of its own and its packaging are
/// those of the sale, whatever the product is sold at there now. A channel none has is refused,
/// then a product that may not be sold, then an article of its packaging that may not pack it, in
/// its order, then a station without a venue yet.
pub async fn read_margin_of_a_sale<R, A, C, S, K, H, L, P, V>(
    ports: MarginPorts<'_, R, A, C, S, K, H, L, P, V>,
    sale: Sale,
) -> Result<Result<Margin, Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
    H: ChannelReading<Error = R::Error>,
    L: SaleReading<Error = R::Error>,
    P: ProductToSellReading<Error = R::Error>,
    V: VenueReading<Error = R::Error>,
{
    let channels = ports.full_costs.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    if !channels
        .iter()
        .any(|channel| channel.id() == sale.channel_id())
    {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(sale.channel_id()),
        }));
    }
    if let Err(refusal) = may_be_sold_as(&ports.full_costs, &sale).await? {
        return Ok(Err(refusal));
    }
    let recipes = match sale.product() {
        Product::Recipe(id) => RecipesToRead::Below(id),
        Product::Article(_) => RecipesToRead::Every,
    };
    let sale_id = sale.id();
    let sales = vec![sale];
    let (costs, _) = full_costs_of_the_sales(&ports.full_costs, &sales, &channels, recipes).await?;
    let margins = match margins_with(ports.venue, (costs, sales, channels)).await? {
        Ok(margins) => margins,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let margin = margins.into_iter().next().ok_or(CostReadFailure::Fault(
        CostFault::MarginSaleNotGiven { sale: sale_id },
    ))?;
    Ok(Ok(margin))
}

/// Whether the product of the sale may be sold, then whether each article of its packaging may
/// pack it, in its order, as a sale kept would be judged.
async fn may_be_sold_as<R, A, C, S, K, H, L, P>(
    ports: &ChannelFullCostPorts<'_, R, A, C, S, K, H, L, P>,
    sale: &Sale,
) -> Result<Result<(), Refusal<SaleOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    P: ProductToSellReading<Error = R::Error>,
{
    let packing = sale
        .packaging()
        .iter()
        .map(|packaging| Product::Article(packaging.article_id));
    let named: Vec<Product> = std::iter::once(sale.product()).chain(packing).collect();
    let products = ports.products.products_to_sell(&named);
    let products = products.await.map_err(CostReadFailure::Reading)?;
    let find = |product: Product| products.iter().find(|found| found.product() == product);
    if let Some(Err(refusal)) = find(sale.product()).map(ProductToSell::may_be_sold) {
        return Ok(Err(refusal));
    }
    for packaging in sale.packaging() {
        if let Some(ProductToSell::Article(article)) = find(Product::Article(packaging.article_id))
            && let Err(refusal) = article.may_pack()
        {
            return Ok(Err(refusal));
        }
    }
    Ok(Ok(()))
}
