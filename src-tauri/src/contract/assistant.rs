use serde::Serialize;
use specta::Type;

/// What the settings of the assistant answer: whether a photo may be read, and the last four
/// characters of the key kept, the only part of it ever shown. The reading is on exactly while a
/// key is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantSettings {
    pub on: bool,
    pub key_ending: Option<String>,
}
