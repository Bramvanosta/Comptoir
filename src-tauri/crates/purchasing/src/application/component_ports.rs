use std::future::Future;

use comptoir_journal::Entries;
use comptoir_kernel::{Conversion, Dimension, Unit};

use super::article_ports::ArticleUse;
use crate::domain::article::ArticleId;

/// A recipe one of whose components names an article in a quantity that does not convert to the
/// unit of another article: the recipe, and the dimension of that quantity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantityNotConverting {
    pub recipe: ArticleUse,
    pub from: Dimension,
}

/// The components of the recipes that name an article, as a merge of two articles reads and points
/// them through the stores `S` of its unit, under the lock the unit holds on both, or through the
/// stores of the read transaction of its preview. What reads the recipes that use an article is
/// `ArticleUses::uses_as_an_ingredient`. A port beside the stores, not one of them, as
/// `ArticleUses` is: Recipes keeps the components, Profitability converts their quantities, and the
/// app crate composes them (CPT-15.10, CPT-15.17), so that Purchasing never names either.
pub trait ArticleComponents<S> {
    type Error;

    /// The recipes one of whose components names the article `article_id` in a quantity that does
    /// not convert to `unit` with the conversions given, those of the article a merge keeps, as
    /// the cost of a recipe converts a quantity to the unit of its price: each component with the
    /// dimension of its quantity, in no order that is promised; none when every quantity converts.
    fn quantities_not_converting(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        unit: Unit,
        conversions: &[Conversion],
    ) -> impl Future<Output = Result<Vec<QuantityNotConverting>, Self::Error>>;

    /// Points every component that names the article `from` at the article `to`, and nothing else:
    /// every other field of each is kept (glossary, "Component"), its recipe, its quantity, its
    /// note, its loss, the offer it is pinned on, the variant it asks for, whether it is on demand
    /// and its position. Records the change of each in the entries of the unit, as Recipes
    /// journals the change of a component, an entry that holds `articleId` from `from` to `to`.
    fn point_components_at(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        from: ArticleId,
        to: ArticleId,
    ) -> impl Future<Output = Result<(), Self::Error>>;
}
