//! The spending on reading by AI as Réglages, Assistant says it (Recette rc.5 K, then the acceptance
//! of 0.3.0-rc.3, CPT-38): the month, its cost in dollars with a French decimal comma, how many
//! readings and when the last was read beside today; then the twelve months it ends, each drawn
//! against the one that cost the most, and their total. Fictional readings, at a station one hour
//! ahead of UTC, as the example venue in winter.

use std::sync::Arc;

use comptoir_assistant::ReadingLedger;
use comptoir_assistant::testing::InMemoryReadingLedger;
use comptoir_assistant::testing::contract::{a_reading, instant};
use comptoir_journal::testing::FixedClock;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{ReadingsOfTheStation, read_readings_of_the_month_inner};
use comptoir_lib::contract::{ReadingsOfAMonth, ReadingsOfTheMonth};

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

    assert_eq!(month.count, 12);
    assert_eq!(
        month.said,
        "Décembre\u{202F}: environ 0,94\u{A0}$, 12 lectures, la dernière aujourd'hui à 14:12"
    );
    assert_eq!(month.cost_in_millionths_of_a_dollar, "940000");
}

#[tokio::test]
async fn recette_rc5_k_one_reading_yesterday_is_said_without_the_last_and_its_cost_rounded_half_up()
{
    let month = month_at(
        "2026-12-05T09:00:00Z",
        &[("2026-12-04T08:40:00Z".to_string(), 1_234_995_000)],
    )
    .await;

    assert_eq!(
        month.said,
        "Décembre\u{202F}: environ 1\u{202F}235,00\u{A0}$, 1 lecture, hier à 09:40"
    );
    assert_eq!(
        month.months.last().and_then(|it| it.cost_shown.as_deref()),
        Some("1\u{202F}235,00\u{A0}$")
    );
}

#[tokio::test]
async fn recette_rc5_k_a_reading_that_costs_less_than_a_cent_is_said_so() {
    let month = month_at(
        "2026-12-05T09:00:00Z",
        &[("2026-12-02T08:00:00Z".to_string(), 4_999)],
    )
    .await;

    assert_eq!(
        month.said,
        "Décembre\u{202F}: moins de 0,01\u{A0}$, 1 lecture, le 2 déc. à 09:00"
    );
    assert_eq!(
        month.months.last().and_then(|it| it.cost_shown.as_deref()),
        Some("<\u{A0}0,01\u{A0}$")
    );
}

#[tokio::test]
async fn recette_rc5_k_a_month_without_a_reading_says_so_and_shows_no_cost() {
    let month = month_at(
        "2026-12-01T08:00:00Z",
        &[("2026-11-30T22:30:00Z".to_string(), 80_000)],
    )
    .await;

    assert_eq!(month.count, 0);
    assert_eq!(month.said, "Décembre\u{202F}: aucune lecture");
    assert_eq!(month.cost_in_millionths_of_a_dollar, "0");
    let december = month.months.last().expect("the month of today");
    assert_eq!(december.cost_shown, None);
    assert_eq!(december.drawn, None);
    assert_eq!(
        month.total_said,
        "environ 0,08\u{A0}$ sur 12 mois, 1 lecture"
    );
}

/// A month as its bar says it, with readings.
fn a_month(name: &str, of_the_year: &str, said: &str, cost: &str, drawn: &str) -> ReadingsOfAMonth {
    ReadingsOfAMonth {
        name_shown: name.to_string(),
        month_shown: of_the_year.to_string(),
        said: said.to_string(),
        cost_shown: Some(cost.to_string()),
        drawn: Some(drawn.to_string()),
    }
}

/// A month as its bar says it, without a reading.
fn a_month_without(name: &str, of_the_year: &str) -> ReadingsOfAMonth {
    ReadingsOfAMonth {
        name_shown: name.to_string(),
        month_shown: of_the_year.to_string(),
        said: "aucune lecture".to_string(),
        cost_shown: None,
        drawn: None,
    }
}

#[tokio::test]
async fn recette_0_3_0_rc_3_cpt_38_the_twelve_months_end_with_today_s_each_drawn_against_the_most_and_their_total()
 {
    // A reading of 1 December 2025 at the station, thirteen months back, which is not counted; one
    // of January 2026 that cost little; two in October, the month that cost the most; one on 31
    // October at 23:30 UTC, 1 November at the station; and the readings of December.
    let kept = [
        ("2025-12-01T08:00:00Z".to_string(), 500_000),
        ("2026-01-15T08:00:00Z".to_string(), 10_000),
        ("2026-10-02T08:00:00Z".to_string(), 400_000),
        ("2026-10-20T08:00:00Z".to_string(), 290_000),
        ("2026-10-31T23:30:00Z".to_string(), 510_000),
        ("2026-12-21T10:38:00Z".to_string(), 520_000),
    ];

    let month = month_at("2026-12-22T09:00:00Z", &kept).await;

    assert_eq!(
        month.said,
        "Décembre\u{202F}: environ 0,52\u{A0}$, 1 lecture, hier à 11:38"
    );
    let without = [
        ("févr.", "février 2026"),
        ("mars", "mars 2026"),
        ("avr.", "avril 2026"),
        ("mai", "mai 2026"),
        ("juin", "juin 2026"),
        ("juil.", "juillet 2026"),
        ("août", "août 2026"),
        ("sept.", "septembre 2026"),
    ];
    let mut expected = vec![a_month(
        "janv.",
        "janvier 2026",
        "environ 0,01\u{A0}$, 1 lecture",
        "0,01\u{A0}$",
        "5",
    )];
    expected.extend(without.map(|(name, of_the_year)| a_month_without(name, of_the_year)));
    expected.extend([
        a_month(
            "oct.",
            "octobre 2026",
            "environ 0,69\u{A0}$, 2 lectures",
            "0,69\u{A0}$",
            "100",
        ),
        a_month(
            "nov.",
            "novembre 2026",
            "environ 0,51\u{A0}$, 1 lecture",
            "0,51\u{A0}$",
            "73.91",
        ),
        a_month(
            "déc.",
            "décembre 2026",
            "environ 0,52\u{A0}$, 1 lecture",
            "0,52\u{A0}$",
            "75.36",
        ),
    ]);
    assert_eq!(month.months, expected);
    assert_eq!(
        month.total_said,
        "environ 1,73\u{A0}$ sur 12 mois, 5 lectures"
    );
}

#[tokio::test]
async fn recette_0_3_0_rc_3_cpt_38_without_a_reading_in_twelve_months_every_month_is_a_stroke() {
    let month = month_at("2026-12-22T09:00:00Z", &[]).await;

    assert_eq!(month.months.len(), 12);
    assert!(month.months.iter().all(|it| it.drawn.is_none()));
    assert_eq!(month.total_said, "Aucune lecture sur 12 mois");
}
