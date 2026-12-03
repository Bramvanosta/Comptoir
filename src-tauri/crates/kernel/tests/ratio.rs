//! The cases of `ratio.test.ts` of the TypeScript kernel (removed in CPT-05.9), each kept.

use comptoir_kernel::{DivisionOutcome, ParsingOutcome, Ratio, Refusal};

const FORTY_DIGITS: &str = "1234567890123456789012345678901234567890";

#[test]
fn equals_a_ratio_of_the_same_value_however_it_was_written() {
    assert_eq!(Ratio::of(1, 2), Ratio::of(-2, -4));
}

#[test]
fn does_not_equal_a_ratio_that_differs_by_its_denominator_alone() {
    assert_ne!(Ratio::of(1, 2), Ratio::of(1, 3));
}

#[test]
fn does_not_equal_a_ratio_that_differs_by_its_numerator_alone() {
    assert_ne!(Ratio::of(1, 3), Ratio::of(2, 3));
}

#[test]
fn is_kept_in_lowest_terms_with_a_positive_denominator() {
    let ratio = Ratio::of(-94, -10);

    assert_eq!(
        (
            ratio.numerator().to_string(),
            ratio.denominator().to_string()
        ),
        ("47".to_string(), "5".to_string())
    );
}

#[test]
fn is_refused_for_a_text_beyond_forty_characters_of_which_the_message_repeats_the_first_forty() {
    assert_eq!(
        Ratio::parse(&format!("{FORTY_DIGITS}1")),
        Err(Refusal {
            outcome: ParsingOutcome::NotADecimal,
            message: format!(
                "\"{FORTY_DIGITS}...\" is not a decimal number: expected one such as 9,40 or 1 250,5"
            ),
        })
    );
}

// A text's length is counted as the TypeScript counts it, in UTF-16 code units: an accented letter
// is one, though two bytes; an emoji is two, though one character.
#[test]
fn is_refused_with_the_whole_text_when_it_holds_forty_characters_at_most_though_more_bytes() {
    let text = "é".repeat(25);

    assert_eq!(
        Ratio::parse(&text).map_err(|refusal| refusal.message),
        Err(format!(
            "\"{text}\" is not a decimal number: expected one such as 9,40 or 1 250,5"
        ))
    );
}

#[test]
fn is_refused_for_a_text_beyond_forty_characters_counted_as_the_typescript_counts_them() {
    // Example: thirty digits, five emojis (two units each, forty in all), then a digit.
    let kept = format!("{}{}", "1".repeat(30), "\u{1f375}".repeat(5));

    assert_eq!(
        Ratio::parse(&format!("{kept}1")).map_err(|refusal| refusal.message),
        Err(format!(
            "\"{kept}...\" is not a decimal number: expected one such as 9,40 or 1 250,5"
        ))
    );
}

// The one deliberate difference from the TypeScript message: where the cut after forty units falls
// inside a character written with two (an emoji), the TypeScript keeps its first half, a lone
// surrogate, which a Rust text cannot hold; the Rust leaves the whole character out.
#[test]
fn leaves_out_of_its_message_a_character_that_the_cut_would_split() {
    let thirty_nine_digits = "1".repeat(39);

    assert_eq!(
        Ratio::parse(&format!("{thirty_nine_digits}\u{1f375}")).map_err(|refusal| refusal.message),
        Err(format!(
            "\"{thirty_nine_digits}...\" is not a decimal number: expected one such as 9,40 or 1 250,5"
        ))
    );
}

#[test]
fn is_refused_without_a_panic_for_a_text_that_is_not_a_decimal_number() {
    assert_eq!(
        Ratio::parse("neuf"),
        Err(Refusal {
            outcome: ParsingOutcome::NotADecimal,
            message: "\"neuf\" is not a decimal number: expected one such as 9,40 or 1 250,5"
                .to_string(),
        })
    );
}

#[test]
fn refuses_a_division_by_zero() {
    assert_eq!(
        Ratio::of(47, 5).divided_by(&Ratio::from(0)),
        Err(Refusal {
            outcome: DivisionOutcome::DivisionByZero,
            message: "47/5 cannot be divided by zero".to_string(),
        })
    );
}

#[test]
#[should_panic(expected = "the ratio 3/0 has a denominator of zero")]
fn panics_when_it_is_built_with_a_denominator_of_zero() {
    let _ = Ratio::of(3, 0);
}

#[test]
fn is_zero_when_its_value_is_zero_not_when_it_is_negative() {
    assert!(Ratio::of(0, 5).is_zero());
    assert!(!Ratio::of(-1, 5).is_zero());
}

#[test]
fn is_written_as_a_whole_number_or_as_a_fraction() {
    assert_eq!(Ratio::from(12).to_string(), "12");
    assert_eq!(Ratio::of(94, 10).to_string(), "47/5");
}
