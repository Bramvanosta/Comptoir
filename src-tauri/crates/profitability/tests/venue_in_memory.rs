//! The contract suite of the venue (`comptoir_profitability::testing::contract::venue`), run on
//! its store in memory, written through the in-memory write unit of the journal. The same suite
//! runs on SQLite in `comptoir-sqlite` (CPT-12.5 AC1 to AC3).

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemory;

comptoir_profitability::venue_contract!(InMemory, #[test] with at_once);
