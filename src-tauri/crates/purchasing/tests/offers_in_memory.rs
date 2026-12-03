//! The contract suites of Purchasing (`comptoir_purchasing::testing::contract`) of the offers and of
//! the purchase prices, run on the stores of Purchasing in memory, written through the in-memory
//! write unit of the journal. The same suites run on SQLite in `comptoir-sqlite`.

use comptoir_journal::testing::at_once;
use comptoir_purchasing::testing::contract::InMemory;

mod offers {
    use super::{InMemory, at_once};

    comptoir_purchasing::offers_contract!(InMemory, #[test] with at_once);
}

mod purchase_prices {
    use super::{InMemory, at_once};

    comptoir_purchasing::purchase_prices_contract!(InMemory, #[test] with at_once);
}
