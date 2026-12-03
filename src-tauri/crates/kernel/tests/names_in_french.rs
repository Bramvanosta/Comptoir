//! The order of French and the search, on a list whose order and matches are those
//! `Intl.Collator("fr")` and `foldedForASearch` give, written here as Node 26 gave them.

use comptoir_kernel::{Sign, folded_for_a_search, holds_the_search, in_french_order};

// Examples: names with accents, ligatures and cases, in no order.
const NAMES: [&str; 10] = [
    "Zeste exemple",
    "oeufs exemple",
    "\u{C9}clair exemple",
    "\u{152}ufs exemple",
    "\u{E9}clair exemple",
    "Farine exemple",
    "Eclair exemple",
    "C\u{153}ur exemple",
    "Ecume exemple",
    "\u{C6}ble exemple",
];

#[test]
fn names_are_sorted_in_the_order_of_french() {
    let mut sorted = NAMES;
    sorted.sort_by(|first, second| in_french_order(first, second).into());

    assert_eq!(
        sorted,
        [
            "\u{C6}ble exemple",
            "C\u{153}ur exemple",
            "Eclair exemple",
            "\u{E9}clair exemple",
            "\u{C9}clair exemple",
            "Ecume exemple",
            "Farine exemple",
            "oeufs exemple",
            "\u{152}ufs exemple",
            "Zeste exemple",
        ]
    );
    assert_eq!(
        in_french_order("Zeste exemple", "Zeste exemple"),
        Sign::Zero
    );
}

#[test]
fn a_search_finds_a_name_whatever_its_accents_its_ligatures_and_its_case() {
    for (search, found) in [
        ("oeuf", &["oeufs exemple", "\u{152}ufs exemple"][..]),
        ("\u{152}UF", &["oeufs exemple", "\u{152}ufs exemple"]),
        (
            "eclair",
            &[
                "\u{C9}clair exemple",
                "\u{E9}clair exemple",
                "Eclair exemple",
            ],
        ),
        (
            "\u{C9}CL",
            &[
                "\u{C9}clair exemple",
                "\u{E9}clair exemple",
                "Eclair exemple",
            ],
        ),
        ("coeur", &["C\u{153}ur exemple"]),
        ("ae", &["\u{C6}ble exemple"]),
        (" Zest ", &["Zeste exemple"]),
        ("ufs", &["oeufs exemple", "\u{152}ufs exemple"]),
        ("exemple", &NAMES),
    ] {
        let matches: Vec<&str> = NAMES
            .into_iter()
            .filter(|name| holds_the_search(name, search))
            .collect();

        assert_eq!(matches, found, "{search}");
    }
}

#[test]
fn a_text_is_folded_without_its_accents_in_lower_case_its_ligatures_as_two_letters_trimmed() {
    assert_eq!(
        NAMES.map(folded_for_a_search),
        [
            "zeste exemple",
            "oeufs exemple",
            "eclair exemple",
            "oeufs exemple",
            "eclair exemple",
            "farine exemple",
            "eclair exemple",
            "coeur exemple",
            "ecume exemple",
            "aeble exemple",
        ]
    );
}

#[test]
fn accents_are_compared_from_the_start_of_a_word_as_in_france_not_from_its_end_as_in_canada() {
    // Examples: the order Node 26 gives with `Intl.Collator("fr")`; `fr-CA` gives
    // cote, côte, coté, côté.
    let mut words = ["c\u{F4}t\u{E9}", "cote", "cot\u{E9}", "c\u{F4}te"];

    words.sort_by(|first, second| in_french_order(first, second).into());

    assert_eq!(words, ["cote", "cot\u{E9}", "c\u{F4}te", "c\u{F4}t\u{E9}"]);
}
