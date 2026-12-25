//! The wire types of the menus: the items of the menu bar a screen says apply, the right click on
//! a recipe card with the categories it offers, and the right click on a component of a recipe.

use serde::Deserialize;
use specta::Type;

/// An item of the menu bar that applies on some screens only, greyed on the others, or that is
/// checked on some screens only: the screen shown says which apply and which are checked
/// (`enable_menu_items`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ScreenAction {
    /// Imprimer la fiche technique, on the page of a recipe.
    PrintSheet,
    /// Ajouter un composant, on a recipe in editing.
    AddComponent,
    /// Ajouter une étape, on a recipe in editing.
    AddStep,
    /// Saisir un nouveau prix, on an article whose preferred offer takes a price.
    EnterNewPrice,
    /// Dupliquer, on a recipe in editing.
    Duplicate,
    /// Supprimer, on a recipe in editing or an article.
    Delete,
    /// Rechercher, on a list that has a search field.
    Search,
    /// Fiche technique ou édition, on the page of a recipe.
    SheetOrEditing,
    /// Étiquette, on the page of a recipe.
    Label,
    /// The tab Étiquette of a recipe shown, which checks "Étiquette".
    LabelShown,
}

/// A category a recipe card's menu offers under "Changer de catégorie", by its identifier and its
/// name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CategoryOffered {
    pub id: String,
    pub name: String,
}

/// The right click on a recipe card: the categories in their order, and the one the recipe is in,
/// `null` for none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecipeCardMenu {
    pub categories: Vec<CategoryOffered>,
    pub category_id: Option<String>,
}

/// The right click on a component of a recipe: whether it is on demand, out of the cost, which
/// checks "Sur demande, hors coût".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentMenu {
    pub is_on_demand: bool,
}
