use comptoir_journal::{
    Actor, Entries, LaterChange, Outcome, OwnedBy, WriteFailure, WriteId, WriteUnit,
};
use comptoir_kernel::{IdGenerator, Refusal};

use super::ports::{
    LaterEntriesReading, RequestDecision, RequestReading, RequestRepository, RequestedOperations,
};
use crate::domain::request::{
    Asked, Decision, Request, RequestId, RequestState, RequestStateKind, what_it_is_about,
};

/// Why a request is not asked, accepted or refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestOutcome<O> {
    /// `not_an_assistant`: only an assistant asks a request; a person writes at once.
    NotAnAssistant,
    /// `not_a_person`: only a person in the application accepts or refuses a request.
    NotAPerson,
    /// `unknown_request`: no request has the identifier.
    UnknownRequest,
    /// `no_longer_waiting`: the request is accepted or refused already.
    NoLongerWaiting,
    /// `changed_since`: a later write changed one of the objects of the request since it was
    /// asked, the latest of them named; the request still waits, and can only be refused.
    ChangedSince(LaterChange),
    /// The operation the request asks refuses, by its own rules.
    Operation(O),
}

fn refused<O>(outcome: RequestOutcome<O>, message: String) -> Refusal<RequestOutcome<O>> {
    Refusal { outcome, message }
}

fn of_the_operation<O>(refusal: Refusal<O>) -> Refusal<RequestOutcome<O>> {
    Refusal {
        outcome: RequestOutcome::Operation(refusal.outcome),
        message: refusal.message,
    }
}

/// What asking a request goes through: the write unit, what gives the identifier of the request,
/// and the operations requests ask, which check it.
pub struct AskRequestPorts<'a, U, P> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub operations: &'a P,
}

/// What an assistant asks, and the assistant, as the change journal names it.
#[derive(Debug, Clone, PartialEq)]
pub struct AskRequestRequest {
    pub asks: Asked,
    pub actor: Actor,
}

type Asking<O> = Result<Request, Refusal<RequestOutcome<O>>>;

/// Asks a request: the operation it asks is checked against its own rules by running it in a unit
/// that keeps nothing, so that a request its operation refuses is refused at once with that
/// refusal and nothing is kept; otherwise the request is kept waiting, journaled as created by the
/// assistant, in a unit of its own, with what it is about (`what_it_is_about`) and the last entry
/// of the journal that unit read before the operation (`Request::asked_after`), so that a write
/// recorded between the two units is a change since. Only an assistant asks. Gives the request
/// kept.
pub async fn ask_request<U, P>(
    ports: AskRequestPorts<'_, U, P>,
    request: AskRequestRequest,
) -> Result<Asking<P::Outcome>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RequestRepository<Error = U::Error> + LaterEntriesReading<Error = U::Error>,
    P: RequestedOperations<U::Stores, Error = U::Error>,
{
    let AskRequestRequest { asks, actor } = request;
    let Actor::Assistant { name } = &actor else {
        let message = "only an assistant asks a request: a person writes at once".to_string();
        return Ok(Err(refused(RequestOutcome::NotAnAssistant, message)));
    };
    let checked = async |stores: &mut U::Stores, entries: &mut Entries| {
        let after = stores.last_recording_number().await?;
        let ran = ports.operations.run(stores, entries, &actor, &asks).await?;
        let about = |()| (after, what_it_is_about(&asks, entries.made()));
        Ok(Outcome::Undo(ran.map(about)))
    };
    let (asked_after, about) = match ports.writes.run(&actor, checked).await? {
        Ok(checked) => checked,
        Err(refusal) => return Ok(Err(of_the_operation(refusal))),
    };
    let id = RequestId::from(ports.ids.new_id());
    let kept = async |stores: &mut U::Stores, entries: &mut Entries| {
        let mut request = Request {
            id,
            asked_by: name.clone(),
            station: entries.station(),
            asked_at: entries.time(),
            // Its write once its entry is recorded; an entry refused fails the unit.
            asked_in: WriteId::new(id.uuid()),
            asked_after,
            asks: asks.clone(),
            objects: about.objects.clone(),
            named: about.named.clone(),
            referenced: about.referenced.clone(),
            state: RequestState::Waiting,
        };
        entries.record(request.asked());
        request.asked_in = entries.write().unwrap_or(request.asked_in);
        stores.add_request(&request).await?;
        Ok(Outcome::Commit(Ok(request)))
    };
    ports.writes.run(&actor, kept).await
}

/// What accepting a request goes through: the write unit, the operations requests ask, and what
/// each context deletes with its objects, by which a later entry is about an object of the request
/// (`Request::is_about`).
pub struct AcceptRequestPorts<'a, U, P> {
    pub writes: &'a U,
    pub operations: &'a P,
    pub owned: &'a [OwnedBy],
}

/// The request a person accepts or refuses, and who, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecideRequestRequest {
    pub request: RequestId,
    pub actor: Actor,
}

type Deciding<O> = Result<Request, Refusal<RequestOutcome<O>>>;

/// A request accepted or refused, as it is now, and the write that journaled its decision: the
/// line a screen shows of the decision is that write's (CPT-16.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Decided {
    pub request: Request,
    pub write: WriteId,
}

type DecidedOrRefused<O> = Result<Decided, Refusal<RequestOutcome<O>>>;

/// Accepts a waiting request: its operation runs for the person, through its own rules, in the
/// same unit as the request accepted, so that both are kept or neither, as one write; the
/// operation's entries come first, so that the write is told by its object (CPT-16.16), and the
/// request's entry, last, holds the assistant that asked and the time it asked. Refused, with
/// nothing written and the request still waiting, when a later write changed one of its objects
/// since it was asked (`changed_since`), or when its operation refuses; refused when the request
/// is decided already or unknown. Only a person accepts. Gives the request accepted, with the
/// write it made.
pub async fn accept_request<U, P>(
    ports: AcceptRequestPorts<'_, U, P>,
    request: DecideRequestRequest,
) -> Result<DecidedOrRefused<P::Outcome>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RequestRepository<Error = U::Error> + LaterEntriesReading<Error = U::Error>,
    P: RequestedOperations<U::Stores, Error = U::Error>,
{
    let DecideRequestRequest { request: id, actor } = request;
    if actor != Actor::Person {
        return Ok(Err(not_a_person()));
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| match operation_run(
        stores, entries, &ports, &actor, id,
    )
    .await?
    {
        Ok(request) => decided(stores, entries, request, Decision::Accepted).await,
        Err(refusal) => Ok(Outcome::Undo(Err(refusal))),
    };
    ports.writes.run(&actor, work).await
}

/// The waiting request of the identifier with its operation run for `actor` in the unit, or the
/// refusal of an acceptance: unknown, decided already, changed since, or its operation refused.
async fn operation_run<S, P>(
    stores: &mut S,
    entries: &mut Entries,
    ports: &AcceptRequestPorts<'_, impl WriteUnit, P>,
    actor: &Actor,
    id: RequestId,
) -> Result<Deciding<P::Outcome>, <S as RequestRepository>::Error>
where
    S: RequestRepository + LaterEntriesReading<Error = <S as RequestRepository>::Error>,
    P: RequestedOperations<S, Error = <S as RequestRepository>::Error>,
{
    let request = match waiting(stores, id).await? {
        Ok(request) => request,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let later = stores
        .entries_after(request.asked_after, &request, ports.owned)
        .await?;
    if let Some(change) = request.changed_since(&later, ports.owned) {
        return Ok(Err(changed_since(change)));
    }
    let ran = ports
        .operations
        .run(stores, entries, actor, &request.asks)
        .await?;
    Ok(ran.map(|()| request).map_err(of_the_operation))
}

/// Whether a waiting request would be accepted now, read by accepting it in a unit that keeps
/// nothing, as `whether_it_undoes` reads an undo (CPT-16.17): refused exactly as `accept_request`
/// would refuse it, a change since or its operation's rules, so that the inspector of a request
/// offers only to refuse one that can no longer be accepted. Only a person accepts.
pub async fn whether_it_accepts<U, P>(
    ports: AcceptRequestPorts<'_, U, P>,
    request: DecideRequestRequest,
) -> Result<Result<(), Refusal<RequestOutcome<P::Outcome>>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RequestRepository<Error = U::Error> + LaterEntriesReading<Error = U::Error>,
    P: RequestedOperations<U::Stores, Error = U::Error>,
{
    let DecideRequestRequest { request: id, actor } = request;
    if actor != Actor::Person {
        return Ok(Err(not_a_person()));
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let run: Deciding<P::Outcome> = operation_run(stores, entries, &ports, &actor, id).await?;
        Ok(Outcome::Undo(run.map(|_| ())))
    };
    ports.writes.run(&actor, work).await
}

/// Refuses a waiting request: nothing is written but its state, journaled as changed by the
/// person, with the assistant that asked it and the time it asked. Refused when the request is
/// decided already or unknown. Only a person refuses. Gives the request refused, with the write
/// that journaled its refusal.
pub async fn refuse_request<U, O>(
    writes: &U,
    request: DecideRequestRequest,
) -> Result<DecidedOrRefused<O>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RequestRepository<Error = U::Error>,
{
    let DecideRequestRequest { request: id, actor } = request;
    if actor != Actor::Person {
        return Ok(Err(not_a_person()));
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let request = match waiting(stores, id).await? {
            Ok(request) => request,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        decided(stores, entries, request, Decision::Refused).await
    };
    writes.run(&actor, work).await
}

/// The requests waiting, the earliest asked first.
pub async fn list_waiting_requests<R: RequestReading>(
    requests: &R,
) -> Result<Vec<Request>, R::Error> {
    requests.waiting_requests().await
}

/// The requests in one of `states`, the waiting ones the earliest asked first, then the decided
/// ones the latest decided first; the waiting ones when `states` names none.
pub async fn list_requests<R: RequestReading>(
    requests: &R,
    states: &[RequestStateKind],
) -> Result<Vec<Request>, R::Error> {
    if states.is_empty() {
        return requests.waiting_requests().await;
    }
    requests.requests_in(states).await
}

fn not_a_person<O>() -> Refusal<RequestOutcome<O>> {
    let message = "only a person in the application accepts or refuses a request".to_string();
    refused(RequestOutcome::NotAPerson, message)
}

fn unknown<O>(id: RequestId) -> Refusal<RequestOutcome<O>> {
    let message = format!("no request has the identifier {id}");
    refused(RequestOutcome::UnknownRequest, message)
}

fn no_longer_waiting<O>(id: RequestId) -> Refusal<RequestOutcome<O>> {
    let message = format!("the request {id} is accepted or refused already");
    refused(RequestOutcome::NoLongerWaiting, message)
}

fn changed_since<O>(change: LaterChange) -> Refusal<RequestOutcome<O>> {
    let message = format!(
        "the {} {} has changed since the request was asked, at {}: the request can only be \
         refused",
        change.object_kind, change.object_id, change.happened_at
    );
    refused(RequestOutcome::ChangedSince(change), message)
}

/// The request of the identifier, read for a change, when it waits.
async fn waiting<S: RequestRepository, O>(
    stores: &mut S,
    id: RequestId,
) -> Result<Result<Request, Refusal<RequestOutcome<O>>>, S::Error> {
    Ok(match stores.find_request_for_change(id).await? {
        None => Err(unknown(id)),
        Some(request) if !request.is_waiting() => Err(no_longer_waiting(id)),
        Some(request) => Ok(request),
    })
}

/// Keeps the decision of a waiting request with its entry, recorded after those of its operation,
/// and gives the request decided: accepted in the write of the unit, the operation's.
async fn decided<S: RequestRepository, O>(
    stores: &mut S,
    entries: &mut Entries,
    request: Request,
    decision: Decision,
) -> Result<Outcome<DecidedOrRefused<O>>, S::Error> {
    let id = request.id;
    entries.record(request.decided(decision));
    let at = entries.time();
    // An entry refused fails the unit whatever the work gives; the write is then none.
    let write = entries.write().unwrap_or(request.asked_in);
    let state = match decision {
        Decision::Accepted => RequestState::Accepted { at, write },
        Decision::Refused => RequestState::Refused { at },
    };
    Ok(match stores.decide_request(id, &state).await? {
        RequestDecision::Decided => Outcome::Commit(Ok(Decided {
            request: Request { state, ..request },
            write,
        })),
        RequestDecision::NoLongerWaiting => Outcome::Undo(Err(no_longer_waiting(id))),
        RequestDecision::UnknownRequest => Outcome::Undo(Err(unknown(id))),
    })
}
