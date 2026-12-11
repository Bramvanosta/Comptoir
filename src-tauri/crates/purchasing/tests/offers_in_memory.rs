//! The contract suites of Purchasing (`comptoir_purchasing::testing::contract`) of the offers and of
//! the purchase prices, run on the stores of Purchasing in memory, written through the in-memory
//! write unit of the journal, and the read of every price. The same suites run on SQLite in
//! `comptoir-sqlite`, the read of every price from CPT-15.8.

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

mod every_purchase_price {
    use super::{InMemory, at_once};

    comptoir_purchasing::every_purchase_price_contract!(InMemory, #[test] with at_once);
}
