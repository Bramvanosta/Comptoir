use std::future::Future;

use crate::domain::composition::{ArticleFacts, ArticleId, Composition, RecipeId};

/// A recipe's components at any depth, read from Recipes (the app crate fulfils it, CPT-26.19):
/// each with its name as the recipe holds it, its note, its quantity and whether it is on demand,
/// each base with its own composition, and of each recipe its yield, the weight of a piece after
/// baking, its mark without nutrition values and the day of the latest change of its components.
pub trait CompositionsToLabel {
    type Error;

    /// The composition of the recipe; none when no recipe of the station has the identifier.
    fn composition_of(
        &self,
        recipe: RecipeId,
    ) -> impl Future<Output = Result<Option<Composition>, Self::Error>>;
}

/// The facts of articles, read from Purchasing (the app crate fulfils it, CPT-26.19): an article's
/// allergens and its traces, the day of their latest change, its values per 100 g and the
/// conversions its cost converts with. CPT-26.8 extends them with its name on the label.
pub trait ArticleFactsToLabel {
    type Error;

    /// The facts of each article of the station among those given, in any order; an article the
    /// station does not have is left out.
    fn facts_of_articles(
        &self,
        articles: &[ArticleId],
    ) -> impl Future<Output = Result<Vec<ArticleFacts>, Self::Error>>;
}
