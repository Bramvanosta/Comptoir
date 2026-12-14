//! The contract every adapter of the reading of a write (`WriteReading`) passes, run on the journal
//! of the write unit in memory and on SQLite (CPT-16.6 AC2): the write of an entry that holds its
//! identifier, and of one written before writes were kept. An adapter gives a harness: a journal
//! that holds the entries a case gives, recorded in their order, and its reading. Examples of a
//! fictional pastry shop.

use std::fmt;

use uuid::Uuid;

use super::change_entry_builder::{ChangeEntryBuilder, a_change_entry};
use super::contract::time;
use crate::application::write_reading::WriteReading;
use crate::domain::actor::Actor;
use crate::domain::change_entry::{ChangeEntry, FieldChange};
use crate::domain::undo::UndoOutcome;
use crate::domain::write::{JournalWrite, WriteId};
use crate::domain::write_to_undo::{OwnedBy, WriteToUndo};

/// What the contract needs of an adapter of the reading of a write.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait JournalWritesHarness: Sized {
    type Reading: WriteReading<Error: fmt::Display>;

    /// A journal of its own that holds these entries, recorded in their order, each a recording
    /// number above those before it.
    async fn holding(entries: Vec<ChangeEntry>) -> Self;
    fn reading(&self) -> &Self::Reading;

    /// The write to undo of this identifier, read inside a write unit of the journal
    /// (`WriteToUndoReading`), or a panic.
    async fn write_to_undo(&self, write: WriteId, owned: &[OwnedBy]) -> Option<WriteToUndo>;
}

/// The identifier of an example entry: `00000000-0000-4000-8000-0000000000c3` is `entry_id(0xc3)`.
pub fn entry_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// An example entry of this identifier, by the person, at the example time.
fn entry(last: u128) -> ChangeEntryBuilder {
    a_change_entry().with_id(entry_id(last))
}

/// The write of an entry, or a panic: the case cannot go on.
async fn write_of<H: JournalWritesHarness>(harness: &H, last: u128) -> Option<JournalWrite> {
    harness
        .reading()
        .write_of_the_entry(entry_id(last))
        .await
        .unwrap_or_else(|e| panic!("the write of {last:#x}: {e}"))
}

/// The identifier of a write and the identifiers of its entries.
async fn told<H: JournalWritesHarness>(harness: &H, last: u128) -> (WriteId, Vec<Uuid>) {
    let write = write_of(harness, last)
        .await
        .unwrap_or_else(|| panic!("the write of {last:#x}"));
    let ids = write.entries().iter().map(|r| r.entry.id()).collect();
    (write.id(), ids)
}

/// AC2: the write of an entry written before writes were kept is the entries of its time, its
/// station and its actor whose recording numbers follow each other around it, as the undo of a
/// deletion reads it; an entry of another time, of another actor, or recorded after one of them,
/// is not among them. The write is named by its first entry, and a restore made by the banner then
/// reads as creations, undoing none.
pub async fn ac2_the_write_of_an_entry_written_before_is_the_entries_of_its_time_station_and_actor_that_follow_each_other<
    H: JournalWritesHarness,
>() {
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };
    let harness = H::holding(vec![
        entry(0xa1).build(),
        entry(0xa2).build(),
        entry(0xa3).build(),
        entry(0xc1).at(time("2026-03-02T08:31:00Z")).build(),
        entry(0xb1).by(&assistant).build(),
        entry(0xa4).build(),
    ])
    .await;

    let unit = [entry_id(0xa1), entry_id(0xa2), entry_id(0xa3)];
    for last in [0xa1, 0xa2, 0xa3] {
        assert_eq!(
            told(&harness, last).await,
            (WriteId::new(entry_id(0xa1)), unit.to_vec()),
            "the write of {last:#x}"
        );
    }
    assert_eq!(
        told(&harness, 0xa4).await,
        (WriteId::new(entry_id(0xa4)), vec![entry_id(0xa4)])
    );
    assert_eq!(
        told(&harness, 0xb1).await,
        (WriteId::new(entry_id(0xb1)), vec![entry_id(0xb1)])
    );
    let write = write_of(&harness, 0xa2).await.expect("its write");
    assert!(
        write.entries().iter().all(|r| r.entry.undoes().is_none()),
        "a write before writes were kept undoes none"
    );
}

/// AC2: two units a clock gave one time, one after the other by the same actor on the same
/// station, are two writes once both hold their identifier; an entry written before, of the same
/// time, recorded just before them, is a write of its own.
pub async fn ac2_an_entry_of_another_unit_given_the_same_time_is_not_in_the_write_once_both_hold_their_identifier<
    H: JournalWritesHarness,
>() {
    let first = WriteId::new(entry_id(0xd1));
    let second = WriteId::new(entry_id(0xe1));
    let harness = H::holding(vec![
        entry(0xf1).build(),
        entry(0xd1).in_write(first).build(),
        entry(0xd2).in_write(first).build(),
        entry(0xe1).in_write(second).build(),
        entry(0xe2).in_write(second).build(),
    ])
    .await;

    assert_eq!(
        told(&harness, 0xd2).await,
        (first, vec![entry_id(0xd1), entry_id(0xd2)])
    );
    assert_eq!(
        told(&harness, 0xe1).await,
        (second, vec![entry_id(0xe1), entry_id(0xe2)])
    );
    assert_eq!(
        told(&harness, 0xf1).await,
        (WriteId::new(entry_id(0xf1)), vec![entry_id(0xf1)])
    );
}

/// The entries of an undo are read back with the write they undo, and the write undone with none.
pub async fn the_entries_of_an_undo_name_the_write_they_undo<H: JournalWritesHarness>() {
    let deletion = WriteId::new(entry_id(0x71));
    let undo = WriteId::new(entry_id(0x72));
    let harness = H::holding(vec![
        entry(0x71).in_write(deletion).build(),
        entry(0x72).in_write(undo).undoing(deletion).build(),
        entry(0x73).in_write(undo).undoing(deletion).build(),
    ])
    .await;

    let undone = write_of(&harness, 0x71).await.expect("the deletion");
    let undoing = write_of(&harness, 0x73).await.expect("the undo");

    assert_eq!(undone.entries()[0].entry.undoes(), None);
    assert_eq!(undoing.id(), undo);
    let undoes: Vec<_> = undoing.entries().iter().map(|r| r.entry.undoes()).collect();
    assert_eq!(undoes, [Some(deletion), Some(deletion)]);
}

/// An entry the journal does not hold has no write.
pub async fn an_entry_the_journal_does_not_hold_has_no_write<H: JournalWritesHarness>() {
    let harness = H::holding(vec![entry(0x91).build()]).await;

    assert_eq!(write_of(&harness, 0x92).await, None);
}

/// CPT-16.11: the writes of identifiers, each whole with its entries in the order of their
/// recording, in the order of their first entry whatever the order asked; an identifier of no write
/// is skipped, and an entry written before writes were kept, which holds none, is never among them,
/// even asked by the identifier its write is named by; none asked, none read.
pub async fn the_writes_of_identifiers_in_the_order_of_their_first_entry<
    H: JournalWritesHarness,
>() {
    let first = WriteId::new(entry_id(0xa1));
    let second = WriteId::new(entry_id(0xc1));
    let harness = H::holding(vec![
        entry(0xa1).in_write(first).build(),
        entry(0xb1).build(),
        entry(0xc1).in_write(second).build(),
        entry(0xa2).in_write(first).build(),
        entry(0xc2).in_write(second).build(),
    ])
    .await;
    let read = async |asked: &[WriteId]| {
        harness
            .reading()
            .writes_of_the_ids(asked)
            .await
            .unwrap_or_else(|e| panic!("the writes: {e}"))
    };
    let told = |writes: Vec<JournalWrite>| -> Vec<(WriteId, Vec<Uuid>)> {
        writes
            .iter()
            .map(|write| {
                let ids = write.entries().iter().map(|r| r.entry.id()).collect();
                (write.id(), ids)
            })
            .collect()
    };

    let asked = [
        second,
        WriteId::new(entry_id(0xf1)),
        WriteId::new(entry_id(0xb1)),
        first,
    ];

    assert_eq!(
        told(read(&asked).await),
        [
            (first, vec![entry_id(0xa1), entry_id(0xa2)]),
            (second, vec![entry_id(0xc1), entry_id(0xc2)]),
        ]
    );
    assert_eq!(told(read(&[]).await), []);
}

/// The kind of the example objects of the cases of the write to undo.
const PRICE: &str = "purchase-price";

/// An example entry of this identifier about an example price, `0xd1` naming
/// `00000000-0000-4000-8000-0000000000d1`.
fn about_price(last: u128, price: u128) -> ChangeEntryBuilder {
    entry(last).of_object(PRICE, &entry_id(price).to_string())
}

/// The prices name their offer by `offerId`.
const OWNED: [OwnedBy; 1] = [OwnedBy {
    object_kind: PRICE,
    field: "offerId",
    or_changing: None,
}];

/// The latest later write a write to undo is refused for, or a panic.
fn changed_since(to_undo: WriteToUndo) -> WriteId {
    match to_undo.undoable() {
        Err(refusal) => match refusal.outcome {
            UndoOutcome::ChangedSince(later) => later.write,
            other => panic!("changed since: {other:?}"),
        },
        Ok(write) => panic!("changed since, not undoable: {}", write.id()),
    }
}

/// CPT-16.1: an identifier of no write reads nothing; a write recorded before writes were kept is
/// named by its first entry.
pub async fn the_write_to_undo_of_an_identifier<H: JournalWritesHarness>() {
    let harness = H::holding(vec![
        about_price(0x11, 0xd1).build(),
        about_price(0x12, 0xd2).build(),
    ])
    .await;

    let older = harness
        .write_to_undo(WriteId::new(entry_id(0x11)), &OWNED)
        .await
        .expect("the older write");
    let unknown = harness
        .write_to_undo(WriteId::new(entry_id(0x12)), &OWNED)
        .await;
    let none = harness
        .write_to_undo(WriteId::new(entry_id(0xff)), &OWNED)
        .await;

    let ids: Vec<_> = older
        .write()
        .entries()
        .iter()
        .map(|r| r.entry.id())
        .collect();
    assert_eq!(ids, [entry_id(0x11), entry_id(0x12)]);
    assert_eq!(unknown, None, "an entry that does not name its write");
    assert_eq!(none, None);
}

/// CPT-16.1: a write of two objects is changed since by a later write about either, and not by one
/// about another object; a later write recorded before writes were kept is named as its write is,
/// by its first entry, though that entry is about another object.
pub async fn the_write_to_undo_holds_the_later_writes_of_its_objects<H: JournalWritesHarness>() {
    let written = WriteId::new(entry_id(0x21));
    let other = WriteId::new(entry_id(0x22));
    let harness = H::holding(vec![
        about_price(0x21, 0xd1).in_write(written).build(),
        about_price(0x2a, 0xd2).in_write(written).build(),
        about_price(0x22, 0xd9).in_write(other).build(),
        about_price(0x23, 0xd8)
            .at(time("2026-03-02T10:00:00Z"))
            .build(),
        about_price(0x24, 0xd2)
            .at(time("2026-03-02T10:00:00Z"))
            .build(),
    ])
    .await;

    let to_undo = harness
        .write_to_undo(written, &OWNED)
        .await
        .expect("the write");
    let unchanged = harness
        .write_to_undo(other, &OWNED)
        .await
        .expect("the other");

    assert_eq!(changed_since(to_undo), WriteId::new(entry_id(0x23)));
    assert_eq!(unchanged.undoable().map(|write| write.id()), Ok(other));
}

/// CPT-16.1: a later entry that names, as its owner, an object the write created is about it: a
/// price added to the offer the write added.
pub async fn a_later_entry_naming_an_object_created_as_its_owner_is_about_it<
    H: JournalWritesHarness,
>() {
    let added = WriteId::new(entry_id(0x31));
    let offer = entry_id(0xb1).to_string();
    let harness = H::holding(vec![
        entry(0x31)
            .in_write(added)
            .of_object("offer", &offer)
            .creating([FieldChange::created("packName", "plaque".into())])
            .build(),
        about_price(0x32, 0xd1)
            .in_write(WriteId::new(entry_id(0x32)))
            .creating([FieldChange::created("offerId", offer.clone().into())])
            .build(),
    ])
    .await;

    let to_undo = harness
        .write_to_undo(added, &OWNED)
        .await
        .expect("the write");
    let unowned = harness.write_to_undo(added, &[]).await.expect("the write");

    assert_eq!(changed_since(to_undo), WriteId::new(entry_id(0x32)));
    assert_eq!(unowned.undoable().map(|write| write.id()), Ok(added));
}

/// CPT-16.7: a later entry that names, as its owner, an object whose order of its parts the write
/// changed is about it, once the owner says that field counts: a price added since to an offer
/// whose order of prices (an example field, `priceOrder`) the write changed.
pub async fn a_later_entry_naming_an_object_whose_order_was_changed_is_about_it<
    H: JournalWritesHarness,
>() {
    let reordered = WriteId::new(entry_id(0x41));
    let offer = entry_id(0xb2).to_string();
    let harness = H::holding(vec![
        entry(0x41)
            .in_write(reordered)
            .of_object("offer", &offer)
            .changing([FieldChange::changed(
                "priceOrder",
                "d1,d2".into(),
                "d2,d1".into(),
            )])
            .build(),
        about_price(0x42, 0xd3)
            .in_write(WriteId::new(entry_id(0x42)))
            .creating([FieldChange::created("offerId", offer.clone().into())])
            .build(),
    ])
    .await;
    let by_its_order = [OwnedBy {
        or_changing: Some("priceOrder"),
        ..OWNED[0]
    }];

    let to_undo = harness
        .write_to_undo(reordered, &by_its_order)
        .await
        .expect("the write");
    let not_by_its_order = harness
        .write_to_undo(reordered, &OWNED)
        .await
        .expect("the write");

    assert_eq!(changed_since(to_undo), WriteId::new(entry_id(0x42)));
    assert_eq!(
        not_by_its_order.undoable().map(|write| write.id()),
        Ok(reordered)
    );
}

/// The tests of the cases of the contract, for a harness, in one of two forms: `async` tests under
/// an attribute that runs them (`#[tokio::test] async`), or tests that run each case with a
/// function (`#[test] with at_once`).
#[doc(hidden)]
#[macro_export]
macro_rules! __journal_writes_tests {
    ([$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::writes_contract::$case::<$harness>().await;
            }
        )*
    };
    ([$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::writes_contract::$case::<$harness>());
            }
        )*
    };
}

/// The cases of the contract of the reading of a write, listed once, as tests for a harness:
/// `journal_writes_contract!(Sqlite, #[tokio::test] async)` or
/// `journal_writes_contract!(InMemory, #[test] with at_once)`.
#[macro_export]
macro_rules! journal_writes_contract {
    ($($form:tt)*) => {
        $crate::__journal_writes_tests!([$($form)*];
            ac2_the_write_of_an_entry_written_before_is_the_entries_of_its_time_station_and_actor_that_follow_each_other,
            ac2_an_entry_of_another_unit_given_the_same_time_is_not_in_the_write_once_both_hold_their_identifier,
            the_entries_of_an_undo_name_the_write_they_undo,
            an_entry_the_journal_does_not_hold_has_no_write,
            the_write_to_undo_of_an_identifier,
            the_write_to_undo_holds_the_later_writes_of_its_objects,
            a_later_entry_naming_an_object_created_as_its_owner_is_about_it,
            a_later_entry_naming_an_object_whose_order_was_changed_is_about_it,
            the_writes_of_identifiers_in_the_order_of_their_first_entry,
        );
    };
}
