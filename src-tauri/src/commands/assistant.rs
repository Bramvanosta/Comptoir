//! The operations of the assistant's settings: read them, save a key and remove it. The key is
//! kept by the Keychain and checked by the provider, never by the database. And the readings by AI
//! of the month and of the twelve months it ends, read from the database, as the pane says them.

use std::sync::Arc;

use comptoir_assistant::{
    self as assistant, ApiKeyOutcome, KeyCheck, KeyStore, MONTHS_OF_THE_SPENDING, MonthOfReadings,
    ReadingLedger, SaveKeyOutcome,
};
use comptoir_kernel::{
    BEFORE_A_COLON, CalendarDay, Clock, Ratio, Refusal, StationTime, share_for_drawing,
    shown_count, shown_month, shown_number,
};

use super::invoices::with_a_capital;
use super::updates::checked_shown;
use crate::contract::{
    AssistantSettings, ErrorDto, ReadingsOfAMonth, ReadingsOfTheMonth, TypedRefusal, sentence_of,
};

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

/// The least a month with readings is drawn at, on a bar of 100: one twentieth of the month that
/// cost the most, about three points of the bar, so that a month that cost little still shows.
const LEAST_DRAWN_IN_TWENTIETHS: u64 = 1;

/// A cost in millionths of a dollar rounded half up to the cent.
fn cents_of(cost: u64) -> u64 {
    cost / MILLIONTHS_IN_A_CENT + u64::from(cost % MILLIONTHS_IN_A_CENT >= MILLIONTHS_IN_A_CENT / 2)
}

/// Cents as dollars are written: `0,52 $`, `1 235,00 $`.
fn dollars_shown(cents: u64) -> String {
    format!("{},{:02}\u{A0}$", shown_number(cents / 100), cents % 100)
}

/// A cost in millionths of a dollar as a sentence says it: `environ 0,94 $`, or `moins de 0,01 $`
/// for a cost that rounds to no cent.
pub(super) fn cost_shown(cost: u64) -> String {
    match cents_of(cost) {
        0 => "moins de 0,01\u{A0}$".to_string(),
        cents => format!("environ {}", dollars_shown(cents)),
    }
}

/// A cost in millionths of a dollar over its bar: `0,52 $`, or `< 0,01 $`.
fn cost_over_a_bar(cost: u64) -> String {
    match cents_of(cost) {
        0 => "<\u{A0}0,01\u{A0}$".to_string(),
        cents => dollars_shown(cents),
    }
}

/// A cost and its readings: `environ 0,69 $, 5 lectures`; `aucune lecture` without one.
fn cost_and_readings(count: u64, cost: u64) -> String {
    if count == 0 {
        return "aucune lecture".to_string();
    }
    format!(
        "{}, {}",
        cost_shown(cost),
        shown_count(count, "lecture", "lectures")
    )
}

/// What the readings of the month say: their month, their cost and their count, then when the
/// last was read, beside today; `Décembre : aucune lecture` without one.
fn readings_said(month: &MonthOfReadings) -> String {
    let in_the_month = with_a_capital(month_of(&month.today));
    let said = cost_and_readings(month.count, month.cost);
    match month.last {
        Some(last) if month.count > 0 => {
            let when = checked_shown(last, month.today);
            if month.count == 1 {
                format!("{in_the_month}{BEFORE_A_COLON} {said}, {when}")
            } else {
                format!("{in_the_month}{BEFORE_A_COLON} {said}, la dernière {when}")
            }
        }
        _ => format!("{in_the_month}{BEFORE_A_COLON} {said}"),
    }
}

/// The months as their bars say them, each drawn against the month that cost the most.
fn months_shown(months: &[assistant::ReadingsOfAMonth]) -> Vec<ReadingsOfAMonth> {
    let most = months.iter().map(|month| month.cost).max().unwrap_or(0);
    months
        .iter()
        .map(|month| {
            let has_readings = month.count > 0;
            let least = most / 20 * LEAST_DRAWN_IN_TWENTIETHS;
            let drawn = has_readings
                .then(|| {
                    share_for_drawing(&Ratio::of(month.cost.max(least), 1), &Ratio::of(most, 1))
                })
                .flatten();
            ReadingsOfAMonth {
                name_shown: shown_month(&month.first_day).to_string(),
                month_shown: format!("{} {}", month_of(&month.first_day), month.first_day.year()),
                said: cost_and_readings(month.count, month.cost),
                cost_shown: has_readings.then(|| cost_over_a_bar(month.cost)),
                drawn,
            }
        })
        .collect()
}

/// What is said under the months: their cost and their readings; `Aucune lecture sur 12 mois`
/// without one.
fn total_said(months: &[assistant::ReadingsOfAMonth]) -> String {
    let count: u64 = months.iter().map(|month| month.count).sum();
    let cost = months
        .iter()
        .fold(0u64, |cost, month| cost.saturating_add(month.cost));
    let over = format!("sur {MONTHS_OF_THE_SPENDING} mois");
    if count == 0 {
        return format!("Aucune lecture {over}");
    }
    format!(
        "{} {over}, {}",
        cost_shown(cost),
        shown_count(count, "lecture", "lectures")
    )
}

/// The spending on reading by AI at the station, as the pane says it: the month of today, then
/// the twelve months it ends.
pub async fn read_readings_of_the_month_inner<L: ReadingLedger>(
    readings: &ReadingsOfTheStation<L>,
) -> Result<ReadingsOfTheMonth, ErrorDto> {
    let clock = readings.clock.as_ref();
    let station_time = readings.station_time.as_ref();
    let month = assistant::readings_of_the_month(&readings.ledger, clock, station_time)
        .await
        .map_err(ErrorDto::database)?;
    let months =
        assistant::readings_of_the_last_twelve_months(&readings.ledger, clock, station_time)
            .await
            .map_err(ErrorDto::database)?;
    Ok(ReadingsOfTheMonth {
        count: u32::try_from(month.count).unwrap_or(u32::MAX),
        said: readings_said(&month),
        cost_in_millionths_of_a_dollar: month.cost.to_string(),
        months: months_shown(&months),
        total_said: total_said(&months),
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
