//! The cases of `money.test.ts` of the TypeScript kernel (removed in CPT-05.9) that concern unit
//! prices, each kept.

#[allow(dead_code, reason = "each test file uses a part of the examples")]
mod examples;

use comptoir_kernel::{
    Dimension, QuantityOutcome, Ratio, Refusal, UnitPrice, UnitPriceDefinitionOutcome,
};
use examples::{conversion, euros, grams, kilograms, litres, pieces, shown, unit_price};

// Example: a butter at 9,40 € per kg.
fn butter() -> UnitPrice {
    unit_price(&euros("9,40"), &kilograms("1"))
}

#[test]
fn cpt_06_1_ac5_9_40_euros_per_kg_times_20_g_is_exactly_0_188_euros_shown_as_0_19_euros() {
    // 9,40 × 20 / 1 000 = 0,188
    assert_eq!(butter().amount_for(&grams("20"), None), Ok(euros("0,188")));
    assert_eq!(shown(&euros("0,188")), "0,19 €");
}

#[test]
fn cpt_06_1_ac5_three_times_the_quantity_is_three_times_the_amount() {
    // 3 × 20 g = 60 g, and 3 × 0,188 = 0,564
    assert_eq!(
        butter().amount_for(&grams("20").times(&Ratio::from(3)), None),
        Ok(euros("0,564"))
    );
}

#[test]
fn is_the_same_for_18_80_euros_per_2_kg_as_for_9_40_euros_per_kg() {
    assert_eq!(unit_price(&euros("18,80"), &kilograms("2")), butter());
}

#[test]
fn prices_a_quantity_of_another_dimension_through_a_conversion() {
    let sixty_grams_per_piece = conversion(grams("60"), pieces("1"));

    // 2 pieces are 120 g: 9,40 × 0,120 = 1,128
    assert_eq!(
        butter().amount_for(&pieces("2"), Some(&sixty_grams_per_piece)),
        Ok(euros("1,128"))
    );
}

#[test]
fn refuses_a_quantity_of_another_dimension_without_its_conversion() {
    let refusal = Err(Refusal {
        outcome: QuantityOutcome::MissingConversion {
            from: Dimension::Piece,
            to: Dimension::Mass,
        },
        message: "the conversion from piece to mass is missing: a quantity in piece cannot be counted in kilogram".to_string(),
    });
    let milk = conversion(litres("1"), grams("1 030"));

    assert_eq!(butter().amount_for(&pieces("2"), None), refusal);
    assert_eq!(butter().amount_for(&pieces("2"), Some(&milk)), refusal);
}

#[test]
fn is_refused_for_zero_or_a_negative_quantity() {
    for (what, quantity) in [("zero", "0"), ("a negative quantity", "-2")] {
        assert_eq!(
            UnitPrice::of(&euros("18,80"), &kilograms(quantity)),
            Err(Refusal {
                outcome: UnitPriceDefinitionOutcome::NotPositive,
                message:
                    "a unit price is an amount for a quantity above zero, such as 9,40 € for 1 kg"
                        .to_string(),
            }),
            "{what}"
        );
    }
}

#[test]
fn is_negative_for_a_negative_amount_as_a_credit_note_writes_it() {
    assert_eq!(
        unit_price(&euros("-18,80"), &kilograms("2")).amount(),
        &euros("-9,40")
    );
}
