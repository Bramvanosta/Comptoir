//! The cases of `wire-form.test.ts` of the TypeScript kernel (removed in CPT-05.9), each that a
//! typed wire form can carry: a numerator that is a number, a missing field, a text or nothing are
//! refused by the reading of JSON, before the kernel.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{
    Quantity, QuantityWireForm, Ratio, RatioWireForm, Refusal, Unit, WireFormOutcome,
};
use examples::whole;

const FORTY_DIGITS: &str = "1234567890123456789012345678901234567890";

fn not_a_ratio() -> Result<Ratio, Refusal<WireFormOutcome>> {
    Err(Refusal {
        outcome: WireFormOutcome::NotARatio,
        message: "a ratio travels as { numerator, denominator }, two whole numbers in base ten written as texts of at most 40 digits, the denominator above zero, such as { \"numerator\": \"47\", \"denominator\": \"5\" }".to_string(),
    })
}

fn wire_form(numerator: &str, denominator: &str) -> RatioWireForm {
    RatioWireForm {
        numerator: numerator.to_string(),
        denominator: denominator.to_string(),
    }
}

#[test]
fn writes_the_numerator_and_the_denominator_as_texts() {
    assert_eq!(RatioWireForm::of(&Ratio::of(-47, 5)), wire_form("-47", "5"));
}

#[test]
fn reads_back_a_ratio_in_lowest_terms_2_4_reads_as_1_2() {
    assert_eq!(wire_form("2", "4").read(), Ok(Ratio::of(1, 2)));
}

#[test]
fn reads_the_longest_whole_numbers_a_table_keeps() {
    let below_zero = format!("-{FORTY_DIGITS}");
    let cases = [
        ("a numerator of forty digits", FORTY_DIGITS, "1"),
        (
            "a numerator of forty digits below zero, the sign apart",
            below_zero.as_str(),
            "1",
        ),
        ("a denominator of forty digits", "1", FORTY_DIGITS),
    ];
    for (what, numerator, denominator) in cases {
        assert_eq!(
            wire_form(numerator, denominator).read(),
            Ok(Ratio::of(whole(numerator), whole(denominator))),
            "{what}"
        );
    }
}

#[test]
fn refuses_without_a_panic_what_is_not_the_wire_form_of_a_ratio() {
    let beyond = format!("{FORTY_DIGITS}1");
    let beyond_below_zero = format!("-{FORTY_DIGITS}1");
    let zeros_first = format!("0{FORTY_DIGITS}");
    let cases = [
        ("a denominator of zero", "1", "0"),
        ("a denominator below zero", "1", "-2"),
        ("a numerator with decimals", "1,5", "2"),
        ("a numerator in another notation", "0x10", "1"),
        ("an empty numerator", "", "1"),
        ("a numerator beyond forty digits", beyond.as_str(), "1"),
        (
            "a numerator beyond forty digits below zero",
            beyond_below_zero.as_str(),
            "1",
        ),
        ("a denominator beyond forty digits", "1", beyond.as_str()),
        (
            "a denominator beyond forty digits, zeros first",
            "1",
            zeros_first.as_str(),
        ),
        ("a numerator that is a minus alone", "-", "1"),
        ("a numerator with a plus", "+1", "1"),
    ];
    for (what, numerator, denominator) in cases {
        assert_eq!(
            wire_form(numerator, denominator).read(),
            not_a_ratio(),
            "{what}"
        );
    }
}

fn quantity_wire_form(numerator: &str, denominator: &str, unit: &str) -> QuantityWireForm {
    QuantityWireForm {
        value: wire_form(numerator, denominator),
        unit: unit.to_string(),
    }
}

#[test]
fn writes_the_value_of_a_quantity_as_a_ratio_travels_and_its_unit() {
    assert_eq!(
        QuantityWireForm::of(&Quantity::of(Ratio::of(1, 3), Unit::Litre)),
        quantity_wire_form("1", "3", "litre")
    );
}

#[test]
fn cpt_19_3_ac4_reads_back_a_quantity_in_the_unit_it_was_written_in() {
    assert_eq!(
        quantity_wire_form("1000", "1", "gram").read(),
        Ok(Quantity::of(1000, Unit::Gram))
    );
}

const NOT_A_QUANTITY: &str = "a quantity travels as { value, unit }, a ratio and one of gram, kilogram, millilitre, litre, piece, such as { \"value\": { \"numerator\": \"60\", \"denominator\": \"1\" }, \"unit\": \"gram\" }";

fn not_a_quantity() -> Result<Quantity, Refusal<WireFormOutcome>> {
    Err(Refusal {
        outcome: WireFormOutcome::NotAQuantity,
        message: NOT_A_QUANTITY.to_string(),
    })
}

#[test]
fn cpt_19_3_ac4_refuses_without_a_panic_a_unit_that_is_none() {
    let cases = [
        ("a unit that is none", "ounce"),
        ("a unit with a capital", "Gram"),
        ("a unit in the plural", "grams"),
        ("a unit after a space", " gram"),
    ];
    for (what, unit) in cases {
        assert_eq!(
            quantity_wire_form("1", "1", unit).read(),
            not_a_quantity(),
            "{what}"
        );
    }
}

#[test]
fn refuses_a_unit_that_is_none_before_a_value_that_is_not_a_ratio() {
    assert_eq!(
        quantity_wire_form("1", "0", "ounce").read(),
        not_a_quantity()
    );
}

#[test]
fn refuses_a_value_of_a_quantity_that_is_not_the_wire_form_of_a_ratio_as_a_ratio_is_refused() {
    assert_eq!(
        quantity_wire_form("1", "0", "gram").read().err(),
        not_a_ratio().err()
    );
}
