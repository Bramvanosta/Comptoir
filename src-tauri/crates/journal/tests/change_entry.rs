//! The entry of a change: what it keeps, and what it refuses before anything is written.

use chrono::DateTime;
use comptoir_journal::testing::contract::{example_note, example_station, note_created};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, EntryOutcome, FieldChange, MAXIMUM_VALUE_DEPTH, ObjectChange,
    Source,
};
use comptoir_kernel::Refusal;
use serde_json::Value;
use serde_json::json;
use uuid::Uuid;

fn entry_of(actor: &Actor, change: ObjectChange) -> Result<ChangeEntry, Refusal<EntryOutcome>> {
    let at = DateTime::from_timestamp(1_768_469_400, 0).expect("an example time");
    ChangeEntry::of(Uuid::from_u128(1), actor, example_station(), at, change)
}

fn refusal_of(actor: &Actor, change: ObjectChange) -> (EntryOutcome, String) {
    match entry_of(actor, change) {
        Ok(entry) => panic!("an entry was made: {entry:?}"),
        Err(refusal) => (refusal.outcome, refusal.message),
    }
}

/// The example change of a note created, changed by one call.
fn change(with: impl FnOnce(&mut ObjectChange)) -> ObjectChange {
    let mut change = note_created(&example_note("note-1"));
    with(&mut change);
    change
}

#[test]
fn an_entry_keeps_its_texts_as_one_line() {
    let assistant = Actor::Assistant {
        name: "  Assistant   exemple ".to_string(),
    };
    let entry = entry_of(
        &assistant,
        change(|c| {
            c.fields = vec![FieldChange::created(
                " text  of\u{A0}note ",
                json!("Note exemple"),
            )]
        }),
    )
    .expect("the entry");
    assert_eq!(
        entry.actor(),
        &Actor::Assistant {
            name: "Assistant exemple".to_string()
        }
    );
    assert_eq!(
        entry.fields(),
        [FieldChange::created("text of note", json!("Note exemple"))]
    );
}

#[test]
fn texts_are_kept_at_their_longest() {
    let kind = format!("{}-{}", "a".repeat(20), "b".repeat(19));
    let id = "i".repeat(200);
    let field = "f".repeat(100);
    let entry = entry_of(
        &Actor::Person,
        change(|c| {
            c.object_kind = kind.clone();
            c.object_id = id.clone();
            c.fields = vec![FieldChange::created(&field, json!(1))];
        }),
    )
    .expect("the entry");
    assert_eq!(
        (
            entry.object_kind(),
            entry.object_id(),
            entry.fields()[0].name()
        ),
        (kind.as_str(), id.as_str(), field.as_str())
    );
}

#[test]
fn a_kind_of_object_that_is_not_a_lower_case_word_is_refused() {
    for kind in [
        "Example-note",
        "example note",
        "example--note",
        "",
        &"a".repeat(41),
    ] {
        assert_eq!(
            refusal_of(&Actor::Person, change(|c| c.object_kind = kind.to_string())),
            (
                EntryOutcome::InvalidObjectKind,
                "the kind of an object is not a word of the glossary in lower case, at most 40 \
                 characters, such as recipe or supplier-offer"
                    .to_string()
            ),
            "{kind:?}"
        );
    }
}

#[test]
fn an_empty_text_is_refused_naming_it() {
    let (outcome, message) = refusal_of(
        &Actor::System {
            name: "   ".to_string(),
        },
        change(|_| {}),
    );
    assert_eq!(
        (outcome, message.as_str()),
        (EntryOutcome::EmptyText, "the name of the system is empty")
    );
}

#[test]
fn a_text_too_long_or_with_a_character_nobody_sees_is_refused_without_repeating_it() {
    let too_long = Actor::Assistant {
        name: "a".repeat(101),
    };
    assert_eq!(
        refusal_of(&too_long, change(|_| {})),
        (
            EntryOutcome::InvalidText,
            "the name the assistant declared has more than 100 characters".to_string()
        )
    );
    for (with, said) in [
        (
            change(|c| c.object_id = "i".repeat(201)),
            "the identifier of the example-note has more than 200 characters",
        ),
        (
            change(|c| c.fields = vec![FieldChange::created(&"f".repeat(101), json!(1))]),
            "the name of a field of the example-note note-1 has more than 100 characters",
        ),
    ] {
        assert_eq!(
            refusal_of(&Actor::Person, with),
            (EntryOutcome::InvalidText, said.to_string())
        );
    }
    let (outcome, message) = refusal_of(
        &Actor::Person,
        change(|c| c.object_id = "note\u{200B}1".to_string()),
    );
    assert_eq!(outcome, EntryOutcome::InvalidText);
    assert!(
        message.starts_with("the identifier of the example-note holds a control"),
        "{message}"
    );
}

#[test]
fn a_change_that_names_no_field_is_refused() {
    assert_eq!(
        refusal_of(
            &Actor::Person,
            change(|c| {
                c.action = ChangeAction::Changed;
                c.fields.clear();
            }),
        ),
        (
            EntryOutcome::NothingChanged,
            "the change of the example-note note-1 names no field: nothing happened, so nothing \
             is recorded"
                .to_string()
        )
    );
}

#[test]
fn a_creation_and_a_deletion_that_name_no_field_are_accepted() {
    for action in [ChangeAction::Created, ChangeAction::Deleted] {
        let entry = entry_of(
            &Actor::Person,
            change(|c| {
                c.action = action;
                c.fields.clear();
            }),
        )
        .expect("the entry");
        assert_eq!(entry.action(), action);
    }
}

#[test]
fn a_field_that_does_not_hold_the_values_of_the_action_is_refused() {
    let cases = [
        (
            ChangeAction::Created,
            FieldChange::changed("text", json!("a"), json!("b")),
            "the field text of the example-note note-1 does not hold what a created object has: its value after and none before",
        ),
        (
            ChangeAction::Changed,
            FieldChange::created("text", json!("b")),
            "the field text of the example-note note-1 does not hold what a changed object has: its value before and its value after",
        ),
        (
            ChangeAction::Deleted,
            FieldChange::changed("text", json!("a"), json!("b")),
            "the field text of the example-note note-1 does not hold what a deleted object has: its value before and none after",
        ),
    ];
    for (action, field, said) in cases {
        assert_eq!(
            refusal_of(
                &Actor::Person,
                change(|c| {
                    c.action = action;
                    c.fields = vec![field];
                }),
            ),
            (EntryOutcome::ValuesAgainstAction, said.to_string())
        );
    }
}

/// A value of lists, one in the other, this many levels deep.
fn nested(levels: usize) -> Value {
    (0..levels).fold(json!(1), |inner, _| json!([inner]))
}

#[test]
fn a_value_nested_deeper_than_the_journal_keeps_is_refused() {
    let kept = entry_of(
        &Actor::Person,
        change(|c| c.fields = vec![FieldChange::created("text", nested(MAXIMUM_VALUE_DEPTH))]),
    );
    assert!(kept.is_ok(), "{kept:?}");
    let deep = json!({ "inside": nested(MAXIMUM_VALUE_DEPTH) });
    assert_eq!(
        refusal_of(
            &Actor::Person,
            change(|c| {
                c.action = ChangeAction::Deleted;
                c.fields = vec![FieldChange::deleted("text", deep)];
            }),
        ),
        (
            EntryOutcome::UnsupportedValue,
            "the field text of the example-note note-1 holds a value the journal cannot keep: a \
             value nested deeper than 32 levels"
                .to_string()
        )
    );
}

/// CPT-29.4: a write that records an invoice starts from it, its word `invoice`, read back as it
/// is kept; a word outside the list is no source.
#[test]
fn a_write_from_an_invoice_keeps_the_word_invoice() {
    assert_eq!(Source::Invoice.as_str(), "invoice");
    assert_eq!(Source::of_word("invoice"), Some(Source::Invoice));
    assert_eq!(Source::of_word("photo"), Some(Source::Photo));
    assert_eq!(Source::of_word("facture"), None);
}
