//! The wire types of the product labels (CPT-26.12), the format "Étiquettes produit" of the sheet
//! "Imprimer": the recipes on the sheet with their number of labels, and the sheets the core wrote.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::PagePicture;

/// A recipe on the sheet of product labels, with its number of labels, 0 to 99; none for a recipe
/// just added, which starts at the pieces of its batch, at most what is left of the sheet (AL,
/// choice 28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductLabelsOfARecipe {
    pub recipe_id: Uuid,
    pub labels: Option<u32>,
}

/// A recipe of the sheet as its row shows it: its labels, those it started at for a recipe just
/// added, 0 for one whose label does not fit; what its row says under its name, "avec la
/// déclaration courte" or "ne tient pas sur l'étiquette"; and whether its label does not fit even
/// with the short declaration, the row flagged ("The reading of the Code de la consommation and
/// of Annex V", 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductLabelsOfARecipeShown {
    pub recipe_id: Uuid,
    pub labels: u32,
    pub shown: Option<String>,
    pub does_not_fit: bool,
}

/// The product labels written by the core (CPT-26.12): the document it holds, which "Imprimer"
/// and "Enregistrer en PDF" name, none while no label is on the sheet; the sheet asked drawn, its
/// cuts marked, none when it could not be; that sheet and how many there are, counted from 1; what
/// a sheet is ("A4, 21 étiquettes de 70 × 42,3 mm"); how many labels are on the sheets, of how many
/// places ("21 sur 21"); the day the batch was made as its field shows it ("30 nov. 2026"); each
/// recipe as its row shows it, in the order given; and what the sheet says before printing, a
/// sentence for each recipe incomplete, printed with the short declaration or left out (AL,
/// choices 12 and 30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductLabelsWritten {
    pub document: Option<String>,
    pub preview: Option<PagePicture>,
    pub sheet: u32,
    pub sheets: u32,
    pub page_shown: String,
    pub count_shown: String,
    pub made_shown: String,
    pub recipes: Vec<ProductLabelsOfARecipeShown>,
    pub said: Vec<String>,
}
