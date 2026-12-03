//! The draft of a recipe read from a photo of its sheet, as the screen of the draft shows it: every
//! number written by the core, each line quoted as it was written, the lines to review with their
//! reason.

use serde::Serialize;
use specta::Type;

use super::quantity::Unit;
use super::recipes::QuantityOfALine;

/// Why a line of the draft is to review: a line read as illegible, a line without a quantity, a
/// unit the core does not count in (such as "sachet"), or pieces of an article dosed in another
/// dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ReviewReason {
    Illegible,
    NoQuantity,
    UnknownUnit,
    AnotherDimension,
}

impl From<comptoir_recipes::ReviewReason> for ReviewReason {
    fn from(reason: comptoir_recipes::ReviewReason) -> Self {
        match reason {
            comptoir_recipes::ReviewReason::Illegible => Self::Illegible,
            comptoir_recipes::ReviewReason::NoQuantity => Self::NoQuantity,
            comptoir_recipes::ReviewReason::UnknownUnit => Self::UnknownUnit,
            comptoir_recipes::ReviewReason::AnotherDimension => Self::AnotherDimension,
        }
    }
}

/// What a line of the draft is a quantity of: an article or a recipe of the station, by its
/// identifier and its name, an ingredient to create in the unit given, or nothing the core named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftContent {
    Article { id: String, name: String },
    Recipe { id: String, name: String },
    NewIngredient { name: String, unit: Unit },
    Unknown,
}

/// A line of a component of the draft: its text as written, what it is a quantity of, its
/// quantity as its field holds it, `null` when the core read none, the unit as written when the
/// core does not count in it, its note and why it is to review, `null` when it is not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftLine {
    pub written: String,
    pub content: DraftContent,
    pub quantity: Option<QuantityOfALine>,
    pub unit_written: Option<String>,
    pub note: Option<String>,
    pub to_review: Option<ReviewReason>,
}

/// The yield of the draft: as written, the quantity the core read, `null` when it read none, and
/// the noun of a piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftYield {
    pub written: Option<String>,
    pub quantity: Option<QuantityOfALine>,
    pub noun: Option<String>,
}

/// The appliance of a step of the draft and its time in whole minutes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftAppliance {
    pub name: String,
    pub minutes: u32,
}

/// A step of the draft, its time of work in whole minutes, `null` when the core read none, never
/// guessed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftStep {
    pub text: String,
    pub working_minutes: Option<u32>,
    pub appliance: Option<DraftAppliance>,
}

/// A recipe as the core read it from a photo of its sheet, what the person checks before it is
/// created: its name, empty when none was read, its yield, its lines, its steps, and how many lines
/// are to review, counted and written (`2 lignes à revoir`), `null` written when none is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeDraft {
    pub name: String,
    pub r#yield: DraftYield,
    pub lines: Vec<DraftLine>,
    pub steps: Vec<DraftStep>,
    pub lines_to_review: u32,
    pub lines_to_review_shown: Option<String>,
}
