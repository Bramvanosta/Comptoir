use chrono::TimeDelta;
use comptoir_kernel::{CalendarDay, Clock, IdGenerator, StationTime, TimeAtTheStation};

use super::ports::ReadingLedger;
use crate::domain::reading::AiReading;

/// What the provider said a message took, and its cost at the model's price, which the adapter of
/// the provider knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingTaken<'a> {
    pub model: &'a str,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// In millionths of a dollar.
    pub cost: u64,
}

/// Keeps a reading the provider answered, now, under a new identifier.
pub async fn keep_reading<L: ReadingLedger>(
    ledger: &L,
    clock: &dyn Clock,
    ids: &dyn IdGenerator,
    taken: ReadingTaken<'_>,
) -> Result<AiReading, L::Error> {
    let reading = AiReading {
        id: ids.new_id(),
        at: clock.now(),
        model: taken.model.to_string(),
        input_tokens: taken.input_tokens,
        output_tokens: taken.output_tokens,
        cost: taken.cost,
    };
    ledger.keep_reading(&reading).await?;
    Ok(reading)
}

/// The readings of the month it is at the station: how many, the moment of the last at the
/// station, and their cost, in millionths of a dollar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthOfReadings {
    /// Today at the station, whose month the readings are of.
    pub today: CalendarDay,
    pub count: u64,
    pub last: Option<TimeAtTheStation>,
    pub cost: u64,
}

/// Longer than a month and the widest offset of a time zone from UTC: every reading of the month at
/// the station is at most this long ago.
const LONGER_THAN_A_MONTH: TimeDelta = TimeDelta::days(33);

/// The readings whose day at the station is in the month of today there. The ledger is asked for
/// those of the last weeks alone; the station tells which are of its month.
pub async fn readings_of_the_month<L: ReadingLedger>(
    ledger: &L,
    clock: &dyn Clock,
    station_time: &dyn StationTime,
) -> Result<MonthOfReadings, L::Error> {
    let today = station_time.today();
    let of_the_month =
        |day: &CalendarDay| day.year() == today.year() && day.month() == today.month();
    let mut month = MonthOfReadings {
        today,
        count: 0,
        last: None,
        cost: 0,
    };
    let mut last_at = None;
    for reading in ledger
        .readings_since(clock.now() - LONGER_THAN_A_MONTH)
        .await?
    {
        let at_the_station = station_time.at_the_station(reading.at);
        if !of_the_month(&at_the_station.day) {
            continue;
        }
        month.count += 1;
        month.cost = month.cost.saturating_add(reading.cost);
        if last_at.is_none_or(|last| reading.at > last) {
            last_at = Some(reading.at);
            month.last = Some(at_the_station);
        }
    }
    Ok(month)
}

/// The readings of one month at the station: its first day, how many and their cost, in
/// millionths of a dollar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingsOfAMonth {
    pub first_day: CalendarDay,
    pub count: u64,
    pub cost: u64,
}

/// How many months the spending on reading shows, the month of today the last (CPT-38).
pub const MONTHS_OF_THE_SPENDING: u32 = 12;

/// Longer than twelve months and the widest offset of a time zone from UTC: every reading of the
/// twelve months at the station is at most this long ago.
const LONGER_THAN_TWELVE_MONTHS: TimeDelta = TimeDelta::days(12 * 31 + 2);

/// The readings of the twelve months at the station that end with the month of today there, the
/// oldest first, each month there with or without a reading (acceptance of 0.3.0-rc.3, CPT-38).
/// The ledger is asked for those of the last year alone; the station tells the month of each.
pub async fn readings_of_the_last_twelve_months<L: ReadingLedger>(
    ledger: &L,
    clock: &dyn Clock,
    station_time: &dyn StationTime,
) -> Result<Vec<ReadingsOfAMonth>, L::Error> {
    let today = station_time.today();
    let mut months: Vec<ReadingsOfAMonth> = (0..MONTHS_OF_THE_SPENDING)
        .rev()
        .filter_map(|before| today.first_day_of_the_month_before(before))
        .map(|first_day| ReadingsOfAMonth {
            first_day,
            count: 0,
            cost: 0,
        })
        .collect();
    let last = months.len().checked_sub(1);
    // The place of a day's month among the twelve, none for a month before them or after today's.
    let index_of = |day: &CalendarDay| -> Option<usize> {
        let before = (i64::from(today.year()) - i64::from(day.year())) * 12
            + i64::from(today.month())
            - i64::from(day.month());
        last?.checked_sub(usize::try_from(before).ok()?)
    };
    for reading in ledger
        .readings_since(clock.now() - LONGER_THAN_TWELVE_MONTHS)
        .await?
    {
        let day = station_time.at_the_station(reading.at).day;
        if let Some(month) = index_of(&day).and_then(|index| months.get_mut(index)) {
            month.count += 1;
            month.cost = month.cost.saturating_add(reading.cost);
        }
    }
    Ok(months)
}
