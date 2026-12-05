//! The contract suite of the fixed charges (`comptoir_profitability::testing::contract::fixed_charges`),
//! run on their store in memory, written through the in-memory write unit of the journal. The same
//! suite runs on SQLite from CPT-12.7 (CPT-12.1 AC3 and AC4).

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemoryCharges;

comptoir_profitability::fixed_charges_contract!(InMemoryCharges, #[test] with at_once);
