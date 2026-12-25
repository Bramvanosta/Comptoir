//! Labelling ("Étiquetage"): what the labels, the screens and the papers say of a recipe, computed
//! from its composition at any depth and from the facts of the articles it reaches, read through
//! ports the app crate fulfils from Recipes and Purchasing (CPT-26.19). It stores nothing. A
//! recipe's allergens (CPT-26.5): those it contains in the order of Annex II of Regulation (EU)
//! 1169/2011, gluten with its cereals and fruits à coque with their nuts, each with the components
//! that bring it and the articles that carry it; its traces, less what it contains; what it does
//! not contain, said under what is to complete; each component's allergens; the articles to
//! complete; and its day. A recipe's nutrition values (CPT-26.6): its batch, what each component
//! brings, its values per 100 g and per piece, its energy by Annex XIV, each exact and written by
//! the rounding of table 4 of the guidance of the Commission of December 2012. A recipe's list of
//! ingredients (CPT-26.8): its parts in decreasing weight, each base followed by its own in
//! brackets at any depth, written as runs, bold where the name on the label marks a word or where
//! the allergens of an article whose name marks none are added; the parts without a weight, last,
//! and the articles to complete.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::ingredients_list::read_ingredients_list;
pub use application::ports::{ArticleFactsToLabel, CompositionsToLabel};
pub use application::recipe_allergens::{LabellingPorts, read_recipe_allergens};
pub use application::recipe_values::read_recipe_values;
pub use domain::allergen::{
    Allergen, ArticleAllergens, Cereal, NamedAllergen, Nut, TypedAllergens,
};
pub use domain::composition::{
    ArticleFacts, ArticleId, ComponentContent, ComponentId, ComponentToLabel, Composition,
    LabelName, LabelPart, RecipeId,
};
pub use domain::ingredients_list::{
    IngredientPart, IngredientsList, NameOnTheLabel, PartWithoutWeight, Run,
};
pub use domain::recipe_allergens::{
    ArticleNamed, BroughtBy, ComponentAllergens, ContainedAllergen, RecipeAllergens, RecipeTrace,
};
pub use domain::recipe_values::{
    ComponentValues, Counted, CountedForNothing, DrawnValues, PerHundredGrams, RecipeValues,
};
pub use domain::values::{
    Nutrient, NutritionValues, WrittenValues, written_grams, written_kcal, written_kj,
};
