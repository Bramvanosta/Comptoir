//! The contract of the reading of the journal (`comptoir_journal::testing::reading_contract`), run
//! on the journal of the write unit in memory (CPT-09.5 AC1).

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::reading_contract::JournalReadingHarness;
use comptoir_journal::testing::{IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{ChangeEntry, ChangeRecorder};
use std::sync::Arc;

/// The write unit in memory, with no store, its journal holding the entries of a case.
struct InMemory(InMemoryWriteUnit<()>);

impl JournalReadingHarness for InMemory {
    type Reading = InMemoryWriteUnit<()>;

    async fn holding(entries: Vec<ChangeEntry>) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time("2026-03-02T08:30:00Z"))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self(InMemoryWriteUnit::new((), recorder).holding_entries(entries))
    }

    fn reading(&self) -> &Self::Reading {
        &self.0
    }
}

comptoir_journal::journal_reading_contract!(InMemory, #[test] with at_once);
