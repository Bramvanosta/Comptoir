//! The contract suites of Recipes (`comptoir_recipes::testing::contract`) of the recipes and their
//! components, of their writes with their entries, and of the nested recipes and the expanded
//! reads, run on the stores of Recipes in memory, written through the in-memory write unit of the
//! journal. The same suites run on SQLite in `comptoir-sqlite`.

use comptoir_journal::testing::at_once;
use comptoir_recipes::testing::contract::InMemory;

mod recipes {
    use super::{InMemory, at_once};

    comptoir_recipes::recipes_contract!(InMemory, #[test] with at_once);
}

mod recipe_writes {
    use super::{InMemory, at_once};

    comptoir_recipes::recipe_writes_contract!(InMemory, #[test] with at_once);
}

mod nesting {
    use super::{InMemory, at_once};

    comptoir_recipes::nesting_contract!(InMemory, #[test] with at_once);
}

mod nesting_writes {
    use super::{InMemory, at_once};

    comptoir_recipes::nesting_writes_contract!(InMemory, #[test] with at_once);
}
