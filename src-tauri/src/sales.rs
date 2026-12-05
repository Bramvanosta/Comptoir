//! Where a recipe or an article is sold, as Recipes and Purchasing ask it before they delete it,
//! change the yield of a recipe, or make an article packaging or dosed in a mass or a volume
//! (CPT-13.2), and where an article is packaging, as Purchasing asks it before it deletes it or
//! changes its type or its unit (CPT-13.4). Until CPT-13.9 composes the sales Profitability keeps
//! on SQLite (CPT-13.7), which no operation writes before CPT-13.8, nothing is sold anywhere: every
//! deletion and every change goes on as in M1.

use std::marker::PhantomData;

use comptoir_purchasing::ArticleSales;
use comptoir_recipes::RecipeSales;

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
