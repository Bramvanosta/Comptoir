//! How a recipe's values are written (CPT-26.6 AC5): rounded by table 4 of the guidance of the
//! Commission of December 2012, a half up, the small values below their threshold, "0 g" for zero
//! alone (AL, choice 17). The figures are examples.

use comptoir_kernel::Ratio;
use comptoir_labelling::{Nutrient, WrittenValues, written_grams, written_kcal, written_kj};

/// What French writes between the groups of three digits.
const GROUPS: &str = "\u{202F}";

fn grams(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|_| panic!("{text} is a figure"))
}

#[test]
fn cpt_26_6_ac5_the_values_at_their_threshold_zero_and_the_halves_are_written_by_table_4() {
    assert_eq!(written_grams(Nutrient::Fat, &grams("0,5")), "< 0,5 g");
    assert_eq!(written_grams(Nutrient::Saturates, &grams("0,1")), "< 0,1 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("0,0125")), "< 0,01 g");
    assert_eq!(written_grams(Nutrient::Sugars, &Ratio::zero()), "0 g");
    assert_eq!(
        written_grams(Nutrient::Carbohydrate, &grams("9,96")),
        "10 g"
    );
    assert_eq!(
        written_grams(Nutrient::Carbohydrate, &grams("9,94")),
        "9,9 g"
    );
    assert_eq!(written_grams(Nutrient::Protein, &grams("2,25")), "2,3 g");
    assert_eq!(written_kcal(&grams("4417,5")), format!("4{GROUPS}418 kcal"));
}

#[test]
fn cpt_26_6_each_value_above_its_threshold_is_rounded_to_its_decimals() {
    // Just above a threshold, the fine decimals.
    assert_eq!(written_grams(Nutrient::Fat, &grams("0,51")), "0,5 g");
    assert_eq!(written_grams(Nutrient::Saturates, &grams("0,11")), "0,1 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("0,0126")), "0,01 g");
    // Above zero and at or under the threshold, below it, never "0 g".
    assert_eq!(written_grams(Nutrient::Protein, &grams("0,04")), "< 0,5 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("0,001")), "< 0,01 g");
    // From the coarse bound on, the coarse decimals; the salt keeps its zeros.
    assert_eq!(written_grams(Nutrient::Fat, &grams("26,874")), "27 g");
    assert_eq!(written_grams(Nutrient::Saturates, &grams("10,5")), "11 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("1,53605")), "1,5 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("0,995")), "1,0 g");
    assert_eq!(written_grams(Nutrient::Salt, &grams("0,303125")), "0,30 g");
    assert_eq!(written_grams(Nutrient::Protein, &grams("3,98583")), "4,0 g");
    assert_eq!(written_kj(&grams("2065,0835")), format!("2{GROUPS}065 kJ"));
    assert_eq!(written_kcal(&grams("284,5325")), "285 kcal");
}

/// CPT-26.19 AC3: a label declares the values with the words of Annex XV, the energy in kJ and
/// kcal (AL, choice 18).
#[test]
fn cpt_26_19_ac3_a_label_declares_the_values_with_the_words_of_annex_xv() {
    let written = WrittenValues {
        energy_kj: format!("2{GROUPS}065 kJ"),
        energy_kcal: "494 kcal".to_string(),
        fat: "27 g".to_string(),
        saturates: "16 g".to_string(),
        carbohydrate: "57 g".to_string(),
        sugars: "47 g".to_string(),
        protein: "6,3 g".to_string(),
        salt: "0,13 g".to_string(),
    };

    assert_eq!(
        written.declared(),
        format!(
            "énergie 2{GROUPS}065 kJ / 494 kcal ; matières grasses 27 g, dont acides gras saturés \
             16 g ; glucides 57 g, dont sucres 47 g ; protéines 6,3 g ; sel 0,13 g"
        )
    );
}

/// CPT-26.12 AC3: a label that does not fit with its whole declaration takes the short one of
/// article 30(5)(b), the energy, the fat, the saturates, the sugars and the salt, with the words of
/// Annex XV: "sucres" without "glucides" nor "protéines".
#[test]
fn cpt_26_12_ac3_the_short_declaration_gives_the_energy_fat_saturates_sugars_and_salt() {
    let written = WrittenValues {
        energy_kj: format!("1{GROUPS}684 kJ"),
        energy_kcal: "403 kcal".to_string(),
        fat: "24 g".to_string(),
        saturates: "13 g".to_string(),
        carbohydrate: "40 g".to_string(),
        sugars: "31 g".to_string(),
        protein: "6,8 g".to_string(),
        salt: "0,11 g".to_string(),
    };

    let short = written.declared_short();

    assert_eq!(
        short,
        format!(
            "énergie 1{GROUPS}684 kJ / 403 kcal ; matières grasses 24 g, dont acides gras saturés \
             13 g ; sucres 31 g ; sel 0,11 g"
        )
    );
    assert!(!short.contains("glucides") && !short.contains("protéines"));
}
