//! The wire type of the pane the window Réglages is opened on.

use serde::Deserialize;
use specta::Type;

/// A pane of the window Réglages, which the main window may open it on: Établissement from the
/// summary of the settings of the venue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SettingsPane {
    General,
    Venue,
    Data,
    Assistant,
    Updates,
}

impl SettingsPane {
    /// The pane as the page of the window names it, in its address and in the event that shows it.
    pub fn key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Venue => "venue",
            Self::Data => "data",
            Self::Assistant => "assistant",
            Self::Updates => "updates",
        }
    }
}
