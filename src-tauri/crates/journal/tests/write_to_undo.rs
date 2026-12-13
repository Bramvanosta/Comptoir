//! The rule of a write to undo (CPT-16.1): a write undoes until a later write, other than its own
//! undo, changed one of its objects; a write of the system does not undo. Examples of a fictional
//! pastry shop: a price of the example butter added, then corrected.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::writes_contract::entry_id;
use comptoir_journal::testing::{FixedClock, IdsInOrder, a_change_entry};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, Entries, EntryOutcome, FieldChange,
    JournalWrite, LaterChange, ObjectChange, Outcome, RecordedEntry, UndoOutcome, WriteId,
    WriteToUndo, unless_it_wrote_nothing,
};
use comptoir_kernel::Refusal;
use serde_json::json;

const PRICE: &str = "00000000-0000-4000-8000-0000000000d1";
const OTHER_PRICE: &str = "00000000-0000-4000-8000-0000000000d2";

fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn write(last: u128) -> WriteId {
    WriteId::new(entry_id(last))
}

/// The price added by the assistant at 10:00, the write a1.
fn price_added() -> ChangeEntry {
    a_change_entry()
        .with_id(entry_id(0xa1))
        .in_write(write(0xa1))
        .by(&assistant())
        .at(time("2026-11-30T10:00:00Z"))
        .of_object("purchase-price", PRICE)
        .creating([FieldChange::created("amount", json!("9.70"))])
        .build()
}

/// The price corrected by the person at `at`, the write of `last`.
fn price_corrected(last: u128, at: &str) -> ChangeEntry {
    a_change_entry()
        .with_id(entry_id(last))
        .in_write(write(last))
        .at(time(at))
        .of_object("purchase-price", PRICE)
        .changing([FieldChange::changed("amount", json!("9.70"), json!("9.80"))])
        .build()
}

/// The journal of these entries, recorded in their order.
fn journal(entries: Vec<ChangeEntry>) -> Vec<RecordedEntry> {
    (1..)
        .zip(entries)
        .map(|(recording_number, entry)| RecordedEntry {
            recording_number,
            entry,
        })
        .collect()
}

/// The write of the entry recorded first, to undo, with every entry of the journal after it.
fn to_undo(journal: &[RecordedEntry], number: i64) -> WriteToUndo {
    let write = JournalWrite::of_the_entry(number, journal).expect("its write");
    let later = journal
        .iter()
        .filter_map(|recorded| JournalWrite::of_the_entry(recorded.recording_number, journal));
    WriteToUndo::of(write, later, &[])
}

/// AC4: a price added, then corrected by a later write: the first write does not undo, the
/// refusal naming the price and the time of the correction.
#[test]
fn ac4_a_write_whose_object_a_later_write_changed_does_not_undo() {
    let journal = journal(vec![
        price_added(),
        price_corrected(0xb1, "2026-11-30T15:02:00Z"),
    ]);

    let refusal = to_undo(&journal, 1).undoable().expect_err("refused");

    assert_eq!(
        refusal.outcome,
        UndoOutcome::ChangedSince(LaterChange {
            write: write(0xb1),
            object_kind: "purchase-price".to_string(),
            object_id: PRICE.to_string(),
            happened_at: time("2026-11-30T15:02:00Z"),
        })
    );
    assert!(refusal.message.contains(PRICE), "{}", refusal.message);
}

/// The latest of the later writes is named: it is the one to undo first.
#[test]
fn the_latest_later_write_is_named() {
    let journal = journal(vec![
        price_added(),
        price_corrected(0xb1, "2026-11-30T15:02:00Z"),
        price_corrected(0xb2, "2026-11-30T16:10:00Z"),
    ]);

    let refusal = to_undo(&journal, 1).undoable().expect_err("refused");

    let UndoOutcome::ChangedSince(later) = refusal.outcome else {
        panic!("changed since: {refusal:?}");
    };
    assert_eq!(later.write, write(0xb2));
    assert_eq!(later.happened_at, time("2026-11-30T16:10:00Z"));
}

/// A later write about another object leaves the write undoable.
#[test]
fn a_later_write_of_another_object_does_not_count() {
    let other = a_change_entry()
        .with_id(entry_id(0xb1))
        .in_write(write(0xb1))
        .of_object("purchase-price", OTHER_PRICE)
        .build();
    let journal = journal(vec![price_added(), other]);

    let undone = to_undo(&journal, 1).undoable().expect("undoable");

    assert_eq!(undone.id(), write(0xa1));
}

/// A write of the system, the example data or an import, does not undo.
#[test]
fn a_write_of_the_system_does_not_undo() {
    let loaded = a_change_entry()
        .with_id(entry_id(0xa1))
        .in_write(write(0xa1))
        .by(&Actor::System {
            name: "donnees-exemple".to_string(),
        })
        .of_object("purchase-price", PRICE)
        .creating([FieldChange::created("amount", json!("9.40"))])
        .build();

    let refusal = to_undo(&journal(vec![loaded]), 1)
        .undoable()
        .expect_err("refused");

    assert_eq!(refusal.outcome, UndoOutcome::NotUndoable);
}

/// The undo of the price added, a deletion that undoes the write a1.
fn price_deleted(last: u128, undoing: u128) -> ChangeEntry {
    a_change_entry()
        .with_id(entry_id(last))
        .in_write(write(last))
        .undoing(write(undoing))
        .at(time("2026-11-30T11:00:00Z"))
        .of_object("purchase-price", PRICE)
        .deleting([FieldChange::deleted("amount", json!("9.70"))])
        .build()
}

/// Its own undo does not stop a write: it is undone already, with nothing left to undo; its undo
/// undoes, which brings it back.
#[test]
fn a_write_undone_has_nothing_to_undo_and_its_undo_undoes() {
    let journal = journal(vec![price_added(), price_deleted(0xc1, 0xa1)]);

    let refusal = to_undo(&journal, 1).undoable().expect_err("refused");
    let undo = to_undo(&journal, 2).undoable().expect("undoable");

    assert_eq!(refusal.outcome, UndoOutcome::NothingToUndo);
    assert_eq!(undo.id(), write(0xc1));
}

/// A note changed by A, then by B, B undone by B': the change of B nets out with its undo, and A
/// undoes; once B' is undone in turn (B''), B stands again, and A is refused naming B''.
#[test]
fn a_later_write_undone_no_longer_stops_the_undo_until_its_undo_is_undone() {
    let b_undone = a_change_entry()
        .with_id(entry_id(0xb9))
        .in_write(write(0xb9))
        .undoing(write(0xb1))
        .at(time("2026-11-30T15:10:00Z"))
        .of_object("purchase-price", PRICE)
        .changing([FieldChange::changed("amount", json!("9.80"), json!("9.70"))])
        .build();
    let b_back = a_change_entry()
        .with_id(entry_id(0xba))
        .in_write(write(0xba))
        .undoing(write(0xb9))
        .at(time("2026-11-30T15:20:00Z"))
        .of_object("purchase-price", PRICE)
        .changing([FieldChange::changed("amount", json!("9.70"), json!("9.80"))])
        .build();
    let netted = journal(vec![
        price_added(),
        price_corrected(0xb1, "2026-11-30T15:02:00Z"),
        b_undone.clone(),
    ]);
    let back = journal(vec![
        price_added(),
        price_corrected(0xb1, "2026-11-30T15:02:00Z"),
        b_undone,
        b_back,
    ]);

    let undone = to_undo(&netted, 1).undoable().expect("undoable");
    let refusal = to_undo(&back, 1).undoable().expect_err("refused");

    assert_eq!(undone.id(), write(0xa1));
    let UndoOutcome::ChangedSince(later) = refusal.outcome else {
        panic!("changed since: {refusal:?}");
    };
    assert_eq!(later.write, write(0xba));
}

/// Once its undo is undone, the write is changed by that later write: undoing that write again is
/// the way.
#[test]
fn a_write_whose_undo_is_undone_is_changed_since_by_that_undo() {
    let brought_back = a_change_entry()
        .with_id(entry_id(0xc2))
        .in_write(write(0xc2))
        .undoing(write(0xc1))
        .at(time("2026-11-30T12:00:00Z"))
        .of_object("purchase-price", PRICE)
        .creating([FieldChange::created("amount", json!("9.70"))])
        .build();
    let journal = journal(vec![price_added(), price_deleted(0xc1, 0xa1), brought_back]);

    let refusal = to_undo(&journal, 1).undoable().expect_err("refused");

    let UndoOutcome::ChangedSince(later) = refusal.outcome else {
        panic!("changed since: {refusal:?}");
    };
    assert_eq!(later.write, write(0xc2));
}

/// The end of an undo that recorded nothing is refused `nothing_to_undo`; one whose first entry
/// could not be made is left as it is, so that the unit gives the refusal of that entry.
#[test]
fn an_undo_that_recorded_nothing_is_refused_unless_an_entry_was_refused() {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-03-02T09:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let ended = |entries: &Entries| {
        unless_it_wrote_nothing(
            entries,
            Outcome::Commit(Ok::<(), Refusal<UndoOutcome>>(())),
            |r| r,
        )
    };
    let nothing = recorder.entries_for(&Actor::Person);
    let mut refused_entry = recorder.entries_for(&Actor::Person);
    refused_entry.record(ObjectChange {
        object_kind: "price".to_string(),
        object_id: PRICE.to_string(),
        action: ChangeAction::Changed,
        fields: vec![],
    });

    let Outcome::Undo(Err(refusal)) = ended(&nothing) else {
        panic!("an undo that recorded nothing is refused");
    };
    assert_eq!(refusal.outcome, UndoOutcome::NothingToUndo);
    assert!(!refused_entry.is_empty());
    assert_eq!(ended(&refused_entry), Outcome::Commit(Ok(())));
    let kept = refused_entry.into_entries().expect_err("the entry refused");
    assert_eq!(kept.outcome, EntryOutcome::NothingChanged);
}
