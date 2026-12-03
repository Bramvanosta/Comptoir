//! The properties of the TypeScript's unit price of an article (removed in CPT-06.20), rewritten
//! with proptest. The unit price of an article times its pack, brought to the reference quantity,
//! is the amount of the pack again. The pack is brought there by hand here, with the sizes of the
//! units written again and one multiplication per conversion, never through the code that is
//! judged.

use comptoir_kernel::{Amount, Quantity, Ratio, Unit};
use comptoir_purchasing::testing::{a_purchase_price, an_article, an_offer};
use comptoir_purchasing::unit_price_of;
use proptest::prelude::*;

const GRAMS_IN_A_KILOGRAM: i64 = 1000;
const MILLILITRES_IN_A_LITRE: i64 = 1000;

/// How many grams, millilitres or pieces one of a unit is.
fn smallest_in(unit: Unit) -> i64 {
    match unit {
        Unit::Gram | Unit::Millilitre | Unit::Piece => 1,
        Unit::Kilogram => GRAMS_IN_A_KILOGRAM,
        Unit::Litre => MILLILITRES_IN_A_LITRE,
    }
}

/// How many grams, millilitres or pieces the reference quantity of an article dosed in a unit is.
fn smallest_in_the_reference_of(unit: Unit) -> i64 {
    match unit {
        Unit::Gram | Unit::Kilogram => GRAMS_IN_A_KILOGRAM,
        Unit::Millilitre | Unit::Litre => MILLILITRES_IN_A_LITRE,
        Unit::Piece => 1,
    }
}

// Bounded so that the run stays fast: up to a million, in thousandths at the finest.
const LARGEST: i64 = 1_000_000;
const FINEST: i64 = 1_000;

fn above_zero() -> impl Strategy<Value = Ratio> {
    (1..=LARGEST, 1..=FINEST).prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn zero_or_more() -> impl Strategy<Value = Ratio> {
    (0..=LARGEST, 1..=FINEST).prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn mass_units() -> impl Strategy<Value = Unit> {
    prop_oneof![Just(Unit::Gram), Just(Unit::Kilogram)]
}

fn volume_units() -> impl Strategy<Value = Unit> {
    prop_oneof![Just(Unit::Millilitre), Just(Unit::Litre)]
}

fn amounts() -> impl Strategy<Value = Amount> {
    zero_or_more().prop_map(Amount::of_euros)
}

fn weights() -> impl Strategy<Value = Quantity> {
    (above_zero(), mass_units()).prop_map(|(value, unit)| Quantity::of(value, unit))
}

fn weights_or_none() -> impl Strategy<Value = Option<Quantity>> {
    proptest::option::of(weights())
}

/// The unit price of an article dosed in a unit, with these weights, from a pack of a size at an
/// amount.
fn unit_amount_of(
    dosed_in: Unit,
    (of_a_piece, of_a_litre): (Option<&Quantity>, Option<&Quantity>),
    (size, amount): (&Quantity, &Amount),
) -> Amount {
    let mut article = an_article().dosed_in(dosed_in);
    if let Some(weight) = of_a_piece {
        article = article.with_piece_weight(weight.clone());
    }
    if let Some(weight) = of_a_litre {
        article = article.with_litre_weight(weight.clone());
    }
    let unit_price = unit_price_of(
        &article.build(),
        Some(&an_offer().packed_by(size.clone()).preferred().build()),
        Some(&a_purchase_price().of(amount.clone()).build()),
    );
    match unit_price {
        Ok(priced) => priced.amount,
        Err(reason) => panic!("The article has no unit price: {reason:?}."),
    }
}

/// A quantity counted in the smallest unit of its dimension: grams, millilitres or pieces.
fn in_smallest(quantity: &Quantity) -> Ratio {
    quantity
        .value()
        .times(&Ratio::from(smallest_in(quantity.unit())))
}

fn same_dimension() -> impl Strategy<Value = (Unit, Unit)> {
    prop_oneof![
        (mass_units(), mass_units()),
        (volume_units(), volume_units()),
        Just((Unit::Piece, Unit::Piece)),
    ]
}

proptest! {
    #[test]
    fn times_the_pack_gives_the_amount_of_the_pack_back_for_a_pack_in_a_unit_of_the_dimension_of_the_article_whatever_weights_the_article_has(
        (dosed_in, packed_in) in same_dimension(),
        size in above_zero(),
        amount in amounts(),
        of_a_piece in weights_or_none(),
        of_a_litre in weights_or_none(),
    ) {
        let size = Quantity::of(size, packed_in);

        let unit_amount =
            unit_amount_of(dosed_in, (of_a_piece.as_ref(), of_a_litre.as_ref()), (&size, &amount));

        // The pack is so many reference quantities: its size in the smallest unit over theirs.
        prop_assert_eq!(
            unit_amount.times(&in_smallest(&size)),
            amount.times(&Ratio::from(smallest_in_the_reference_of(dosed_in)))
        );
    }

    #[test]
    fn times_the_pack_gives_the_amount_of_the_pack_back_through_the_weight_of_a_piece_from_pieces_to_a_mass_and_from_a_mass_to_pieces_with_or_without_the_weight_of_a_litre(
        mass_unit in mass_units(),
        size in above_zero(),
        amount in amounts(),
        of_a_piece in weights(),
        of_a_litre in weights_or_none(),
    ) {
        let in_pieces = Quantity::of(size.clone(), Unit::Piece);
        let in_a_mass = Quantity::of(size.clone(), mass_unit);
        let weights = (Some(&of_a_piece), of_a_litre.as_ref());

        let per_kilogram = unit_amount_of(mass_unit, weights, (&in_pieces, &amount));
        let per_piece = unit_amount_of(Unit::Piece, weights, (&in_a_mass, &amount));

        // So many pieces weigh so many grams, a thousand to the kilogram.
        prop_assert_eq!(
            per_kilogram.times(&size).times(&in_smallest(&of_a_piece)),
            amount.times(&Ratio::from(GRAMS_IN_A_KILOGRAM))
        );
        // So many grams are so many pieces: the grams over the weight of a piece.
        prop_assert_eq!(
            per_piece.times(&in_smallest(&in_a_mass)),
            amount.times(&in_smallest(&of_a_piece))
        );
    }

    #[test]
    fn times_the_pack_gives_the_amount_of_the_pack_back_through_the_weight_of_a_litre_from_a_volume_to_a_mass_and_from_a_mass_to_a_volume_with_or_without_the_weight_of_a_piece(
        (mass_unit, volume_unit) in (mass_units(), volume_units()),
        size in above_zero(),
        amount in amounts(),
        of_a_piece in weights_or_none(),
        of_a_litre in weights(),
    ) {
        let in_a_volume = Quantity::of(size.clone(), volume_unit);
        let in_a_mass = Quantity::of(size, mass_unit);
        let weights = (of_a_piece.as_ref(), Some(&of_a_litre));

        let per_kilogram = unit_amount_of(mass_unit, weights, (&in_a_volume, &amount));
        let per_litre = unit_amount_of(volume_unit, weights, (&in_a_mass, &amount));

        // So many millilitres weigh the weight of a litre a thousandth each, a thousand grams to
        // the kilogram.
        prop_assert_eq!(
            per_kilogram
                .times(&in_smallest(&in_a_volume))
                .times(&in_smallest(&of_a_litre)),
            amount.times(&Ratio::from(MILLILITRES_IN_A_LITRE * GRAMS_IN_A_KILOGRAM))
        );
        // So many grams are so many litres: the grams over the weight of a litre.
        prop_assert_eq!(
            per_litre.times(&in_smallest(&in_a_mass)),
            amount.times(&in_smallest(&of_a_litre))
        );
    }
}
