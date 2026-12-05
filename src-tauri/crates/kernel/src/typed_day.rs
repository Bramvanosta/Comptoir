//! A day typed as French writes it, read against today at the venue: the WebKit of Safari 13.1
//! has no field of a date on the Mac, so a day is typed as text and read here.

use chrono::NaiveDate;

use crate::calendar_day::{CalendarDay, CalendarDayOutcome};
use crate::names_in_french::folded_for_a_search;
use crate::ratio::Refusal;

/// The longest text read as a day: `30 septembre 2026` and its spaces, with room to spare. A longer
/// one is refused before it is looked at.
const LONGEST_TYPED_DAY: usize = 40;

/// The months as French writes them, folded (no accent, lower case), each with the abbreviations
/// read for it, without their full stop.
const MONTHS: [&[&str]; 12] = [
    &["janvier", "janv", "jan"],
    &["fevrier", "fevr", "fev"],
    &["mars", "mar"],
    &["avril", "avr"],
    &["mai"],
    &["juin"],
    &["juillet", "juil"],
    &["aout"],
    &["septembre", "sept", "sep"],
    &["octobre", "oct"],
    &["novembre", "nov"],
    &["decembre", "dec"],
];

/// The refusal of a text no day is read from, with a message that repeats nothing of it.
fn not_a_day() -> Refusal<CalendarDayOutcome> {
    Refusal::new(
        CalendarDayOutcome::NotACalendarDay,
        "a day is written as French writes it, such as 30 nov. 2026, 30 novembre 2026, 30/11/2026 \
         or 30/11, or as the year, the month and the day, such as 2026-11-30"
            .to_string(),
    )
}

/// The day a text means, typed as French writes it: `30 nov. 2026`, `30 novembre 2026`,
/// `30/11/2026`, and without its year, this year at the venue (`30/11`, `30 nov.`); `1er` for the
/// first; whatever its accents and the case of its letters. The form of the wire, `2026-11-30`, is
/// read too. The refusal of a text of another form or of a day the calendar does not have
/// (`31 nov.`). Never panics.
pub fn typed_day(
    text: &str,
    today: &CalendarDay,
) -> Result<CalendarDay, Refusal<CalendarDayOutcome>> {
    if text.len() > LONGEST_TYPED_DAY {
        return Err(not_a_day());
    }
    if let Ok(day) = CalendarDay::parse(text.trim()) {
        return Ok(day);
    }
    let folded = folded_for_a_search(text);
    let (day, month, year) = if folded.contains('/') {
        in_figures(&folded)
    } else {
        in_words(&folded)
    }
    .ok_or_else(not_a_day)?;
    let year = year.unwrap_or_else(|| today.year());
    NaiveDate::from_ymd_opt(year, month, day)
        .map(CalendarDay::of_date)
        .ok_or_else(not_a_day)
}

/// `30/11/2026` or `30/11`: the day, the month and the year of four digits if any.
fn in_figures(folded: &str) -> Option<(u32, u32, Option<i32>)> {
    let parts: Vec<&str> = folded.split('/').map(str::trim).collect();
    let (day, month, year) = match parts.as_slice() {
        [day, month] => (day, month, None),
        [day, month, year] => (day, month, Some(year_of(year)?)),
        _ => return None,
    };
    Some((number_of(day, 2)?, number_of(month, 2)?, year))
}

/// `30 nov. 2026`, `30 novembre`, `1er dec.`: the day, the month named and the year if any.
fn in_words(folded: &str) -> Option<(u32, u32, Option<i32>)> {
    let words: Vec<&str> = folded.split_whitespace().collect();
    let (day, month, year) = match words.as_slice() {
        [day, month] => (day, month, None),
        [day, month, year] => (day, month, Some(year_of(year)?)),
        _ => return None,
    };
    let day = match *day {
        "1er" => 1,
        day => number_of(day, 2)?,
    };
    let month = month.strip_suffix('.').unwrap_or(month);
    let month = MONTHS
        .iter()
        .position(|names| names.contains(&month))
        .and_then(|at| u32::try_from(at + 1).ok())?;
    Some((day, month, year))
}

/// A whole number of one digit to `most`, digits alone.
fn number_of(text: &str, most: usize) -> Option<u32> {
    (!text.is_empty() && text.len() <= most && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// A year of four digits, from 1 to 9999.
fn year_of(text: &str) -> Option<i32> {
    (text.len() == 4)
        .then(|| number_of(text, 4))
        .flatten()
        .and_then(|year| i32::try_from(year).ok())
        .filter(|year| *year >= 1)
}
