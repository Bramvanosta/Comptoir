//! The cases of `name.test.ts` of the TypeScript kernel (removed in CPT-05.9), but the text that is
//! not well formed (a lone surrogate), which a Rust string cannot hold.

use std::collections::HashSet;

use comptoir_kernel::{Name, NameOutcome, Sign};

const OF_AN_ARTICLE: &str = "the name of an article";

fn named(text: &str) -> Name {
    Name::parse(text, OF_AN_ARTICLE).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// The message of the refusal of a text, which the test gives wrong.
fn refusal_of(text: &str, said_of_the_name: &str) -> String {
    match Name::parse(text, said_of_the_name) {
        Ok(name) => panic!("{text} is read as {name:?}"),
        Err(refusal) => {
            assert_eq!(refusal.outcome, NameOutcome::InvalidName);
            refusal.message
        }
    }
}

#[test]
fn is_trimmed_and_its_runs_of_spaces_the_no_break_ones_too_are_one_space() {
    assert_eq!(
        named("  Farine \u{A0} exemple\u{202F}T55 ").value(),
        "Farine exemple T55"
    );
}

#[test]
fn is_composed_an_accent_written_in_two_characters_is_the_same_name_as_in_one() {
    let decomposed = named("Cre\u{301}me exemple");

    assert_eq!(decomposed.value(), "Cr\u{E9}me exemple");
    assert!(decomposed.is_same_as(&named("Cr\u{E9}me exemple")));
}

#[test]
fn is_the_same_as_a_name_that_differs_by_the_case_of_its_letters_and_keeps_its_own_writing() {
    let name = named("Farine exemple T55");

    assert!(name.is_same_as(&named("FARINE EXEMPLE t55")));
    assert!(!name.is_same_as(&named("Farine exemple T65")));
    assert_eq!(name.value(), "Farine exemple T55");
}

#[test]
fn has_120_characters_at_most() {
    assert_eq!(named(&"a".repeat(120)).value().len(), 120);
    assert_eq!(
        refusal_of(&"a".repeat(121), OF_AN_ARTICLE),
        "the name of an article has more than 120 characters"
    );
}

#[test]
fn is_refused_for_an_empty_text_or_spaces_alone() {
    for (what, text) in [("an empty text", ""), ("spaces alone", "   ")] {
        assert_eq!(
            refusal_of(text, OF_AN_ARTICLE),
            "the name of an article is empty: expected 1 to 120 characters",
            "{what}"
        );
    }
}

#[test]
fn is_refused_when_it_holds_a_control_or_format_character_which_the_message_does_not_repeat() {
    for (what, text) in [
        ("a tab", "Farine\texemple"),
        ("a line break", "Farine\nexemple"),
        ("a zero width space", "Farine\u{200B}exemple"),
        (
            "a mark that reverses the reading order",
            "Farine \u{202E}exemple",
        ),
        ("a line separator", "Farine\u{2028}exemple"),
        ("a paragraph separator", "Farine\u{2029}exemple"),
    ] {
        assert_eq!(
            refusal_of(text, OF_AN_ARTICLE),
            "the name of an article holds a control or format character, such as a tab or a line break",
            "{what}"
        );
    }
}

#[test]
fn is_refused_in_the_words_its_caller_calls_it_by() {
    assert_eq!(
        refusal_of(" ", "the name of a supplier"),
        "the name of a supplier is empty: expected 1 to 120 characters"
    );
}

#[test]
fn comes_before_another_by_its_letters_whatever_their_case_a_shorter_name_first() {
    let mut sorted: Vec<Name> = [
        "sucre exemple",
        "Farine exemple T65",
        "Farine exemple",
        "beurre exemple",
    ]
    .into_iter()
    .map(named)
    .collect();
    sorted.sort_by(|first, second| first.compare(second).into());

    assert_eq!(
        sorted.iter().map(Name::value).collect::<Vec<_>>(),
        [
            "beurre exemple",
            "Farine exemple",
            "Farine exemple T65",
            "sucre exemple"
        ]
    );
    assert_eq!(
        named("Sucre Exemple").compare(&named("sucre exemple")),
        Sign::Zero
    );
}

#[test]
fn comes_before_another_one_way_round_and_after_it_the_other_way_round() {
    let flour = named("Farine exemple");
    let longer_flour = named("farine exemple T65");
    let sugar = named("Sucre exemple");

    assert_eq!(flour.compare(&sugar), Sign::Negative);
    assert_eq!(sugar.compare(&flour), Sign::Positive);
    assert_eq!(flour.compare(&longer_flour), Sign::Negative);
    assert_eq!(longer_flour.compare(&flour), Sign::Positive);
}

#[test]
fn equals_and_hashes_as_the_same_name_whatever_the_case_of_its_letters() {
    let names: HashSet<Name> = ["Farine exemple", "farine exemple", "Sucre exemple"]
        .into_iter()
        .map(named)
        .collect();

    assert_eq!(named("Farine exemple"), named("farine exemple"));
    assert_ne!(named("Farine exemple"), named("Sucre exemple"));
    assert_eq!(names.len(), 2);
}

#[test]
fn counts_its_characters_as_the_interface_does_an_accented_letter_as_one_and_an_emoji_beyond_the_first_plane_as_two()
 {
    // An emoji beyond the first plane of Unicode, written with two UTF-16 code units.
    let grinning = "\u{1F600}";

    assert_eq!(named(&"\u{E9}".repeat(120)).value(), "\u{E9}".repeat(120));
    assert_eq!(named(&grinning.repeat(60)).value(), grinning.repeat(60));
    assert_eq!(
        refusal_of(&grinning.repeat(61), OF_AN_ARTICLE),
        "the name of an article has more than 120 characters"
    );
}

#[test]
fn is_trimmed_of_the_byte_order_mark_as_the_interface_trims_a_text() {
    assert_eq!(named("\u{FEFF}Farine exemple").value(), "Farine exemple");
}

#[test]
fn is_composed_and_nothing_more_a_ligature_kept_as_it_is_written() {
    // Example: the ligature fi (U+FB01), which a compatibility form would write as two letters.
    assert_eq!(
        named("P\u{E2}te \u{FB01}ne").value(),
        "P\u{E2}te \u{FB01}ne"
    );
}

#[test]
fn is_the_same_as_a_name_that_differs_by_the_case_of_an_accented_letter() {
    assert!(named("\u{C9}CLAIR exemple").is_same_as(&named("\u{E9}clair exemple")));
}
