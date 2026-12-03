//! The cases of the TypeScript that judge a supplier (removed in CPT-06.20), each kept but the note
//! that is not a well formed text (a lone surrogate), which a Rust string cannot hold.

use comptoir_kernel::Refusal;
use comptoir_purchasing::testing::a_supplier;
use comptoir_purchasing::{
    Supplier, SupplierChange, SupplierChanging, SupplierDefinitionOutcome, SupplierDescription,
    SupplierField, SupplierId,
};
use uuid::Uuid;

/// An example wholesaler, with a name alone.
fn a_wholesaler() -> SupplierDescription {
    SupplierDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f2).into(),
        name: "Grossiste exemple".to_string(),
        note: None,
    }
}

fn noted(note: &str) -> SupplierDescription {
    SupplierDescription {
        note: Some(note.to_string()),
        ..a_wholesaler()
    }
}

fn refused_note(message: &str) -> Refusal<SupplierDefinitionOutcome> {
    Refusal {
        outcome: SupplierDefinitionOutcome::InvalidNote,
        message: message.to_string(),
    }
}

fn note_of(note: &str) -> Option<String> {
    a_supplier().noted(note).build().note().map(str::to_string)
}

fn note_change(note: Option<&str>) -> SupplierChange {
    SupplierChange {
        note: Some(note.map(str::to_string)),
        ..SupplierChange::default()
    }
}

#[test]
fn is_defined_with_a_name_alone_and_has_no_note() {
    let supplier = Supplier::define(a_wholesaler()).expect("a supplier");

    assert_eq!(supplier.id(), a_wholesaler().id);
    assert_eq!(supplier.name().value(), "Grossiste exemple");
    assert_eq!(supplier.note(), None);
}

#[test]
fn is_refused_with_a_name_that_is_not_one_in_the_words_of_a_supplier() {
    let refusal = Supplier::define(SupplierDescription {
        name: " ".to_string(),
        ..a_wholesaler()
    });

    assert_eq!(
        refusal,
        Err(Refusal {
            outcome: SupplierDefinitionOutcome::InvalidName,
            message: "the name of a supplier is empty: expected 1 to 120 characters".to_string(),
        })
    );
    assert_eq!(
        refusal.map_err(|r| r.outcome.field()),
        Err(SupplierField::Name)
    );
}

#[test]
fn keeps_its_note_trimmed_with_its_line_breaks_each_written_as_one_line_feed() {
    assert_eq!(
        note_of("  Livre le mardi.\r\nCommande avant midi.\rFerm\u{E9} en ao\u{FB}t.\n "),
        Some("Livre le mardi.\nCommande avant midi.\nFerm\u{E9} en ao\u{FB}t.".to_string())
    );
}

#[test]
fn keeps_its_note_composed_a_letter_and_its_accent_as_one_character() {
    assert_eq!(
        note_of("Ferme\u{301} en aou\u{302}t."),
        Some("Ferm\u{E9} en ao\u{FB}t.".to_string())
    );
}

#[test]
fn has_no_note_when_it_is_given_an_empty_text_or_spaces_and_line_breaks_alone() {
    for note in ["", " \n  \r\n "] {
        assert_eq!(note_of(note), None, "{note:?}");
    }
}

#[test]
fn has_a_note_of_2000_characters_at_most_counted_once_trimmed() {
    assert_eq!(
        note_of(&format!(" {} ", "a".repeat(2000))).map(|note| note.len()),
        Some(2000)
    );
    assert_eq!(
        Supplier::define(noted(&"a".repeat(2001))),
        Err(refused_note(
            "the note of a supplier has more than 2000 characters"
        ))
    );
}

#[test]
fn is_refused_when_its_note_holds_a_control_or_format_character_which_the_message_does_not_repeat()
{
    for (what, note) in [
        ("a tab", "Livre\tle mardi"),
        ("a zero width space", "Livre\u{200B}le mardi"),
        (
            "a mark that reverses the reading order",
            "Livre \u{202E}le mardi",
        ),
        ("an escape character", "Livre \u{1B}le mardi"),
    ] {
        assert_eq!(
            Supplier::define(noted(note)),
            Err(refused_note(
                "the note of a supplier holds a control or format character other than a line break, such as a tab"
            )),
            "{what}"
        );
    }
}

#[test]
fn keeps_an_emoji_whose_parts_a_zero_width_joiner_holds_together_and_one_with_a_variation_selector()
{
    let note = "Livre le mardi \u{1F468}\u{200D}\u{1F373} \u{2764}\u{FE0F}";

    assert_eq!(note_of(note), Some(note.to_string()));
}

#[test]
fn takes_the_line_and_the_paragraph_separators_for_line_breaks() {
    assert_eq!(
        note_of("Livre le mardi.\u{2028}Commande avant midi.\u{2029}Ferm\u{E9} en ao\u{FB}t."),
        Some("Livre le mardi.\nCommande avant midi.\nFerm\u{E9} en ao\u{FB}t.".to_string())
    );
}

#[test]
fn changed_takes_the_fields_given_and_says_which_differ() {
    let supplier = a_supplier().noted("Livre le mardi.").build();

    let changing = supplier.changed_by(SupplierChange {
        name: Some("Moulin exemple".to_string()),
        note: Some(Some("Livre le mardi.".to_string())),
    });

    assert_eq!(
        changing,
        Ok(SupplierChanging {
            supplier: a_supplier()
                .named("Moulin exemple")
                .noted("Livre le mardi.")
                .build(),
            changed_fields: vec![SupplierField::Name],
        })
    );
}

#[test]
fn changed_has_no_note_any_more_when_its_note_is_given_as_none_or_an_empty_text() {
    for note in [None, Some("  ")] {
        let changing = a_supplier()
            .noted("Livre le mardi.")
            .build()
            .changed_by(note_change(note));

        assert_eq!(
            changing,
            Ok(SupplierChanging {
                supplier: a_supplier().build(),
                changed_fields: vec![SupplierField::Note],
            }),
            "{note:?}"
        );
    }
}

#[test]
fn changed_is_itself_no_field_changed_when_every_field_given_has_the_value_it_had() {
    let supplier = a_supplier().noted("Livre le mardi.").build();

    let changing = supplier.changed_by(SupplierChange {
        name: Some(" Grossiste  exemple".to_string()),
        note: Some(Some("Livre le mardi.\n".to_string())),
    });

    assert_eq!(
        changing,
        Ok(SupplierChanging {
            supplier,
            changed_fields: vec![],
        })
    );
}

#[test]
fn changed_is_refused_with_a_note_that_is_not_one_and_with_a_name_that_is_not_one() {
    let supplier = a_supplier().build();

    let refusal = supplier.changed_by(note_change(Some(&"a".repeat(2001))));
    assert_eq!(
        refusal.map_err(|r| (r.outcome, r.outcome.field())),
        Err((SupplierDefinitionOutcome::InvalidNote, SupplierField::Note))
    );
    assert_eq!(
        supplier.changed_by(SupplierChange {
            name: Some("a".repeat(121)),
            ..SupplierChange::default()
        }),
        Err(Refusal {
            outcome: SupplierDefinitionOutcome::InvalidName,
            message: "the name of a supplier has more than 120 characters".to_string(),
        })
    );
}

// Beyond the cases of the TypeScript.

#[test]
fn changed_takes_a_name_written_in_another_case_as_a_change() {
    let changing = a_supplier().build().changed_by(SupplierChange {
        name: Some("GROSSISTE exemple".to_string()),
        ..SupplierChange::default()
    });

    assert_eq!(
        changing,
        Ok(SupplierChanging {
            supplier: a_supplier().named("GROSSISTE exemple").build(),
            changed_fields: vec![SupplierField::Name],
        })
    );
}

#[test]
fn is_refused_its_name_before_its_note_when_both_are_not_one() {
    assert_eq!(
        Supplier::define(SupplierDescription {
            name: " ".to_string(),
            ..noted("Livre\tle mardi")
        }),
        Err(Refusal {
            outcome: SupplierDefinitionOutcome::InvalidName,
            message: "the name of a supplier is empty: expected 1 to 120 characters".to_string(),
        })
    );
}

#[test]
fn is_not_the_same_supplier_as_one_of_another_id() {
    let other = SupplierId::from(Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f9));

    assert_ne!(a_supplier().build(), a_supplier().with_id(other).build());
}

#[test]
fn has_an_id_that_is_the_uuid_it_is_made_from_and_written_as_it() {
    let uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f9);
    let id = SupplierId::from(uuid);

    assert_eq!(Uuid::from(id), uuid);
    assert_eq!(id.to_string(), "00000000-0000-4000-8000-0000000000f9");
}
