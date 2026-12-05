use std::future::Future;

use comptoir_icons::IconKey;
use comptoir_kernel::Unit;

use crate::domain::ingredient::{
    Article, ArticleId, ArticleType, ArticleVariant, OfferId, VariantId,
};

/// An article of Purchasing as a recipe shows it beside a component: its identifier, its name as
/// it is written, its type and its icon, which the line of the component shows, and the unit it is
/// dosed in, and its variants, which a line asking for one names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub id: ArticleId,
    pub name: String,
    pub r#type: ArticleType,
    pub unit: Unit,
    pub icon: IconKey,
    pub variants: Vec<ArticleVariant>,
}

impl Ingredient {
    /// The name of its variant that has the identifier; none for one it does not have.
    pub fn variant_name(&self, id: VariantId) -> Option<&str> {
        self.variants
            .iter()
            .find(|variant| variant.id == id)
            .map(|variant| variant.name.as_str())
    }
}

impl From<&Article> for Ingredient {
    fn from(article: &Article) -> Self {
        Self {
            id: article.id,
            name: article.name.clone(),
            r#type: article.r#type,
            unit: article.unit,
            icon: article.icon,
            variants: article.variants.clone(),
        }
    }
}

/// The articles of Purchasing as a recipe asks for them when it writes a component, read through
/// the stores `S` of the write unit. A port beside the stores, not one of them: Purchasing fulfils
/// it and the app crate composes the two on a type of its own (CPT-07.31), so that Recipes never
/// names Purchasing.
pub trait Ingredients<S> {
    type Error;

    /// The article as it is now, kept from deletion until the unit ends, so that a component never
    /// lacks its article. None when no article has the identifier.
    fn find_article_kept_from_deletion(
        &self,
        stores: &mut S,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// The article a component of the recipe read for a change is a quantity of, as it is now. It
    /// fails when no article has the identifier: the component keeps it from deletion, so only a
    /// store kept corrupted meets it.
    fn article_of_component(
        &self,
        stores: &mut S,
        id: ArticleId,
    ) -> impl Future<Output = Result<Article, Self::Error>>;

    /// Whether the offer is one of the article, kept from deletion until the unit ends, so that an
    /// ingredient is never pinned on an offer deleted meanwhile.
    fn offer_of_article_kept_from_deletion(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Whether the variant is one of the article, kept from deletion until the unit ends, so that
    /// an ingredient never asks for a variant deleted meanwhile.
    fn variant_of_article_kept_from_deletion(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The articles of Purchasing as a recipe shows them beside its components, read outside any
/// write unit. Purchasing fulfils it and the app crate composes it (CPT-07.31): Recipes reads no
/// table of Purchasing itself.
pub trait IngredientReading {
    type Error;

    /// The ingredients the components of a recipe are quantities of, each once, in no order that
    /// is promised, all in one read so that an adapter reads them as they are at one time. It
    /// fails when an identifier has no article: a component keeps its article from deletion, so
    /// only a store kept corrupted meets it.
    fn ingredients_of_components(
        &self,
        ids: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<Ingredient>, Self::Error>>;
}
