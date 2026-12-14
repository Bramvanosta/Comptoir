//! The contract suite of the requests (`comptoir_requests::testing::contract`), run on their store
//! in memory, written through the in-memory write unit of the journal (CPT-16.2). CPT-16.10 runs
//! the same suite on SQLite.

use comptoir_journal::testing::at_once;
use comptoir_requests::testing::contract::InMemoryRequestsHarness;

comptoir_requests::requests_contract!(InMemoryRequestsHarness, #[test] with at_once);
