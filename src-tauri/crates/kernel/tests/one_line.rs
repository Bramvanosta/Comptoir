//! The cases of `one-line.test.ts` of the TypeScript kernel (removed in CPT-05.9), and those of the
//! text of several lines (`optionalTextOf`), which the TypeScript tested through the note of a
//! supplier (removed in CPT-06.20). A text that is not well formed (a lone surrogate) is not among
//! them: a Rust string cannot hold one.

use comptoir_kernel::{fitted_line_of, optional_line_of, optional_note_line_of, optional_text_of};

const A_CONTROL_OR_FORMAT_CHARACTER: &str =
    "holds a control or format character, such as a tab or a line break";
// A woman and a frying pan, held together by a zero width joiner (U+200D).
const COOK: &str = "\u{1F469}\u{200D}\u{1F373}";

fn refused(said: &str) -> Result<Option<String>, String> {
    Err(said.to_string())
}

fn kept(text: &str) -> Result<Option<String>, String> {
    Ok(Some(text.to_string()))
}

#[test]
fn an_optional_line_is_trimmed_composed_and_its_runs_of_spaces_the_no_break_ones_too_are_one_space()
{
    assert_eq!(
        optional_line_of(Some(" \u{A0}pour  les\u{A0} moules "), 20),
        kept("pour les moules")
    );
    assert_eq!(
        optional_line_of(Some("cre\u{301}me"), 20),
        kept("cr\u{E9}me")
    );
}

#[test]
fn an_optional_line_is_no_line_for_no_text_an_empty_text_or_spaces_alone() {
    for (what, text) in [
        ("no text", None),
        ("an empty text", Some("")),
        ("spaces alone", Some("   ")),
    ] {
        assert_eq!(optional_line_of(text, 20), Ok(None), "{what}");
    }
}

#[test]
fn an_optional_line_has_the_most_characters_its_caller_gives_counted_once_trimmed() {
    assert_eq!(
        optional_line_of(Some(&format!(" {} ", "a".repeat(20))), 20),
        kept(&"a".repeat(20))
    );
    assert_eq!(
        optional_line_of(Some(&"a".repeat(21)), 20),
        refused("has more than 20 characters")
    );
}

#[test]
fn an_optional_line_is_refused_when_it_holds_a_control_or_format_character_in_words_that_do_not_repeat_it()
 {
    for (what, text) in [
        ("a tab", "pour\tles moules"),
        ("a line break", "pour\nles moules"),
        ("a zero width space", "pour\u{200B}les moules"),
        ("a paragraph separator", "pour\u{2029}les moules"),
    ] {
        assert_eq!(
            optional_line_of(Some(text), 20),
            refused(A_CONTROL_OR_FORMAT_CHARACTER),
            "{what}"
        );
    }
}

#[test]
fn an_optional_line_of_a_note_is_read_as_an_optional_line_is() {
    assert_eq!(
        optional_note_line_of(Some("  pour  les  moules "), 20),
        kept("pour les moules")
    );
    assert_eq!(optional_note_line_of(Some("  "), 20), Ok(None));
    assert_eq!(optional_note_line_of(None, 20), Ok(None));
    assert_eq!(
        optional_note_line_of(Some(&"a".repeat(21)), 20),
        refused("has more than 20 characters")
    );
}

#[test]
fn an_optional_line_of_a_note_keeps_an_emoji_sequence_with_its_zero_width_joiner_which_a_line_that_is_a_name_refuses()
 {
    let note = format!("pour {COOK}");

    assert_eq!(optional_note_line_of(Some(&note), 20), kept(&note));
    assert_eq!(
        optional_line_of(Some(&note), 20),
        refused(A_CONTROL_OR_FORMAT_CHARACTER)
    );
}

#[test]
fn an_optional_line_of_a_note_is_refused_when_it_holds_a_control_or_format_character() {
    for (what, text) in [
        ("a tab", "pour\tles moules"),
        ("a line break", "pour\nles moules"),
        ("a zero width space", "pour\u{200B}les moules"),
        (
            "a mark that reverses the reading order",
            "pour\u{202E}les moules",
        ),
        ("a paragraph separator", "pour\u{2029}les moules"),
    ] {
        assert_eq!(
            optional_note_line_of(Some(text), 20),
            refused(A_CONTROL_OR_FORMAT_CHARACTER),
            "{what}"
        );
    }
}

#[test]
fn an_optional_text_is_trimmed_with_its_line_breaks_each_written_as_one_line_feed() {
    assert_eq!(
        optional_text_of(
            Some("  Livre le mardi.\r\nCommande avant midi.\rFerm\u{E9} en ao\u{FB}t.\n "),
            2000
        ),
        kept("Livre le mardi.\nCommande avant midi.\nFerm\u{E9} en ao\u{FB}t.")
    );
}

#[test]
fn an_optional_text_is_composed_a_letter_and_its_accent_as_one_character() {
    assert_eq!(
        optional_text_of(Some("Ferme\u{301} en aou\u{302}t."), 2000),
        kept("Ferm\u{E9} en ao\u{FB}t.")
    );
}

#[test]
fn an_optional_text_is_no_text_for_no_text_an_empty_text_or_spaces_and_line_breaks_alone() {
    for (what, text) in [
        ("no text", None),
        ("an empty text", Some("")),
        ("spaces and line breaks alone", Some(" \n  \r\n ")),
    ] {
        assert_eq!(optional_text_of(text, 2000), Ok(None), "{what}");
    }
}

#[test]
fn an_optional_text_has_the_most_characters_its_caller_gives_counted_once_trimmed() {
    assert_eq!(
        optional_text_of(Some(&format!(" {} ", "a".repeat(2000))), 2000),
        kept(&"a".repeat(2000))
    );
    assert_eq!(
        optional_text_of(Some(&"a".repeat(2001)), 2000),
        refused("has more than 2000 characters")
    );
}

#[test]
fn an_optional_text_is_refused_when_it_holds_a_control_or_format_character_other_than_a_line_break()
{
    for (what, text) in [
        ("a tab", "Livre\tle mardi"),
        ("a zero width space", "Livre\u{200B}le mardi"),
        (
            "a mark that reverses the reading order",
            "Livre \u{202E}le mardi",
        ),
        ("an escape character", "Livre \u{1B}le mardi"),
    ] {
        assert_eq!(
            optional_text_of(Some(text), 2000),
            refused("holds a control or format character other than a line break, such as a tab"),
            "{what}"
        );
    }
}

#[test]
fn an_optional_text_keeps_an_emoji_whose_parts_a_zero_width_joiner_holds_together_and_one_with_a_variation_selector()
 {
    let note = "Livre le mardi \u{1F468}\u{200D}\u{1F373} \u{2764}\u{FE0F}";

    assert_eq!(optional_text_of(Some(note), 2000), kept(note));
}

#[test]
fn an_optional_text_takes_the_line_and_the_paragraph_separators_for_line_breaks() {
    assert_eq!(
        optional_text_of(
            Some("Livre le mardi.\u{2028}Commande avant midi.\u{2029}Ferm\u{E9} en ao\u{FB}t."),
            2000
        ),
        kept("Livre le mardi.\nCommande avant midi.\nFerm\u{E9} en ao\u{FB}t.")
    );
}

#[test]
fn a_line_and_a_text_count_their_characters_as_the_interface_does_an_accented_letter_as_one_and_an_emoji_beyond_the_first_plane_as_two()
 {
    // An emoji beyond the first plane of Unicode, written with two UTF-16 code units.
    let grinning = "\u{1F600}";

    for read in [optional_line_of, optional_note_line_of, optional_text_of] {
        assert_eq!(
            read(Some(&"\u{E9}".repeat(20)), 20),
            kept(&"\u{E9}".repeat(20))
        );
        assert_eq!(
            read(Some(&grinning.repeat(10)), 20),
            kept(&grinning.repeat(10))
        );
        assert_eq!(
            read(Some(&grinning.repeat(11)), 20),
            refused("has more than 20 characters")
        );
    }
}

#[test]
fn a_line_and_a_text_are_trimmed_as_the_interface_trims_a_text() {
    // A tab, the byte order mark, a no-break space, the line and the paragraph separators are
    // trimmed; the next line character of old systems (U+0085) is not, and is refused.
    assert_eq!(optional_line_of(Some("\tpour"), 20), kept("pour"));
    assert_eq!(
        optional_line_of(Some("\u{2028}pour\u{2029}"), 20),
        kept("pour")
    );
    assert_eq!(optional_line_of(Some("\u{FEFF}pour"), 20), kept("pour"));
    assert_eq!(
        optional_line_of(Some("pour\u{85}"), 20),
        refused(A_CONTROL_OR_FORMAT_CHARACTER)
    );
    assert_eq!(
        optional_text_of(Some("\u{A0}Livre\u{FEFF}"), 2000),
        kept("Livre")
    );
    assert_eq!(
        optional_text_of(Some("Livre\u{85}"), 2000),
        refused("holds a control or format character other than a line break, such as a tab")
    );
}

#[test]
fn a_line_and_a_text_are_composed_and_nothing_more_a_ligature_kept_as_it_is_written() {
    // Example: the ligature fi (U+FB01), which a compatibility form would write as two letters.
    let text = "P\u{E2}te \u{FB01}ne";

    assert_eq!(optional_line_of(Some(text), 20), kept(text));
    assert_eq!(optional_text_of(Some(text), 20), kept(text));
}

#[test]
fn a_fitted_line_makes_each_control_or_format_character_a_space() {
    assert_eq!(
        fitted_line_of("Assistant\u{7}\u{200B}exemple\n\tdu\u{2028}poste ", 100),
        Some("Assistant exemple du poste".to_string())
    );
    assert_eq!(
        fitted_line_of(COOK, 100),
        Some("\u{1F469} \u{1F373}".to_string())
    );
}

#[test]
fn a_fitted_line_is_cut_to_whole_characters_within_the_most_characters_and_trimmed_again() {
    assert_eq!(fitted_line_of("abcd efgh", 5), Some("abcd".to_string()));
    // A family of an emoji is two UTF-16 units: one fits in three, not a second.
    assert_eq!(
        fitted_line_of("a\u{1F46A}\u{1F46A}", 3),
        Some("a\u{1F46A}".to_string())
    );
    // A mark kept with its letter: the e, its accent and its circle are one character as a
    // person sees it, two UTF-16 units once composed, which do not fit beside the a in two.
    assert_eq!(
        fitted_line_of("ae\u{301}\u{20DD}", 2),
        Some("a".to_string())
    );
    let fitted = fitted_line_of(&"x".repeat(150), 100).expect("a line");
    assert_eq!(fitted.len(), 100);
}

#[test]
fn a_fitted_line_of_nothing_seen_is_no_line() {
    assert_eq!(fitted_line_of("", 100), None);
    assert_eq!(fitted_line_of(" \u{7}\u{200B}\n ", 100), None);
}

#[test]
fn the_line_fitted_is_kept_as_it_is_by_a_line() {
    for text in [
        "  Un\u{0}exemple\u{202E}  ",
        COOK,
        "cre\u{301}me \u{A0} d'exemple",
    ] {
        let fitted = fitted_line_of(text, 8).expect("a line");
        assert_eq!(
            optional_line_of(Some(&fitted), 8),
            kept(&fitted),
            "{text:?}"
        );
    }
}
