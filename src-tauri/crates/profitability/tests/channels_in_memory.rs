//! The contract suite of the channels (`comptoir_profitability::testing::contract::channels`), run
//! on their store in memory, written through the in-memory write unit of the journal (CPT-13.1).
//! CPT-13.7 runs the same suite on SQLite.

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemoryChannelsHarness;

comptoir_profitability::channels_contract!(InMemoryChannelsHarness, #[test] with at_once);
