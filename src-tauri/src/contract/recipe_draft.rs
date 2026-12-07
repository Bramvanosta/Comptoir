//! The draft of a recipe read from a photo of its sheet, as the screen of the draft shows it: every
//! number written by the core, each line quoted as it was written, the lines to review with their
//! reason.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::quantity::{TypedQuantity, Unit};
use super::reading::present;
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
/// Each but the last with the key of its icon in the catalogue: an article's own, a recipe's own
/// with its category, whose hue its badge takes, and the one a new ingredient will have once
/// created, suggested by its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftContent {
    Article {
        id: String,
        name: String,
        icon: String,
    },
    Recipe {
        id: String,
        name: String,
        icon: String,
        #[serde(rename = "categoryId")]
        category_id: Option<String>,
    },
    NewIngredient {
        name: String,
        unit: Unit,
        icon: String,
    },
    Unknown,
}

/// A line of a component of the draft: its text as written, and as the screen quotes it (`Lu « 250 g
/// farine »`), what it is a quantity of, whether the reading proposed another name than the one
/// written, which the screen marks, its quantity as its field holds it, `null` when the core read
/// none, the unit as written when the core does not count in it, its note, why it is to review,
/// `null` when it is not, and what the screen says to do of it then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftLine {
    pub written: String,
    pub read_shown: String,
    pub content: DraftContent,
    pub is_interpreted: bool,
    pub quantity: Option<QuantityOfALine>,
    pub unit_written: Option<String>,
    pub note: Option<String>,
    pub to_review: Option<ReviewReason>,
    pub to_review_shown: Option<String>,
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

/// The appliance of a step of the draft and its time in whole minutes, and written (`45 min`): an
/// appliance of the venue, by its identifier and its name as it is written now, or a name the venue
/// does not have, alone (`applianceId` `null`), which the screen marks "aucun appareil de ce nom".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftAppliance {
    pub name: String,
    pub appliance_id: Option<String>,
    pub minutes: u32,
    pub time_shown: String,
}

/// A step of the draft: its text as the reading proposes it, and what was written as the screen
/// quotes it (`Lu « pétrir 5 min + sel »`), `null` when the two are one; what the screen says under
/// it, what was written then the appliance of the venue the reading named (`Lu « pétrir 5 min +
/// sel », au batteur mélangeur de l'établissement`), `null` when neither is; its time of work and
/// its time of rest in whole minutes, each `null` when the sheet writes none, never guessed, and
/// written (`10 min`); and its appliance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DraftStep {
    pub text: String,
    pub text_read_shown: Option<String>,
    pub read_shown: Option<String>,
    pub working_minutes: Option<u32>,
    pub working_shown: Option<String>,
    pub resting_minutes: Option<u32>,
    pub resting_shown: Option<String>,
    pub appliance: Option<DraftAppliance>,
}

/// The category the reading proposes for the draft: one of the station by its identifier and its
/// name, or a new one, created with the recipe under its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftCategory {
    Existing { id: String, name: String },
    New { name: String },
}

/// A recipe as the core read it from a photo of its sheet, what the person checks before it is
/// created: its name as the reading proposes it, empty when none was read, and the name written as
/// the screen quotes it (`Lu « Recette brioche »`), `null` when the two are one; the category
/// proposed, `null` when none is; its yield, its lines, its steps, and how many lines are to
/// review, counted and written (`2 lignes à revoir`), `null` written when none is. As the person
/// settles them, the screen says how many are left as `to_review_left_shown` writes them, by their
/// count: its item 1 is `1 ligne à revoir`, its item 0 `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeDraft {
    pub name: String,
    pub name_read_shown: Option<String>,
    pub category: Option<DraftCategory>,
    pub r#yield: DraftYield,
    pub lines: Vec<DraftLine>,
    pub steps: Vec<DraftStep>,
    pub lines_to_review: u32,
    pub lines_to_review_shown: Option<String>,
    pub to_review_left_shown: Vec<Option<String>>,
}

/// What a line of a draft kept is a quantity of: an article or a recipe of the station by its
/// identifier, or an ingredient to create under the name typed, dosed in the unit given.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DraftLineKept {
    Article { id: Uuid },
    Recipe { id: Uuid },
    NewIngredient { name: String, unit: Unit },
}

/// A line of a draft as the person kept it: what it is a quantity of, its quantity typed, a
/// decimal text in a unit, and its note. A line the person left is not sent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DraftLineCreation {
    pub content: DraftLineKept,
    pub quantity: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub note: Option<String>,
}

/// A step of a draft as the person kept it: its text and its times typed, whole minutes, blank or
/// left out when the step has none. Its appliance is a name (`appliance`), which uses the appliance
/// of the venue it matches or stays a name without an appliance, or an appliance of the venue by
/// its identifier (`applianceId`), never both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DraftStepCreation {
    pub text: String,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub working_time: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub appliance: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub appliance_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub appliance_time: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub resting_time: Option<String>,
}

/// What creates a recipe from its draft, as the person kept it: its name, its yield, a decimal
/// text in a unit, the noun of a piece, its category, or the name of a new category to create with
/// it, its icon and its colour given by the lexicon, its lines and its steps, in their order. A
/// refusal names its field by its path, such as `lines.2.quantity.value`, the lines and the steps
/// counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DraftCreation {
    pub name: String,
    pub r#yield: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub yield_noun: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub category_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub new_category: Option<String>,
    pub lines: Vec<DraftLineCreation>,
    pub steps: Vec<DraftStepCreation>,
}

/// An article a draft created, by its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArticleCreatedFromDraft {
    pub id: String,
    pub name: String,
}

/// The recipe created from its draft: its identifier, the articles created with it, and what the
/// screen says of it (`Recette créée depuis la photo, avec 2 nouveaux articles sans prix : Graines
/// de pavot, Citron jaune.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeCreatedFromDraft {
    pub id: String,
    pub articles_created: Vec<ArticleCreatedFromDraft>,
    pub created_shown: String,
}
