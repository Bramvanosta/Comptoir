use std::future::Future;

use comptoir_journal::{Actor, Entries, OwnedBy, RecordedEntry};
use comptoir_kernel::Refusal;

use crate::domain::request::{Asked, Request, RequestId, RequestState, RequestStateKind};

/// What deciding a request gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestDecision {
    /// The request was waiting: it holds its decision now.
    Decided,
    /// The request is decided already: it keeps its decision.
    NoLongerWaiting,
    /// No request has the identifier.
    UnknownRequest,
}

/// The requests as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_requests::{Request, RequestReading};
/// async fn adds(requests: &impl RequestReading, request: &Request) {
///     let _ = requests.add_request(request).await;
/// }
/// ```
pub trait RequestReading {
    type Error;

    /// The requests waiting, the earliest asked first, as a list to work through comes: by the
    /// time they were asked, then, for one time, the one kept first first.
    fn waiting_requests(&self) -> impl Future<Output = Result<Vec<Request>, Self::Error>>;

    /// The requests in one of `states`: the waiting ones first, the earliest asked first as
    /// `waiting_requests` orders them, then the decided ones, the latest decided first, then, for
    /// one time, the one kept last first; none for no state.
    fn requests_in(
        &self,
        states: &[RequestStateKind],
    ) -> impl Future<Output = Result<Vec<Request>, Self::Error>>;

    /// The request of the identifier, whatever its state; none when no request has it.
    fn find_request(
        &self,
        id: RequestId,
    ) -> impl Future<Output = Result<Option<Request>, Self::Error>>;
}

/// The requests as a use case writes them, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. A request is never deleted, and a decided request
/// never waits again.
pub trait RequestRepository {
    type Error;

    /// Keeps a request. An identifier another request has already is a fault, an error of the
    /// stores.
    fn add_request(&mut self, request: &Request) -> impl Future<Output = Result<(), Self::Error>>;

    /// The request as it is now, kept from any other change until the unit ends: an acceptance
    /// and a refusal read its state through it, so that no request is decided twice.
    fn find_request_for_change(
        &mut self,
        id: RequestId,
    ) -> impl Future<Output = Result<Option<Request>, Self::Error>>;

    /// Keeps the decision `state` of the request, accepted or refused, unless it is decided
    /// already, which it keeps; says so when no request has the identifier.
    fn decide_request(
        &mut self,
        id: RequestId,
        state: &RequestState,
    ) -> impl Future<Output = Result<RequestDecision, Self::Error>>;
}

/// What the asking and the acceptance of a request read of the change journal, inside their write
/// unit, so that no write changes one of its objects until the unit ends: implemented by the
/// stores of a unit.
pub trait LaterEntriesReading {
    type Error;

    /// The recording number of the last entry the journal holds, 0 when it holds none: where the
    /// asking of a request reads its objects from (`Request::asked_after`).
    fn last_recording_number(&mut self) -> impl Future<Output = Result<i64, Self::Error>>;

    /// The entries recorded after the recording number `after`, in the order of their recording,
    /// that are about one of the objects of `request` as `Request::is_about` tells it with
    /// `owned`, each with every entry of its write about them, and every entry of an undo of
    /// such a write, so that the use case nets a write with its undo. It may give entries about
    /// other objects too, which the use case leaves out, never one recorded at or before `after`.
    fn entries_after(
        &mut self,
        after: i64,
        request: &Request,
        owned: &[OwnedBy],
    ) -> impl Future<Output = Result<Vec<RecordedEntry>, Self::Error>>;
}

/// The operations a request asks, run inside the write unit of the asking, which keeps nothing of
/// them, and of the acceptance, which keeps them with the request accepted: the deletions and the
/// removals of each context, the prices of a supplier, a recipe written whole and the merge of two
/// articles, through their own rules. The app crate composes them (CPT-16.11); no context reads
/// the store of another.
pub trait RequestedOperations<S> {
    /// What the stores fail with.
    type Error;
    /// Why an operation refuses, by its own rules.
    type Outcome;

    /// Runs the operation of `asked` for `actor`, its writes through `stores` and each of its
    /// changes recorded in `entries`, or gives its refusal, after which the unit keeps nothing.
    fn run(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        actor: &Actor,
        asked: &Asked,
    ) -> impl Future<Output = Result<Result<(), Refusal<Self::Outcome>>, Self::Error>>;
}
