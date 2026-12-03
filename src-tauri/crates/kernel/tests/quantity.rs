//! The cases of `quantity.test.ts` of the TypeScript kernel (removed in CPT-05.9), each kept.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{
    Conversion, ConversionDefinitionOutcome, Dimension, Quantity, QuantityOutcome, Ratio, Refusal,
    Sign, Unit,
};
use examples::{conversion, grams, kilograms, litres, millilitres, pieces};

// Examples: an egg of 60 g, a milk of 1 030 g per litre.
fn sixty_grams_per_piece() -> Conversion {
    conversion(grams("60"), pieces("1"))
}

fn milk() -> Conversion {
    conversion(litres("1"), grams("1 030"))
}

fn missing_conversion<T>(
    from: Dimension,
    to: Dimension,
    message: &str,
) -> Result<T, Refusal<QuantityOutcome>> {
    Err(Refusal {
        outcome: QuantityOutcome::MissingConversion { from, to },
        message: message.to_string(),
    })
}

const PIECE_TO_MASS_IN_GRAM: &str =
    "the conversion from piece to mass is missing: a quantity in piece cannot be counted in gram";

#[test]
fn cpt_06_1_ac3_1_kg_plus_250_g_is_1_250_g_in_the_smaller_of_the_two_units() {
    assert_eq!(kilograms("1").plus(&grams("250"), None), Ok(grams("1 250")));
    assert_eq!(grams("250").plus(&kilograms("1"), None), Ok(grams("1 250")));
}

#[test]
fn cpt_06_1_ac3_1_l_equals_1_000_ml() {
    assert_eq!(
        litres("1").compare(&millilitres("1 000"), None),
        Ok(Sign::Zero)
    );
    assert_eq!(
        litres("1").in_unit(Unit::Millilitre, None),
        Ok(millilitres("1 000"))
    );
}

#[test]
fn cpt_06_1_ac4_2_pieces_at_60_g_per_piece_are_120_g() {
    assert_eq!(
        pieces("2").in_unit(Unit::Gram, Some(&sixty_grams_per_piece())),
        Ok(grams("120"))
    );
}

#[test]
fn cpt_06_1_ac4_without_a_conversion_the_refusal_names_the_missing_one() {
    assert_eq!(
        pieces("2").in_unit(Unit::Gram, None),
        missing_conversion(Dimension::Piece, Dimension::Mass, PIECE_TO_MASS_IN_GRAM)
    );
}

#[test]
fn is_converted_by_a_conversion_in_either_direction_into_any_unit() {
    let egg = sixty_grams_per_piece();
    assert_eq!(
        grams("120").in_unit(Unit::Piece, Some(&egg)),
        Ok(pieces("2"))
    );
    assert_eq!(
        pieces("50").in_unit(Unit::Kilogram, Some(&egg)),
        Ok(kilograms("3"))
    );
    assert_eq!(
        millilitres("500").in_unit(Unit::Gram, Some(&milk())),
        Ok(grams("515"))
    );
    assert_eq!(
        kilograms("2,06").in_unit(Unit::Litre, Some(&milk())),
        Ok(litres("2"))
    );
}

#[test]
fn refuses_a_conversion_that_links_two_other_dimensions() {
    let refusal = pieces("2")
        .in_unit(Unit::Gram, Some(&milk()))
        .expect_err("a conversion of mass per litre does not count pieces");

    assert_eq!(
        refusal.outcome,
        QuantityOutcome::MissingConversion {
            from: Dimension::Piece,
            to: Dimension::Mass
        }
    );
}

#[test]
fn refuses_to_count_pieces_in_litres_through_a_conversion_of_mass_per_piece() {
    assert_eq!(
        pieces("2").in_unit(Unit::Litre, Some(&sixty_grams_per_piece())),
        missing_conversion(
            Dimension::Piece,
            Dimension::Volume,
            "the conversion from piece to volume is missing: a quantity in piece cannot be counted in litre"
        )
    );
}

#[test]
fn refuses_to_count_grams_in_pieces_through_a_conversion_of_mass_per_litre() {
    assert_eq!(
        grams("120").in_unit(Unit::Piece, Some(&milk())),
        missing_conversion(
            Dimension::Mass,
            Dimension::Piece,
            "the conversion from mass to piece is missing: a quantity in gram cannot be counted in piece"
        )
    );
}

#[test]
fn stays_exact_a_third_of_a_litre_in_millilitres_and_back_is_a_third_of_a_litre() {
    let third = Quantity::of(Ratio::of(1, 3), Unit::Litre);
    let in_millilitres = Quantity::of(Ratio::of(1000, 3), Unit::Millilitre);

    assert_eq!(
        third.in_unit(Unit::Millilitre, None),
        Ok(in_millilitres.clone())
    );
    assert_eq!(in_millilitres.in_unit(Unit::Litre, None), Ok(third));
}

#[test]
fn is_compared_whatever_the_units() {
    assert_eq!(
        grams("999").compare(&kilograms("1"), None),
        Ok(Sign::Negative)
    );
    assert_eq!(
        kilograms("1").compare(&grams("999"), None),
        Ok(Sign::Positive)
    );
}

#[test]
fn is_built_from_a_whole_number_as_from_a_ratio() {
    assert_eq!(Quantity::of(250, Unit::Gram), grams("250"));
}

#[test]
fn is_multiplied_by_a_whole_number_or_a_ratio() {
    assert_eq!(grams("20").times(&Ratio::from(3)), grams("60"));
    assert_eq!(grams("20").times(&Ratio::of(1, 2)), grams("10"));
}

#[test]
fn is_added_to_and_compared_with_another_dimension_through_a_conversion() {
    let egg = sixty_grams_per_piece();
    assert_eq!(
        grams("100").plus(&pieces("2"), Some(&egg)),
        Ok(grams("220"))
    );
    assert_eq!(
        pieces("2").compare(&grams("120"), Some(&egg)),
        Ok(Sign::Zero)
    );
}

#[test]
fn refuses_to_add_or_compare_two_dimensions_without_a_conversion() {
    assert_eq!(
        grams("100").plus(&pieces("2"), None),
        missing_conversion(Dimension::Piece, Dimension::Mass, PIECE_TO_MASS_IN_GRAM)
    );
    assert_eq!(
        grams("100").compare(&pieces("2"), None),
        missing_conversion(Dimension::Piece, Dimension::Mass, PIECE_TO_MASS_IN_GRAM)
    );
}

#[test]
fn the_reference_quantity_of_a_unit_is_one_kilogram_one_litre_or_one_piece() {
    let cases = [
        (Unit::Gram, kilograms("1")),
        (Unit::Kilogram, kilograms("1")),
        (Unit::Millilitre, litres("1")),
        (Unit::Litre, litres("1")),
        (Unit::Piece, pieces("1")),
    ];
    for (unit, reference) in cases {
        assert_eq!(unit.reference_quantity(), reference, "{unit}");
    }
}

#[test]
fn a_conversion_is_refused_between_two_quantities_of_one_dimension() {
    assert_eq!(
        Conversion::between(grams("60"), kilograms("1")),
        Err(Refusal {
            outcome: ConversionDefinitionOutcome::SameDimension,
            message: "a conversion links two dimensions, such as 60 g for 1 piece: both quantities are a mass".to_string(),
        })
    );
}

#[test]
fn a_conversion_of_one_dimension_is_refused_as_such_even_with_a_quantity_of_zero() {
    assert_eq!(
        Conversion::between(grams("0"), kilograms("1")).map_err(|refusal| refusal.outcome),
        Err(ConversionDefinitionOutcome::SameDimension)
    );
}

#[test]
fn a_conversion_is_refused_with_zero_or_a_negative_quantity() {
    let cases = [
        ("zero", grams("0"), pieces("1")),
        ("a negative quantity", grams("60"), pieces("-1")),
    ];
    for (what, quantity, equivalent) in cases {
        assert_eq!(
            Conversion::between(quantity, equivalent),
            Err(Refusal {
                outcome: ConversionDefinitionOutcome::NotPositive,
                message: "a conversion needs two quantities above zero, such as 60 g for 1 piece"
                    .to_string(),
            }),
            "{what}"
        );
    }
}
