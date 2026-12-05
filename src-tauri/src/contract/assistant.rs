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

/// The readings by AI of the month at the station, as the row "Ce mois-ci" of Réglages, Assistant
/// says them, and their figures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadingsOfTheMonth {
    /// How many readings the month holds.
    pub count: u32,
    /// What the row says under its name: `12 lectures en décembre, la dernière aujourd'hui à
    /// 14:12`, `1 lecture en décembre, hier à 09:40`, `Aucune lecture en décembre`.
    pub said: String,
    /// Their cost at the right of the row, in dollars as Anthropic bills them: `environ 0,94 $`,
    /// `moins de 0,01 $`; none without a reading.
    pub cost_shown: Option<String>,
    /// Their cost in millionths of a dollar, a whole number written in base ten (`"940000"`),
    /// which a number of TypeScript could not always hold.
    pub cost_in_millionths_of_a_dollar: String,
}
