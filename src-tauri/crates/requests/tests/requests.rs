//! The requests to validate (CPT-16.2): asked by an assistant, checked against the rules of their
//! operation at once, accepted by a person in one write with their operation, or refused, which
//! writes nothing but their state. In memory, with a fake operation, the deletion of a recipe,
//! whose refusals the test sets. Examples of a fictional tea room.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, LaterChange, ObjectChange, Outcome,
    OwnedBy, RecordedEntry, WriteId, WriteUnit,
};
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Refusal};
use comptoir_requests::testing::InMemoryRequests;
use comptoir_requests::{
    AcceptRequestPorts, AskRequestPorts, AskRequestRequest, Asked, AskedPrice,
    DecideRequestRequest, JournalObject, REQUEST_OBJECT_KIND, Request, RequestId, RequestOutcome,
    RequestReading, RequestState, RequestedOperations, accept_request, ask_request,
    list_waiting_requests, refuse_request, whether_it_accepts,
};
use serde_json::json;
use uuid::Uuid;

const ASKED_AT: &str = "2026-12-04T15:40:00Z";
const DECIDED_AT: &str = "2026-12-04T15:52:00Z";
const TART: &str = "00000000-0000-4000-8000-000000000a01";
const SWEET_PASTRY: &str = "00000000-0000-4000-8000-000000000a02";
const RECIPE: &str = "recipe";
const COMPONENT: &str = "component";
const OFFER: &str = "offer";
const PRICE: &str = "purchase-price";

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
    prices_made: AtomicU64,
}

impl FakeOperations {
    fn refusing(&self, outcome: DeletionOutcome) {
        *self.refusal.lock().unwrap_or_else(|e| e.into_inner()) = Some(outcome);
    }

    /// The creation of a recipe in the category, under an identifier made at each run, as a recipe
    /// written whole creates it.
    fn recipe_created_in(&self, category: Uuid) -> ObjectChange {
        let made = self.prices_made.fetch_add(1, Ordering::Relaxed) + 1;
        ObjectChange {
            object_kind: RECIPE.to_string(),
            object_id: uuid_of(0xe00 + u128::from(made)).to_string(),
            action: ChangeAction::Created,
            fields: vec![
                FieldChange::created("name", json!("Tarte amandine exemple")),
                FieldChange::created("categoryId", json!(category.to_string())),
            ],
        }
    }

    /// The creation of a price of the offer, under an identifier made at each run, as a price
    /// added by the operation of the prices of a supplier.
    fn price_added(&self, offer: Uuid) -> ObjectChange {
        let made = self.prices_made.fetch_add(1, Ordering::Relaxed) + 1;
        ObjectChange {
            object_kind: PRICE.to_string(),
            object_id: uuid_of(0xd00 + u128::from(made)).to_string(),
            action: ChangeAction::Created,
            fields: vec![
                FieldChange::created("offerId", json!(offer.to_string())),
                FieldChange::created("amount", json!("9.70")),
            ],
        }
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
        let object = match asked {
            Asked::Deletion { object } => object,
            Asked::SupplierPrices { prices, .. } => {
                for price in prices {
                    entries.record(self.price_added(price.offer_id));
                }
                return Ok(Ok(()));
            }
            Asked::WholeRecipe { .. } => {
                entries.record(self.recipe_created_in(category()));
                entries.record(component_switched_to(almond_powder()));
                return Ok(Ok(()));
            }
            _ => {
                return Err(InMemoryFailure(
                    "the fake asks no such operation".to_string(),
                ));
            }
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
        self.ask_for(deletion_of(recipe), &self.ids)
    }

    fn ask_for(
        &self,
        asks: Asked,
        ids: &dyn IdGenerator,
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        let ports = AskRequestPorts {
            writes: &self.unit,
            ids,
            operations: &self.operations,
        };
        let request = AskRequestRequest {
            asks,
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
        at_once(accept_request(ports, request))
            .unwrap_or_else(|e| panic!("the acceptance: {e}"))
            .map(|decided| decided.request)
    }

    /// Whether the person would accept it now, read in a unit that keeps nothing.
    fn whether_it_accepts(
        &self,
        id: RequestId,
    ) -> Result<(), Refusal<RequestOutcome<DeletionOutcome>>> {
        let ports = AcceptRequestPorts {
            writes: &self.unit,
            operations: &self.operations,
            owned: &OWNED,
        };
        let request = DecideRequestRequest {
            request: id,
            actor: Actor::Person,
        };
        at_once(whether_it_accepts(ports, request)).unwrap_or_else(|e| panic!("the reading: {e}"))
    }

    fn accept(&self, id: RequestId) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.accept_as(id, Actor::Person)
    }

    /// Accepts it with prices named by their offer (`offerId`) beside the components.
    fn accept_with_prices_owned(
        &self,
        id: RequestId,
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        let owned = [
            OWNED[0],
            OwnedBy {
                object_kind: PRICE,
                field: "offerId",
                or_changing: None,
            },
        ];
        self.accept_with(id, &owned)
    }

    /// Accepts it as the person, with the objects `owned` names by their owner.
    fn accept_with(
        &self,
        id: RequestId,
        owned: &[OwnedBy],
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.clock.set(time(DECIDED_AT));
        let ports = AcceptRequestPorts {
            writes: &self.unit,
            operations: &self.operations,
            owned,
        };
        let request = DecideRequestRequest {
            request: id,
            actor: Actor::Person,
        };
        at_once(accept_request(ports, request))
            .unwrap_or_else(|e| panic!("the acceptance: {e}"))
            .map(|decided| decided.request)
    }

    fn refuse_as(
        &self,
        id: RequestId,
        actor: Actor,
    ) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.clock.set(time(DECIDED_AT));
        let request = DecideRequestRequest { request: id, actor };
        at_once(refuse_request(&self.unit, request))
            .unwrap_or_else(|e| panic!("the refusal: {e}"))
            .map(|decided| decided.request)
    }

    fn refuse(&self, id: RequestId) -> Result<Request, Refusal<RequestOutcome<DeletionOutcome>>> {
        self.refuse_as(id, Actor::Person)
    }

    /// A write of the person, recording `change`, with `write` done to the recipes.
    fn later_write(&self, change: ObjectChange, write: impl FnOnce(&mut Recipes)) -> WriteId {
        self.write_undoing(None, change, write)
    }

    /// The undo of the write `undone`, recording `change`.
    fn undo(&self, undone: WriteId, change: ObjectChange) -> WriteId {
        self.write_undoing(Some(undone), change, |_| {})
    }

    fn write_undoing(
        &self,
        undone: Option<WriteId>,
        change: ObjectChange,
        write: impl FnOnce(&mut Recipes),
    ) -> WriteId {
        let work = async |stores: &mut Stores, entries: &mut Entries| {
            if let Some(undone) = undone {
                entries.undoing(undone);
            }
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

fn uuid_of(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// The example supplier, and two of its offers.
fn supplier() -> Uuid {
    uuid_of(0x501)
}

fn butter_offer() -> Uuid {
    uuid_of(0xb01)
}

fn flour_offer() -> Uuid {
    uuid_of(0xb02)
}

/// The prices of the butter of the example supplier from 1 December 2026.
fn butter_price() -> Asked {
    Asked::SupplierPrices {
        supplier_id: supplier(),
        day: CalendarDay::parse("2026-12-01").unwrap_or_else(|r| panic!("{}", r.message)),
        prices: vec![AskedPrice {
            offer_id: butter_offer(),
            amount: Amount::of_cents(970),
        }],
    }
}

fn offer_changed(offer: Uuid) -> ObjectChange {
    ObjectChange {
        object_kind: OFFER.to_string(),
        object_id: offer.to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("packQuantity", json!("1"), json!("2"))],
    }
}

fn prices_asked(station: &Station) -> Request {
    let asked = station.ask_for(butter_price(), &station.ids);
    asked.unwrap_or_else(|r| panic!("the asking was refused: {}", r.message))
}

#[test]
fn a_request_of_prices_is_about_their_supplier_and_offers_not_the_prices_its_check_created() {
    let station = Station::new();

    let request = prices_asked(&station);

    assert_eq!(request.objects, vec![]);
    assert_eq!(
        request.named,
        vec![supplier().to_string(), butter_offer().to_string()]
    );
}

#[test]
fn a_request_of_prices_whose_offer_changed_since_is_refused_and_one_of_another_offer_accepted() {
    let changed = Station::new();
    let stale = prices_asked(&changed);
    let write = changed.later_write(offer_changed(butter_offer()), |_| {});
    let other = Station::new();
    let fresh = prices_asked(&other);
    other.later_write(offer_changed(flour_offer()), |_| {});

    let refused = outcome_of(changed.accept(stale.id));
    let accepted = other.accept(fresh.id);

    let RequestOutcome::ChangedSince(change) = refused else {
        panic!("changed since: {refused:?}");
    };
    assert_eq!((change.write, change.object_kind.as_str()), (write, OFFER));
    assert!(accepted.is_ok(), "accepted: {accepted:?}");
    assert_eq!(changed.waiting(), vec![stale]);
}

#[test]
fn a_price_added_since_to_an_offer_of_the_request_makes_it_stale() {
    let station = Station::new();
    let request = prices_asked(&station);
    let price = station.operations.price_added(butter_offer());
    station.later_write(price, |_| {});

    let refused = outcome_of(station.accept_with_prices_owned(request.id));

    assert!(
        matches!(&refused, RequestOutcome::ChangedSince(change) if change.object_kind == PRICE),
        "changed since: {refused:?}"
    );
}

/// The identifiers of a test, which makes a write of the offer of the butter the first time it is
/// asked for one: between the unit that checks a request and the unit that keeps it.
struct WritingBetweenTheUnits<'a> {
    station: &'a Station,
    written: Mutex<Option<WriteId>>,
}

impl IdGenerator for WritingBetweenTheUnits<'_> {
    fn new_id(&self) -> Uuid {
        let mut written = self.written.lock().unwrap_or_else(|e| e.into_inner());
        if written.is_none() {
            let change = offer_changed(butter_offer());
            *written = Some(self.station.later_write(change, |_| {}));
        }
        self.station.ids.new_id()
    }
}

#[test]
fn a_write_between_the_check_and_the_keeping_of_a_request_is_a_change_since() {
    let station = Station::new();
    let between = WritingBetweenTheUnits {
        station: &station,
        written: Mutex::new(None),
    };
    let request = station
        .ask_for(butter_price(), &between)
        .unwrap_or_else(|r| panic!("the asking was refused: {}", r.message));
    let written = between
        .written
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();

    let refused = outcome_of(station.accept(request.id));

    let RequestOutcome::ChangedSince(change) = refused else {
        panic!("changed since: {refused:?}");
    };
    assert_eq!(Some(change.write), written);
}

#[test]
fn a_change_since_undone_leaves_the_request_to_accept() {
    let station = Station::new();
    let request = asked(&station, TART);
    let write = station.later_write(renamed(TART), |recipes| {
        recipes.0[0].name = "Tarte fine exemple";
    });
    let back = ObjectChange {
        fields: vec![FieldChange::changed(
            "name",
            json!("Tarte fine exemple"),
            json!("Tarte exemple"),
        )],
        ..renamed(TART)
    };
    station.undo(write, back);

    let accepted = station.accept(request.id);

    assert!(accepted.is_ok(), "accepted: {accepted:?}");
    assert_eq!(station.recipes(), vec![SWEET_PASTRY]);
}

/// The example category of the tarts, an existing article, the almond powder, and a component of
/// an existing recipe a recipe written whole switches to it.
fn category() -> Uuid {
    uuid_of(0xca1)
}

fn almond_powder() -> Uuid {
    uuid_of(0xa02)
}

fn switched_component() -> Uuid {
    uuid_of(0xc05)
}

fn component_switched_to(article: Uuid) -> ObjectChange {
    ObjectChange {
        object_kind: COMPONENT.to_string(),
        object_id: switched_component().to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "articleId",
            json!(uuid_of(0xa01).to_string()),
            json!(article.to_string()),
        )],
    }
}

fn changed(kind: &str, id: Uuid) -> ObjectChange {
    ObjectChange {
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("name", json!("avant"), json!("après"))],
    }
}

fn whole_recipe_asked(station: &Station) -> Request {
    let asks = Asked::WholeRecipe {
        recipe: json!({ "name": "Tarte amandine exemple", "categoryId": category().to_string() }),
    };
    let asked = station.ask_for(asks, &station.ids);
    asked.unwrap_or_else(|r| panic!("the asking was refused: {}", r.message))
}

/// A recipe names its category by `categoryId`, as if a category owned its recipes.
const IN_A_CATEGORY: OwnedBy = OwnedBy {
    object_kind: RECIPE,
    field: "categoryId",
    or_changing: None,
};

#[test]
fn a_recipe_written_whole_is_about_the_identifiers_its_check_named_not_what_shares_them() {
    let station = Station::new();
    let request = whole_recipe_asked(&station);
    let other = station.operations.recipe_created_in(category());
    station.later_write(other, |_| {});

    let accepted = station.accept_with(request.id, &[IN_A_CATEGORY]);

    assert_eq!(
        request.referenced,
        vec![category().to_string(), almond_powder().to_string()]
    );
    assert_eq!(
        request.objects,
        vec![JournalObject {
            kind: COMPONENT.to_string(),
            id: switched_component().to_string(),
        }]
    );
    assert!(accepted.is_ok(), "accepted: {accepted:?}");
}

#[test]
fn a_recipe_written_whole_whose_category_or_new_article_changed_since_is_stale() {
    for (kind, id) in [("category", category()), ("article", almond_powder())] {
        let station = Station::new();
        let request = whole_recipe_asked(&station);
        let write = station.later_write(changed(kind, id), |_| {});

        let refused = outcome_of(station.accept_with(request.id, &[IN_A_CATEGORY]));

        let RequestOutcome::ChangedSince(change) = refused else {
            panic!("changed since for the {kind}: {refused:?}");
        };
        assert_eq!((change.write, change.object_kind.as_str()), (write, kind));
    }
}

/// CPT-16.17: whether a request accepts is read by accepting it in a unit that keeps nothing: yes
/// while nothing changed, then refused as the acceptance would refuse it, a change since or its
/// operation; the recipes, the journal and the request are left as they were.
#[test]
fn whether_a_request_accepts_is_read_as_its_acceptance_and_keeps_nothing() {
    let station = Station::new();
    let request = asked(&station, TART);
    let refusing = Station::new();
    let refused_request = asked(&refusing, TART);
    refusing.operations.refusing(DeletionOutcome::SetByTheTest);
    let recorded_before = station.recorded();

    let accepts = station.whether_it_accepts(request.id);
    let refused = refusing.whether_it_accepts(refused_request.id);
    let write = station.later_write(renamed(TART), |_| {});
    let changed = station.whether_it_accepts(request.id);

    assert!(accepts.is_ok(), "accepts: {accepts:?}");
    assert_eq!(
        outcome_of(refused),
        RequestOutcome::Operation(DeletionOutcome::SetByTheTest)
    );
    let RequestOutcome::ChangedSince(change) = outcome_of(changed) else {
        panic!("changed since");
    };
    assert_eq!(change.write, write);
    assert_eq!(
        station.recorded()[..recorded_before.len()],
        recorded_before[..]
    );
    assert_eq!(station.recorded().len(), recorded_before.len() + 1);
    assert_eq!(station.recipes(), vec![TART, SWEET_PASTRY]);
    assert_eq!(station.waiting(), vec![request]);
}
