//! The requests to validate (CPT-16.2): asked by an assistant, checked against the rules of their
//! operation at once, accepted by a person in one write with their operation, or refused, which
//! writes nothing but their state. In memory, with a fake operation, the deletion of a recipe,
//! whose refusals the test sets. Examples of a fictional tea room.

use std::sync::{Arc, Mutex};

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, LaterChange, ObjectChange, Outcome,
    OwnedBy, RecordedEntry, WriteId, WriteUnit,
};
use comptoir_kernel::Refusal;
use comptoir_requests::testing::InMemoryRequests;
use comptoir_requests::{
    AcceptRequestPorts, AskRequestPorts, AskRequestRequest, Asked, DecideRequestRequest,
    JournalObject, REQUEST_OBJECT_KIND, Request, RequestId, RequestOutcome, RequestReading,
    RequestState, RequestedOperations, accept_request, ask_request, list_waiting_requests,
    refuse_request,
};
use serde_json::json;

const ASKED_AT: &str = "2026-12-04T15:40:00Z";
const DECIDED_AT: &str = "2026-12-04T15:52:00Z";
const TART: &str = "00000000-0000-4000-8000-000000000a01";
const SWEET_PASTRY: &str = "00000000-0000-4000-8000-000000000a02";
const RECIPE: &str = "recipe";
const COMPONENT: &str = "component";

/// An example recipe of the fake operation: its name, and the recipe that holds it, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ExampleRecipe {
    id: &'static str,
    name: &'static str,
    held_by: Option<&'static str>,
}

/// The recipes the fake operation deletes, kept beside the requests.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Recipes(Vec<ExampleRecipe>);

type Stores = InMemoryRequests<Recipes>;
type Unit = InMemoryWriteUnit<Stores>;

/// Why the fake deletion refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DeletionOutcome {
    /// `recipe_in_use`: another recipe holds it, named.
    RecipeInUse(String),
    /// A refusal the test sets, whatever the recipe.
    SetByTheTest,
}

/// The fake operation of a request: the deletion of a recipe, refused when another holds it, or
/// with the refusal the test sets.
#[derive(Default)]
struct FakeOperations {
    refusal: Mutex<Option<DeletionOutcome>>,
}

impl FakeOperations {
    fn refusing(&self, outcome: DeletionOutcome) {
        *self.refusal.lock().unwrap_or_else(|e| e.into_inner()) = Some(outcome);
    }
}

fn deleted(recipe: &ExampleRecipe) -> ObjectChange {
    ObjectChange {
        object_kind: RECIPE.to_string(),
        object_id: recipe.id.to_string(),
        action: ChangeAction::Deleted,
        fields: vec![FieldChange::deleted("name", json!(recipe.name))],
    }
}

impl RequestedOperations<Stores> for FakeOperations {
    type Error = InMemoryFailure;
    type Outcome = DeletionOutcome;

    async fn run(
        &self,
        stores: &mut Stores,
        entries: &mut Entries,
        _actor: &Actor,
        asked: &Asked,
    ) -> Result<Result<(), Refusal<DeletionOutcome>>, InMemoryFailure> {
        let refusal = |outcome, message: &str| {
            Ok(Err(Refusal {
                outcome,
                message: message.to_string(),
            }))
        };
        if let Some(outcome) = self
            .refusal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
        {
            return refusal(outcome, "refused by the test");
        }
        let Asked::Deletion { object } = asked else {
            return Err(InMemoryFailure("the fake deletes recipes only".to_string()));
        };
        let recipes = &mut stores.beside.0;
        let Some(at) = recipes.iter().position(|recipe| recipe.id == object.id) else {
            return Err(InMemoryFailure("no such recipe".to_string()));
        };
        if let Some(holder) = recipes[at].held_by {
            let name = recipes
                .iter()
                .find(|r| r.id == holder)
                .map_or("", |r| r.name);
            return refusal(
                DeletionOutcome::RecipeInUse(name.to_string()),
                "another recipe holds it",
            );
        }
        let recipe = recipes.remove(at);
        entries.record(deleted(&recipe));
        Ok(Ok(()))
    }
}

fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn tart() -> ExampleRecipe {
    ExampleRecipe {
        id: TART,
        name: "Tarte exemple",
        held_by: None,
    }
}

fn sweet_pastry_held_by_the_tart() -> ExampleRecipe {
    ExampleRecipe {
        id: SWEET_PASTRY,
        name: "Pâte sucrée exemple",
        held_by: Some(TART),
    }
}

/// A component names its recipe by `recipeId`: one added since is about the recipe.
const OWNED: [OwnedBy; 1] = [OwnedBy {
    object_kind: COMPONENT,
    field: "recipeId",
    or_changing: None,
}];

/// The station of a case: its unit over the tart and the pastry the tart holds, its clock, set at
/// the time of the asking, and its operations.
struct Station {
    unit: Unit,
    clock: Arc<FixedClock>,
    operations: FakeOperations,
    ids: IdsInOrder,
}

impl Station {
    fn new() -> Self {
        let clock = Arc::new(FixedClock::at(time(ASKED_AT)));
        let recorder = ChangeRecorder::new(
            clock.clone(),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let recipes = Recipes(vec![tart(), sweet_pastry_held_by_the_tart()]);
        Self {
            unit: InMemoryRequests::unit(recipes, recorder),
            clock,
            operations: FakeOperations::default(),
            ids: IdsInOrder::default(),
        }
    }

    fn ask(&self, recipe: &str) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        let ports = AskRequestPorts {
            writes: &self.unit,
            ids: &self.ids,
            operations: &self.operations,
        };
        let request = AskRequestRequest {
            asks: deletion_of(recipe),
            actor: assistant(),
        };
        at_once(ask_request(ports, request)).unwrap_or_else(|e| panic!("the asking: {e}"))
    }

    fn accept_as(
        &self,
        id: RequestId,
        actor: Actor,
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.clock.set(time(DECIDED_AT));
        let ports = AcceptRequestPorts {
            writes: &self.unit,
            operations: &self.operations,
            owned: &OWNED,
        };
        let request = DecideRequestRequest { request: id, actor };
        at_once(accept_request(ports, request)).unwrap_or_else(|e| panic!("the acceptance: {e}"))
    }

    fn accept(&self, id: RequestId) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.accept_as(id, Actor::Person)
    }

    fn refuse_as(
        &self,
        id: RequestId,
        actor: Actor,
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.clock.set(time(DECIDED_AT));
        let request = DecideRequestRequest { request: id, actor };
        at_once(refuse_request(&self.unit, request)).unwrap_or_else(|e| panic!("the refusal: {e}"))
    }

    fn refuse(&self, id: RequestId) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.refuse_as(id, Actor::Person)
    }

    /// A write of the person, recording `change`, with `write` done to the recipes.
    fn later_write(&self, change: ObjectChange, write: impl FnOnce(&mut Recipes)) -> WriteId {
        let work = async |stores: &mut Stores, entries: &mut Entries| {
            write(&mut stores.beside);
            entries.record(change);
            Ok(Outcome::Commit(entries.write()))
        };
        let written = at_once(self.unit.run(&Actor::Person, work));
        let write = written.unwrap_or_else(|e| panic!("the later write: {e}"));
        write.unwrap_or_else(|| panic!("the write of the later change"))
    }

    fn recipes(&self) -> Vec<&'static str> {
        self.unit.stores().beside.0.iter().map(|r| r.id).collect()
    }

    fn waiting(&self) -> Vec<Request> {
        at_once(list_waiting_requests(&self.unit)).unwrap_or_else(|e| panic!("the requests: {e}"))
    }

    fn request(&self, id: RequestId) -> Option<Request> {
        at_once(self.unit.find_request(id)).unwrap_or_else(|e| panic!("the request: {e}"))
    }

    fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

fn deletion_of(recipe: &str) -> Asked {
    Asked::Deletion {
        object: JournalObject {
            kind: RECIPE.to_string(),
            id: recipe.to_string(),
        },
    }
}

fn asked(station: &Station, recipe: &str) -> Request {
    station
        .ask(recipe)
        .unwrap_or_else(|r| panic!("the asking was refused: {}", r.message))
}

fn outcome_of<T: std::fmt::Debug>(
    refused: Result<T, Refusal<RequestOutcome<DeletionOutcome>>>,
) -> RequestOutcome<DeletionOutcome> {
    refused.expect_err("refused").outcome
}

fn renamed(recipe: &str) -> ObjectChange {
    ObjectChange {
        object_kind: RECIPE.to_string(),
        object_id: recipe.to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "name",
            json!("Tarte exemple"),
            json!("Tarte fine exemple"),
        )],
    }
}

#[test]
fn ac1_a_deletion_asked_by_an_assistant_waits_journaled_as_asked_by_it_the_recipe_untouched() {
    let station = Station::new();

    let request = asked(&station, TART);

    assert_eq!(station.waiting(), vec![request.clone()]);
    assert_eq!(request.state, RequestState::Waiting);
    assert_eq!(request.asked_by, "Assistant exemple");
    assert_eq!(request.asked_at, time(ASKED_AT));
    assert_eq!(request.station, example_station());
    assert_eq!(request.asks, deletion_of(TART));
    let tart = JournalObject {
        kind: RECIPE.to_string(),
        id: TART.to_string(),
    };
    assert_eq!(request.objects, vec![tart]);
    assert_eq!(station.recipes(), vec![TART, SWEET_PASTRY]);
    let recorded = station.recorded();
    assert_eq!(recorded.len(), 1, "the asking alone: {recorded:?}");
    let entry = &recorded[0].entry;
    assert_eq!(entry.actor(), &assistant());
    assert_eq!(entry.object_kind(), REQUEST_OBJECT_KIND);
    assert_eq!(entry.object_id(), request.id.to_string());
    assert_eq!(entry.action(), ChangeAction::Created);
    assert_eq!(entry.write(), Some(request.asked_in));
    let fields: Vec<_> = entry
        .fields()
        .iter()
        .map(|f| (f.name(), f.after()))
        .collect();
    assert_eq!(
        fields,
        vec![
            ("state", Some(&json!("waiting"))),
            ("asks", Some(&json!("deletion"))),
            ("objectKind", Some(&json!(RECIPE))),
            ("objectId", Some(&json!(TART))),
        ]
    );
}

#[test]
fn ac2_a_deletion_asked_of_a_recipe_another_holds_is_refused_at_once_and_nothing_is_kept() {
    let station = Station::new();

    let refused = station.ask(SWEET_PASTRY);

    assert_eq!(
        outcome_of(refused),
        RequestOutcome::Operation(DeletionOutcome::RecipeInUse("Tarte exemple".to_string()))
    );
    assert_eq!(station.waiting(), vec![]);
    assert_eq!(station.unit.stores().requests(), &[]);
    assert_eq!(station.recorded(), vec![]);
    assert_eq!(station.recipes(), vec![TART, SWEET_PASTRY]);
}

#[test]
fn only_an_assistant_asks_a_request() {
    let station = Station::new();
    let ports = AskRequestPorts {
        writes: &station.unit,
        ids: &station.ids,
        operations: &station.operations,
    };
    let request = AskRequestRequest {
        asks: deletion_of(TART),
        actor: Actor::Person,
    };

    let refused = at_once(ask_request(ports, request)).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(outcome_of(refused), RequestOutcome::NotAnAssistant);
    assert_eq!(station.recorded(), vec![]);
    assert_eq!(station.recipes(), vec![TART, SWEET_PASTRY]);
}

#[test]
fn ac3_an_accepted_deletion_deletes_and_accepts_in_one_write_of_the_person() {
    let station = Station::new();
    let request = asked(&station, TART);

    let accepted = station
        .accept(request.id)
        .unwrap_or_else(|r| panic!("refused: {}", r.message));

    assert_eq!(station.recipes(), vec![SWEET_PASTRY]);
    let recorded = station.recorded();
    let of_the_acceptance: Vec<_> = recorded[1..].iter().map(|r| &r.entry).collect();
    let deletion = of_the_acceptance[0];
    let write = WriteId::new(deletion.id());
    assert_eq!(
        accepted.state,
        RequestState::Accepted {
            at: time(DECIDED_AT),
            write,
        }
    );
    assert_eq!(station.request(request.id), Some(accepted));
    assert_eq!(station.waiting(), vec![]);
    let told: Vec<_> = of_the_acceptance
        .iter()
        .map(|e| (e.object_kind(), e.action()))
        .collect();
    assert_eq!(
        told,
        [
            (RECIPE, ChangeAction::Deleted),
            (REQUEST_OBJECT_KIND, ChangeAction::Changed)
        ]
    );
    for entry in &of_the_acceptance {
        assert_eq!(entry.actor(), &Actor::Person);
        assert_eq!(entry.write(), Some(write));
        assert_eq!(entry.happened_at(), time(DECIDED_AT));
    }
    let fields: Vec<_> = of_the_acceptance[1]
        .fields()
        .iter()
        .map(|f| (f.name(), f.before().cloned(), f.after().cloned()))
        .collect();
    let same = |value: &str| (Some(json!(value)), Some(json!(value)));
    let (by_before, by_after) = same("Assistant exemple");
    let (at_before, at_after) = same("2026-12-04T15:40:00.000000000Z");
    assert_eq!(
        fields,
        vec![
            ("state", Some(json!("waiting")), Some(json!("accepted"))),
            ("askedBy", by_before, by_after),
            ("askedAt", at_before, at_after),
        ]
    );
}

#[test]
fn ac4_a_refused_request_writes_nothing_but_its_state_journaled_with_who_asked_and_when() {
    let station = Station::new();
    let request = asked(&station, TART);
    let stores_before = station.unit.stores().beside;

    let refused = station
        .refuse(request.id)
        .unwrap_or_else(|r| panic!("refused: {}", r.message));

    let expected = RequestState::Refused {
        at: time(DECIDED_AT),
    };
    assert_eq!(refused.state, expected);
    assert_eq!(station.request(request.id).map(|r| r.state), Some(expected));
    assert_eq!(station.unit.stores().beside, stores_before);
    assert_eq!(station.waiting(), vec![]);
    let recorded = station.recorded();
    assert_eq!(
        recorded.len(),
        2,
        "the asking and the refusal: {recorded:?}"
    );
    let entry = &recorded[1].entry;
    assert_eq!(entry.actor(), &Actor::Person);
    assert_eq!(entry.object_kind(), REQUEST_OBJECT_KIND);
    assert_eq!(entry.object_id(), request.id.to_string());
    let fields: Vec<_> = entry
        .fields()
        .iter()
        .map(|f| (f.name(), f.after()))
        .collect();
    assert_eq!(
        fields,
        vec![
            ("state", Some(&json!("refused"))),
            ("askedBy", Some(&json!("Assistant exemple"))),
            ("askedAt", Some(&json!("2026-12-04T15:40:00.000000000Z"))),
        ]
    );
}

#[test]
fn ac5_a_request_whose_object_a_later_write_changed_is_refused_changed_since_and_still_waits() {
    let station = Station::new();
    let request = asked(&station, TART);
    let write = station.later_write(renamed(TART), |recipes| {
        recipes.0[0].name = "Tarte fine exemple";
    });
    let recorded_before = station.recorded();
    let stores_before = station.unit.stores();

    let refused = station.accept(request.id);

    assert_eq!(
        outcome_of(refused),
        RequestOutcome::ChangedSince(LaterChange {
            write,
            object_kind: RECIPE.to_string(),
            object_id: TART.to_string(),
            happened_at: time(ASKED_AT),
        })
    );
    assert_eq!(station.recorded(), recorded_before);
    assert_eq!(station.unit.stores(), stores_before);
    assert_eq!(station.waiting(), vec![request]);
}

#[test]
fn a_request_whose_object_was_deleted_since_or_given_a_component_is_refused_changed_since() {
    let gone = Station::new();
    let deleted_request = asked(&gone, TART);
    let deletion = gone.later_write(deleted(&tart()), |recipes| {
        recipes.0.retain(|r| r.id != TART);
    });
    let added = Station::new();
    let added_request = asked(&added, TART);
    let component = ObjectChange {
        object_kind: COMPONENT.to_string(),
        object_id: "00000000-0000-4000-8000-000000000c01".to_string(),
        action: ChangeAction::Created,
        fields: vec![FieldChange::created("recipeId", json!(TART))],
    };
    let addition = added.later_write(component, |_| {});

    let after_the_deletion = outcome_of(gone.accept(deleted_request.id));
    let after_the_addition = outcome_of(added.accept(added_request.id));

    let RequestOutcome::ChangedSince(change) = after_the_deletion else {
        panic!("changed since: {after_the_deletion:?}");
    };
    assert_eq!(change.write, deletion);
    let RequestOutcome::ChangedSince(change) = after_the_addition else {
        panic!("changed since: {after_the_addition:?}");
    };
    assert_eq!(
        (change.write, change.object_kind.as_str()),
        (addition, COMPONENT)
    );
    assert_eq!(gone.waiting(), vec![deleted_request]);
    assert_eq!(added.waiting(), vec![added_request]);
}

#[test]
fn a_change_of_another_object_since_leaves_the_request_to_accept() {
    let station = Station::new();
    let request = asked(&station, TART);
    station.later_write(renamed(SWEET_PASTRY), |_| {});

    let accepted = station.accept(request.id);

    assert!(accepted.is_ok(), "accepted: {accepted:?}");
    assert_eq!(station.recipes(), vec![SWEET_PASTRY]);
}

#[test]
fn an_operation_refused_at_the_acceptance_writes_nothing_and_the_request_still_waits() {
    let station = Station::new();
    let request = asked(&station, TART);
    let recorded_before = station.recorded();
    station.operations.refusing(DeletionOutcome::SetByTheTest);

    let refused = station.accept(request.id);

    assert_eq!(
        outcome_of(refused),
        RequestOutcome::Operation(DeletionOutcome::SetByTheTest)
    );
    assert_eq!(station.recorded(), recorded_before);
    assert_eq!(station.recipes(), vec![TART, SWEET_PASTRY]);
    assert_eq!(station.waiting(), vec![request]);
}

#[test]
fn a_request_is_decided_once_a_second_acceptance_or_refusal_writes_nothing() {
    let accepted_twice = Station::new();
    let first = asked(&accepted_twice, TART);
    let refused_then_accepted = Station::new();
    let second = asked(&refused_then_accepted, TART);

    let accepted = accepted_twice.accept(first.id);
    let recorded_once = accepted_twice.recorded();
    let again = accepted_twice.accept(first.id);
    let refused_after = accepted_twice.refuse(first.id);
    let refused = refused_then_accepted.refuse(second.id);
    let recorded_refused = refused_then_accepted.recorded();
    let accepted_after = refused_then_accepted.accept(second.id);

    assert!(accepted.is_ok() && refused.is_ok());
    assert_eq!(outcome_of(again), RequestOutcome::NoLongerWaiting);
    assert_eq!(outcome_of(refused_after), RequestOutcome::NoLongerWaiting);
    assert_eq!(outcome_of(accepted_after), RequestOutcome::NoLongerWaiting);
    assert_eq!(accepted_twice.recorded(), recorded_once);
    assert_eq!(refused_then_accepted.recorded(), recorded_refused);
    assert_eq!(refused_then_accepted.recipes(), vec![TART, SWEET_PASTRY]);
    let state = refused_then_accepted.request(second.id).map(|r| r.state);
    assert_eq!(
        state,
        Some(RequestState::Refused {
            at: time(DECIDED_AT)
        })
    );
}

#[test]
fn only_a_person_accepts_or_refuses_and_an_unknown_request_is_said() {
    let station = Station::new();
    let request = asked(&station, TART);
    let recorded_before = station.recorded();
    let unknown = RequestId::from(uuid_of(0xe09));

    let by_an_assistant = station.accept_as(request.id, assistant());
    let refused_by_an_assistant = station.refuse_as(request.id, assistant());
    let accepted_unknown = station.accept(unknown);
    let refused_unknown = station.refuse(unknown);

    assert_eq!(outcome_of(by_an_assistant), RequestOutcome::NotAPerson);
    assert_eq!(
        outcome_of(refused_by_an_assistant),
        RequestOutcome::NotAPerson
    );
    assert_eq!(outcome_of(accepted_unknown), RequestOutcome::UnknownRequest);
    assert_eq!(outcome_of(refused_unknown), RequestOutcome::UnknownRequest);
    assert_eq!(station.recorded(), recorded_before);
    assert_eq!(station.waiting(), vec![request]);
}

fn uuid_of(last: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}
