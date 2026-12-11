//! The full costs and the margins at another price, today at the venue: what making another offer
//! preferred would change, what a price's last change did, what a request that changes prices
//! would change. Read through the ports of the margins, each once whatever the number of recipes,
//! articles and offers changed.

use comptoir_kernel::Refusal;

use super::channel_ports::ChannelReading;
use super::fixed_charge_ports::FixedChargeReading;
use super::full_costs::settings_to_cost;
use super::kwh_price_ports::KwhPriceReading;
use super::margins::MarginPorts;
use super::recipe_costs::{ArticlesToCost, CostReadFailure, RecipesToCost};
use super::sale_ports::{ProductToSellReading, SaleReading};
use super::venue::NO_VENUE_MESSAGE;
use super::venue_ports::VenueReading;
use super::work_setting_ports::WorkSettingReading;
use crate::domain::costs_at_another_price::{
    CostsAtAnotherPrice, CostsAtAnotherPriceOutcome, CostsToCompare, PricesToChange, SalesToCost,
    SideOfThePricesGiven, articles_at_another_price, costs_at_another_price, recipes_reaching,
};
use crate::domain::labour_cost::Labour;
use crate::domain::sale::{ArticleToSell, Product, ProductToSell, Sale};

/// The prices to change, which side of the change they are, today's prices being the other, and
/// whether labour counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostsAtAnotherPriceRequest {
    pub prices: PricesToChange,
    pub side: SideOfThePricesGiven,
    pub labour: Labour,
}

/// The full costs per unit of the recipes that reach an article whose price changes, at any depth,
/// each once, and the margins of their products on each channel they are sold on, before and
/// after the change, today at the venue, with labour or without it as asked, the margins the
/// change lowered under their target or raised to it told. A component pinned on an offer costs at
/// that offer on both sides. An offer no article has is refused, then a station without a venue
/// yet when a recipe costed is sold. Nothing more than the recipes and the articles is read when
/// no recipe reaches the articles changed; otherwise the settings, the channels, the sales of each
/// channel, the articles of their packaging and the venue once each, whatever the number of
/// recipes, articles and offers changed.
pub async fn read_costs_at_another_price<R, A, C, S, K, H, L, P, V>(
    ports: MarginPorts<'_, R, A, C, S, K, H, L, P, V>,
    request: CostsAtAnotherPriceRequest,
) -> Result<
    Result<CostsAtAnotherPrice, Refusal<CostsAtAnotherPriceOutcome>>,
    CostReadFailure<R::Error>,
>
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
    let CostsAtAnotherPriceRequest {
        prices,
        side,
        labour,
    } = request;
    let ports_of_costs = &ports.full_costs.costs;
    let day = ports_of_costs.station_time.today();
    let recipes = ports_of_costs.recipes.every_recipe_to_cost();
    let recipes = recipes.await.map_err(CostReadFailure::Reading)?;
    let today = ports_of_costs.articles.every_article_to_cost();
    let today = today.await.map_err(CostReadFailure::Reading)?;
    let at_another_price = match articles_at_another_price(&today, &prices) {
        Ok(at_another_price) => at_another_price,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let reaching = recipes_reaching(&recipes, &at_another_price.changed);
    if reaching.is_empty() {
        return Ok(Ok(CostsAtAnotherPrice::none(labour)));
    }
    let settings = settings_to_cost(ports_of_costs).await?;
    let channels = ports.full_costs.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    let mut sales: Vec<Sale> = Vec::new();
    for channel in &channels {
        let on_channel = ports.full_costs.sales.sales_on_channel(channel.id());
        let on_channel = on_channel.await.map_err(CostReadFailure::Reading)?;
        sales.extend(on_channel.into_iter().filter(|sale| match sale.product() {
            Product::Recipe(id) => reaching.contains(&id),
            Product::Article(_) => false,
        }));
    }
    let (packaging, venue) = if sales.is_empty() {
        (Vec::new(), None)
    } else {
        let packaging = packaging_of(&ports, &sales).await?;
        let venue = ports.venue.find_venue();
        let Some(venue) = venue.await.map_err(CostReadFailure::Reading)? else {
            return Ok(Err(Refusal {
                outcome: CostsAtAnotherPriceOutcome::NoVenue,
                message: NO_VENUE_MESSAGE.to_string(),
            }));
        };
        (packaging, Some(venue))
    };
    let inputs = CostsToCompare {
        recipes: &recipes,
        today: &today,
        at_another_price: &at_another_price,
        side,
        settings: &settings,
        day: &day,
        sales: venue.as_ref().map(|venue| SalesToCost {
            sales: &sales,
            channels: &channels,
            packaging: &packaging,
            venue,
        }),
    };
    let costs =
        costs_at_another_price(&inputs, &reaching, labour).map_err(CostReadFailure::Fault)?;
    Ok(Ok(costs))
}

/// The articles of the packaging of the sales, as Purchasing gives them to sell, in one read;
/// none read when no sale is packed.
async fn packaging_of<R, A, C, S, K, H, L, P, V>(
    ports: &MarginPorts<'_, R, A, C, S, K, H, L, P, V>,
    sales: &[Sale],
) -> Result<Vec<ArticleToSell>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    P: ProductToSellReading<Error = R::Error>,
{
    let mut named: Vec<Product> = Vec::new();
    for packaging in sales.iter().flat_map(Sale::packaging) {
        let article = Product::Article(packaging.article_id);
        if !named.contains(&article) {
            named.push(article);
        }
    }
    if named.is_empty() {
        return Ok(Vec::new());
    }
    let products = ports.full_costs.products.products_to_sell(&named);
    let products = products.await.map_err(CostReadFailure::Reading)?;
    Ok(products
        .into_iter()
        .filter_map(|product| match product {
            ProductToSell::Article(article) => Some(article),
            ProductToSell::Recipe(_) => None,
        })
        .collect())
}
