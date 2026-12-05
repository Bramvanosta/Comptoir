//! The contract suite of the appliance of a step (`comptoir_recipes::testing::contract`), run on the
//! stores of Recipes in memory, written through the in-memory write unit of the journal, the
//! appliances of the venue told by the in-memory port of the appliances. The same suite runs on
//! SQLite in `comptoir-sqlite` (`tests/step_appliances.rs`): every case gives the same answer,
//! refusal and entries on both (CPT-11.5 AC5).

use comptoir_journal::testing::at_once;
use comptoir_recipes::testing::contract::InMemory;

comptoir_recipes::step_appliances_contract!(InMemory, #[test] with at_once);
