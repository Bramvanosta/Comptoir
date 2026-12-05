//! The wire types of the preferences of the station that the costs and the margins read.

use serde::Serialize;
use specta::Type;

use super::Labour;

/// The preferences of the station as the screens read them: whether the figures count labour, and
/// the channel last chosen by its identifier, `null` while none is chosen or when the one chosen no
/// longer exists, after an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StationPreferences {
    pub labour: Labour,
    pub channel_id: Option<String>,
}
