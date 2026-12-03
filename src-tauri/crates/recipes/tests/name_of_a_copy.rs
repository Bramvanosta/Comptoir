//! The cases of the TypeScript's name of a copy (removed in CPT-07.27), each kept.

use comptoir_kernel::{Name, length_of};
use comptoir_recipes::name_of_a_copy;

/// The name a text holds, or a panic: a test gives valid names alone.
fn named(text: &str) -> Name {
    Name::parse(text, "an example name").unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// Each name is longer than the 112 UTF-16 units the first copy leaves it, and holds at the cut one
// character a person sees that is written with several code points.
#[test]
fn cpt_07_10_ac2_the_name_of_a_copy_drops_whole_a_character_that_would_pass_the_cut_never_keeping_a_part_of_it()
 {
    for (what, name, kept) in [
        (
            "a flag, two regional indicators",
            format!("{}\u{1F1EB}\u{1F1F7}ab", "f".repeat(110)),
            "f".repeat(110),
        ),
        (
            "a heart with its variation selector",
            format!("{}\u{2764}\u{FE0F}ab", "f".repeat(111)),
            "f".repeat(111),
        ),
        (
            "a thumb with its skin tone",
            format!("{}\u{1F44D}\u{1F3FD}ab", "f".repeat(110)),
            "f".repeat(110),
        ),
    ] {
        assert_eq!(
            name_of_a_copy(&named(&name), 1).value(),
            format!("{kept} (copie)"),
            "{what}"
        );
    }
}

#[test]
fn cpt_07_10_ac2_the_name_of_a_copy_keeps_whole_a_flag_that_ends_right_at_the_cut_the_name_at_120_utf_16_units()
 {
    let copy = name_of_a_copy(
        &named(&format!("{}\u{1F1EB}\u{1F1F7}abc", "f".repeat(108))),
        1,
    );

    assert_eq!(
        (copy.value(), length_of(copy.value())),
        (
            format!("{}\u{1F1EB}\u{1F1F7} (copie)", "f".repeat(108)).as_str(),
            120
        )
    );
}

#[test]
fn the_name_of_a_copy_after_the_first_says_its_number_and_keeps_a_short_name_whole() {
    let original = named("Tarte exemple");

    assert_eq!(
        [1, 2, 13].map(|number| name_of_a_copy(&original, number).value().to_string()),
        [
            "Tarte exemple (copie)",
            "Tarte exemple (copie 2)",
            "Tarte exemple (copie 13)"
        ]
    );
}
