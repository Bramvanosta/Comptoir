//! The requests to validate (Q-209, Q-416, CPT-16.2): a deletion or a removal, the prices of a
//! supplier changed together, a recipe written whole or the merge of two articles, asked by an
//! assistant and written only once a person accepts it in the application; refused, it changes
//! nothing and stays in the journal. A request is checked against the rules of its operation when
//! it is asked, and accepted in one write with its operation, unless one of its objects changed
//! since. The operations run through a port the app crate composes.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::ports::{
    LaterEntriesReading, RequestDecision, RequestReading, RequestRepository, RequestedOperations,
};
pub use application::use_cases::{
    AcceptRequestPorts, AskRequestPorts, AskRequestRequest, DecideRequestRequest, Decided,
    RequestOutcome, accept_request, ask_request, list_requests, list_waiting_requests,
    refuse_request, whether_it_accepts,
};
pub use domain::request::{
    Asked, AskedPrice, Decision, JournalObject, REQUEST_OBJECT_KIND, Request, RequestId,
    RequestState, RequestStateKind, WhatItIsAbout, what_it_is_about,
};
