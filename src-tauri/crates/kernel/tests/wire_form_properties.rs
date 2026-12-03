//! The properties of `wire-form.property.test.ts` of the TypeScript kernel (removed in CPT-05.9),
//! rewritten with proptest, and the refusal of what is longer than a wire form allows.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{
    BigInt, MOST_DIGITS_OF_A_WIRE_FORM, Quantity, QuantityWireForm, Ratio, RatioWireForm, Refusal,
    Unit, WireFormOutcome,
};
use examples::whole;
use proptest::prelude::*;

const NOT_A_RATIO: &str = "a ratio travels as { numerator, denominator }, two whole numbers in base ten written as texts of at most 40 digits, the denominator above zero, such as { \"numerator\": \"47\", \"denominator\": \"5\" }";

/// A whole number of `digits` digits at most, zeros first allowed, and its sign.
fn wholes(digits: std::ops::RangeInclusive<usize>) -> impl Strategy<Value = BigInt> {
    let (fewest, most) = (*digits.start(), *digits.end());
    (
        any::<bool>(),
        proptest::string::string_regex(&format!("[0-9]{{{fewest},{most}}}"))
            .expect("a pattern of digits"),
    )
        .prop_map(|(negative, digits)| {
            let magnitude = whole(&digits);
            if negative { -magnitude } else { magnitude }
        })
}

/// A whole number above zero of `digits` digits at most.
fn positive_wholes(digits: std::ops::RangeInclusive<usize>) -> impl Strategy<Value = BigInt> {
    wholes(digits)
        .prop_map(|whole| if whole < BigInt::ZERO { -whole } else { whole })
        .prop_filter("a whole number above zero", |whole| *whole > BigInt::ZERO)
}

/// A ratio up to the longest whole numbers the wire form reads: forty digits, the sign apart.
fn ratios() -> impl Strategy<Value = Ratio> {
    (
        wholes(1..=MOST_DIGITS_OF_A_WIRE_FORM),
        positive_wholes(1..=MOST_DIGITS_OF_A_WIRE_FORM),
    )
        .prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

/// A ratio whose numerator or denominator is one to four digits longer than a wire form allows,
/// the other one: such a ratio is in lowest terms.
fn ratios_beyond_the_wire_form() -> impl Strategy<Value = Ratio> {
    let most = MOST_DIGITS_OF_A_WIRE_FORM;
    let longer = format!("[1-9][0-9]{{{most},{}}}", most + 3);
    (
        proptest::string::string_regex(&longer).expect("a pattern of digits"),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(digits, negative, numerator_is_long)| {
            let (long, one) = (whole(&digits), BigInt::from(1));
            let sign = if negative {
                BigInt::from(-1)
            } else {
                one.clone()
            };
            if numerator_is_long {
                Ratio::of(sign * long, one)
            } else {
                Ratio::of(sign, long)
            }
        })
}

fn quantities() -> impl Strategy<Value = Quantity> {
    (ratios(), proptest::sample::select(Unit::ALL.to_vec()))
        .prop_map(|(value, unit)| Quantity::of(value, unit))
}

proptest! {
    #[test]
    fn the_wire_form_gives_back_the_ratio_that_was_written(ratio in ratios()) {
        prop_assert_eq!(RatioWireForm::of(&ratio).read(), Ok(ratio));
    }

    #[test]
    fn cpt_19_3_ac4_the_wire_form_gives_back_the_quantity_that_was_written(
        quantity in quantities(),
    ) {
        prop_assert_eq!(QuantityWireForm::of(&quantity).read(), Ok(quantity));
    }

    #[test]
    fn the_wire_form_of_a_ratio_beyond_forty_digits_is_written_and_refused_when_read(
        ratio in ratios_beyond_the_wire_form(),
    ) {
        prop_assert_eq!(
            RatioWireForm::of(&ratio).read(),
            Err(Refusal {
                outcome: WireFormOutcome::NotARatio,
                message: NOT_A_RATIO.to_string(),
            })
        );
    }
}
