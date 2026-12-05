//! The wire type of when a price grows old, a preference of the station.

use serde::Serialize;
use specta::Type;

/// The number of days after which a purchase price is old: the articles, their offers and the
/// recipes say it then, until the next price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OldPriceSetting {
    pub days: u32,
}
