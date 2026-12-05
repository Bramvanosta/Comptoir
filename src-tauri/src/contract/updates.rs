//! The wire types of the updates of the application: where they stand, as the pane Mises à jour and
//! the window of the notes show it, and the update ready, as the card of the sidebar shows it.

use serde::Serialize;
use specta::Type;

/// The updates as the pane Mises à jour and the window of the notes show them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdatesShown {
    /// The version that runs, `0.1.0-rc.2`.
    pub running: String,
    /// Whether the feed is read at start, once a day ("Rechercher automatiquement").
    pub automatic: bool,
    /// When the feed was last read, written: `aujourd'hui à 09:00`, `hier à 18:30`, `le 3 déc. à
    /// 09:00`.
    pub checked: Option<String>,
    pub status: UpdateStatusShown,
}

/// Where the updates stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum UpdateStatusShown {
    /// No check has ended since the application started, nor earlier today.
    NotChecked,
    /// The feed is being read, or the update it offers downloaded.
    Checking,
    /// The feed offers no version newer than the one that runs.
    UpToDate,
    /// A newer version: its version, its notes one news a line, and whether it is downloaded,
    /// ready to install when the application quits.
    Available {
        version: String,
        notes: Vec<String>,
        ready: bool,
    },
    /// The last check, its download or the install did not end: why, in a sentence.
    Failed { reason: String },
}

/// The update downloaded, which installs when the application quits: the card at the foot of the
/// sidebar says its version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadyUpdate {
    pub version: String,
}
