//! The readings by AI (Recette rc.5 K): a reading kept with its moment, its model, its tokens and
//! its cost; the readings of the month at the station, whose month is that of its own day; and the
//! contract of the ledger, on the ledger in memory. Fictional readings.

use chrono::NaiveTime;
use comptoir_assistant::testing::contract::{a_reading, instant};
use comptoir_assistant::testing::{InMemoryReadingLedger, at_once, contract};
use comptoir_assistant::{
    AiReading, MonthOfReadings, ReadingLedger, ReadingTaken, keep_reading, readings_of_the_month,
};
use comptoir_journal::testing::{FixedClock, TheseIds};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{CalendarDay, TimeAtTheStation};
use uuid::Uuid;

#[test]
fn recette_rc5_k_the_ledger_in_memory_keeps_a_reading_whole() {
    at_once(contract::a_reading_kept_is_read_back_whole(
        InMemoryReadingLedger::default(),
    ));
}

#[test]
fn recette_rc5_k_the_ledger_in_memory_reads_the_readings_since_an_instant_in_their_order() {
    at_once(
        contract::the_readings_since_an_instant_are_those_at_it_and_after_in_their_order(
            InMemoryReadingLedger::default(),
        ),
    );
}

#[test]
fn cpt_29_14_the_ledger_in_memory_finds_a_reading_by_its_identifier() {
    at_once(contract::a_reading_is_found_by_its_identifier(
        InMemoryReadingLedger::default(),
    ));
}

#[test]
fn recette_rc5_k_a_reading_is_kept_now_under_a_new_identifier_with_what_it_took_and_cost() {
    let ledger = InMemoryReadingLedger::default();
    let id = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0a01);
    let now = instant("2026-12-05T13:12:00Z");

    let kept = at_once(keep_reading(
        &ledger,
        &FixedClock::at(now),
        &TheseIds::new([id]),
        ReadingTaken {
            model: "modele-exemple",
            input_tokens: 1834,
            output_tokens: 712,
            cost: 21_576,
        },
    ))
    .unwrap();

    let expected = AiReading {
        id,
        at: now,
        model: "modele-exemple".to_string(),
        input_tokens: 1834,
        output_tokens: 712,
        cost: 21_576,
    };
    assert_eq!(kept, expected);
    assert_eq!(ledger.kept(), [expected]);
}

fn ledger_holding(readings: &[AiReading]) -> InMemoryReadingLedger {
    let ledger = InMemoryReadingLedger::default();
    for reading in readings {
        at_once(ledger.keep_reading(reading)).unwrap();
    }
    ledger
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day")
}

/// The month at a station one hour ahead of UTC, as the example venue in winter, at `now`.
fn month_at(ledger: &InMemoryReadingLedger, now: &str) -> MonthOfReadings {
    let now = instant(now);
    at_once(readings_of_the_month(
        ledger,
        &FixedClock::at(now),
        &FixedStationTime::at(now, 1),
    ))
    .unwrap()
}

#[test]
fn recette_rc5_k_the_month_counts_the_readings_of_its_days_at_the_station_and_their_cost() {
    // At the station, one hour ahead: 30 November at 23:30, then 1 December at 00:30, a later one
    // kept before an earlier one, and the 5th at 14:12, the last.
    let mut last = a_reading(3, "2026-12-05T13:12:00Z");
    last.cost = 500_000;
    let mut first_of_december = a_reading(2, "2026-11-30T23:30:00Z");
    first_of_december.cost = 440_000;
    let mut november = a_reading(1, "2026-11-30T22:30:00Z");
    november.cost = 1_000_000;
    let ledger = ledger_holding(&[november, last, first_of_december]);

    let month = month_at(&ledger, "2026-12-05T14:00:00Z");

    assert_eq!(
        month,
        MonthOfReadings {
            today: day("2026-12-05"),
            count: 2,
            last: Some(TimeAtTheStation {
                day: day("2026-12-05"),
                time: NaiveTime::from_hms_opt(14, 12, 0).expect("a time"),
            }),
            cost: 940_000,
        }
    );
}

#[test]
fn recette_rc5_k_a_month_without_a_reading_counts_none_and_costs_nothing() {
    let ledger = ledger_holding(&[a_reading(1, "2026-11-30T22:30:00Z")]);

    let month = month_at(&ledger, "2026-12-01T08:00:00Z");

    assert_eq!(
        month,
        MonthOfReadings {
            today: day("2026-12-01"),
            count: 0,
            last: None,
            cost: 0,
        }
    );
}
