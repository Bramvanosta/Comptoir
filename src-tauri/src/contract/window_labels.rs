//! The wire types of the window labels (CPT-26.11), the format "Étiquettes vitrine" of the sheet
//! "Imprimer": the recipes on the sheet with their number of labels, and the sheets the core wrote.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::PagePicture;

/// A recipe on the sheet of window labels, with its number of labels, 1 to 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowLabelsOfARecipe {
    pub recipe_id: Uuid,
    pub labels: u32,
}

/// The window labels written by the core (CPT-26.11): the document it holds, which "Imprimer" and
/// "Enregistrer en PDF" name, none while no label is on the sheet; the sheet asked drawn, its cuts
/// marked, none when it could not be; that sheet and how many there are, counted from 1; what a
/// sheet is ("A4, 8 étiquettes de 105 × 74 mm"); how many labels are on the sheets, of how many
/// places ("12 sur 16, 2 feuilles"); and, for each recipe whose allergens are not all typed or that
/// has none, what its labels print, said before printing (AL, choice 12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowLabelsWritten {
    pub document: Option<String>,
    pub preview: Option<PagePicture>,
    pub sheet: u32,
    pub sheets: u32,
    pub page_shown: String,
    pub count_shown: String,
    pub said: Option<String>,
}
