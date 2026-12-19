//! The contract of a ledger of the readings by AI, which the ledger in memory and the one on
//! SQLite pass: each case takes a ledger that holds nothing. Fictional readings.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::ports::ReadingLedger;
use crate::domain::reading::AiReading;

/// An instant of a case, written in RFC 3339.
pub fn instant(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap_or_else(|e| panic!("{text} is no instant: {e}"))
        .with_timezone(&Utc)
}

/// A reading of an example model at `at`, its identifier ending in `last`.
pub fn a_reading(last: u128, at: &str) -> AiReading {
    AiReading {
        id: Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0000 + last),
        at: instant(at),
        model: "modele-exemple".to_string(),
        input_tokens: 1834,
        output_tokens: 712,
        cost: 21_576,
    }
}

async fn kept<L: ReadingLedger>(ledger: &L, reading: &AiReading) {
    ledger
        .keep_reading(reading)
        .await
        .unwrap_or_else(|e| panic!("the reading {} kept: {e}", reading.id));
}

async fn since<L: ReadingLedger>(ledger: &L, at: &str) -> Vec<AiReading> {
    ledger
        .readings_since(instant(at))
        .await
        .unwrap_or_else(|e| panic!("the readings since {at}: {e}"))
}

/// Recette rc.5 K: a reading kept is read back whole, its moment to the nanosecond, its tokens and
/// its cost however large.
pub async fn a_reading_kept_is_read_back_whole<L: ReadingLedger>(ledger: L) {
    let mut reading = a_reading(1, "2026-12-05T13:12:07.123456789Z");
    reading.model = "claude-exemple-1".to_string();
    reading.input_tokens = 4_000_000_000;
    reading.output_tokens = 0;
    reading.cost = 16_000_000_000_000;

    kept(&ledger, &reading).await;

    assert_eq!(
        since(&ledger, "2026-12-05T13:12:07.123456789Z").await,
        [reading]
    );
}

/// Recette rc.5 K: the readings since an instant are those at it and after, in the order of their
/// moments, whatever the order they were kept in.
pub async fn the_readings_since_an_instant_are_those_at_it_and_after_in_their_order<
    L: ReadingLedger,
>(
    ledger: L,
) {
    let before = a_reading(1, "2026-11-30T22:59:59.999999999Z");
    let at = a_reading(2, "2026-11-30T23:00:00Z");
    let latest = a_reading(3, "2026-12-05T13:12:00Z");
    let between = a_reading(4, "2026-12-01T08:00:00Z");
    for reading in [&before, &latest, &at, &between] {
        kept(&ledger, reading).await;
    }

    assert_eq!(
        since(&ledger, "2026-11-30T23:00:00Z").await,
        [at, between, latest]
    );
    assert_eq!(since(&ledger, "2026-12-06T00:00:00Z").await, []);
}

/// CPT-29.14: a reading is found by its identifier, whole, and none is found for an identifier no
/// reading has, among others kept.
pub async fn a_reading_is_found_by_its_identifier<L: ReadingLedger>(ledger: L) {
    let first = a_reading(1, "2026-11-30T09:00:00Z");
    let second = a_reading(2, "2026-11-30T14:38:00Z");
    let third = a_reading(3, "2026-12-01T08:00:00Z");
    for reading in [&first, &second, &third] {
        kept(&ledger, reading).await;
    }

    let found = async |id| {
        ledger
            .find_reading(id)
            .await
            .unwrap_or_else(|e| panic!("the reading {id} found: {e}"))
    };
    assert_eq!(found(second.id).await, Some(second.clone()));
    assert_eq!(found(a_reading(4, "2026-11-30T09:00:00Z").id).await, None);
}
