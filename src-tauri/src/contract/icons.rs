//! The wire types of the search of the icons of the catalogue.

use serde::Serialize;
use specta::Type;

/// An icon of the catalogue a search found: its key and its name in French.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundIcon {
    /// The key of the icon, as the catalogue writes it: `croissant`.
    pub key: String,
    /// Its name in French, as the grid shows it: `Croissant`.
    pub name: String,
}

/// The icons a search proposes, in the order the grid shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundIcons {
    pub icons: Vec<FoundIcon>,
}
