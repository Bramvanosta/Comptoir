//! The requests kept in memory, written through the in-memory write unit of the journal, which
//! they read inside a unit.

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{ChangeRecorder, OwnedBy, RecordedEntry};

use crate::{
    LaterEntriesReading, Request, RequestDecision, RequestId, RequestReading, RequestRepository,
    RequestState, RequestStateKind,
};

/// The requests kept in memory, as the units committed them, in the order they were kept, and the
/// journal of their unit, read inside it. Beside them, `beside`: what the operations of a test
/// write, kept and undone with the requests, as one database keeps them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InMemoryRequests<B = ()> {
    requests: Vec<Request>,
    journal: InMemoryJournal,
    pub beside: B,
}

impl<B: Clone + PartialEq + Send> InMemoryRequests<B> {
    /// The unit that writes into requests in memory, none kept, with `beside` kept beside them,
    /// and records into the journal they read; it makes its entries with `recorder`.
    pub fn unit(beside: B, recorder: ChangeRecorder) -> InMemoryWriteUnit<Self> {
        let journal = InMemoryJournal::default();
        let stores = Self {
            requests: Vec::new(),
            journal: journal.clone(),
            beside,
        };
        InMemoryWriteUnit::on(journal, stores, recorder)
    }

    /// Every request kept, in the order they were kept.
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }
}

impl<B> RequestRepository for InMemoryRequests<B> {
    type Error = InMemoryFailure;

    async fn add_request(&mut self, request: &Request) -> Result<(), InMemoryFailure> {
        if self.requests.iter().any(|kept| kept.id == request.id) {
            let message = format!("a request has the identifier {} already", request.id);
            return Err(InMemoryFailure(message));
        }
        self.requests.push(request.clone());
        Ok(())
    }

    async fn find_request_for_change(
        &mut self,
        id: RequestId,
    ) -> Result<Option<Request>, InMemoryFailure> {
        Ok(self.requests.iter().find(|kept| kept.id == id).cloned())
    }

    async fn decide_request(
        &mut self,
        id: RequestId,
        state: &RequestState,
    ) -> Result<RequestDecision, InMemoryFailure> {
        let Some(kept) = self.requests.iter_mut().find(|kept| kept.id == id) else {
            return Ok(RequestDecision::UnknownRequest);
        };
        if !kept.is_waiting() {
            return Ok(RequestDecision::NoLongerWaiting);
        }
        kept.state = state.clone();
        Ok(RequestDecision::Decided)
    }
}

// Every entry after the number, whatever its object: the use case leaves out those about others.
impl<B> LaterEntriesReading for InMemoryRequests<B> {
    type Error = InMemoryFailure;

    async fn last_recording_number(&mut self) -> Result<i64, InMemoryFailure> {
        let recorded = self.journal.recorded();
        Ok(recorded.last().map_or(0, |last| last.recording_number))
    }

    async fn entries_after(
        &mut self,
        after: i64,
        _request: &Request,
        _owned: &[OwnedBy],
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        let recorded = self.journal.recorded();
        Ok(recorded
            .into_iter()
            .filter(|entry| entry.recording_number > after)
            .collect())
    }
}

impl<B: Clone> RequestReading for InMemoryWriteUnit<InMemoryRequests<B>> {
    type Error = InMemoryFailure;

    async fn waiting_requests(&self) -> Result<Vec<Request>, InMemoryFailure> {
        let mut waiting: Vec<Request> = self
            .stores()
            .requests
            .into_iter()
            .filter(Request::is_waiting)
            .collect();
        waiting.sort_by_key(|request| request.asked_at);
        Ok(waiting)
    }

    async fn requests_in(
        &self,
        states: &[RequestStateKind],
    ) -> Result<Vec<Request>, InMemoryFailure> {
        let kept: Vec<Request> = self
            .stores()
            .requests
            .into_iter()
            .filter(|request| states.contains(&request.state.kind()))
            .collect();
        // The waiting ones the earliest asked first, then the decided ones the latest decided
        // first, the one kept last first for one time.
        let (mut read, mut decided): (Vec<Request>, Vec<Request>) =
            kept.into_iter().partition(Request::is_waiting);
        read.sort_by_key(|request| request.asked_at);
        decided.reverse();
        decided.sort_by_key(|request| std::cmp::Reverse(request.state.decided_at()));
        read.extend(decided);
        Ok(read)
    }

    async fn find_request(&self, id: RequestId) -> Result<Option<Request>, InMemoryFailure> {
        let requests = self.stores().requests;
        Ok(requests.into_iter().find(|kept| kept.id == id))
    }
}
