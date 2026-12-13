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
use crate::domain::change_entry::ChangeEntry;
use crate::domain::write::{JournalWrite, WriteId};

/// What the contract needs of an adapter of the reading of a write.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait JournalWritesHarness: Sized {
    type Reading: WriteReading<Error: fmt::Display>;

    /// A journal of its own that holds these entries, recorded in their order, each a recording
    /// number above those before it.
    async fn holding(entries: Vec<ChangeEntry>) -> Self;
    fn reading(&self) -> &Self::Reading;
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
        );
    };
}
