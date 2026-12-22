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

/// The spending on reading by AI at the station, as the row "Dépenses de lecture par IA" of
/// Réglages, Assistant says it (acceptance of 0.3.0-rc.3, CPT-38): the month of today, then the
/// twelve months it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadingsOfTheMonth {
    /// How many readings the month of today holds.
    pub count: u32,
    /// What the row says under its name, in dollars as Anthropic bills them: `Décembre : environ
    /// 0,52 $, 4 lectures, la dernière hier à 11:38`, `Décembre : environ 0,05 $, 1 lecture, hier
    /// à 09:40`, `Décembre : aucune lecture`.
    pub said: String,
    /// Their cost in millionths of a dollar, a whole number written in base ten (`"520000"`),
    /// which a number of TypeScript could not always hold.
    pub cost_in_millionths_of_a_dollar: String,
    /// The twelve months that end with the month of today, the oldest first: always twelve.
    pub months: Vec<ReadingsOfAMonth>,
    /// What is said under the months: `environ 3,10 $ sur 12 mois, 23 lectures`, `Aucune lecture
    /// sur 12 mois`.
    pub total_said: String,
}

/// One month of the spending on reading, as its bar says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadingsOfAMonth {
    /// Its name under its bar: `oct.`.
    pub name_shown: String,
    /// Its name and its year, over what hovering its bar says: `octobre 2026`.
    pub month_shown: String,
    /// Its cost and its readings: `environ 0,69 $, 5 lectures`, `aucune lecture`.
    pub said: String,
    /// Its cost over the bar of the month of today: `0,52 $`, `< 0,01 $`; none without a reading.
    pub cost_shown: Option<String>,
    /// How high its bar is drawn on a bar of 100, the month that cost the most at 100, a number of
    /// SVG: `"75.36"`. A month with readings is drawn at least at 5; none without a reading, whose
    /// bar is a stroke on the baseline.
    pub drawn: Option<String>,
}
