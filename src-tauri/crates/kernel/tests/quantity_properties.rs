//! The properties of `money.property.test.ts` of the TypeScript kernel (removed in CPT-05.9) that
//! concern quantities and unit prices, rewritten with proptest.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{
    Amount, Conversion, Quantity, QuantityOutcome, Ratio, Refusal, Sign, Unit, UnitPrice,
};
use examples::{conversion, divided, unit_price};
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

fn positive_ratios() -> impl Strategy<Value = Ratio> {
    (1..=LARGEST_DENOMINATOR, 1..=LARGEST_DENOMINATOR)
        .prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn wholes() -> impl Strategy<Value = Ratio> {
    (-LARGEST_NUMERATOR..=LARGEST_NUMERATOR).prop_map(Ratio::from)
}

fn amounts() -> impl Strategy<Value = Amount> {
    ratios().prop_map(Amount::of_euros)
}

fn units() -> impl Strategy<Value = Unit> {
    proptest::sample::select(Unit::ALL.to_vec())
}

fn quantities() -> impl Strategy<Value = Quantity> {
    (ratios(), units()).prop_map(|(value, unit)| Quantity::of(value, unit))
}

/// A quantity, and two units of its dimension.
fn quantities_with_two_units_of_their_dimension() -> impl Strategy<Value = (Quantity, Unit, Unit)> {
    quantities().prop_flat_map(|quantity| {
        let same_dimension: Vec<Unit> = Unit::ALL
            .into_iter()
            .filter(|unit| unit.dimension() == quantity.dimension())
            .collect();
        (
            Just(quantity),
            proptest::sample::select(same_dimension.clone()),
            proptest::sample::select(same_dimension),
        )
    })
}

/// Two units of two dimensions: the one a price is for, and another.
fn units_of_two_dimensions() -> impl Strategy<Value = (Unit, Unit)> {
    (units(), units()).prop_filter("two dimensions", |(priced, other)| {
        priced.dimension() != other.dimension()
    })
}

/// Three units of three dimensions.
fn units_of_three_dimensions() -> impl Strategy<Value = (Unit, Unit, Unit)> {
    (units(), units(), units()).prop_filter("three dimensions", |(first, second, third)| {
        let dimensions = [first.dimension(), second.dimension(), third.dimension()];
        dimensions[0] != dimensions[1]
            && dimensions[1] != dimensions[2]
            && dimensions[0] != dimensions[2]
    })
}

fn amount_of(price: &UnitPrice, quantity: &Quantity, link: Option<&Conversion>) -> Amount {
    price
        .amount_for(quantity, link)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn counted(quantity: &Quantity, unit: Unit) -> Quantity {
    quantity
        .in_unit(unit, None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn sum_of(first: &Quantity, second: &Quantity) -> Quantity {
    first
        .plus(second, None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

proptest! {
    #[test]
    fn quantities_come_back_when_counted_in_another_unit_of_their_dimension_then_in_their_own(
        (quantity, unit, _) in quantities_with_two_units_of_their_dimension(),
    ) {
        prop_assert_eq!(counted(&counted(&quantity, unit), quantity.unit()), quantity);
    }

    #[test]
    fn cpt_19_3_ac2_quantities_come_back_exactly_when_counted_in_one_unit_then_another_and_back(
        (quantity, first, second) in quantities_with_two_units_of_their_dimension(),
    ) {
        let there = counted(&counted(&quantity, first), second);
        prop_assert_eq!(counted(&counted(&there, first), quantity.unit()), quantity);
    }

    #[test]
    fn cpt_06_1_ac3_quantities_add_up_to_the_same_sum_whatever_units_the_terms_are_written_in(
        (first, unit_of_second, other_unit) in quantities_with_two_units_of_their_dimension(),
        value_of_second in ratios(),
    ) {
        let second = Quantity::of(value_of_second, unit_of_second);
        let sum = sum_of(&first, &second);
        let sum_of_rewritten = sum_of(&counted(&first, other_unit), &counted(&second, other_unit));

        prop_assert_eq!(sum.compare(&sum_of_rewritten, None), Ok(Sign::Zero));
    }
}

proptest! {
    #[test]
    fn cpt_06_1_ac5_quantities_cost_n_times_the_amount_when_multiplied_by_a_whole_number_n(
        amount in amounts(),
        (priced_value, priced_unit) in (positive_ratios(), units()),
        (linked_value, unit) in (positive_ratios(), units()),
        value in ratios(),
        n in wholes(),
    ) {
        let priced_quantity = Quantity::of(priced_value, priced_unit);
        let price = unit_price(&amount, &priced_quantity);
        let quantity = Quantity::of(value, unit);
        // The two dimensions are linked by a conversion when they differ, as an article does.
        let link = (unit.dimension() != priced_unit.dimension())
            .then(|| conversion(priced_quantity, Quantity::of(linked_value, unit)));
        let once = amount_of(&price, &quantity, link.as_ref());

        prop_assert_eq!(
            amount_of(&price, &quantity.times(&n), link.as_ref()),
            once.times(&n)
        );
    }

    #[test]
    fn quantities_are_refused_a_price_through_a_conversion_that_links_another_pair_of_dimensions(
        (amount, positive, value) in (amounts(), positive_ratios(), ratios()),
        (priced_unit, unit, other_unit) in units_of_three_dimensions(),
        links_the_priced_unit in any::<bool>(),
    ) {
        let price = unit_price(&amount, &Quantity::of(positive.clone(), priced_unit));
        let link = conversion(
            Quantity::of(positive.clone(), if links_the_priced_unit { priced_unit } else { unit }),
            Quantity::of(positive, other_unit),
        );
        let refusal = price
            .amount_for(&Quantity::of(value, unit), Some(&link))
            .expect_err("a conversion of another pair of dimensions prices nothing");

        prop_assert_eq!(
            refusal.outcome,
            QuantityOutcome::MissingConversion {
                from: unit.dimension(),
                to: priced_unit.dimension(),
            }
        );
    }

    #[test]
    fn cpt_19_3_ac3_a_quantity_of_another_dimension_costs_what_it_costs_once_converted(
        (amount, priced_value, linked_value, value) in
            (amounts(), positive_ratios(), positive_ratios(), ratios()),
        (priced_unit, unit) in units_of_two_dimensions(),
    ) {
        let price = unit_price(&amount, &Quantity::of(priced_value.clone(), priced_unit));
        let link = conversion(
            Quantity::of(priced_value, priced_unit),
            Quantity::of(linked_value.clone(), unit),
        );
        // By hand: linked_value of the unit is priced_value of the priced unit, whose price is
        // the amount, so the quantity costs amount × value / linked_value.
        let by_hand = divided(&amount.times(&value), &linked_value);
        let quantity = Quantity::of(value, unit);
        let converted_first = quantity
            .in_unit(priced_unit, Some(&link))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));

        prop_assert_eq!(
            price.amount_for(&quantity, Some(&link)),
            Ok(amount_of(&price, &converted_first, None))
        );
        prop_assert_eq!(price.amount_for(&quantity, Some(&link)), Ok(by_hand));
        prop_assert_eq!(
            price.amount_for(&quantity, None),
            Err(Refusal {
                outcome: QuantityOutcome::MissingConversion {
                    from: unit.dimension(),
                    to: priced_unit.dimension(),
                },
                message: format!(
                    "the conversion from {} to {} is missing: a quantity in {unit} cannot be counted in {priced_unit}",
                    unit.dimension(),
                    priced_unit.dimension()
                ),
            })
        );
    }
}
