//! Where a recipe or an article is sold, as Recipes and Purchasing ask it before they delete it,
//! change the yield of a recipe, or make an article packaging or dosed in a mass or a volume
//! (CPT-13.2), and where an article is packaging, as Purchasing asks it before it deletes it or
//! changes its type or its unit (CPT-13.4). Until CPT-13.9 composes the sales Profitability keeps
//! on SQLite (CPT-13.7) for them, they answer that nothing is sold anywhere: every deletion and
//! every change goes on as in M1.
//!
//! The products to sell as Profitability asks them of Recipes and Purchasing in the unit that sells
//! a product or packs it (CPT-13.8): a recipe with its name and the unit of its yield, an article
//! with its name, its type and the unit it is dosed in, each read for a change through the stores
//! of that unit, so that the write lock of the unit keeps it as it is read until the unit ends.

use std::marker::PhantomData;

use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, Product, ProductToSell, ProductsToSell, RecipeToSell,
};
use comptoir_purchasing::{ArticleRepository, ArticleSales, ArticleType};
use comptoir_recipes::{RecipeRepository, RecipeSales};
use comptoir_sqlite::SqliteStores;
use uuid::Uuid;

use crate::purchasing::SqliteFailure;
use crate::recipes::RecipesAndPurchasing;

/// The sales as Recipes and Purchasing read them until CPT-13.9: none. The error is that of the
/// stores it is asked through, which it never reads.
pub struct SoldOnNoChannel<E>(PhantomData<fn() -> E>);

impl<E> SoldOnNoChannel<E> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<E> Default for SoldOnNoChannel<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, E> RecipeSales<S> for SoldOnNoChannel<E> {
    type Error = E;

    async fn channels_selling_recipe(
        &self,
        _: &mut S,
        _: comptoir_recipes::RecipeId,
    ) -> Result<Vec<comptoir_recipes::NamedChannel>, E> {
        Ok(Vec::new())
    }
}

impl<S, E> ArticleSales<S> for SoldOnNoChannel<E> {
    type Error = E;

    async fn channels_selling_article(
        &self,
        _: &mut S,
        _: comptoir_purchasing::ArticleId,
    ) -> Result<Vec<comptoir_purchasing::NamedChannel>, E> {
        Ok(Vec::new())
    }

    async fn channels_using_article_as_packaging(
        &self,
        _: &mut S,
        _: comptoir_purchasing::ArticleId,
    ) -> Result<Vec<comptoir_purchasing::NamedChannel>, E> {
        Ok(Vec::new())
    }
}

/// The type of an article of Purchasing, in the words of Profitability.
fn type_to_sell(article_type: ArticleType) -> ArticleTypeToSell {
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
