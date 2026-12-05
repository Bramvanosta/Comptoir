//! The wire types of the appearance of the window, a preference of the station.

use serde::{Deserialize, Serialize};
use specta::Type;

/// The appearance chosen for the window: Automatique follows the system, Clair and Sombre hold it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    Automatic,
    Light,
    Dark,
}

/// The appearance chosen, and whether it may be chosen on the macOS the window runs on: not on
/// macOS 10.13, which has no dark appearance and where the setting is hidden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceSetting {
    pub chosen: Appearance,
    pub choosable: bool,
}
