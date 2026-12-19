//! The operations of the assistant's settings: read them, save a key and remove it. The key is
//! kept by the Keychain and checked by the provider, never by the database. And the readings by AI
//! of the month, read from the database, as the pane says them.

use std::sync::Arc;

use comptoir_assistant::{
    self as assistant, ApiKeyOutcome, KeyCheck, KeyStore, MonthOfReadings, ReadingLedger,
    SaveKeyOutcome,
};
use comptoir_kernel::{CalendarDay, Clock, Refusal, StationTime, shown_count, shown_number};

use super::updates::checked_shown;
use crate::contract::{AssistantSettings, ErrorDto, ReadingsOfTheMonth, TypedRefusal, sentence_of};

/// The settings on the wire.
fn settings_of(settings: &assistant::AssistantSettings) -> AssistantSettings {
    AssistantSettings {
        on: settings.is_on(),
        key_ending: settings.key_ending.clone(),
    }
}

/// The settings as the store holds them.
pub async fn read_assistant_settings_inner<S: KeyStore>(
    store: &S,
) -> Result<AssistantSettings, ErrorDto> {
    let settings = assistant::read_assistant_settings(store)
        .await
        .map_err(ErrorDto::keychain)?;
    Ok(settings_of(&settings))
}

/// Keeps the key typed once the provider accepts it: refused on its field `key` when it is no
/// key, `key_refused` or `provider_unreachable` when the provider does not accept it.
pub async fn save_assistant_key_inner<S: KeyStore, C: KeyCheck>(
    store: &S,
    check: &C,
    key: String,
) -> Result<AssistantSettings, ErrorDto> {
    match assistant::save_assistant_key(store, check, &key)
        .await
        .map_err(ErrorDto::keychain)?
    {
        Ok(settings) => Ok(settings_of(&settings)),
        Err(Refusal { outcome, message }) => Err(match outcome {
            SaveKeyOutcome::InvalidKey(why) => {
                let reason = match why {
                    ApiKeyOutcome::Empty => TypedRefusal::Empty,
                    ApiKeyOutcome::TooLong => TypedRefusal::TooLong,
                    ApiKeyOutcome::NotOneWord => TypedRefusal::NotOneWord,
                };
                ErrorDto::refused_as_typed("key", reason, &message)
            }
            SaveKeyOutcome::KeyRefused => ErrorDto::KeyRefused {
                message: sentence_of(&message),
            },
            SaveKeyOutcome::ProviderUnreachable => ErrorDto::ProviderUnreachable {
                message: sentence_of(&message),
            },
        }),
    }
}

/// Removes the key kept, which turns the reading off.
pub async fn remove_assistant_key_inner<S: KeyStore>(
    store: &S,
) -> Result<AssistantSettings, ErrorDto> {
    let settings = assistant::remove_assistant_key(store)
        .await
        .map_err(ErrorDto::keychain)?;
    Ok(settings_of(&settings))
}

/// The readings by AI of a station: where they are kept, the clock, and the time at the station
/// that tells their month.
pub struct ReadingsOfTheStation<L> {
    pub ledger: L,
    pub clock: Arc<dyn Clock>,
    pub station_time: Arc<dyn StationTime>,
}

/// The months of the year, as French writes them in a sentence.
const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

pub(crate) fn month_of(day: &CalendarDay) -> &'static str {
    MONTHS[usize::try_from(day.month() - 1).expect("a month fits a usize")]
}

/// Millionths of a dollar in a cent.
const MILLIONTHS_IN_A_CENT: u64 = 10_000;

/// What the readings of the month say: their count and their month, then when the last was read,
/// beside today; `Aucune lecture en décembre` without one.
fn readings_said(month: &MonthOfReadings) -> String {
    let in_the_month = month_of(&month.today);
    match month.last {
        Some(last) if month.count > 0 => {
            let when = checked_shown(last, month.today);
            let readings = shown_count(month.count, "lecture", "lectures");
            if month.count == 1 {
                format!("{readings} en {in_the_month}, {when}")
            } else {
                format!("{readings} en {in_the_month}, la dernière {when}")
            }
        }
        _ => format!("Aucune lecture en {in_the_month}"),
    }
}

/// A cost in millionths of a dollar rounded half up to the cent, as the row says it: `environ 0,94
/// $`, or `moins de 0,01 $` for a cost that rounds to no cent.
pub(super) fn cost_shown(cost: u64) -> String {
    let cents = cost / MILLIONTHS_IN_A_CENT
        + u64::from(cost % MILLIONTHS_IN_A_CENT >= MILLIONTHS_IN_A_CENT / 2);
    if cents == 0 {
        return "moins de 0,01\u{A0}$".to_string();
    }
    format!(
        "environ {},{:02}\u{A0}$",
        shown_number(cents / 100),
        cents % 100
    )
}

/// The readings by AI of the month at the station, as the pane says them.
pub async fn read_readings_of_the_month_inner<L: ReadingLedger>(
    readings: &ReadingsOfTheStation<L>,
) -> Result<ReadingsOfTheMonth, ErrorDto> {
    let month = assistant::readings_of_the_month(
        &readings.ledger,
        readings.clock.as_ref(),
        readings.station_time.as_ref(),
    )
    .await
    .map_err(ErrorDto::database)?;
    Ok(ReadingsOfTheMonth {
        count: u32::try_from(month.count).unwrap_or(u32::MAX),
        said: readings_said(&month),
        cost_shown: (month.count > 0).then(|| cost_shown(month.cost)),
        cost_in_millionths_of_a_dollar: month.cost.to_string(),
    })
}

/// The readings by AI of the month: `read_readings_of_the_month_inner` on the database.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn read_readings_of_the_month(
    readings: tauri::State<'_, ReadingsOfTheStation<comptoir_sqlite::SqliteReadingLedger>>,
) -> Result<ReadingsOfTheMonth, ErrorDto> {
    read_readings_of_the_month_inner(readings.inner()).await
}

/// The settings of the assistant: `read_assistant_settings_inner` on the Keychain.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn read_assistant_settings(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
) -> Result<AssistantSettings, ErrorDto> {
    read_assistant_settings_inner(keychain.inner()).await
}

/// Saves the key typed: `save_assistant_key_inner` on the Keychain and Anthropic's API.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn save_assistant_key(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
    check: tauri::State<'_, crate::assistant::ClaudeKeyCheck>,
    key: String,
) -> Result<AssistantSettings, ErrorDto> {
    save_assistant_key_inner(keychain.inner(), check.inner(), key).await
}

/// Removes the key: `remove_assistant_key_inner` on the Keychain.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn remove_assistant_key(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
) -> Result<AssistantSettings, ErrorDto> {
    remove_assistant_key_inner(keychain.inner()).await
}
