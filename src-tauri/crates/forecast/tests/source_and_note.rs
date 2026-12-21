//! The source and the note of an assumption of the forecast (CPT-27.1 AC3): each of the six sources
//! read back by its key, a note of several lines read back as it was written, an empty note no
//! note, and a note longer than the kernel's longest text refused. The notes are examples.

use comptoir_forecast::{AssumptionSource, Note, NoteOutcome};
use comptoir_kernel::MAXIMUM_TEXT_LENGTH;

fn note(text: &str) -> Option<String> {
    Note::parse(Some(text))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .map(|note| note.value().to_string())
}

/// AC3: each of the six sources, set by its key, is read back, and the keys are those the example
/// data and the journal write.
#[test]
fn reads_back_each_of_the_six_sources_by_its_key() {
    let keys: Vec<&str> = AssumptionSource::ALL.iter().map(|s| s.key()).collect();

    assert_eq!(
        keys,
        [
            "measured",
            "contract",
            "quote",
            "survey",
            "estimated",
            "to_estimate"
        ]
    );
    for source in AssumptionSource::ALL {
        assert_eq!(AssumptionSource::of_key(source.key()), Some(source));
    }
    assert_eq!(AssumptionSource::of_key("Mesuré"), None);
}

/// AC3: a note of several lines is read back as it was written, its line breaks kept, a line break
/// of Windows written as one; an empty note, or one of spaces and line breaks alone, is no note.
#[test]
fn reads_back_a_note_of_several_lines_and_takes_an_empty_note_for_no_note() {
    let written = "D'après un sondage exemple auprès de 80 passants.\nÀ revoir après trois mois.";

    assert_eq!(note(written), Some(written.to_string()));
    assert_eq!(
        note("  Première ligne\r\nDeuxième ligne \n"),
        Some("Première ligne\nDeuxième ligne".to_string())
    );
    for empty in ["", "   ", "\n \r\n"] {
        assert_eq!(note(empty), None, "{empty:?}");
    }
    assert_eq!(Note::parse(None), Ok(None));
}

/// AC3: a note of the kernel's longest text is kept; one character more is refused `invalid_note`,
/// without repeating the note.
#[test]
fn refuses_a_note_longer_than_the_kernel_s_longest_text() {
    let longest = "a".repeat(MAXIMUM_TEXT_LENGTH);
    let longer = "b".repeat(MAXIMUM_TEXT_LENGTH + 1);

    assert_eq!(
        note(&longest).map(|kept| kept.len()),
        Some(MAXIMUM_TEXT_LENGTH)
    );
    let refusal = Note::parse(Some(&longer)).expect_err("too long");
    assert_eq!(refusal.outcome, NoteOutcome::InvalidNote);
    assert_eq!(refusal.message, "the note has more than 2000 characters");
    assert!(!refusal.message.contains("bbb"));
}

/// A note that holds a tab, a control character other than a line break, is refused
/// `invalid_note`.
#[test]
fn refuses_a_note_with_a_tab() {
    let refusal = Note::parse(Some("Prix\texemple")).expect_err("a tab");

    assert_eq!(refusal.outcome, NoteOutcome::InvalidNote);
}
