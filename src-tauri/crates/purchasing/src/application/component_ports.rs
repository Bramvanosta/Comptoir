use std::future::Future;

use comptoir_journal::Entries;

use crate::domain::article::ArticleId;
use crate::domain::recipe::NamedRecipe;

/// The components of the recipes that name an article, read and pointed at another article through
/// the stores `S` of the write unit that merges two articles, under the lock the unit holds on
/// both. A port beside the stores, not one of them, as `ArticleUses` is: Recipes keeps the
/// components and the app crate composes the two (CPT-15.10), so that Purchasing never names
/// Recipes.
pub trait ArticleComponents<S> {
    type Error;

    /// The recipes one of whose components names the article, each once, in no order that is
    /// promised: none when no component does.
    fn recipes_holding(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// Points every component that names the article `from` at the article `to`, its quantity,
    /// its note and the offer it is pinned on kept, and records the change of each in the entries
    /// of the unit, as Recipes journals the change of a component.
    fn point_components_at(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        from: ArticleId,
        to: ArticleId,
    ) -> impl Future<Output = Result<(), Self::Error>>;
}
