//! For tests only (feature `test-support`): the requests kept in memory, the builder of a request,
//! and the contract suite every adapter of their ports passes.

mod builder;
pub mod contract;
mod in_memory;

pub use builder::{RequestBuilder, a_request, a_request_id, a_write_id, an_example_recipe};
pub use in_memory::InMemoryRequests;
