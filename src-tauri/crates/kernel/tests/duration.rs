//! The cases of `duration.test.ts` of the TypeScript kernel (removed in CPT-05.9), but a number of
//! minutes that is not whole, not a number or infinite: the kernel takes a whole number, and such a
//! number is refused where it is decoded.

use comptoir_kernel::{Duration, DurationOutcome, Refusal};

const SAID: &str = "the working time of a step";

#[test]
fn is_whole_minutes_from_1_to_30_days() {
    for minutes in [1, 25, 43_200] {
        let duration = Duration::of_minutes(minutes, SAID);

        assert_eq!(duration.map(|d| d.minutes()), Ok(minutes.unsigned_abs()));
    }
}

#[test]
fn is_refused_in_the_words_of_its_caller() {
    for (what, minutes) in [
        ("zero", 0),
        ("below zero", -5),
        ("one minute more than 30 days", 43_201),
    ] {
        assert_eq!(
            Duration::of_minutes(minutes, SAID),
            Err(Refusal {
                outcome: DurationOutcome::InvalidDuration,
                message: "the working time of a step is a whole number of minutes from 1 to 43200 (30 days), such as 25".to_string(),
            }),
            "{what}"
        );
    }
}

#[test]
fn adds_up_exactly_past_30_days_too_from_no_time_at_all() {
    let twenty_days = Duration::of_minutes(28_800, SAID).expect("twenty days");

    let total = Duration::ZERO.plus(twenty_days).plus(twenty_days);

    assert_eq!(total.minutes(), 57_600);
    assert_eq!(Duration::ZERO.minutes(), 0);
}
