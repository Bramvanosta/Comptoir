//! The cases of the TypeScript's use cases of the suppliers (removed in CPT-06.20), each kept, run
//! on the stores of Purchasing in memory, written through the in-memory write unit with a fixed
//! clock and given identifiers. Who writes is an example assistant, as the caller names it: each
//! entry names it. Beyond the TypeScript: the person at the station and the system as actors.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, EntryOutcome, FieldChange, ObjectChange,
    WriteFailure, WriteId,
};
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, OfferBuilder, a_supplier, an_article, an_offer,
};
use comptoir_purchasing::{
    ArticleId, ChangeSupplierOutcome, ChangeSupplierPorts, ChangeSupplierRequest,
    CreateSupplierOutcome, CreateSupplierPorts, CreateSupplierRequest, DeleteSupplierOutcome,
    DeleteSupplierPorts, DeleteSupplierRequest, ListSuppliersWithTheirOfferCountsPorts, Offer,
    OfferOfSupplier, ReadSupplierOutcome, Supplier, SupplierChange, SupplierChanging,
    SupplierField, SupplierId, SupplierReading, change_supplier, create_supplier, delete_supplier,
    list_suppliers, list_suppliers_with_their_offer_counts, read_supplier,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
const A_NOTE: &str = "Livre le mardi et le vendredi.";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn wholesaler_id() -> SupplierId {
    id(0xf1).into()
}

fn second_id() -> SupplierId {
    id(0xf2).into()
}

fn unknown_id() -> SupplierId {
    id(0xf9).into()
}

fn butter_id() -> ArticleId {
    id(0xc2).into()
}

fn entry_id(n: u128) -> Uuid {
    id(0xe0 | n)
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The stores in memory, the suppliers and the change journal written as one unit, the example
/// flour and the example butter kept, for a test that keeps an offer of one. The suppliers created
/// get the identifiers f1 then f2, the entries e1 to e4.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: TheseIds,
}

/// The stores where the example flour and the example butter are kept.
fn with_the_articles() -> InMemoryPurchasing {
    let butter = an_article().with_id(butter_id()).named("Beurre exemple");
    InMemoryPurchasing::default()
        .holding_article(an_article().build())
        .holding_article(butter.build())
}

/// The stores where the articles and these offers are kept. The offers are kept before the
/// suppliers are created, the stores of the unit being written only through it.
fn with_the_offers(offers: impl IntoIterator<Item = Offer>) -> InMemoryPurchasing {
    offers
        .into_iter()
        .fold(with_the_articles(), InMemoryPurchasing::holding_offer)
}

impl Given {
    fn new() -> Self {
        Self::with(with_the_articles())
    }

    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=4).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: TheseIds::new([id(0xf1), id(0xf2)]),
        }
    }

    fn create(
        &self,
        request: CreateSupplierRequest,
    ) -> Result<Supplier, Refusal<CreateSupplierOutcome>> {
        let ports = CreateSupplierPorts {
            suppliers: &self.unit,
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(create_supplier(ports, request)).unwrap_or_else(|e| panic!("the creation: {e}"))
    }

    fn change(
        &self,
        id: SupplierId,
        change: SupplierChange,
    ) -> Result<SupplierChanging, Refusal<ChangeSupplierOutcome>> {
        self.change_by(an_actor(), id, change)
            .unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn change_by(
        &self,
        actor: Actor,
        id: SupplierId,
        change: SupplierChange,
    ) -> Result<
        Result<SupplierChanging, Refusal<ChangeSupplierOutcome>>,
        WriteFailure<InMemoryFailure>,
    > {
        let ports = ChangeSupplierPorts {
            suppliers: &self.unit,
            writes: &self.unit,
        };
        at_once(change_supplier(
            ports,
            ChangeSupplierRequest { id, change, actor },
        ))
    }

    fn delete(&self, id: SupplierId) -> Result<(), Refusal<DeleteSupplierOutcome>> {
        self.delete_by(an_actor(), id)
    }

    fn delete_by(
        &self,
        actor: Actor,
        id: SupplierId,
    ) -> Result<(), Refusal<DeleteSupplierOutcome>> {
        let ports = DeleteSupplierPorts { writes: &self.unit };
        at_once(delete_supplier(ports, DeleteSupplierRequest { id, actor }))
            .unwrap_or_else(|e| panic!("the deletion: {e}"))
    }

    fn list(&self) -> Vec<Supplier> {
        at_once(list_suppliers(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"))
    }

    fn read(&self, id: SupplierId) -> Result<Supplier, Refusal<ReadSupplierOutcome>> {
        at_once(read_supplier(&self.unit, id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

/// The request that creates the example wholesaler, without a note.
fn wholesaler() -> CreateSupplierRequest {
    CreateSupplierRequest {
        name: "Grossiste exemple".to_string(),
        note: None,
        actor: an_actor(),
    }
}

fn wholesaler_named(name: &str) -> CreateSupplierRequest {
    CreateSupplierRequest {
        name: name.to_string(),
        ..wholesaler()
    }
}

fn wholesaler_noted(note: &str) -> CreateSupplierRequest {
    CreateSupplierRequest {
        note: Some(note.to_string()),
        ..wholesaler()
    }
}

/// An offer of the example flour from the example wholesaler, in a sack of 25 kg.
fn sack_of_flour() -> OfferBuilder {
    an_offer()
        .packed_by(Quantity::of(25, Unit::Kilogram))
        .in_a_pack_named("sac")
}

fn noted(note: &str) -> SupplierChange {
    SupplierChange {
        note: Some(Some(note.to_string())),
        ..SupplierChange::default()
    }
}

/// The entry a supplier's change makes, by the example actor, on the example station, now.
fn entry(
    n: u128,
    object_id: SupplierId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> ChangeEntry {
    ChangeEntry::of(
        entry_id(n),
        &an_actor(),
        example_station(),
        time(NOW),
        ObjectChange {
            object_kind: "supplier".to_string(),
            object_id: object_id.to_string(),
            action,
            fields,
        },
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    // Each entry the first of its write, unless a case says otherwise.
    .in_write(Some(WriteId::new(entry_id(n))))
}

fn names_listed(given: &Given) -> Vec<String> {
    given
        .list()
        .iter()
        .map(|supplier| supplier.name().value().to_string())
        .collect()
}

// Creating a supplier.

#[test]
fn creates_a_supplier_with_a_name_and_a_note_lists_it_with_them_and_journals_the_value_of_every_field()
 {
    let given = Given::new();

    let result = given.create(wholesaler_noted(A_NOTE));

    let created = a_supplier().noted(A_NOTE).build();
    assert_eq!(result, Ok(created.clone()));
    let listed = given.list();
    assert_eq!(listed, [created]);
    assert_eq!(
        (listed[0].id(), listed[0].name().value(), listed[0].note()),
        (wholesaler_id(), "Grossiste exemple", Some(A_NOTE))
    );
    assert_eq!(
        given.entries(),
        [entry(
            1,
            wholesaler_id(),
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Grossiste exemple")),
                FieldChange::created("note", json!(A_NOTE)),
            ],
        )]
    );
}

#[test]
fn refuses_the_name_of_a_supplier_in_another_letter_case_names_the_supplier_and_keeps_nothing() {
    let given = Given::new();
    given.create(wholesaler()).ok();

    let result = given.create(wholesaler_named("GROSSISTE  exemple"));

    assert_eq!(
        result,
        Err(Refusal {
            outcome: CreateSupplierOutcome::NameAlreadyUsed {
                existing: Some(a_supplier().build()),
            },
            message: "the name is already used by the supplier \"Grossiste exemple\"".to_string(),
        })
    );
    assert_eq!(given.list().len(), 1);
    assert_eq!(given.entries().len(), 1);
}

/// Beyond the TypeScript's data: "Moulin" comes before "grossiste" by their bytes, after it
/// whatever the case of their letters.
#[test]
fn lists_the_suppliers_by_their_name_whatever_the_case_of_its_letters() {
    let given = Given::new();
    given.create(wholesaler_named("Moulin exemple")).ok();
    given.create(wholesaler_named("grossiste exemple")).ok();

    assert_eq!(
        names_listed(&given),
        ["grossiste exemple", "Moulin exemple"]
    );
}

#[test]
fn lists_each_supplier_with_the_number_of_its_offers_by_its_name_and_none_for_a_supplier_without_an_offer()
 {
    // Created first, the mill gets the first identifier, and both offers.
    let butter = an_offer().with_id(id(0xb2).into()).of_article(butter_id());
    let given = Given::with(with_the_offers([
        sack_of_flour().from_supplier(wholesaler_id()).build(),
        butter.from_supplier(wholesaler_id()).build(),
    ]));
    given.create(wholesaler_named("Moulin exemple")).ok();
    given.create(wholesaler()).ok();

    let ports = ListSuppliersWithTheirOfferCountsPorts {
        suppliers: &given.unit,
        offers: &given.unit,
    };
    let listed = at_once(list_suppliers_with_their_offer_counts(ports))
        .unwrap_or_else(|e| panic!("the list: {e}"));

    let counted: Vec<(String, usize)> = listed
        .into_iter()
        .map(|listed| {
            (
                listed.supplier.name().value().to_string(),
                listed.offer_count,
            )
        })
        .collect();
    assert_eq!(
        counted,
        [
            ("Grossiste exemple".to_string(), 0),
            ("Moulin exemple".to_string(), 2)
        ]
    );
}

#[test]
fn journals_no_note_as_null_for_a_supplier_created_without_one() {
    let given = Given::new();

    given.create(wholesaler_noted("  ")).ok();

    assert_eq!(
        given.entries()[0].fields(),
        [
            FieldChange::created("name", json!("Grossiste exemple")),
            FieldChange::created("note", Value::Null),
        ]
    );
}

#[test]
fn refuses_a_name_that_is_not_one_and_a_note_that_is_not_one_and_keeps_nothing() {
    let given = Given::new();

    let unnamed = given.create(wholesaler_named("  "));
    let noted = given.create(wholesaler_noted(&"a".repeat(2001)));

    assert_eq!(
        unnamed,
        Err(Refusal {
            outcome: CreateSupplierOutcome::InvalidName,
            message: "the name of a supplier is empty: expected 1 to 120 characters".to_string(),
        })
    );
    assert_eq!(
        noted,
        Err(Refusal {
            outcome: CreateSupplierOutcome::InvalidNote,
            message: "the note of a supplier has more than 2000 characters".to_string(),
        })
    );
    let fields: Vec<_> = [unnamed, noted]
        .into_iter()
        .map(|result| result.err().and_then(|refusal| refusal.outcome.field()))
        .collect();
    assert_eq!(
        fields,
        [Some(SupplierField::Name), Some(SupplierField::Note)]
    );
    assert_eq!(given.list(), []);
    assert_eq!(given.entries(), []);
}

// "is given no write of a supplier outside the unit of work, which the type check holds": the
// compiler holds it, `SupplierReading` declaring no write. Its `compile_fail` examples are the
// crate's doctests, one for each of `add_supplier`, `replace_supplier`, `remove_supplier` and
// `find_supplier_for_change`.

// Changing a supplier.

#[test]
fn stores_the_note_set_changed_and_removed_and_journals_each_time_the_value_before_and_after() {
    let given = Given::new();
    given.create(wholesaler()).ok();
    let change = |note: Option<&str>| {
        given.change(
            wholesaler_id(),
            SupplierChange {
                note: Some(note.map(str::to_string)),
                ..SupplierChange::default()
            },
        )
    };

    let noted = change(Some(A_NOTE));
    change(Some("Ne livre plus.")).ok();
    let without_note = change(None);

    assert_eq!(
        noted,
        Ok(SupplierChanging {
            supplier: a_supplier().noted(A_NOTE).build(),
            changed_fields: vec![SupplierField::Note],
        })
    );
    assert_eq!(
        without_note.map(|changing| changing.supplier),
        Ok(a_supplier().build())
    );
    assert_eq!(given.read(wholesaler_id()), Ok(a_supplier().build()));
    assert_eq!(
        given.entries()[1..],
        [
            entry(
                2,
                wholesaler_id(),
                ChangeAction::Changed,
                vec![FieldChange::changed("note", Value::Null, json!(A_NOTE))],
            ),
            entry(
                3,
                wholesaler_id(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "note",
                    json!(A_NOTE),
                    json!("Ne livre plus.")
                )],
            ),
            entry(
                4,
                wholesaler_id(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "note",
                    json!("Ne livre plus."),
                    Value::Null
                )],
            ),
        ]
    );
}

#[test]
fn journals_only_the_fields_that_changed_and_records_no_entry_for_a_change_that_changes_nothing() {
    let given = Given::new();
    given.create(wholesaler_noted(A_NOTE)).ok();

    let renamed = given.change(
        wholesaler_id(),
        SupplierChange {
            name: Some("Moulin exemple".to_string()),
            note: Some(Some(A_NOTE.to_string())),
        },
    );
    let unchanged = given.change(
        wholesaler_id(),
        SupplierChange {
            name: Some("Moulin exemple".to_string()),
            ..SupplierChange::default()
        },
    );

    assert_eq!(
        renamed.map(|changing| changing.changed_fields),
        Ok(vec![SupplierField::Name])
    );
    assert_eq!(
        unchanged,
        Ok(SupplierChanging {
            supplier: a_supplier().named("Moulin exemple").noted(A_NOTE).build(),
            changed_fields: vec![],
        })
    );
    assert_eq!(
        given.entries()[1..],
        [entry(
            2,
            wholesaler_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "name",
                json!("Grossiste exemple"),
                json!("Moulin exemple")
            )],
        )]
    );
}

#[test]
fn refuses_the_name_of_another_supplier_in_another_letter_case_and_names_that_supplier() {
    let given = Given::new();
    given.create(wholesaler()).ok();
    given.create(wholesaler_named("Moulin exemple")).ok();

    let result = given.change(
        second_id(),
        SupplierChange {
            name: Some("grossiste EXEMPLE".to_string()),
            ..SupplierChange::default()
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeSupplierOutcome::NameAlreadyUsed {
                existing: Some(a_supplier().build()),
            },
            message: "the name is already used by the supplier \"Grossiste exemple\"".to_string(),
        })
    );
    let kept = at_once(given.unit.find_supplier(second_id()))
        .ok()
        .flatten();
    assert_eq!(
        kept.map(|supplier| supplier.name().value().to_string()),
        Some("Moulin exemple".to_string())
    );
    assert_eq!(given.entries().len(), 2);
}

#[test]
fn writes_the_name_of_a_supplier_in_another_letter_case_which_is_its_own_name() {
    let given = Given::new();
    given.create(wholesaler()).ok();

    let result = given.change(
        wholesaler_id(),
        SupplierChange {
            name: Some("GROSSISTE exemple".to_string()),
            ..SupplierChange::default()
        },
    );

    assert_eq!(
        result.map(|changing| changing.supplier.name().value().to_string()),
        Ok("GROSSISTE exemple".to_string())
    );
}

#[test]
fn refuses_an_identifier_no_supplier_has_and_a_note_that_is_not_one() {
    let given = Given::new();
    given.create(wholesaler()).ok();

    let unknown = given.change(
        unknown_id(),
        SupplierChange {
            name: Some("Moulin exemple".to_string()),
            ..SupplierChange::default()
        },
    );
    let noted = given.change(
        wholesaler_id(),
        SupplierChange {
            note: Some(Some("Livre\tle mardi".to_string())),
            ..SupplierChange::default()
        },
    );

    assert_eq!(
        unknown,
        Err(Refusal {
            outcome: ChangeSupplierOutcome::UnknownSupplier,
            message: format!("no supplier has the identifier {}", unknown_id()),
        })
    );
    assert_eq!(
        noted,
        Err(Refusal {
            outcome: ChangeSupplierOutcome::InvalidNote,
            message: "the note of a supplier holds a control or format character other than a \
                      line break, such as a tab"
                .to_string(),
        })
    );
    assert_eq!(
        noted.err().and_then(|refusal| refusal.outcome.field()),
        Some(SupplierField::Note)
    );
    assert_eq!(given.entries().len(), 1);
}

/// AC3: the journal refuses the entry of the change, here the name of an assistant that declared
/// none, and the unit keeps neither the supplier changed nor any entry.
#[test]
fn keeps_the_supplier_as_it_was_when_the_journal_cannot_record_the_change() {
    let given = Given::with(with_the_articles().holding_supplier(a_supplier().build()));
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };

    let changing = given.change_by(nameless, wholesaler_id(), noted(A_NOTE));

    let Err(WriteFailure::Refused(refusal)) = changing else {
        panic!("the change was not refused its entry: {changing:?}");
    };
    assert_eq!(refusal.outcome, EntryOutcome::EmptyText);
    assert_eq!(given.read(wholesaler_id()), Ok(a_supplier().build()));
    assert_eq!(given.entries(), []);
}

/// AC2, beyond the TypeScript: the person at the station and the system, named after what acted,
/// are recorded as the caller gives them.
#[test]
fn records_the_person_at_the_station_and_the_system_as_the_caller_gives_them() {
    let given = Given::new();
    given.create(wholesaler()).ok();
    let system = Actor::System {
        name: "import".to_string(),
    };

    given
        .change_by(Actor::Person, wholesaler_id(), noted(A_NOTE))
        .ok();
    given.delete_by(system.clone(), wholesaler_id()).ok();

    let actors: Vec<Actor> = given.entries().iter().map(|e| e.actor().clone()).collect();
    assert_eq!(actors, [an_actor(), Actor::Person, system]);
}

// Deleting a supplier.

#[test]
fn deletes_a_supplier_without_an_offer_which_leaves_the_list_and_journals_the_value_every_field_had()
 {
    let given = Given::new();
    given.create(wholesaler_noted(A_NOTE)).ok();

    let result = given.delete(wholesaler_id());

    assert_eq!(result, Ok(()));
    assert_eq!(given.list(), []);
    assert_eq!(
        given.entries()[1],
        entry(
            2,
            wholesaler_id(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Grossiste exemple")),
                FieldChange::deleted("note", json!(A_NOTE)),
            ],
        )
    );
}

#[test]
fn refuses_to_delete_a_supplier_with_an_offer_names_the_offer_and_keeps_the_supplier() {
    let sack = sack_of_flour().build();
    let given = Given::with(with_the_offers([sack.clone()]));
    given.create(wholesaler()).ok();

    let result = given.delete(wholesaler_id());

    assert_eq!(
        result,
        Err(Refusal {
            outcome: DeleteSupplierOutcome::SupplierInUse {
                offers: vec![OfferOfSupplier {
                    offer_id: sack.id(),
                    article_id: sack.article_id(),
                    article_name: "Farine exemple T55".to_string(),
                    pack: sack.pack().clone(),
                }],
            },
            message: "the supplier \"Grossiste exemple\" cannot be deleted: it is used by the \
                      offer \"Farine exemple T55, sac, 25 kg\""
                .to_string(),
        })
    );
    assert_eq!(given.list().len(), 1);
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn names_every_offer_of_a_supplier_that_has_several_in_the_order_of_the_names_of_their_articles() {
    let butter = an_offer().with_id(id(0xb2).into()).of_article(butter_id());
    let given = Given::with(with_the_offers([
        sack_of_flour().build(),
        butter.in_a_pack_named("plaque").build(),
    ]));
    given.create(wholesaler()).ok();

    let result = given.delete(wholesaler_id());

    assert_eq!(
        result.err().map(|refusal| refusal.message),
        Some(
            "the supplier \"Grossiste exemple\" cannot be deleted: it is used by the offer \
             \"Beurre exemple, plaque, 1 kg\", the offer \"Farine exemple T55, sac, 25 kg\""
                .to_string()
        )
    );
}

#[test]
fn names_the_first_three_offers_of_a_supplier_that_has_five_says_how_many_more_there_are_and_gives_all_five_beside_the_message()
 {
    let offers = (1..=5).map(|kilograms| {
        let offer = an_offer().with_id(id(0xb0 | kilograms).into());
        offer
            .packed_by(Quantity::of(kilograms, Unit::Kilogram))
            .build()
    });
    let given = Given::with(with_the_offers(offers));
    given.create(wholesaler()).ok();

    let result = given.delete(wholesaler_id());

    let Err(Refusal {
        outcome: DeleteSupplierOutcome::SupplierInUse { offers },
        message,
    }) = result
    else {
        panic!("the supplier was not refused as in use: {result:?}");
    };
    assert_eq!(
        message,
        "the supplier \"Grossiste exemple\" cannot be deleted: it is used by the offer \"Farine \
         exemple T55, 1 kg\", the offer \"Farine exemple T55, 2 kg\", the offer \"Farine exemple \
         T55, 3 kg\" and 2 more"
    );
    let packs: Vec<String> = offers.iter().map(|offer| offer.pack.said()).collect();
    assert_eq!(packs, ["1 kg", "2 kg", "3 kg", "4 kg", "5 kg"]);
}

#[test]
fn refuses_an_identifier_no_supplier_has_for_a_deletion_and_for_a_read() {
    let given = Given::new();
    let message = format!("no supplier has the identifier {}", unknown_id());

    assert_eq!(
        given.delete(unknown_id()),
        Err(Refusal {
            outcome: DeleteSupplierOutcome::UnknownSupplier,
            message: message.clone(),
        })
    );
    assert_eq!(
        given.read(unknown_id()),
        Err(Refusal {
            outcome: ReadSupplierOutcome::UnknownSupplier,
            message,
        })
    );
    assert_eq!(given.entries(), []);
}
