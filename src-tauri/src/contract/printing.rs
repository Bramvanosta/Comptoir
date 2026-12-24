//! The wire types of the printing of a PDF the core wrote (CPT-26.20): the printers the sheet
//! "Imprimer" offers in its field "Imprimante", and how a document saved ended.

use serde::Serialize;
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
