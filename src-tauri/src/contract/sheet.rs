//! The wire types of the technical sheet of a recipe (CPT-07.7): the recipe as it is read and
//! printed, every value written by the core, without a cost.

use serde::Serialize;
use specta::Type;

use super::articles::ArticleType;
use super::recipe_label::{SheetAllergens, SheetValues};
use super::steps::StepOnItsPage;

/// What a fact of the head of a printed sheet is: the batch, or the total of a kind of time of the
/// steps, which its icon tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FactKind {
    Batch,
    Working,
    Appliance,
    Resting,
}

/// A fact of the head of a printed sheet, its value apart from what it says so that the value
/// stands out: `12` and `pièces`, `40 min` and `de travail`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct FactOfASheet {
    pub kind: FactKind,
    pub value: String,
    pub said: String,
}

/// A recipe the recipe of the sheet nests, as the sheet lists it under the bases to prepare: the
/// identifier of its component and of that recipe, which the sheet links to, its category, `null`
/// when it is in none, its name followed by the note of its component (`Crème citron`,
/// `Crème citron, pour le fond`), and its quantity written (`600 g`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BaseOnASheet {
    pub id: String,
    pub recipe_id: String,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub name_shown: String,
    pub quantity_shown: String,
}

/// An article the recipe of the sheet holds, as the sheet lists it under what to weigh: the
/// identifier of its component, the type of its article and the key of its icon, which draw its
/// badge, its name followed
/// by the note of its component (`Beurre doux, pour les moules`), and its quantity written
/// (`20 g`, `1 pièce`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IngredientOnASheet {
    pub id: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub icon: String,
    pub name_shown: String,
    pub quantity_shown: String,
    /// The supplier of the offer the ingredient is pinned on, which the cook reads; `null` for the
    /// preferred offer of its article.
    pub offer_shown: Option<String>,
    /// The brand, the range and the label of that offer, those it has, which the cook looks for on
    /// the shelf; empty for the preferred offer of its article.
    pub offer_tags: Vec<String>,
}

/// The technical sheet of a recipe, every value written: its name, its category, `null` when it is
/// in none, its batch (`12 pièces`, `12 pièces de 100 g` once a piece is weighed after baking),
/// the facts of its printed head (the batch, then each total of the times of its steps that is
/// not zero), its bases to prepare and what to weigh, in the order
/// of its components, each list counted as its heading says it (`3 recettes`, `2 ingrédients`),
/// its steps in their order, the totals of their times as the heading of the method says them,
/// `null` when no step has a time, and the day the sheet is read at the station and the name of
/// the venue, `null` while it has none, which the foot of the printed page gives (`30 nov. 2026`,
/// `Pâtisserie exemple`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRecipeSheet {
    pub id: String,
    pub name: String,
    pub category_id: Option<String>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: String,
    pub batch_shown: String,
    pub facts: Vec<FactOfASheet>,
    pub bases: Vec<BaseOnASheet>,
    pub bases_shown: String,
    pub ingredients: Vec<IngredientOnASheet>,
    pub ingredients_shown: String,
    pub steps: Vec<StepOnItsPage>,
    pub step_totals: Option<String>,
    /// Its allergens in the narrow column (CPT-26.19).
    pub allergens: SheetAllergens,
    /// Its values in the narrow column (CPT-26.19).
    pub values: SheetValues,
    pub day_shown: String,
    pub venue_name: Option<String>,
    /// Whether the window can print on the system it runs on: `Imprimer` shows only then.
    pub print_available: bool,
}
