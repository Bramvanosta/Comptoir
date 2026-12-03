//! For tests only (feature `test-support`): the write unit in memory, which reads its journal too,
//! the clock and identifiers a test fixes, the builder of an entry, the contract every adapter of
//! the write unit passes and the contract every adapter of the reading of the journal passes.

mod change_entry_builder;
pub mod contract;
mod doubles;
mod in_memory;
pub mod reading_contract;

pub use change_entry_builder::{ChangeEntryBuilder, a_change_entry};
pub use doubles::{AdvancingClock, FixedClock, IdsInOrder, SameIdEveryTime, TheseIds};
pub use in_memory::{InMemoryFailure, InMemoryWriteUnit, at_once};
