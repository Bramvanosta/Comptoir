use serde::Serialize;
use specta::Type;

/// What `about` answers: the version of the application and the station it runs on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct About {
    /// The version of the application, the one of its `Cargo.toml`.
    pub version: String,
    /// The identifier of the station, a UUID in lower case with its hyphens.
    pub station: String,
}
