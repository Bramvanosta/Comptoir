//! The wire types of the search of "Aller à…": the results grouped, each written.

use serde::Serialize;
use specta::Type;

use super::CategoryColour;

/// A group of results, in the order the search answers them; the categories found are in the
/// group of the recipes, after them, as Prune A draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ResultGroup {
    Recipes,
    Articles,
    Actions,
}

/// An action "Aller à…" runs, which the interface does as its button or its menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PaletteAction {
    NewRecipe,
    NewArticle,
    NewSupplier,
    Export,
    Import,
    Settings,
}

/// What a result opens or runs: a recipe, a category, an article by its identifier, or an action
/// with its keys written (`⌘N`), `null` when it has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Found {
    Recipe {
        id: String,
    },
    Category {
        id: String,
    },
    Article {
        id: String,
    },
    Action {
        action: PaletteAction,
        keys_shown: Option<String>,
    },
}

/// A result: what it opens or runs, the key of its icon, its name, and its detail written
/// (`catégorie, 4 recettes`, `0,28 € / pièce`), `null` when it has none. `colour` is the colour of
/// the category of a recipe, or of a category found, which its badge takes; `null` for a recipe in
/// no category, an article (its icon gives its hue) and an action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub found: Found,
    pub icon: String,
    pub name: String,
    pub detail: Option<String>,
    pub colour: Option<CategoryColour>,
}

/// A group with its title (`Recettes`) and its results, in their order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GroupOfResults {
    pub group: ResultGroup,
    pub title: String,
    pub results: Vec<SearchResult>,
}

/// The results of a search, grouped, a group kept only with a result; none when nothing matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub groups: Vec<GroupOfResults>,
}
