//! Where a recipe or an article is sold, as Recipes and Purchasing ask it before they delete it,
//! change the yield of a recipe, or make an article packaging or dosed in a mass or a volume
//! (CPT-13.2), and where an article is packaging, as Purchasing asks it before it deletes it or
//! changes its type or its unit (CPT-13.4): read from the sales of Profitability through the
//! stores of the unit that deletes or changes it (`SalesOfProfitability`, CPT-13.9), under its
//! write lock, so that a sale or a packaging made meanwhile is either met there or meets the
//! recipe or the article as that unit leaves it. The sales of a recipe are copied onto its copy
//! in the unit that duplicates it (CPT-13.6). Recipes and Purchasing never name Profitability:
//! a channel is restated here in the words of each.
//!
//! The products to sell as Profitability asks them of Recipes and Purchasing in the unit that sells
//! a product or packs it (CPT-13.8): a recipe with its name and the unit of its yield, an article
//! with its name, its type and the unit it is dosed in, each read for a change through the stores
//! of that unit, so that the write lock of the unit keeps it as it is read until the unit ends.

use comptoir_journal::Entries;
use comptoir_kernel::IdGenerator;
use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, Channel, ChannelRepository, Product, ProductToSell,
    ProductsToSell, RecipeToSell, SaleRepository, copy_sales_in_a_unit,
};
use comptoir_purchasing::{ArticleRepository, ArticleSales, ArticleType};
use comptoir_recipes::{RecipeRepository, RecipeSales, SalesNotCopied};
use comptoir_sqlite::SqliteStores;
use uuid::Uuid;

use crate::purchasing::SqliteFailure;
use crate::recipes::RecipesAndPurchasing;

/// The sales of Profitability as Recipes and Purchasing read them, through the stores `S` of the
/// unit that deletes or changes a recipe or an article: the channels it is sold on, and those an
/// article packs a product on, each by its identifier and its name as it is written now.
#[derive(Debug, Clone, Copy, Default)]
pub struct SalesOfProfitability;

/// A channel of Profitability by its identifier and its name, as Recipes names it.
fn as_recipes_name_it(channel: &Channel) -> comptoir_recipes::NamedChannel {
    comptoir_recipes::NamedChannel {
        id: Uuid::from(channel.id()).into(),
        name: channel.name().value().to_string(),
    }
}

/// A channel of Profitability by its identifier and its name, as Purchasing names it.
fn as_purchasing_names_it(channel: &Channel) -> comptoir_purchasing::NamedChannel {
    comptoir_purchasing::NamedChannel {
        id: Uuid::from(channel.id()).into(),
        name: channel.name().value().to_string(),
    }
}

impl<S> RecipeSales<S> for SalesOfProfitability
where
    S: SaleRepository + ChannelRepository<Error = <S as SaleRepository>::Error>,
    RecipesAndPurchasing: ProductsToSell<S, Error = <S as SaleRepository>::Error>,
{
    type Error = <S as SaleRepository>::Error;

    async fn channels_selling_recipe(
        &self,
        stores: &mut S,
        id: comptoir_recipes::RecipeId,
    ) -> Result<Vec<comptoir_recipes::NamedChannel>, Self::Error> {
        let product = Product::Recipe(Uuid::from(id).into());
        let channels = stores.channels_selling_for_change(product).await?;
        Ok(channels.iter().map(as_recipes_name_it).collect())
    }

    /// The sales of the original copied onto the copy by Profitability (`copy_sales_in_a_unit`),
    /// the copy read as a product to sell through the same stores, kept as the unit holds it.
    async fn copy_sales(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        ids: &dyn IdGenerator,
        original: comptoir_recipes::RecipeId,
        copy: comptoir_recipes::RecipeId,
    ) -> Result<Result<(), SalesNotCopied>, Self::Error> {
        let original = Product::Recipe(Uuid::from(original).into());
        let copy = Product::Recipe(Uuid::from(copy).into());
        let copied =
            copy_sales_in_a_unit(stores, entries, &RecipesAndPurchasing, ids, original, copy)
                .await?;
        Ok(copied.map(|_| ()).map_err(|refusal| SalesNotCopied {
            message: refusal.message,
        }))
    }
}

impl<S> ArticleSales<S> for SalesOfProfitability
where
    S: SaleRepository,
{
    type Error = S::Error;

    async fn channels_selling_article(
        &self,
        stores: &mut S,
        id: comptoir_purchasing::ArticleId,
    ) -> Result<Vec<comptoir_purchasing::NamedChannel>, S::Error> {
        let product = Product::Article(Uuid::from(id).into());
        let channels = stores.channels_selling_for_change(product).await?;
        Ok(channels.iter().map(as_purchasing_names_it).collect())
    }

    async fn channels_using_article_as_packaging(
        &self,
        stores: &mut S,
        id: comptoir_purchasing::ArticleId,
    ) -> Result<Vec<comptoir_purchasing::NamedChannel>, S::Error> {
        let channels = stores
            .channels_packed_with_for_change(Uuid::from(id).into())
            .await?;
        Ok(channels.iter().map(as_purchasing_names_it).collect())
    }
}

/// The type of an article of Purchasing, in the words of Profitability.
pub(crate) fn type_to_sell(article_type: ArticleType) -> ArticleTypeToSell {
    match article_type {
        ArticleType::Ingredient => ArticleTypeToSell::Ingredient,
        ArticleType::Packaging => ArticleTypeToSell::Packaging,
        ArticleType::ResoldAsItIs => ArticleTypeToSell::ResoldAsItIs,
    }
}

/// A recipe or an article as the unit that sells or packs it reads it, for a change, so that what
/// Recipes or Purchasing change meanwhile waits for the unit to end.
impl ProductsToSell<SqliteStores> for RecipesAndPurchasing {
    type Error = SqliteFailure;

    async fn find_product_to_sell(
        &self,
        stores: &mut SqliteStores,
        product: Product,
    ) -> Result<Option<ProductToSell>, SqliteFailure> {
        Ok(match product {
            Product::Recipe(id) => stores
                .find_recipe_for_change(Uuid::from(id).into())
                .await?
                .map(|recipe| {
                    ProductToSell::Recipe(RecipeToSell {
                        id,
                        name: recipe.name().value().to_string(),
                        yield_unit: recipe.r#yield().quantity().unit(),
                    })
                }),
            Product::Article(id) => stores
                .find_article_for_change(Uuid::from(id).into())
                .await?
                .map(|article| {
                    ProductToSell::Article(ArticleToSell {
                        id,
                        name: article.name().value().to_string(),
                        article_type: type_to_sell(article.article_type()),
                        unit: article.unit(),
                    })
                }),
        })
    }
}
