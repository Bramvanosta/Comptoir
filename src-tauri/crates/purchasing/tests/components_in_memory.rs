//! The contract suite of Purchasing (`comptoir_purchasing::testing::contract`) of the components
//! pointed at another article by a merge, run on the stores of Purchasing in memory, written
//! through the in-memory write unit of the journal. The same suite runs on SQLite where the app
//! crate composes the port from Recipes (`src-tauri/tests/articles_merged_on_sqlite.rs`).

use comptoir_journal::testing::at_once;
use comptoir_purchasing::testing::contract::components::InMemoryComponents;

comptoir_purchasing::components_contract!(InMemoryComponents, #[test] with at_once);
