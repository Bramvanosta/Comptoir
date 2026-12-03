//! The order of texts of the adapters, the one JavaScript's `<` gives: by UTF-16 code unit.

use comptoir_kernel::{Sign, compare_texts};

// An example emoji, U+1F600, written in UTF-16 as the surrogates U+D83D U+DE00.
const AN_EMOJI: &str = "\u{1F600}";
// The fullwidth letter A, U+FF21: before the emoji by code point, after it by code unit, as in
// JavaScript, where "\u{1F600}" < "\u{FF21}" is true.
const A_FULLWIDTH_A: &str = "\u{FF21}";

#[test]
fn orders_a_character_beyond_u_ffff_before_one_from_u_e000_as_javascript_does() {
    assert_eq!(compare_texts(AN_EMOJI, A_FULLWIDTH_A), Sign::Negative);
    assert_eq!(compare_texts(A_FULLWIDTH_A, AN_EMOJI), Sign::Positive);
}

#[test]
fn orders_by_each_code_unit_then_a_shorter_text_first_and_finds_the_same_text_the_same() {
    assert_eq!(
        compare_texts("Beurre exemple", "Farine exemple"),
        Sign::Negative
    );
    assert_eq!(
        compare_texts("Sucre exemple", "farine exemple"),
        Sign::Negative
    );
    assert_eq!(compare_texts("sac", "sac, 25 kg"), Sign::Negative);
    assert_eq!(
        compare_texts("éclair exemple", "éclair exemple"),
        Sign::Zero
    );
}
