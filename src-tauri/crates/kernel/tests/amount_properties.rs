//! The properties of `money.property.test.ts` of the TypeScript kernel (removed in CPT-05.9) that
//! concern amounts, rewritten with proptest. Those of quantities and unit prices are in
//! `quantity_properties.rs`.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use std::path::Path;

use comptoir_kernel::{Amount, Ratio, Sign};
use examples::divided;
use proptest::prelude::*;

// Bounded so that the run stays fast: up to a thousand billion, in millionths at the finest.
const LARGEST_NUMERATOR: i64 = 1_000_000_000_000;
const LARGEST_DENOMINATOR: i64 = 1_000_000;

fn ratios() -> impl Strategy<Value = Ratio> {
    (
        -LARGEST_NUMERATOR..=LARGEST_NUMERATOR,
        1..=LARGEST_DENOMINATOR,
    )
        .prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn ratios_but_zero() -> impl Strategy<Value = Ratio> {
    ratios().prop_filter("a ratio other than zero", |ratio| !ratio.is_zero())
}

fn wholes_but_zero() -> impl Strategy<Value = Ratio> {
    (-LARGEST_NUMERATOR..=LARGEST_NUMERATOR)
        .prop_filter("a whole number other than zero", |whole| *whole != 0)
        .prop_map(Ratio::from)
}

fn amounts() -> impl Strategy<Value = Amount> {
    ratios().prop_map(Amount::of_euros)
}

proptest! {
    #[test]
    fn amounts_add_up_in_any_order(a in amounts(), b in amounts()) {
        prop_assert_eq!(a.plus(&b), b.plus(&a));
    }

    #[test]
    fn amounts_add_up_in_any_grouping(a in amounts(), b in amounts(), c in amounts()) {
        prop_assert_eq!(a.plus(&b).plus(&c), a.plus(&b.plus(&c)));
    }

    #[test]
    fn cpt_06_1_ac2_amounts_come_back_when_divided_by_a_whole_number_then_multiplied_by_it(
        amount in amounts(),
        n in wholes_but_zero(),
    ) {
        prop_assert_eq!(divided(&amount, &n).times(&n), amount);
    }

    #[test]
    fn amounts_come_back_when_divided_by_a_ratio_then_multiplied_by_it(
        amount in amounts(),
        ratio in ratios_but_zero(),
    ) {
        prop_assert_eq!(divided(&amount, &ratio).times(&ratio), amount);
    }

    #[test]
    fn amounts_multiply_a_sum_as_they_multiply_its_terms(
        a in amounts(),
        b in amounts(),
        ratio in ratios(),
    ) {
        // (a + b) × r is a × r + b × r
        prop_assert_eq!(a.plus(&b).times(&ratio), a.times(&ratio).plus(&b.times(&ratio)));
    }

    #[test]
    fn amounts_are_shown_within_half_a_cent_of_what_they_are(amount in amounts()) {
        let half_a_cent = Amount::of_euros(Ratio::of(1, 200));
        let gap = Amount::of_cents(amount.rounded_to_cents()).minus(&amount);

        prop_assert_ne!(gap.compare(&half_a_cent), Sign::Positive);
        prop_assert_ne!(gap.compare(&half_a_cent.times(&Ratio::from(-1))), Sign::Negative);
    }

    // Half a cent goes away from zero: an amount and its opposite show opposite cents.
    #[test]
    fn amounts_and_their_opposites_are_shown_as_opposite_cents(amount in amounts()) {
        let opposite = amount.times(&Ratio::from(-1));

        prop_assert_eq!(opposite.rounded_to_cents(), -amount.rounded_to_cents());
    }

    // Rounded up, an amount is at most a cent short of the cents it gives, and never above them.
    #[test]
    fn amounts_rounded_up_are_their_cents_or_less_within_a_cent(amount in amounts()) {
        let gap = Amount::of_cents(amount.rounded_up_to_cents()).minus(&amount);

        prop_assert_ne!(gap.sign(), Sign::Negative);
        prop_assert_eq!(gap.compare(&Amount::of_cents(1)), Sign::Negative);
    }
}

/// The source files of the kernel, read for what they must not name.
fn kernel_sources() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources: Vec<(String, String)> = std::fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.expect("a file of src/").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (
                format!("src/{}", path.file_name().unwrap_or_default().display()),
                text,
            )
        })
        .collect();
    sources.sort();
    sources
}

/// Whether a line names a floating-point type or a conversion to or from one: `f64`, `to_f64`,
/// `from_float`, `approximate_float`.
fn names_a_floating_point_type(line: &str) -> bool {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .flat_map(|identifier| identifier.split('_'))
        .any(|part| ["f32", "f64", "float"].contains(&part))
}

#[test]
fn no_figure_of_the_kernel_goes_through_a_floating_point_type() {
    let sources = kernel_sources();
    assert!(
        sources.iter().any(|(path, _)| path.ends_with("amount.rs")),
        "the scan reads no source of the kernel: {sources:?}"
    );
    let found: Vec<String> = sources
        .iter()
        .flat_map(|(path, text)| {
            text.lines()
                .enumerate()
                .filter(|(_, line)| names_a_floating_point_type(line))
                .map(move |(at, line)| format!("{path}:{}: {}", at + 1, line.trim()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a figure goes through a floating-point type:\n{}",
        found.join("\n")
    );
}
