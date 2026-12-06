//! The cases of `money.test.ts` of the TypeScript kernel (removed in CPT-05.9) that concern
//! amounts, each kept. Those of a unit price are in `unit_price.rs`.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{Amount, BigInt, DivisionOutcome, ParsingOutcome, Ratio, Refusal, Sign};
use examples::{divided, euros, ratio, shown, whole};

const FORTY_DIGITS: &str = "1234567890123456789012345678901234567890";

#[test]
fn cpt_06_1_ac1_0_10_euros_plus_0_20_euros_is_exactly_0_30_euros() {
    assert_eq!(euros("0,10").plus(&euros("0,20")), euros("0,30"));
}

#[test]
fn cpt_06_1_ac2_9_20_euros_divided_by_12_then_multiplied_by_12_is_exactly_9_20_euros() {
    let twelfth = divided(&euros("9,20"), &Ratio::from(12));

    assert_eq!(twelfth.times(&Ratio::from(12)), euros("9,20"));
}

#[test]
fn cpt_06_1_ac2_the_twelfth_of_9_20_euros_is_shown_as_0_77_euros() {
    let twelfth = divided(&euros("9,20"), &Ratio::from(12));

    // 9,20 / 12 = 0,7666...
    assert_eq!(shown(&twelfth), "0,77 €");
}

#[test]
fn is_built_from_a_whole_number_of_cents() {
    assert_eq!(Amount::of_cents(940), euros("9,40"));
}

#[test]
fn is_parsed_from_a_decimal_text() {
    let cases = [
        ("a comma", "9,40", Ratio::of(47, 5)),
        ("a point and two decimals", "9.40", Ratio::of(47, 5)),
        ("a point and one decimal", "0.5", Ratio::of(1, 2)),
        ("a point and four decimals", "1.2505", Ratio::of(2501, 2000)),
        (
            "a comma and three decimals, as a French reader writes five quarters",
            "1,250",
            Ratio::of(5, 4),
        ),
        ("a space between thousands", "1 250,5", Ratio::of(2501, 2)),
        (
            "a narrow no-break space between thousands",
            "1\u{202f}250,5",
            Ratio::of(2501, 2),
        ),
        (
            "a no-break space between thousands",
            "12\u{a0}345\u{a0}678",
            Ratio::from(12_345_678),
        ),
        (
            "a first group of three digits",
            "123 456,78",
            Ratio::of(6_172_839, 50),
        ),
        (
            "narrow no-break spaces, forty characters at most though more than forty bytes",
            "1\u{202f}234\u{202f}567\u{202f}890\u{202f}123\u{202f}456\u{202f}789\u{202f}012,5",
            Ratio::of(whole("12345678901234567890125"), 10),
        ),
        ("a minus", "-3,5", Ratio::of(-7, 2)),
        ("spaces around it", " 12 ", Ratio::from(12)),
        // What the TypeScript `trim` removes, the Rust `trim` does not all.
        (
            "a zero width no-break space before it",
            "\u{feff}9,40",
            Ratio::of(47, 5),
        ),
        (
            "a tab and a no-break space around it",
            "\t9,40\u{a0}",
            Ratio::of(47, 5),
        ),
        (
            "more decimals than a number holds",
            "0,1234567890123456789",
            Ratio::of(1_234_567_890_123_456_789_i64, BigInt::from(10).pow(19)),
        ),
        (
            "a long whole number without groups",
            "123456789012",
            Ratio::from(123_456_789_012_i64),
        ),
        (
            "twenty decimals",
            "0,12345678901234567891",
            Ratio::of(whole("12345678901234567891"), BigInt::from(10).pow(20)),
        ),
    ];
    for (what, text, expected) in cases {
        assert_eq!(
            Amount::parse(text),
            Ok(Amount::of_euros(expected)),
            "a text with {what}"
        );
    }
}

#[test]
fn is_refused_without_a_panic_when_the_text_is_not_a_decimal_number() {
    let cases = [
        ("nothing", ""),
        ("letters", "neuf"),
        ("two separators", "9,4,0"),
        ("no digit before the separator", ",5"),
        ("no digit after the separator", "5,"),
        ("a group of two digits", "1 25"),
        ("a group of four digits before a space", "1234 567"),
        ("a group of four digits after a space", "1 2345"),
        ("a semicolon as separator", "9;40"),
        ("an apostrophe between thousands", "1'250"),
        ("a currency sign", "9,40 €"),
        ("an exponent", "1e3"),
        // The TypeScript `trim` keeps a next line (U+0085), which the Rust `trim` removes.
        ("a next line around it", "\u{85}9,40\u{85}"),
    ];
    for (what, text) in cases {
        assert_eq!(
            Amount::parse(text),
            Err(Refusal {
                outcome: ParsingOutcome::NotADecimal,
                message: format!(
                    "\"{text}\" is not an amount: expected one such as 9,40 or 1 250,5"
                ),
            }),
            "a text with {what}"
        );
    }
}

#[test]
fn is_parsed_from_a_text_of_forty_characters_the_longest_one_read() {
    assert_eq!(
        Amount::parse(FORTY_DIGITS),
        Ok(Amount::of_euros(Ratio::from(whole(FORTY_DIGITS))))
    );
}

#[test]
fn is_refused_for_a_text_beyond_forty_characters_of_which_the_message_repeats_the_first_forty() {
    assert_eq!(
        Amount::parse(&format!("{FORTY_DIGITS}1")),
        Err(Refusal {
            outcome: ParsingOutcome::NotADecimal,
            message: format!(
                "\"{FORTY_DIGITS}...\" is not an amount: expected one such as 9,40 or 1 250,5"
            ),
        })
    );
}

#[test]
fn is_refused_as_ambiguous_when_a_point_is_followed_by_exactly_three_digits() {
    for text in ["1.250", "0.188", "-12.500", "1 234.567"] {
        assert_eq!(
            Amount::parse(text),
            Err(Refusal {
                outcome: ParsingOutcome::AmbiguousPoint,
                message: format!(
                    "\"{text}\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250"
                ),
            })
        );
    }
}

#[test]
fn keeps_one_shape_for_equal_amounts_however_they_were_built() {
    assert_eq!(euros("0,50"), Amount::of_euros(Ratio::of(-2, -4)));
}

#[test]
fn is_subtracted_exactly() {
    assert_eq!(euros("0,30").minus(&euros("0,10")), euros("0,20"));
}

#[test]
fn is_multiplied_and_divided_by_an_exact_ratio() {
    let third = Ratio::of(1, 3);

    assert_eq!(euros("9,00").times(&third), euros("3,00"));
    assert_eq!(divided(&euros("3,00"), &third), euros("9,00"));
}

#[test]
fn refuses_a_division_by_zero_by_a_whole_number_or_a_ratio() {
    let refusal = Err(Refusal {
        outcome: DivisionOutcome::DivisionByZero,
        message: "an amount of 47/5 € cannot be divided by zero".to_string(),
    });

    assert_eq!(euros("9,40").divided_by(&Ratio::from(0)), refusal);
    assert_eq!(euros("9,40").divided_by(&ratio("0,0")), refusal);
}

#[test]
fn is_compared_with_another_and_knows_its_sign_and_whether_it_is_zero() {
    assert_eq!(euros("0,10").compare(&euros("0,20")), Sign::Negative);
    assert_eq!(euros("0,20").compare(&euros("0,10")), Sign::Positive);
    assert_eq!(euros("0,20").compare(&euros("0,200")), Sign::Zero);
    assert_eq!(euros("0,20"), euros("0,200"));
    assert_ne!(euros("0,20"), euros("0,21"));
    assert_eq!(euros("-0,01").sign(), Sign::Negative);
    assert_eq!(euros("0,01").sign(), Sign::Positive);
    assert_eq!(Amount::zero().sign(), Sign::Zero);
    assert!(euros("0,00").is_zero());
    assert!(!euros("0,01").is_zero());
}

// Half up means half away from zero: half a cent never goes towards zero, on either side.
#[test]
fn is_rounded_only_when_shown_half_a_cent_away_from_zero() {
    let cases = [
        ("0,005", "0,01 €"),
        ("-0,005", "-0,01 €"),
        ("0,0049", "0,00 €"),
        ("-0,0049", "0,00 €"),
        ("0,015", "0,02 €"),
        ("2,675", "2,68 €"),
        ("-2,675", "-2,68 €"),
        ("1250,5", "1250,50 €"),
    ];
    for (text, expected) in cases {
        assert_eq!(shown(&euros(text)), expected, "{text} €");
    }
}

// A price that must reach a figure is rounded up: never a cent below what it must be.
#[test]
fn is_rounded_up_to_the_fewest_whole_cents_that_are_it_or_more() {
    let cases = [
        ("6,861", 687),
        ("6,87", 687),
        ("6,870001", 688),
        ("0", 0),
        ("0,0001", 1),
        ("-0,019", -1),
        ("-0,01", -1),
        ("-0,0001", 0),
    ];
    for (text, cents) in cases {
        assert_eq!(
            euros(text).rounded_up_to_cents(),
            BigInt::from(cents),
            "{text} €"
        );
    }
}
