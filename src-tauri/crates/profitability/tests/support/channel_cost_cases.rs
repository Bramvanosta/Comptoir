//! The channels, the sales and the products to sell of the example data set, as Profitability and
//! Purchasing give them, and the check of a full cost on a channel against its reference case of
//! M2: the costs of the channel line by line, the purchase price of an article resold as it is,
//! and the full cost per piece, rounded to the cent from the exact value, with its bound.

use comptoir_example_data::{
    Bound, ChannelCase, CostPart, ExampleArticleType, ExampleProduct, FullCostCase, example_data,
};
use comptoir_kernel::{Amount, Quantity, Sign, UnitPrice};
use comptoir_profitability::testing::{InMemoryProductsToSell, a_channel, a_sale};
use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, Channel, ChannelCostPart, ChannelFullCost,
    CostBeforeTheChannel, CountedParts, Product, ProductToSell, RecipeToSell, Sale,
};

use super::example_set::example_set_to_cost;
use super::full_cost_cases::shown;

/// The name of the flat amount of a channel among the costs of the channel, as the file writes it.
const FLAT_AMOUNT: &str = "Flat amount per piece";

/// The channels of the example data set, in the order they were created.
pub fn channels_of_the_set() -> Vec<Channel> {
    example_data()
        .channels
        .iter()
        .map(|channel| {
            let mut built = a_channel().with_id(channel.id.into()).named(channel.name);
            if let Some(rate) = &channel.default_vat_rate {
                built = built.with_vat_rate(rate.clone());
            }
            if let Some(amount) = &channel.flat_amount_per_piece {
                built = built.with_flat_amount(amount.clone());
            }
            if let Some(rate) = &channel.target_margin_rate {
                built = built.aiming_at(rate.clone());
            }
            built.build()
        })
        .collect()
}

pub fn product_of(product: ExampleProduct) -> Product {
    match product {
        ExampleProduct::Recipe(id) => Product::Recipe(id.into()),
        ExampleProduct::Article(id) => Product::Article(id.into()),
    }
}

/// The sales of the example data set, each with its packaging.
pub fn sales_of_the_set() -> Vec<Sale> {
    example_data()
        .sales
        .iter()
        .map(|sale| {
            let built = a_sale()
                .with_id(sale.id.into())
                .of(product_of(sale.product))
                .on(sale.channel_id.into())
                .at(sale.price.clone());
            let built = match &sale.vat_rate {
                Some(rate) => built.with_vat_rate(rate.clone()),
                None => built,
            };
            sale.packaging
                .iter()
                .fold(built, |built, packaging| {
                    built.packed_in(
                        packaging.id.into(),
                        packaging.article_id.into(),
                        packaging.quantity_per_piece.clone(),
                    )
                })
                .build()
        })
        .collect()
}

/// The articles of the example data set as Purchasing gives them to sell: their type and the unit
/// they are dosed in.
pub fn articles_of_the_set_to_sell() -> Vec<ArticleToSell> {
    example_data()
        .articles
        .iter()
        .map(|article| ArticleToSell {
            id: article.id.into(),
            name: article.name.to_string(),
            article_type: match article.r#type {
                ExampleArticleType::Ingredient => ArticleTypeToSell::Ingredient,
                ExampleArticleType::Packaging => ArticleTypeToSell::Packaging,
                ExampleArticleType::ResoldAsItIs => ArticleTypeToSell::ResoldAsItIs,
            },
            unit: article.unit,
        })
        .collect()
}

/// The recipes and the articles of the example data set as Recipes and Purchasing give them to
/// sell, the articles priced on the set's today.
pub fn products_of_the_set_to_sell() -> InMemoryProductsToSell {
    let set = example_data();
    let recipes = set.recipes.iter().map(|recipe| {
        ProductToSell::Recipe(RecipeToSell {
            id: recipe.id.into(),
            name: recipe.name.to_string(),
            yield_unit: recipe.r#yield.quantity.unit(),
        })
    });
    let articles = articles_of_the_set_to_sell()
        .into_iter()
        .map(ProductToSell::Article);
    let held = recipes.chain(articles).fold(
        InMemoryProductsToSell::default(),
        InMemoryProductsToSell::holding,
    );
    example_set_to_cost(None)
        .articles
        .into_iter()
        .fold(held, InMemoryProductsToSell::priced)
}

/// A line of the costs of a channel as the test reads it: what, its quantity, its unit price and
/// its cost.
type ChannelCostRow = (String, Option<Quantity>, Option<UnitPrice>, Amount);

fn rows_of(cost: &ChannelFullCost) -> Vec<ChannelCostRow> {
    cost.channel_costs
        .parts
        .iter()
        .map(|part| match part {
            ChannelCostPart::Packaging(packaging) => (
                packaging.article.name.clone(),
                Some(packaging.quantity.clone()),
                Some(packaging.priced.unit_price.clone()),
                packaging.priced.cost.clone(),
            ),
            ChannelCostPart::FlatAmount(amount) => {
                (FLAT_AMOUNT.to_string(), None, None, amount.clone())
            }
        })
        .collect()
}

fn same_quantity(first: Option<&Quantity>, second: Option<&Quantity>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => first.compare(second, None) == Ok(Sign::Zero),
        (first, second) => first.is_none() && second.is_none(),
    }
}

/// Holds that a full cost on a channel has what the case of its product writes on that channel:
/// each cost of the channel, its quantity, its unit price and its cost; for an article resold as it
/// is, its purchase price for one piece; and the full cost per piece with labour, rounded to the
/// cent, at least when it misses something.
#[track_caller]
pub fn assert_channel_cost_as_the_case_writes(
    cost: &ChannelFullCost,
    case: &FullCostCase,
    on: &ChannelCase,
) {
    let rows = rows_of(cost);
    assert_eq!(
        rows.len(),
        on.costs.len(),
        "{} on {}: the costs of the channel",
        case.product,
        on.channel
    );
    for (row, line) in rows.iter().zip(&on.costs) {
        let context = format!("{} on {}, {}", case.product, on.channel, line.cost);
        assert_eq!(row.0, line.cost, "{context}");
        assert!(
            same_quantity(row.1.as_ref(), line.quantity.as_ref()),
            "{context}: the quantity"
        );
        assert_eq!(row.2, line.unit_price, "{context}: the unit price");
        assert_eq!(row.3, line.amount, "{context}: the cost");
    }
    if let CostBeforeTheChannel::Article(part) = &cost.before_the_channel {
        let line = case
            .parts
            .iter()
            .find(|line| line.part == CostPart::PurchasePrice)
            .unwrap_or_else(|| panic!("the purchase price of {}", case.product));
        assert_eq!(part.cost(), line.batch.value, "{}", case.product);
    }
    let total = cost.total(CountedParts::ALL);
    assert_eq!(
        shown(&total.per_piece),
        shown(&on.full_cost.value),
        "{} on {}: the full cost on the channel",
        case.product,
        on.channel
    );
    let bound = if total.is_complete() {
        Bound::Equal
    } else {
        Bound::AtLeast
    };
    assert_eq!(
        bound, on.full_cost.bound,
        "{} on {}",
        case.product, on.channel
    );
}
