//! The wire types of the preferences of the station that the costs and the margins read.

use serde::Serialize;
use specta::Type;

use super::CountedParts;

/// The preferences of the station as the screens read them: the parts of a cost the figures count
/// beside the material, and
/// the channel last chosen by its identifier, `null` while none is chosen or when the one chosen no
/// longer exists, after an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StationPreferences {
    pub counted_parts: CountedParts,
    pub channel_id: Option<String>,
}
