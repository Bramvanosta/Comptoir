//! The contract suite of the invoices (`comptoir_purchasing::testing::contract::invoices`), run on
//! the stores of Purchasing in memory, written through the in-memory write unit of the journal.
//! The same suite runs on SQLite in `comptoir-sqlite` (CPT-29.12).

use comptoir_journal::testing::at_once;
use comptoir_purchasing::testing::contract::InMemory;

comptoir_purchasing::invoices_contract!(InMemory, #[test] with at_once);
