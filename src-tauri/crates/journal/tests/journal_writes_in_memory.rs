//! The contract of the reading of a write (`comptoir_journal::testing::writes_contract`), run on
//! the journal of the write unit in memory (CPT-16.6 AC2).

use std::sync::Arc;

use comptoir_journal::ChangeEntry;
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::writes_contract::JournalWritesHarness;
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};

/// The write unit in memory, with no store, its journal holding the entries of a case.
struct InMemory(InMemoryWriteUnit<()>);

impl JournalWritesHarness for InMemory {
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

comptoir_journal::journal_writes_contract!(InMemory, #[test] with at_once);
