use std::future::Future;

use comptoir_journal::Entries;

use crate::domain::article::ArticleId;

/// The components of the recipes that name an article, pointed at another article through the
/// stores `S` of the write unit that merges two articles, under the lock the unit holds on both.
/// What reads them is `ArticleUses::uses_as_an_ingredient`; this port writes them. A port beside
/// the stores, not one of them, as `ArticleUses` is: Recipes keeps the components and the app crate
/// composes the two (CPT-15.10), so that Purchasing never names Recipes.
pub trait ArticleComponents<S> {
    type Error;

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
