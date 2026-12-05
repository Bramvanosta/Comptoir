//! The wire types of the export and the import started from a page: the last export, written.

use serde::Serialize;
use specta::Type;

/// The last export written from this station: its day at the station written (`4 déc. 2026`), its
/// file whole, and the name of that file alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LastExportShown {
    pub day_shown: String,
    pub file: String,
    pub file_name: String,
}
