//! How a context tells the journal the changes of one kind of object, on an example note with a
//! text and a quantity.

use comptoir_journal::{
    ChangeAction, FieldChange, Journaled, ObjectChange, journaled_quantity, journaled_ratio,
};
use comptoir_kernel::{Quantity, Ratio, Unit};
use serde_json::{Value, json};

/// An example object: a note of a text and, when it has one, a quantity.
struct ExampleNote {
    text: &'static str,
    quantity: Option<Quantity>,
}

#[derive(Clone, Copy)]
enum NoteField {
    Text,
    Quantity,
}

const JOURNALED_NOTE: Journaled<ExampleNote, NoteField> = Journaled {
    object_kind: "example-note",
    name_of: |field| match field {
        NoteField::Text => "text",
        NoteField::Quantity => "quantity",
    },
    value_of: |note, field| match field {
        NoteField::Text => json!(note.text),
        NoteField::Quantity => journaled_quantity(note.quantity.as_ref()),
    },
};

const BOTH: [NoteField; 2] = [NoteField::Text, NoteField::Quantity];

fn a_third_of_a_litre() -> ExampleNote {
    ExampleNote {
        text: "Note exemple",
        quantity: Some(Quantity::of(Ratio::of(1, 3), Unit::Litre)),
    }
}

fn unmeasured() -> ExampleNote {
    ExampleNote {
        text: "Autre note exemple",
        quantity: None,
    }
}

fn change(action: ChangeAction, fields: Vec<FieldChange>) -> ObjectChange {
    ObjectChange {
        object_kind: "example-note".to_string(),
        object_id: "note-1".to_string(),
        action,
        fields,
    }
}

#[test]
fn keeps_a_quantity_in_its_exact_wire_form_and_none_as_null() {
    assert_eq!(
        journaled_quantity(Some(&Quantity::of(Ratio::of(103, 100), Unit::Kilogram))),
        json!({ "value": { "numerator": "103", "denominator": "100" }, "unit": "kilogram" })
    );
    assert_eq!(journaled_quantity(None), Value::Null);
}

/// A ratio in lowest terms, a negative one with the sign on its numerator, as the percentage of a
/// loss is kept: `12,5` is `25/2`.
#[test]
fn keeps_a_ratio_in_its_exact_wire_form_in_lowest_terms_and_none_as_null() {
    assert_eq!(
        journaled_ratio(Some(&Ratio::of(50, 4))),
        json!({ "numerator": "25", "denominator": "2" })
    );
    assert_eq!(
        journaled_ratio(Some(&Ratio::of(1, -100))),
        json!({ "numerator": "-1", "denominator": "100" })
    );
    assert_eq!(journaled_ratio(None), Value::Null);
}

#[test]
fn tells_a_creation_a_change_and_a_deletion_with_the_values_of_the_fields_given_in_their_order() {
    let third = json!({ "value": { "numerator": "1", "denominator": "3" }, "unit": "litre" });
    let (before, after) = (a_third_of_a_litre(), unmeasured());

    assert_eq!(
        JOURNALED_NOTE.created("note-1".to_string(), &BOTH, &before),
        change(
            ChangeAction::Created,
            vec![
                FieldChange::created("text", json!("Note exemple")),
                FieldChange::created("quantity", third.clone()),
            ],
        )
    );
    assert_eq!(
        JOURNALED_NOTE.changed(
            "note-1".to_string(),
            &[NoteField::Quantity],
            &before,
            &after
        ),
        change(
            ChangeAction::Changed,
            vec![FieldChange::changed("quantity", third, Value::Null)],
        )
    );
    assert_eq!(
        JOURNALED_NOTE.deleted("note-1".to_string(), &BOTH, &after),
        change(
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("text", json!("Autre note exemple")),
                FieldChange::deleted("quantity", Value::Null),
            ],
        )
    );
}
