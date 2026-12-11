//! The contract suite of Purchasing (`comptoir_purchasing::testing::contract`) of the components
//! pointed at another article by a merge, run on the stores of Purchasing in memory, written
//! through the in-memory write unit of the journal. The same suite runs on SQLite once the app
//! crate composes the port from Recipes (CPT-15.10).

use comptoir_journal::testing::at_once;
use comptoir_purchasing::testing::contract::components::InMemoryComponents;

comptoir_purchasing::components_contract!(InMemoryComponents, #[test] with at_once);
