//! The contract suites of Purchasing (`comptoir_purchasing::testing::contract`) of the articles,
//! their allergens (CPT-26.1), their values and their names on the label (CPT-26.2) included, and
//! of the suppliers, run on the stores of Purchasing in memory, written through the in-memory write
//! unit of the journal. The same suites run on SQLite in `comptoir-sqlite`.

use comptoir_journal::testing::at_once;
use comptoir_purchasing::testing::contract::InMemory;

mod articles {
    use super::{InMemory, at_once};

    comptoir_purchasing::articles_contract!(InMemory, #[test] with at_once);
    comptoir_purchasing::article_allergens_contract!(InMemory, #[test] with at_once);
    comptoir_purchasing::article_values_contract!(InMemory, #[test] with at_once);
}

mod suppliers {
    use super::{InMemory, at_once};

    comptoir_purchasing::suppliers_contract!(InMemory, #[test] with at_once);
}
