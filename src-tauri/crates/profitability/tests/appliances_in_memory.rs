//! The contract suite of the appliances (`comptoir_profitability::testing::contract::appliances`),
//! run on their store in memory, written through the in-memory write unit of the journal. The same
//! suite runs on SQLite from CPT-11.8.

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemoryAppliancesHarness;

comptoir_profitability::appliances_contract!(InMemoryAppliancesHarness, #[test] with at_once);
