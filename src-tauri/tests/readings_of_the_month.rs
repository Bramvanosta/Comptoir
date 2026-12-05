//! The readings by AI of the month as Réglages, Assistant says them (Recette rc.5 K): how many, in
//! which month, when the last was read beside today, and their cost in dollars with a French
//! decimal comma; nothing to cost without a reading. Fictional readings, at a station one hour
//! ahead of UTC, as the example venue in winter.

use std::sync::Arc;

use comptoir_assistant::ReadingLedger;
use comptoir_assistant::testing::InMemoryReadingLedger;
use comptoir_assistant::testing::contract::{a_reading, instant};
use comptoir_journal::testing::FixedClock;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{ReadingsOfTheStation, read_readings_of_the_month_inner};
use comptoir_lib::contract::ReadingsOfTheMonth;

/// The readings of the month at `now`, the ledger holding readings at these instants and costs.
async fn month_at(now: &str, kept: &[(String, u64)]) -> ReadingsOfTheMonth {
    let ledger = InMemoryReadingLedger::default();
    for (last, (at, cost)) in (1u128..).zip(kept) {
        let mut reading = a_reading(last, at);
        reading.cost = *cost;
        ledger.keep_reading(&reading).await.expect("kept");
    }
    let now = instant(now);
    read_readings_of_the_month_inner(&ReadingsOfTheStation {
        ledger,
        clock: Arc::new(FixedClock::at(now)),
        station_time: Arc::new(FixedStationTime::at(now, 1)),
    })
    .await
    .expect("the readings of the month")
}

#[tokio::test]
async fn recette_rc5_k_the_readings_of_the_month_their_last_today_and_their_cost_about_in_dollars()
{
    // One on 30 November at 23:30 at the station, eleven from the 1st, then the last today at
    // 14:12.
    let mut kept = vec![("2026-11-30T22:30:00Z".to_string(), 3_000_000)];
    for day in 1..=11 {
        kept.push((format!("2026-12-{day:02}T08:00:00Z"), 80_000));
    }
    kept.push(("2026-12-12T13:12:00Z".to_string(), 60_000));

    let month = month_at("2026-12-12T15:00:00Z", &kept).await;

    assert_eq!(
        month,
        ReadingsOfTheMonth {
            count: 12,
            said: "12 lectures en décembre, la dernière aujourd'hui à 14:12".to_string(),
            cost_shown: Some("environ 0,94\u{A0}$".to_string()),
            cost_in_millionths_of_a_dollar: "940000".to_string(),
        }
    );
}

#[tokio::test]
async fn recette_rc5_k_one_reading_yesterday_is_said_without_the_last_and_its_cost_rounded_half_up()
{
    let month = month_at(
        "2026-12-05T09:00:00Z",
        &[("2026-12-04T08:40:00Z".to_string(), 1_234_995_000)],
    )
    .await;

    assert_eq!(month.said, "1 lecture en décembre, hier à 09:40");
    assert_eq!(
        month.cost_shown.as_deref(),
        Some("environ 1\u{202F}235,00\u{A0}$")
    );
}

#[tokio::test]
async fn recette_rc5_k_a_reading_that_costs_less_than_a_cent_is_said_so() {
    let month = month_at(
        "2026-12-05T09:00:00Z",
        &[("2026-12-02T08:00:00Z".to_string(), 4_999)],
    )
    .await;

    assert_eq!(month.said, "1 lecture en décembre, le 2 déc. à 09:00");
    assert_eq!(month.cost_shown.as_deref(), Some("moins de 0,01\u{A0}$"));
}

#[tokio::test]
async fn recette_rc5_k_a_month_without_a_reading_says_so_and_shows_no_cost() {
    let month = month_at(
        "2026-12-01T08:00:00Z",
        &[("2026-11-30T22:30:00Z".to_string(), 80_000)],
    )
    .await;

    assert_eq!(
        month,
        ReadingsOfTheMonth {
            count: 0,
            said: "Aucune lecture en décembre".to_string(),
            cost_shown: None,
            cost_in_millionths_of_a_dollar: "0".to_string(),
        }
    );
}
