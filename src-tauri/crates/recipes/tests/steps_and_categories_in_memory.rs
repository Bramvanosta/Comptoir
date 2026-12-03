//! The contract suites of Recipes (`comptoir_recipes::testing::contract`) of the steps, of the
//! categories, and of their writes with their entries, the duplication and the deletion of a
//! recipe among them, run on the stores of Recipes in memory, written through the in-memory write
//! unit of the journal. The same suites run on SQLite in `comptoir-sqlite`
//! (`tests/steps_and_categories.rs`).

use comptoir_journal::testing::at_once;
use comptoir_recipes::testing::contract::InMemory;

mod steps {
    use super::{InMemory, at_once};

    comptoir_recipes::steps_contract!(InMemory, #[test] with at_once);
}

mod categories {
    use super::{InMemory, at_once};

    comptoir_recipes::categories_contract!(InMemory, #[test] with at_once);
}

mod step_and_category_writes {
    use super::{InMemory, at_once};

    comptoir_recipes::step_and_category_writes_contract!(InMemory, #[test] with at_once);
}
