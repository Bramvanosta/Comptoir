//! The wire types of the categories of recipes and of the recipes listed by category, in the shape
//! of the JSON of the routes of the TypeScript server they replaced (removed in CPT-07.27).

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::articles::Named;
use super::reading::present;
use super::recipes::ListedRecipe;

/// The colour of a category, one of its set, named after the colour: the interface draws it with
/// the token of the same name (`--hue-gold` for `gold`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum CategoryColour {
    Amber,
    Gold,
    Copper,
    Rose,
    Lavender,
    Green,
    Blue,
    Slate,
}

/// A category of recipes: a group of recipes chosen by the pastry chef, its name as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub colour: CategoryColour,
    /// The key of an icon of the catalogue of the icons, or `layers`, the icon of a base.
    pub icon: String,
}

/// Every category, in its order: a category created comes last, and one is moved to any place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Categories {
    pub categories: Vec<Category>,
}

/// What creates a category, which comes last of the order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct CategoryCreation {
    pub name: String,
    pub colour: CategoryColour,
    pub icon: String,
}

/// What changes a category: only the fields given change. Its place is changed by moving it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct CategoryChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = CategoryColour, optional)]
    pub colour: Option<CategoryColour>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
}

/// What moves a category to a place of the order: from 1, the first, to the number of categories.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct CategoryMove {
    pub position: i32,
}

/// A category with the recipes in it, sorted by their names whatever the case of their letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CategoryWithRecipes {
    pub id: String,
    pub name: String,
    pub colour: CategoryColour,
    pub icon: String,
    pub recipes: Vec<ListedRecipe>,
}

/// Every recipe under its category: the categories in their order, each with its recipes, then the
/// recipes in no category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipesByCategory {
    pub categories: Vec<CategoryWithRecipes>,
    pub without_category: Vec<ListedRecipe>,
}

/// The category that has the name, as it is written; absent when it was gone once the refusal was
/// written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CategoryNameAlreadyUsed {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Named, optional)]
    pub category: Option<Named>,
}
