//! The reading of a photo of a recipe sheet as the screens ask for it (CPT-24.7): a photo given by
//! its path or by its bytes, and where its reading stands.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::reading::present;
use super::recipe_draft::RecipeDraft;

/// A photo given to read: by the path of a file the open panel answered, or by its bytes in base
/// 64, for a photo dropped or pasted in the window, with the name of its file when it has one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PhotoGiven {
    Path {
        path: String,
    },
    Bytes {
        base64: String,
        #[serde(default, deserialize_with = "present")]
        #[specta(type = String, optional)]
        name: Option<String>,
    },
}

/// What the screen says of a reading that failed, as the core writes it: what happened, then what
/// the person can do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FailureShown {
    pub title: String,
    pub hint: String,
}

/// The photo of the reading held, as the core made it ready to read: a JPEG in base 64, which the
/// window shows whatever the photo given was (a HEIC included), and the name of its file, `null`
/// for a photo pasted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadingPhoto {
    pub name: Option<String>,
    pub jpeg: String,
}

/// Why a reading failed: the reading is off (no key), the key refused, no credit left, the
/// provider unreachable or busy, a photo the station or the reading cannot make out, or a photo
/// of no recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ReadingFailureKind {
    KeyMissing,
    KeyRefused,
    NoCredit,
    ProviderUnreachable,
    ProviderBusy,
    PhotoUnreadable,
    NotARecipe,
}

impl From<comptoir_recipes::ReadingFailure> for ReadingFailureKind {
    fn from(failure: comptoir_recipes::ReadingFailure) -> Self {
        use comptoir_recipes::ReadingFailure;
        match failure {
            ReadingFailure::KeyMissing => Self::KeyMissing,
            ReadingFailure::KeyRefused => Self::KeyRefused,
            ReadingFailure::NoCredit => Self::NoCredit,
            ReadingFailure::ProviderUnreachable => Self::ProviderUnreachable,
            ReadingFailure::ProviderBusy => Self::ProviderBusy,
            ReadingFailure::PhotoUnreadable => Self::PhotoUnreadable,
            ReadingFailure::NotARecipe => Self::NotARecipe,
        }
    }
}

/// Where the reading the core holds stands: none, reading, failed with why, or its draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PhotoReading {
    None,
    Reading,
    Failed {
        reason: ReadingFailureKind,
        shown: FailureShown,
    },
    Drafted {
        draft: Box<RecipeDraft>,
    },
}
