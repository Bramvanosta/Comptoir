//! A day typed as French writes it (`typed_day`), read against today at the venue, an example
//! 2026-12-04.

use comptoir_kernel::{CalendarDay, CalendarDayOutcome, typed_day};

fn today() -> CalendarDay {
    CalendarDay::parse("2026-12-04").expect("a day")
}

/// The day the text means, as the wire writes it.
fn read(text: &str) -> String {
    typed_day(text, &today())
        .unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
        .to_string()
}

#[test]
fn cpt_25_12_ac1_reads_each_form_of_a_day_as_the_day_meant() {
    for (typed, meant) in [
        ("30 nov. 2026", "2026-11-30"),
        ("30 novembre 2026", "2026-11-30"),
        ("30/11/2026", "2026-11-30"),
        ("30/11", "2026-11-30"),
        ("30 nov.", "2026-11-30"),
        ("30 nov", "2026-11-30"),
        ("  30  Novembre  ", "2026-11-30"),
        ("1er déc. 2026", "2026-12-01"),
        ("1 dec", "2026-12-01"),
        ("05/01/2027", "2027-01-05"),
        ("5/1", "2026-01-05"),
        ("12 févr. 2026", "2026-02-12"),
        ("12 fevrier", "2026-02-12"),
        ("15 août 2026", "2026-08-15"),
        ("29 FÉVR. 2028", "2028-02-29"),
        ("2026-11-30", "2026-11-30"),
    ] {
        assert_eq!(read(typed), meant, "{typed}");
    }
}

#[test]
fn cpt_25_12_ac2_refuses_a_text_no_day_is_read_from_with_a_message_that_repeats_nothing_of_it() {
    for typed in [
        "31 nov.",
        "31/11/2026",
        "29 févr. 2026",
        "demain",
        "",
        "   ",
        "30",
        "30 nov. 26",
        "30/11/26",
        "30 brumaire",
        "0/11",
        "30/13",
        "123/11",
        "30 nov. 2026 midi",
        "30/11/2026/1",
        "2026-11-31",
        "١٢/١١",
        &"30 ".repeat(30),
    ] {
        let refusal = typed_day(typed, &today()).expect_err(typed);
        assert_eq!(
            refusal.outcome,
            CalendarDayOutcome::NotACalendarDay,
            "{typed}"
        );
        assert_eq!(
            refusal.message,
            "a day is written as French writes it, such as 30 nov. 2026, 30 novembre 2026, \
             30/11/2026 or 30/11, or as the year, the month and the day, such as 2026-11-30",
            "{typed}"
        );
    }
}
