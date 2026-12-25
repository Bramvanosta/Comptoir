//! Labelling ("Étiquetage"): what the labels, the screens and the papers say of a recipe, computed
//! from its composition at any depth and from the facts of the articles it reaches, read through
//! ports the app crate fulfils from Recipes and Purchasing (CPT-26.19). It stores nothing. A
//! recipe's allergens (CPT-26.5): those it contains in the order of Annex II of Regulation (EU)
//! 1169/2011, gluten with its cereals and fruits à coque with their nuts, each with the components
//! that bring it and the articles that carry it; its traces, less what it contains; what it does
//! not contain, said under what is to complete; each component's allergens; the articles to
//! complete; and its day.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::ports::{ArticleFactsToLabel, CompositionsToLabel};
pub use application::recipe_allergens::{LabellingPorts, read_recipe_allergens};
pub use domain::allergen::{
    Allergen, ArticleAllergens, Cereal, NamedAllergen, Nut, TypedAllergens,
};
pub use domain::composition::{
    ArticleFacts, ArticleId, ComponentContent, ComponentId, ComponentToLabel, Composition, RecipeId,
};
pub use domain::recipe_allergens::{
    ArticleNamed, BroughtBy, ComponentAllergens, ContainedAllergen, RecipeAllergens, RecipeTrace,
};
