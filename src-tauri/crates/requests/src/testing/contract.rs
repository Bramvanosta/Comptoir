//! The contract suite of the ports of the requests that a store answers (`RequestRepository`,
//! `RequestReading`, `LaterEntriesReading`), written once and run on every adapter: the store in
//! memory and, since CPT-16.10, that of the database. An adapter gives a harness: an empty store,
//! the unit that writes into it, composed with the clock, the identifiers and the station of the
//! case, a failure of its own, and the entries it kept. Each case takes a harness of its own. The
//! names of the cases are written once, in `requests_contract!`, which an adapter's test file
//! calls with its harness and the form of its tests. Examples of a fictional tea room.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, LaterChange, ObjectChange, Outcome,
    OwnedBy, RecordedEntry, WriteFailure, WriteId, WriteUnit,
};
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use serde_json::json;
use uuid::Uuid;

use crate::testing::{InMemoryRequests, a_request, a_request_id, a_write_id, an_example_recipe};
use crate::{
    Asked, AskedPrice, JournalObject, LaterEntriesReading, Request, RequestDecision,
    RequestReading, RequestRepository, RequestState, RequestStateKind,
};

/// What the contract needs of an adapter of the ports of the requests.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait RequestsHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: RequestRepository<Error = Self::Error> + LaterEntriesReading<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + RequestReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the requests in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemoryRequestsHarness {
    unit: InMemoryWriteUnit<InMemoryRequests>,
}

impl RequestsHarness for InMemoryRequestsHarness {
    type Error = InMemoryFailure;
    type Stores = InMemoryRequests;
    type Unit = InMemoryWriteUnit<InMemoryRequests>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryRequests::unit((), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The time of the units of a case.
const NOW: &str = "2026-12-04T15:40:00Z";

/// The recorder of the units of a case: the clock at `NOW`, identifiers 1, 2, 3 and so on, the
/// example station.
pub fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

async fn harness<H: RequestsHarness>() -> H {
    H::new(recorder()).await
}

/// A change of an example object, recorded by a unit of a case.
fn a_change_of(object: &JournalObject, field: &str, value: &str) -> ObjectChange {
    ObjectChange {
        object_kind: object.kind.clone(),
        object_id: object.id.clone(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(field, json!("avant"), json!(value))],
    }
}

/// Runs a work of the stores in a unit of the person that commits it with `change`, and gives
/// what the work gave and the write of the unit.
async fn in_a_unit<H: RequestsHarness, R>(
    harness: &H,
    change: ObjectChange,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> (R, WriteId) {
    let unit = harness.unit().run(
        &Actor::Person,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(change);
            let write = entries
                .write()
                .unwrap_or_else(|| panic!("the entry of the unit"));
            Ok(Outcome::Commit((value, write)))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Keeps a request in a unit of its own, journaled as asked, and gives it as it was kept, in the
/// write of that unit, checked after the last entry the journal held then.
async fn asked<H: RequestsHarness>(harness: &H, request: Request) -> Request {
    let change = request.asked();
    let mut kept = request;
    let unit = harness.unit().run(
        &Actor::Person,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            kept.asked_after = stores.last_recording_number().await?;
            entries.record(change);
            kept.asked_in = entries
                .write()
                .unwrap_or_else(|| panic!("the entry of the asking"));
            stores.add_request(&kept).await?;
            Ok(Outcome::Commit(kept))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

async fn waiting<H: RequestsHarness>(harness: &H) -> Vec<Request> {
    let read = harness.unit().waiting_requests().await;
    read.unwrap_or_else(|e| panic!("the requests waiting: {e}"))
}

async fn found<H: RequestsHarness>(harness: &H, request: &Request) -> Option<Request> {
    let read = harness.unit().find_request(request.id).await;
    read.unwrap_or_else(|e| panic!("the request: {e}"))
}

fn at(text: &str) -> DateTime<Utc> {
    time(text)
}

/// No request is read before one is kept.
pub async fn reads_no_request_before_one_is_kept<H: RequestsHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(waiting(&harness).await, Vec::<Request>::new());
    assert_eq!(found(&harness, &a_request().build()).await, None);
}

/// Each kind of asking is read back whole: the deletion of an object, the prices of a supplier
/// with an amount whose fraction has thirty-nine digits, a recipe written whole, a merge, a change of
/// dose with its weight and its values as typed; a request accepted keeps its
/// time and its write, a refused one its time, to the nanosecond.
pub async fn keeps_what_each_request_asks_and_reads_it_back_whole<H: RequestsHarness>() {
    let harness = harness::<H>().await;
    let offer = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b01);
    let prices = Asked::SupplierPrices {
        supplier_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0501),
        day: CalendarDay::parse("2026-12-01").unwrap_or_else(|r| panic!("{}", r.message)),
        prices: vec![
            AskedPrice {
                offer_id: offer,
                amount: Amount::of_cents(970),
            },
            AskedPrice {
                offer_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b02),
                amount: Amount::of_euros(Ratio::of(i128::MAX, i128::MAX - 2)),
            },
        ],
    };
    let recipe = Asked::WholeRecipe {
        recipe: json!({
            "name": "Tarte amandine exemple",
            "lines": [{ "articleId": offer.to_string(), "quantity": { "value": "0,5", "unit": "kilogram" } }],
            "steps": [{ "name": "Cuire", "minutes": 25 }],
        }),
    };
    let merge = Asked::Merge {
        merged_article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c01),
        kept_article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c02),
        preferred_offer_id: Some(offer),
    };
    let dose = Asked::Dose {
        article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c03),
        dose: json!({
            "unit": "piece",
            "pieceWeight": { "value": "60", "unit": "gram" },
            "values": [{ "kind": "offer", "id": offer.to_string(), "value": "50" }],
        }),
    };
    let offer_object = JournalObject {
        kind: "offer".to_string(),
        id: offer.to_string(),
    };
    let requests = [
        a_request().build(),
        a_request()
            .with_id(a_request_id(2))
            .asking(prices, vec![], vec![offer.to_string()])
            .in_state(RequestState::Accepted {
                at: at("2026-12-04T15:52:07.123456789Z"),
                write: a_write_id(7),
            })
            .build(),
        a_request()
            .with_id(a_request_id(3))
            .asked_by("Autre assistant exemple")
            .asking(recipe, vec![], vec![])
            .in_state(RequestState::Refused {
                at: at("2026-12-04T15:44:00.000000001Z"),
            })
            .build(),
        a_request()
            .with_id(a_request_id(4))
            .asking(
                merge,
                vec![an_example_recipe(), offer_object],
                vec![offer.to_string(), "c-1".to_string()],
            )
            .referencing(vec!["a-1".to_string()])
            .build(),
        a_request()
            .with_id(a_request_id(5))
            .asking(dose, vec![], vec![offer.to_string()])
            .build(),
    ];

    let mut kept = Vec::new();
    for request in requests {
        kept.push(asked(&harness, request).await);
    }

    for request in &kept {
        assert_eq!(found(&harness, request).await.as_ref(), Some(request));
    }
}

/// The requests waiting are read the earliest asked first, by their time, then, for one time, the
/// one kept first first, whatever their identifiers; a request decided is left out (decided by
/// Claude on 2026-12-17, "Four questions of M3, answered by Claude").
pub async fn lists_the_waiting_requests_the_earliest_asked_first<H: RequestsHarness>() {
    let harness = harness::<H>().await;
    let request = |number: u16, asked_at: &str| {
        a_request()
            .with_id(a_request_id(number))
            .asked_at(at(asked_at))
            .build()
    };
    let decided = a_request()
        .with_id(a_request_id(9))
        .asked_at(at("2026-12-04T16:00:00Z"))
        .in_state(RequestState::Refused {
            at: at("2026-12-04T16:01:00Z"),
        })
        .build();
    let mut kept = Vec::new();
    for request in [
        request(3, "2026-12-04T15:00:00Z"),
        request(5, "2026-12-04T14:00:00Z"),
        request(1, "2026-12-04T15:30:00Z"),
        decided,
        request(4, "2026-12-04T15:30:00Z"),
    ] {
        kept.push(asked(&harness, request).await);
    }

    let read: Vec<_> = waiting(&harness).await.into_iter().map(|r| r.id).collect();

    let ids = |numbers: &[u16]| numbers.iter().map(|&n| a_request_id(n)).collect::<Vec<_>>();
    assert_eq!(read, ids(&[5, 3, 1, 4]));
}

/// The requests of the states asked are listed the waiting ones first, the earliest asked first,
/// for one time the one kept first first, then the decided ones, the latest decided first whenever
/// they were asked, for one time the one kept last first, those of other states left out; no state
/// asked lists none.
pub async fn lists_the_waiting_requests_first_then_the_latest_decided<H: RequestsHarness>() {
    let harness = harness::<H>().await;
    let request = |number: u16, asked_at: &str, state: RequestState| {
        a_request()
            .with_id(a_request_id(number))
            .asked_at(at(asked_at))
            .in_state(state)
            .build()
    };
    let refused = RequestState::Refused {
        at: at("2026-12-04T16:01:00Z"),
    };
    let refused_last = RequestState::Refused {
        at: at("2026-12-04T16:03:00Z"),
    };
    let accepted = RequestState::Accepted {
        at: at("2026-12-04T16:02:00Z"),
        write: a_write_id(2),
    };
    for request in [
        request(1, "2026-12-04T15:00:00Z", refused.clone()),
        request(2, "2026-12-04T15:30:00Z", RequestState::Waiting),
        request(3, "2026-12-04T15:40:00Z", accepted),
        request(4, "2026-12-04T14:00:00Z", refused_last),
        request(5, "2026-12-04T15:40:00Z", RequestState::Waiting),
        // Asked at the same time as 5, kept after it.
        request(6, "2026-12-04T15:40:00Z", RequestState::Waiting),
        // Refused at the same time as 1, kept after it.
        request(7, "2026-12-04T13:00:00Z", refused.clone()),
    ] {
        asked(&harness, request).await;
    }
    let listed = async |states: &[RequestStateKind]| -> Vec<Request> {
        let read = harness.unit().requests_in(states).await;
        read.unwrap_or_else(|e| panic!("the requests: {e}"))
    };
    let ids = |requests: Vec<Request>| requests.into_iter().map(|r| r.id).collect::<Vec<_>>();
    let numbers = |numbers: &[u16]| numbers.iter().map(|&n| a_request_id(n)).collect::<Vec<_>>();

    let decided = listed(&[RequestStateKind::Accepted, RequestStateKind::Refused]).await;
    let every = listed(&[
        RequestStateKind::Waiting,
        RequestStateKind::Accepted,
        RequestStateKind::Refused,
    ])
    .await;
    let refused = listed(&[RequestStateKind::Refused]).await;

    assert_eq!(ids(decided), numbers(&[4, 3, 7, 1]));
    assert_eq!(ids(every), numbers(&[2, 5, 6, 4, 3, 7, 1]));
    assert_eq!(ids(refused), numbers(&[4, 7, 1]));
    assert_eq!(listed(&[]).await, Vec::<Request>::new());
}

/// A waiting request is decided once: a second decision, accepted or refused, is answered as no
/// longer waiting and leaves the first; an identifier no request has is said.
pub async fn decides_a_waiting_request_once_and_says_when_none_has_its_identifier<
    H: RequestsHarness,
>() {
    let harness = harness::<H>().await;
    let request = asked(&harness, a_request().build()).await;
    let accepted = RequestState::Accepted {
        at: at("2026-12-04T15:52:00Z"),
        write: a_write_id(2),
    };
    let refused = RequestState::Refused {
        at: at("2026-12-04T15:53:00Z"),
    };
    let decide = |state: RequestState, id| {
        let change = a_change_of(&an_example_recipe(), "example", "décidé");
        in_a_unit(&harness, change, async move |stores: &mut H::Stores| {
            stores.decide_request(id, &state).await
        })
    };

    let first = decide(accepted.clone(), request.id).await.0;
    let second = decide(refused.clone(), request.id).await.0;
    let third = decide(accepted.clone(), request.id).await.0;
    let unknown = decide(refused, a_request_id(8)).await.0;

    assert_eq!(first, RequestDecision::Decided);
    assert_eq!(second, RequestDecision::NoLongerWaiting);
    assert_eq!(third, RequestDecision::NoLongerWaiting);
    assert_eq!(unknown, RequestDecision::UnknownRequest);
    let read = found(&harness, &request).await.map(|r| r.state);
    assert_eq!(read, Some(accepted));
    assert_eq!(waiting(&harness).await, Vec::<Request>::new());
}

/// A unit that fails after keeping a request and recording its entry keeps neither.
pub async fn keeps_neither_a_request_nor_an_entry_when_the_work_fails_after_both<
    H: RequestsHarness,
>() {
    let harness = harness::<H>().await;
    let request = a_request().build();
    let failure = harness.a_failure();

    let ended = harness
        .unit()
        .run(
            &Actor::Person,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_request(&request).await?;
                entries.record(request.asked());
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    assert!(matches!(ended, Err(WriteFailure::Failed(_))));
    assert_eq!(found(&harness, &request).await, None);
    assert_eq!(harness.recorded().await, Vec::new());
}

/// The entries read after the asking of a request tell the latest change of one of its objects
/// since: one about an object of the request, or naming one by a field of `owned`, recorded after
/// the asking; not one recorded before it, nor one about another object.
pub async fn reads_the_entries_recorded_after_the_asking_about_its_objects<H: RequestsHarness>() {
    let harness = harness::<H>().await;
    let recipe = an_example_recipe();
    let other = JournalObject {
        kind: "recipe".to_string(),
        id: "00000000-0000-4000-8000-000000000a02".to_string(),
    };
    let component = |id: &str, recipe: &JournalObject| ObjectChange {
        object_kind: "component".to_string(),
        object_id: id.to_string(),
        action: ChangeAction::Created,
        fields: vec![FieldChange::created("recipeId", json!(recipe.id))],
    };
    let owned = [OwnedBy {
        object_kind: "component",
        field: "recipeId",
        or_changing: None,
    }];
    let read_after = async |request: &Request| {
        let change = a_change_of(&other, "example", "lu");
        let read = in_a_unit(&harness, change, async |stores: &mut H::Stores| {
            stores
                .entries_after(request.asked_after, request, &owned)
                .await
        });
        let (later, _) = read.await;
        request.changed_since(&later, &owned)
    };
    let nothing = async |_: &mut H::Stores| Ok::<(), H::Error>(());

    in_a_unit(&harness, a_change_of(&recipe, "name", "avant"), nothing).await;
    let request = asked(&harness, a_request().build()).await;
    let before = read_after(&request).await;
    in_a_unit(&harness, a_change_of(&other, "name", "autre"), nothing).await;
    in_a_unit(&harness, component("c-1", &other), nothing).await;
    let about_others = read_after(&request).await;
    let (_, renamed) = in_a_unit(&harness, a_change_of(&recipe, "name", "après"), nothing).await;
    let changed = read_after(&request).await;
    let (_, added) = in_a_unit(&harness, component("c-2", &recipe), nothing).await;
    in_a_unit(&harness, a_change_of(&other, "name", "encore"), nothing).await;
    let owned_since = read_after(&request).await;

    let later = |write, kind: &str, id: &str| LaterChange {
        write,
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        happened_at: time(NOW),
    };
    assert_eq!(before, None);
    assert_eq!(about_others, None);
    assert_eq!(changed, Some(later(renamed, "recipe", &recipe.id)));
    assert_eq!(owned_since, Some(later(added, "component", "c-2")));
}

/// The entries read after the asking hold the undo of a change since, so that a change undone no
/// longer makes the request stale, and the undo of that undo does again; an object the request
/// names by its identifier alone, whatever its kind, is one of its objects, and an object that
/// names it as its owner (a price of a named offer, by `offerId`) is about it too, until undone.
pub async fn reads_the_undo_of_a_change_since_and_the_objects_named_by_their_identifier<
    H: RequestsHarness,
>() {
    let harness = harness::<H>().await;
    let offer = JournalObject {
        kind: "offer".to_string(),
        id: "00000000-0000-4000-8000-000000000b01".to_string(),
    };
    let named = a_request()
        .asking(
            Asked::Deletion {
                object: an_example_recipe(),
            },
            vec![],
            vec![offer.id.clone()],
        )
        .build();
    let request = asked(&harness, named).await;
    let undoing = async |change: ObjectChange, undone: WriteId| {
        let unit = harness.unit().run(
            &Actor::Person,
            async |_: &mut H::Stores, entries: &mut Entries| {
                entries.undoing(undone);
                entries.record(change);
                Ok(Outcome::Commit(entries.write()))
            },
        );
        let write = unit.await.unwrap_or_else(|e| panic!("the undo: {e}"));
        write.unwrap_or_else(|| panic!("the entry of the undo"))
    };
    let owned = [OwnedBy {
        object_kind: "purchase-price",
        field: "offerId",
        or_changing: None,
    }];
    let read_after = async || {
        let read = in_a_unit(
            &harness,
            a_change_of(&an_example_recipe(), "example", "lu"),
            async |stores: &mut H::Stores| {
                stores
                    .entries_after(request.asked_after, &request, &owned)
                    .await
            },
        );
        let (later, _) = read.await;
        request.changed_since(&later, &owned)
    };
    let nothing = async |_: &mut H::Stores| Ok::<(), H::Error>(());
    let price = |action: ChangeAction| {
        let offer_id = json!(offer.id);
        let field = match action {
            ChangeAction::Created => FieldChange::created("offerId", offer_id),
            _ => FieldChange::deleted("offerId", offer_id),
        };
        ObjectChange {
            object_kind: "purchase-price".to_string(),
            object_id: "00000000-0000-4000-8000-000000000d01".to_string(),
            action,
            fields: vec![field],
        }
    };

    let (_, priced) = in_a_unit(&harness, price(ChangeAction::Created), nothing).await;
    let after_the_price = read_after().await.map(|later| later.write);
    undoing(price(ChangeAction::Deleted), priced).await;
    let after_the_price_undone = read_after().await;

    let (_, changed) = in_a_unit(&harness, a_change_of(&offer, "name", "après"), nothing).await;
    let after_the_change = read_after().await.map(|later| later.write);
    let undo = undoing(a_change_of(&offer, "name", "avant"), changed).await;
    let after_the_undo = read_after().await;
    let undo_of_the_undo = undoing(a_change_of(&offer, "name", "après"), undo).await;
    let after_the_undo_of_the_undo = read_after().await.map(|later| later.write);

    assert_eq!(after_the_price, Some(priced));
    assert_eq!(after_the_price_undone, None);
    assert_eq!(after_the_change, Some(changed));
    assert_eq!(after_the_undo, None);
    assert_eq!(after_the_undo_of_the_undo, Some(undo_of_the_undo));
}

/// The entries read after the asking hold the write an undo since undoes, even when that write is
/// about other objects than the request's: an undo of it about an object of the request leaves
/// nothing in effect about the request, and the undo of that undo is a change since, the write it
/// puts back being about other objects.
pub async fn reads_the_write_an_undo_since_undoes_even_when_it_is_about_other_objects<
    H: RequestsHarness,
>() {
    let harness = harness::<H>().await;
    let recipe = an_example_recipe();
    let other = JournalObject {
        kind: "recipe".to_string(),
        id: "00000000-0000-4000-8000-000000000a02".to_string(),
    };
    let request = asked(&harness, a_request().build()).await;
    let undoing = async |change: ObjectChange, undone: WriteId| {
        let unit = harness.unit().run(
            &Actor::Person,
            async |_: &mut H::Stores, entries: &mut Entries| {
                entries.undoing(undone);
                entries.record(change);
                Ok(Outcome::Commit(entries.write()))
            },
        );
        let write = unit.await.unwrap_or_else(|e| panic!("the undo: {e}"));
        write.unwrap_or_else(|| panic!("the entry of the undo"))
    };
    let read_after = async || {
        let read = in_a_unit(
            &harness,
            a_change_of(&other, "example", "lu"),
            async |stores: &mut H::Stores| {
                stores
                    .entries_after(request.asked_after, &request, &[])
                    .await
            },
        );
        let (later, _) = read.await;
        request.changed_since(&later, &[])
    };
    let nothing = async |_: &mut H::Stores| Ok::<(), H::Error>(());

    let (_, renamed) = in_a_unit(&harness, a_change_of(&other, "name", "après"), nothing).await;
    let undo = undoing(a_change_of(&recipe, "name", "avant"), renamed).await;
    let after_the_undo = read_after().await;
    let undo_of_the_undo = undoing(a_change_of(&recipe, "name", "après"), undo).await;
    let after_the_undo_of_the_undo = read_after().await.map(|later| later.write);

    assert_eq!(after_the_undo, None);
    assert_eq!(after_the_undo_of_the_undo, Some(undo_of_the_undo));
}

/// The tests of the cases of the suite, for a harness, in one of two forms: `async` tests under
/// an attribute that runs them (`#[tokio::test] async`), or tests that run each case with a
/// function (`#[test] with at_once`).
#[macro_export]
macro_rules! requests_contract {
    ($($form:tt)*) => {
        $crate::__requests_contract_tests!([$($form)*];
            reads_no_request_before_one_is_kept,
            keeps_what_each_request_asks_and_reads_it_back_whole,
            lists_the_waiting_requests_the_earliest_asked_first,
            lists_the_waiting_requests_first_then_the_latest_decided,
            decides_a_waiting_request_once_and_says_when_none_has_its_identifier,
            keeps_neither_a_request_nor_an_entry_when_the_work_fails_after_both,
            reads_the_entries_recorded_after_the_asking_about_its_objects,
            reads_the_undo_of_a_change_since_and_the_objects_named_by_their_identifier,
            reads_the_write_an_undo_since_undoes_even_when_it_is_about_other_objects,
        );
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __requests_contract_tests {
    ([$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::contract::$case::<$harness>().await;
            }
        )*
    };
    ([$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::contract::$case::<$harness>());
            }
        )*
    };
}
