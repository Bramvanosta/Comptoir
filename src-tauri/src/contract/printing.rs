//! The wire types of the printing of a PDF the core wrote (CPT-26.20): the printers the sheet
//! "Imprimer" offers in its field "Imprimante", and how a document saved ended.

use serde::{Deserialize, Serialize};
use specta::Type;

/// A printer the system lists: its name, and whether it is the default one, which comes first and
/// which the field chooses when the sheet opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PrinterShown {
    pub name: String,
    pub is_default: bool,
}

/// How "Enregistrer en PDF" ended: the file written whole, the save dialog cancelled and nothing
/// written, or the writing failed and nothing left, which the dialog of the system has said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum DocumentSaved {
    Written { file: String },
    Cancelled,
    Failed { reason: String },
}

/// How a document is printed: in colour, or in greys alone, which every colour of it has a second
/// sign beside, so that black and white reads the same (`AL-R-affiche`, "Couleur").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PrintColour {
    Colour,
    BlackAndWhite,
}

/// A page of a document drawn as a picture, which the sheet "Imprimer" shows as its preview: WebKit
/// on High Sierra shows no PDF in a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PagePicture {
    pub media_type: String,
    pub base64: String,
}

/// The poster of the allergens of a recipe written by the core (CPT-26.10): the document the core
/// holds, which "Imprimer" and "Enregistrer en PDF" name; its page drawn, none when it could not
/// be; what the page is ("A4, une recette par page"); and, for a recipe whose allergens are not
/// all typed or that has none, what the poster prints of it, said before printing (AL, choice 12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PosterWritten {
    pub document: String,
    pub preview: Option<PagePicture>,
    pub page_shown: String,
    pub said: Option<String>,
}

/// The technical sheet of a recipe written by the core as a PDF (CPT-26.13): the document the core
/// holds, which "Imprimer" and "Enregistrer en PDF" name; its first page drawn, none when it could
/// not be; what its pages are ("A4, une page", "A4, deux pages"); and, for a recipe whose allergens
/// are not all typed or that has none, what the sheet prints of them, said before printing (AL,
/// choice 12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PrintedSheetWritten {
    pub document: String,
    pub preview: Option<PagePicture>,
    pub page_shown: String,
    pub said: Option<String>,
}
