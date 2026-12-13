//! For tests only (feature `test-support`): the write unit in memory, which reads its journal too,
//! the clock and identifiers a test fixes, the builder of an entry, the contract every adapter of
//! the write unit passes, the contract every adapter of the reading of the journal passes, and the
//! contract of the reading of a write.

mod change_entry_builder;
pub mod contract;
mod doubles;
mod in_memory;
pub mod reading_contract;
pub mod writes_contract;

pub use change_entry_builder::{ChangeEntryBuilder, a_change_entry};
pub use doubles::{AdvancingClock, FixedClock, IdsInOrder, SameIdEveryTime, TheseIds};
pub use in_memory::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once};
