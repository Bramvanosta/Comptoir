//! The listing of the change journal and of its actors, on the journal of the write unit in memory
//! (CPT-09.4), one change per write since CPT-16.16. The cases of `list-changes.test.ts` and of the route tests of the journal (removed
//! in CPT-05.9) that are not about HTTP or accounts. Examples of a fictional pastry shop: the
//! person at the example station, an assistant on it, the system, the person at another station,
//! and the objects they write.

use std::cell::RefCell;
use std::sync::Arc;

use chrono::{DateTime, NaiveTime, Utc};
use comptoir_journal::testing::contract::example_station;
use comptoir_journal::testing::{
    ChangeEntryBuilder, FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, a_change_entry,
    at_once,
};
use comptoir_journal::{
    Actor, ActorKey, ActorKeyOutcome, ActorWithItsWrites, CHANGES_PER_PAGE, ChangeAction,
    ChangeEntry, ChangeJournalReading, ChangeRecorder, ChangesPage, EntriesAsked,
    EntryNamingValues, FieldChange, JournalWrite, KindNaming, ListChangesPorts, ListChangesRequest,
    NamingField, ObjectName, ObjectNaming, ObjectNamings, OwnedEntry, RecordedEntry, Reference,
    StationId, UndoOfAWrite, ValueAsked, WriteId, WritesAsked, list_actors, list_changes,
};
use comptoir_kernel::CalendarDay;
use comptoir_kernel::testing::FixedStationTime;
use serde_json::{Value, json};
use uuid::Uuid;

fn other_station() -> StationId {
    StationId::new(Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0002))
}

const ASSISTANT_NAME: &str = "Assistant exemple";
/// The name an assistant declared, holding the separator of a key.
const NAME_WITH_A_COLON: &str = "Assistant: bureau exemple";

fn assistant() -> Actor {
    Actor::Assistant {
        name: ASSISTANT_NAME.to_string(),
    }
}

fn system() -> Actor {
    Actor::System {
        name: "import".to_string(),
    }
}

/// Who acts, and on which station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// The person at the example station.
    Person,
    /// An assistant on the example station.
    Assistant,
    /// The system.
    System,
    /// The person at another station.
    OtherPerson,
    /// The same assistant on another station.
    OtherAssistant,
    /// An assistant on the example station whose name holds a colon.
    ColonAssistant,
}

impl Who {
    fn actor(self) -> Actor {
        match self {
            Self::Person | Self::OtherPerson => Actor::Person,
            Self::Assistant | Self::OtherAssistant => assistant(),
            Self::ColonAssistant => Actor::Assistant {
                name: NAME_WITH_A_COLON.to_string(),
            },
            Self::System => system(),
        }
    }

    fn station(self) -> StationId {
        match self {
            Self::OtherPerson | Self::OtherAssistant => other_station(),
            _ => example_station(),
        }
    }

    fn key(self) -> ActorKey {
        ActorKey::of(&self.actor(), self.station())
    }
}

// How the objects of the example are named, as the app crate composes it for the real ones.
const NAMINGS: ObjectNamings = ObjectNamings(&[
    KindNaming {
        kind: "article",
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: "supplier",
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: "offer",
        naming: ObjectNaming::TheObjectsItRefersTo(&[
            Reference {
                field: "articleId",
                kind: "article",
            },
            Reference {
                field: "supplierId",
                kind: "supplier",
            },
        ]),
    },
    KindNaming {
        kind: "purchase-price",
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "offerId",
            kind: "offer",
        }]),
    },
    KindNaming {
        kind: "recipe",
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: "recipe-component",
        naming: ObjectNaming::TheObjectsItRefersTo(&[
            Reference {
                field: "recipeId",
                kind: "recipe",
            },
            Reference {
                field: "articleId",
                kind: "article",
            },
            Reference {
                field: "nestedRecipeId",
                kind: "recipe",
            },
        ]),
    },
]);

fn time(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an example time")
        .to_utc()
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn id_of(prefix: u128, number: u128) -> String {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 + (prefix << 40) + number).to_string()
}

/// How many times the journal was read, by method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Reads {
    pages: usize,
    values: usize,
    actors: usize,
    names: usize,
}

/// A journal in memory, its reads counted, and the station's time, the example venue one hour
/// ahead of UTC on 2 December 2026 at 09:00.
struct Opened {
    unit: InMemoryWriteUnit<()>,
    reads: RefCell<Reads>,
    station_time: FixedStationTime,
    recorded: usize,
}

impl ChangeJournalReading for Opened {
    type Error = InMemoryFailure;

    async fn latest_entries(
        &self,
        asked: EntriesAsked<'_>,
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        self.reads.borrow_mut().pages += 1;
        self.unit.latest_entries(asked).await
    }

    async fn latest_writes(
        &self,
        asked: WritesAsked<'_>,
    ) -> Result<Vec<JournalWrite>, InMemoryFailure> {
        self.reads.borrow_mut().pages += 1;
        self.unit.latest_writes(asked).await
    }

    async fn entry_values_at(
        &self,
        asked: &[ValueAsked],
    ) -> Result<Vec<Option<Value>>, InMemoryFailure> {
        self.reads.borrow_mut().values += 1;
        self.unit.entry_values_at(asked).await
    }

    async fn naming_values(
        &self,
        fields: &[NamingField],
    ) -> Result<Vec<EntryNamingValues>, InMemoryFailure> {
        self.reads.borrow_mut().names += 1;
        self.unit.naming_values(fields).await
    }

    async fn undos_of(&self, writes: &[WriteId]) -> Result<Vec<UndoOfAWrite>, InMemoryFailure> {
        self.unit.undos_of(writes).await
    }

    async fn latest_entries_of_the_objects(
        &self,
        object_kind: &str,
        object_ids: &[String],
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        self.unit
            .latest_entries_of_the_objects(object_kind, object_ids)
            .await
    }

    async fn latest_entries_holding(
        &self,
        object_kind: &str,
        object_ids: &[String],
        fields: &[&str],
    ) -> Result<Vec<RecordedEntry>, InMemoryFailure> {
        self.unit
            .latest_entries_holding(object_kind, object_ids, fields)
            .await
    }

    async fn latest_entries_of_what_is_owned(
        &self,
        object_kind: &str,
        owner_field: &str,
        owners: &[String],
    ) -> Result<Vec<OwnedEntry>, InMemoryFailure> {
        self.unit
            .latest_entries_of_what_is_owned(object_kind, owner_field, owners)
            .await
    }

    async fn entry_actors(&self) -> Result<Vec<ActorWithItsWrites>, InMemoryFailure> {
        self.reads.borrow_mut().actors += 1;
        self.unit.entry_actors().await
    }
}

fn opened() -> Opened {
    let now = time("2026-12-02T08:00:00Z");
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(now)),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    Opened {
        unit: InMemoryWriteUnit::new((), recorder),
        reads: RefCell::new(Reads::default()),
        station_time: FixedStationTime::at(now, 1),
        recorded: 0,
    }
}

impl Opened {
    /// Records one entry under a new identifier, by whom it names, a write of its own.
    fn record(&mut self, who: Who, entry: ChangeEntryBuilder) -> ChangeEntry {
        self.record_write(who, vec![entry]).remove(0)
    }

    /// Records the entries of one write, each under a new identifier, by whom it names, the write
    /// named by the first.
    fn record_write(&mut self, who: Who, entries: Vec<ChangeEntryBuilder>) -> Vec<ChangeEntry> {
        self.record_write_led_by(who, entries, 0)
    }

    /// Records the entries of one write, as `record_write`, the write named by its lead, the entry
    /// at the place `lead`, as a use case names it (`Entries::record_lead`).
    fn record_write_led_by(
        &mut self,
        who: Who,
        entries: Vec<ChangeEntryBuilder>,
        lead: usize,
    ) -> Vec<ChangeEntry> {
        let write = WriteId::new(Uuid::from_u128(0xe000 + (self.recorded + lead) as u128 + 1));
        let entries: Vec<ChangeEntry> = entries
            .into_iter()
            .map(|entry| {
                self.recorded += 1;
                entry
                    .with_id(Uuid::from_u128(0xe000 + self.recorded as u128))
                    .by(&who.actor())
                    .on(who.station())
                    .in_write(write)
                    .build()
            })
            .collect();
        let _ = self.unit.clone().holding_entries(entries.clone());
        entries
    }

    /// Records the example change of a recipe.
    fn record_by(&mut self, who: Who) -> ChangeEntry {
        self.record(who, a_change_entry())
    }

    fn list(&self, request: ListChangesRequest) -> ChangesPage {
        self.list_with(NAMINGS, request)
    }

    fn list_with(&self, namings: ObjectNamings, request: ListChangesRequest) -> ChangesPage {
        let ports = ListChangesPorts {
            journal: self,
            namings,
            station_time: &self.station_time,
        };
        at_once(list_changes(ports, request)).unwrap_or_else(|e| panic!("{e}"))
    }

    fn reads(&self) -> Reads {
        *self.reads.borrow()
    }
}

fn first_page() -> ListChangesRequest {
    ListChangesRequest::default()
}

fn ids_of(page: &ChangesPage) -> Vec<Uuid> {
    page.changes
        .iter()
        .map(|change| change.entry.id())
        .collect()
}

fn names_of(page: &ChangesPage) -> Vec<Vec<ObjectName>> {
    page.changes
        .iter()
        .map(|change| change.object_names.clone())
        .collect()
}

fn object(kind: &str, id: &str) -> (String, String) {
    (kind.to_string(), id.to_string())
}

fn named(object: &(String, String), name: &str) -> ObjectName {
    ObjectName {
        kind: object.0.clone(),
        id: object.1.clone(),
        name: Some(name.to_string()),
    }
}

fn of(object: &(String, String)) -> ChangeEntryBuilder {
    a_change_entry().of_object(&object.0, &object.1)
}

fn created(name: &str, after: Value) -> FieldChange {
    FieldChange::created(name, after)
}

fn changed(name: &str, before: Value, after: Value) -> FieldChange {
    FieldChange::changed(name, before, after)
}

#[test]
fn ac1_lists_the_entries_of_the_person_an_assistant_and_the_system_latest_first_fifty_at_a_time_with_a_mark_and_a_page_asked_again_after_new_entries_holds_the_same_entries()
 {
    let mut journal = opened();
    let actors = [Who::Person, Who::Assistant, Who::System];
    let recorded: Vec<ChangeEntry> = (0..CHANGES_PER_PAGE + 3)
        .map(|number| journal.record_by(actors[number % actors.len()]))
        .collect();
    let latest_first: Vec<Uuid> = recorded.iter().rev().map(ChangeEntry::id).collect();

    let first = journal.list(first_page());

    assert_eq!(ids_of(&first), latest_first[..CHANGES_PER_PAGE]);
    let first_actors: Vec<ActorKey> = first.changes[..3]
        .iter()
        .map(|change| change.actor.clone())
        .collect();
    assert_eq!(
        first_actors,
        [Who::Assistant.key(), Who::Person.key(), Who::System.key()]
    );
    let next = first.next.expect("the first page gives a mark of the next");
    let second_before = journal.list(ListChangesRequest {
        actor: None,
        after: Some(next),
        search: None,
    });

    // Two entries recorded between the two pages come on no page after the first.
    journal.record_by(Who::System);
    journal.record_by(Who::System);
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: Some(next),
        search: None,
    });

    assert_eq!(ids_of(&second), latest_first[CHANGES_PER_PAGE..]);
    assert_eq!(second.next, None);
    assert_eq!(second, second_before);
}

/// CPT-23.10 AC2: a page asked after a mark tells the day at the station of the entry of the mark,
/// the last of the page before, in the same read of the page and without listing it; a first page
/// tells none, and neither does a page after a mark whose entry is not of the actor asked.
#[test]
fn tells_the_day_of_the_entry_a_page_follows_in_the_read_of_the_page() {
    let mut journal = opened();
    for _ in 0..2 {
        journal.record(
            Who::Person,
            a_change_entry().at(time("2026-11-30T10:00:00Z")),
        );
    }
    let by_the_assistant = journal.record(
        Who::Assistant,
        a_change_entry().at(time("2026-12-01T10:00:00Z")),
    );
    for _ in 0..CHANGES_PER_PAGE {
        journal.record(
            Who::Person,
            a_change_entry().at(time("2026-12-02T07:00:00Z")),
        );
    }

    let first = journal.list(first_page());
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: first.next,
        search: None,
    });
    let reads = journal.reads().pages;
    let of_the_person = journal.list(ListChangesRequest {
        actor: Some(Who::Person.key()),
        after: Some(3),
        search: None,
    });

    assert_eq!(first.day_followed, None);
    assert_eq!(
        (second.day_followed, ids_of(&second)[0], reads),
        (Some(day("2026-12-02")), by_the_assistant.id(), 2)
    );
    assert_eq!(
        (of_the_person.day_followed, of_the_person.changes.len()),
        (None, 2)
    );
}

#[test]
fn ac1_gives_no_mark_when_the_journal_holds_fifty_entries_exactly() {
    let mut journal = opened();
    for _ in 0..CHANGES_PER_PAGE {
        journal.record_by(Who::Person);
    }

    let page = journal.list(first_page());

    assert_eq!((page.changes.len(), page.next), (CHANGES_PER_PAGE, None));
}

#[test]
fn ac1_lists_each_change_with_its_actor_its_action_its_object_named_then_and_its_fields_as_journaled_and_the_next_page_after_the_mark()
 {
    let mut journal = opened();
    let butter = object("article", &id_of(0xb, 1));
    let butter_creation = journal.record(
        Who::Person,
        of(&butter).creating([
            created("name", json!("Beurre exemple")),
            created("type", json!("ingredient")),
        ]),
    );
    let by_the_assistant: Vec<ChangeEntry> = (0..49)
        .map(|_| {
            journal.record(
                Who::Assistant,
                of(&butter).changing([changed("type", json!("ingredient"), json!("resale"))]),
            )
        })
        .collect();
    let dairy = object("supplier", &id_of(0xc, 1));
    let dairy_creation = journal.record(
        Who::OtherPerson,
        of(&dairy).creating([
            created("name", json!("Laiterie exemple")),
            created("note", Value::Null),
        ]),
    );
    let latest = journal.record(
        Who::Assistant,
        of(&butter).changing([changed("type", json!("ingredient"), json!("resale"))]),
    );

    let first = journal.list(first_page());

    let told: Vec<(ActorKey, ChangeAction, Vec<ObjectName>, Vec<FieldChange>)> = first.changes[..2]
        .iter()
        .map(|change| {
            (
                change.actor.clone(),
                change.entry.action(),
                change.object_names.clone(),
                change.entry.fields().to_vec(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (
                Who::Assistant.key(),
                ChangeAction::Changed,
                vec![named(&butter, "Beurre exemple")],
                latest.fields().to_vec(),
            ),
            (
                Who::OtherPerson.key(),
                ChangeAction::Created,
                vec![named(&dairy, "Laiterie exemple")],
                vec![
                    created("name", json!("Laiterie exemple")),
                    created("note", Value::Null),
                ],
            ),
        ]
    );
    assert_eq!(first.changes[0].entry, latest);
    assert_eq!(first.changes[1].entry, dairy_creation);
    let rest: Vec<Uuid> = by_the_assistant[1..]
        .iter()
        .rev()
        .map(ChangeEntry::id)
        .collect();
    assert_eq!(ids_of(&first)[2..], rest);
    assert!(
        first.changes[2..]
            .iter()
            .all(|change| change.object_names == [named(&butter, "Beurre exemple")])
    );
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: first.next,
        search: None,
    });
    assert_eq!(
        ids_of(&second),
        [by_the_assistant[0].id(), butter_creation.id()]
    );
    assert_eq!(
        (second.changes[1].actor.clone(), second.next),
        (Who::Person.key(), None)
    );
}

#[test]
fn ac2_lists_only_the_entries_of_the_actor_whose_key_is_given() {
    for (who, actor) in [
        ("the assistant", Who::Assistant),
        (
            "the person at the station the assistant acts on",
            Who::Person,
        ),
        ("the person at another station", Who::OtherPerson),
        ("the same assistant on another station", Who::OtherAssistant),
        ("the system", Who::System),
    ] {
        let mut journal = opened();
        let mut recorded_by = Vec::new();
        for one in [
            Who::Person,
            Who::Assistant,
            Who::OtherPerson,
            Who::OtherAssistant,
            Who::System,
            Who::Assistant,
            Who::Person,
            Who::OtherAssistant,
            Who::OtherPerson,
            Who::System,
        ] {
            recorded_by.push((one, journal.record_by(one).id()));
        }

        let page = journal.list(ListChangesRequest {
            actor: Some(actor.key()),
            after: None,
            search: None,
        });

        let expected: Vec<Uuid> = recorded_by
            .iter()
            .rev()
            .filter(|(by, _)| *by == actor)
            .map(|(_, id)| *id)
            .collect();
        assert_eq!(ids_of(&page), expected, "the entries of {who}");
    }
}

#[test]
fn ac2_lists_each_actor_once_the_latest_to_act_first_in_one_read_whatever_the_number_of_entries() {
    let mut journal = opened();
    for who in [
        Who::Person,
        Who::Assistant,
        Who::OtherPerson,
        Who::System,
        Who::OtherPerson,
        Who::Assistant,
        Who::Person,
        Who::Assistant,
    ] {
        journal.record(
            who,
            a_change_entry().changing([changed("name", json!("Flan"), json!("Flan vanille"))]),
        );
    }

    let actors = at_once(list_actors(&journal)).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(
        actors
            .into_iter()
            .map(|counted| counted.actor)
            .collect::<Vec<_>>(),
        [
            Who::Assistant.key(),
            Who::Person.key(),
            Who::OtherPerson.key(),
            Who::System.key(),
        ]
    );
    assert_eq!(
        journal.reads(),
        Reads {
            pages: 0,
            values: 0,
            actors: 1,
            names: 0
        }
    );
}

#[test]
fn ac2_lists_each_actor_with_the_key_that_filters_by_it() {
    let mut journal = opened();
    let mut recorded_by = Vec::new();
    for who in [
        Who::System,
        Who::OtherPerson,
        Who::ColonAssistant,
        Who::Assistant,
        Who::Person,
    ] {
        recorded_by.push((who, journal.record_by(who).id()));
    }
    let station = example_station().uuid();
    let other = other_station().uuid();

    let actors = at_once(list_actors(&journal)).unwrap_or_else(|e| panic!("{e}"));

    let keys: Vec<String> = actors
        .iter()
        .map(|counted| counted.actor.to_string())
        .collect();
    assert_eq!(
        keys,
        [
            format!("person:{station}"),
            format!("assistant:{station}:{ASSISTANT_NAME}"),
            format!("assistant:{station}:{NAME_WITH_A_COLON}"),
            format!("person:{other}"),
            "system:import".to_string(),
        ]
    );
    for (key, (who, id)) in keys.iter().zip(recorded_by.iter().rev()) {
        let actor = ActorKey::parse(key).unwrap_or_else(|refusal| panic!("{}", refusal.message));
        assert_eq!(actor.actor(), who.actor(), "the actor of {key}");
        let page = journal.list(ListChangesRequest {
            actor: Some(actor),
            after: None,
            search: None,
        });
        assert_eq!(ids_of(&page), [*id], "the entries listed by {key}");
    }
}

#[test]
fn refuses_a_key_whose_name_holds_a_character_no_name_of_an_actor_holds_or_whose_station_is_spelled_otherwise()
 {
    let station = example_station().uuid();
    for (what, key) in [
        ("the character U+0000", "system:\u{0}".to_string()),
        (
            "a line break",
            format!("assistant:{station}:Assistant\nexemple"),
        ),
        (
            "a zero width space",
            "system:account\u{200B}:create".to_string(),
        ),
        (
            "a name the journal would trim",
            "system: import".to_string(),
        ),
        (
            "a station in upper case",
            "person:0193abcd-0000-7000-8000-00000000000a".to_uppercase(),
        ),
        (
            "a station without its hyphens",
            "person:0193abcd000070008000000000000a0a".to_string(),
        ),
        ("no name", format!("assistant:{station}:")),
        (
            "a name longer than the journal keeps",
            format!("system:{}", "a".repeat(101)),
        ),
        ("another kind", format!("account:{station}")),
    ] {
        let refused = ActorKey::parse(&key).map_err(|refusal| refusal.outcome);

        assert_eq!(refused, Err(ActorKeyOutcome::NamesNoActor), "{what}");
    }
    let kept =
        ActorKey::parse("person:0193abcd-0000-7000-8000-00000000000a").map(|key| key.to_string());
    assert_eq!(
        kept,
        Ok("person:0193abcd-0000-7000-8000-00000000000a".to_string()),
        "the station in lower case with its hyphens"
    );
}

#[test]
fn lists_the_system_named_after_what_acted() {
    let mut journal = opened();
    let flour = object("article", &id_of(0xb, 2));
    journal.record(
        Who::System,
        of(&flour).creating([created("name", json!("Farine exemple"))]),
    );

    let page = journal.list(first_page());

    let [listed] = page.changes.as_slice() else {
        panic!("one change is listed: {page:?}");
    };
    assert_eq!(
        (
            listed.actor.clone(),
            listed.actor.to_string(),
            listed.object_names.clone()
        ),
        (
            ActorKey::System {
                name: "import".to_string()
            },
            "system:import".to_string(),
            vec![named(&flour, "Farine exemple")]
        )
    );
}

#[test]
fn ac3_names_an_article_renamed_and_then_deleted_by_the_name_it_had_at_each_entry() {
    let mut journal = opened();
    let butter = object("article", &id_of(0xb, 1));
    journal.record(
        Who::Person,
        of(&butter).creating([created("name", json!("Beurre exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&butter).changing([changed("type", json!("ingredient"), json!("resale"))]),
    );
    journal.record(
        Who::Person,
        of(&butter).changing([changed(
            "name",
            json!("Beurre exemple"),
            json!("Beurre doux exemple"),
        )]),
    );
    journal.record(
        Who::Person,
        of(&butter).deleting([FieldChange::deleted("name", json!("Beurre doux exemple"))]),
    );

    let page = journal.list(first_page());

    let expected: Vec<Vec<ObjectName>> = [
        "Beurre doux exemple",
        "Beurre doux exemple",
        "Beurre exemple",
        "Beurre exemple",
    ]
    .iter()
    .map(|name| vec![named(&butter, name)])
    .collect();
    assert_eq!(names_of(&page), expected);
}

#[test]
fn ac3_names_an_offer_a_price_and_a_component_by_the_objects_they_refer_to_with_the_names_those_had_at_the_entry_in_at_most_three_reads_of_the_names()
 {
    let mut journal = opened();
    let butter = object("article", &id_of(0xb, 1));
    let dairy = object("supplier", &id_of(0xc, 1));
    let offer = object("offer", &id_of(0xd, 1));
    let price = object("purchase-price", &id_of(0xf, 1));
    let tart = object("recipe", &id_of(0xa, 1));
    let component = object("recipe-component", &id_of(0xa, 2));
    journal.record(
        Who::Person,
        of(&butter).creating([created("name", json!("Beurre exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&dairy).creating([created("name", json!("Laiterie exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&offer).creating([
            created("articleId", json!(butter.1)),
            created("supplierId", json!(dairy.1)),
        ]),
    );
    journal.record(
        Who::Person,
        of(&price).creating([created("offerId", json!(offer.1))]),
    );
    journal.record(
        Who::Person,
        of(&tart).creating([created("name", json!("Tarte exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&component).creating([
            created("recipeId", json!(tart.1)),
            created("articleId", json!(butter.1)),
            created("nestedRecipeId", Value::Null),
        ]),
    );
    // The changes hold no identifier of what names them: only the creations do.
    journal.record(
        Who::Assistant,
        of(&price).changing([changed("amount", json!("9"), json!("10"))]),
    );
    journal.record(
        Who::Assistant,
        of(&component).changing([changed("note", Value::Null, json!("fondu"))]),
    );
    // Renamed after: the entries above keep the names of before.
    journal.record(
        Who::Person,
        of(&dairy).changing([changed(
            "name",
            json!("Laiterie exemple"),
            json!("Crèmerie exemple"),
        )]),
    );
    journal.record(
        Who::Person,
        of(&tart).changing([changed(
            "name",
            json!("Tarte exemple"),
            json!("Tarte fine exemple"),
        )]),
    );
    journal.record(
        Who::Person,
        of(&butter).changing([changed(
            "name",
            json!("Beurre exemple"),
            json!("Beurre doux exemple"),
        )]),
    );

    let page = journal.list(ListChangesRequest {
        actor: Some(Who::Assistant.key()),
        after: None,
        search: None,
    });

    let butter_then = named(&butter, "Beurre exemple");
    assert_eq!(
        names_of(&page),
        [
            vec![named(&tart, "Tarte exemple"), butter_then.clone()],
            vec![butter_then, named(&dairy, "Laiterie exemple")],
        ]
    );
    assert_eq!(journal.reads().values, 3);
}

#[test]
fn ac3_names_an_object_with_no_name_of_its_own_in_the_journal_by_nothing() {
    let mut journal = opened();
    let butter = object("article", &id_of(0xb, 1));
    let step = object("recipe-step", &id_of(0xa, 3));
    journal.record(
        Who::Person,
        of(&butter).changing([changed("type", json!("ingredient"), json!("resale"))]),
    );
    journal.record(
        Who::Person,
        of(&step).creating([created("text", json!("Cuire."))]),
    );

    let page = journal.list(first_page());

    assert_eq!(
        names_of(&page),
        [
            vec![],
            vec![ObjectName {
                kind: butter.0,
                id: butter.1,
                name: None
            }]
        ]
    );
}

#[test]
fn reads_the_page_and_the_names_in_a_bounded_number_of_reads_whatever_the_number_of_entries() {
    let mut journal = opened();
    for number in 1..=CHANGES_PER_PAGE {
        let article = object("article", &id_of(0xb, number as u128));
        journal.record(
            Who::Person,
            of(&article).creating([created("name", json!(format!("A{number}")))]),
        );
        journal.record(
            Who::OtherPerson,
            of(&article).changing([changed("type", json!("ingredient"), json!("resale"))]),
        );
    }

    journal.list(first_page());

    // The page, and one read of the names of the articles.
    assert_eq!(
        journal.reads(),
        Reads {
            pages: 1,
            values: 1,
            actors: 0,
            names: 0
        }
    );
}

#[test]
fn reads_a_page_of_fifty_entries_in_four_reads_whatever_objects_they_name_the_page_and_three_levels_of_names()
 {
    // A correction of a price holds no offer: it is named through the price's creation, then its
    // offer, then its article and its supplier, three levels below the entry. Renames fill the
    // page.
    let mut journal = opened();
    let salt = object("article", &id_of(0xb, 1));
    let saline = object("supplier", &id_of(0xc, 1));
    let offer = object("offer", &id_of(0xd, 1));
    let price = object("purchase-price", &id_of(0xf, 1));
    journal.record(
        Who::Person,
        of(&salt).creating([created("name", json!("Sel exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&saline).creating([created("name", json!("Saline exemple"))]),
    );
    journal.record(
        Who::Person,
        of(&offer).creating([
            created("articleId", json!(salt.1)),
            created("supplierId", json!(saline.1)),
        ]),
    );
    journal.record(
        Who::Person,
        of(&price).creating([created("offerId", json!(offer.1))]),
    );
    let mut name = "Sel exemple".to_string();
    for number in 1..=50 {
        let renamed = format!("Sel exemple {number}");
        journal.record(
            Who::Person,
            of(&salt).changing([changed("name", json!(name), json!(renamed))]),
        );
        name = renamed;
    }
    journal.record(
        Who::Person,
        of(&price).changing([changed("amount", json!("1"), json!("3/2"))]),
    );

    let page = journal.list(first_page());

    assert_eq!(
        (page.changes.len(), journal.reads()),
        (
            50,
            Reads {
                pages: 1,
                values: 3,
                actors: 0,
                names: 0
            }
        )
    );
    assert_eq!(
        page.changes[0].object_names,
        [
            named(&salt, "Sel exemple 50"),
            named(&saline, "Saline exemple")
        ]
    );
}

#[test]
fn ac4_tells_each_change_by_its_day_and_its_time_at_the_station_and_the_page_by_today_and_yesterday_there_whatever_the_day_in_utc()
 {
    let mut journal = opened();
    for instant in [
        // 17:45 at the station on 1 December.
        "2026-12-01T16:45:00Z",
        // 23:30 at the station the day before today.
        "2026-12-01T22:30:00Z",
        // Still 1 December in UTC, already 00:30 on 2 December at the station.
        "2026-12-01T23:30:00Z",
        // 09:05 at the station.
        "2026-12-02T08:05:00Z",
    ] {
        journal.record(Who::Person, a_change_entry().at(time(instant)));
    }

    let page = journal.list(first_page());

    let hour = |h, m| NaiveTime::from_hms_opt(h, m, 0).expect("a time of the day");
    let told: Vec<(CalendarDay, NaiveTime)> = page
        .changes
        .iter()
        .map(|change| (change.at_the_station.day, change.at_the_station.time))
        .collect();
    assert_eq!(
        (page.today, page.yesterday),
        (day("2026-12-02"), day("2026-12-01"))
    );
    assert_eq!(
        told,
        [
            (day("2026-12-02"), hour(9, 5)),
            (day("2026-12-02"), hour(0, 30)),
            (page.yesterday, hour(23, 30)),
            (day("2026-12-01"), hour(17, 45)),
        ]
    );
}

#[test]
fn ac4_tells_yesterday_across_the_turn_of_a_year_at_the_station() {
    let mut journal = opened();
    // 00:30 on 1 January 2027 at the station, still 31 December in UTC.
    journal.station_time.set(time("2026-12-31T23:30:00Z"));
    // The latest change was made the day before, at 18:00 at the station: today is not its day.
    journal.record(
        Who::Person,
        a_change_entry().at(time("2026-12-31T17:00:00Z")),
    );

    let page = journal.list(first_page());

    assert_eq!(
        (
            page.today,
            page.yesterday,
            page.changes[0].at_the_station.day
        ),
        (day("2027-01-01"), day("2026-12-31"), day("2026-12-31"))
    );
}

#[test]
#[should_panic(expected = "The namings of the journal refer deeper than 4 objects.")]
fn a_naming_that_refers_deeper_than_four_objects_is_a_fault_of_the_composition() {
    // Each kind is named by the next, five deep, as namings that loop would be.
    const DEEP: ObjectNamings = ObjectNamings(&[
        KindNaming {
            kind: "first",
            naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
                field: "next",
                kind: "second",
            }]),
        },
        KindNaming {
            kind: "second",
            naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
                field: "next",
                kind: "third",
            }]),
        },
        KindNaming {
            kind: "third",
            naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
                field: "next",
                kind: "fourth",
            }]),
        },
        KindNaming {
            kind: "fourth",
            naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
                field: "next",
                kind: "fifth",
            }]),
        },
        KindNaming {
            kind: "fifth",
            naming: ObjectNaming::ItsField("name"),
        },
    ]);
    let mut journal = opened();
    for (kind, next) in [
        ("fifth", None),
        ("fourth", Some("5")),
        ("third", Some("4")),
        ("second", Some("3")),
        ("first", Some("2")),
    ] {
        let id = match kind {
            "first" => "1",
            "second" => "2",
            "third" => "3",
            "fourth" => "4",
            _ => "5",
        };
        let field = match next {
            Some(next) => created("next", json!(next)),
            None => created("name", json!("Exemple")),
        };
        journal.record(
            Who::Person,
            a_change_entry().of_object(kind, id).creating([field]),
        );
    }

    journal.list_with(DEEP, first_page());
}

/// A recipe created in one write with four components of one article and two steps: the entries of
/// the write, the recipe first.
fn a_recipe_with_its_components_and_its_steps() -> Vec<ChangeEntryBuilder> {
    let recipe = object("recipe", &id_of(0x16, 1));
    let butter = object("article", &id_of(0x16, 2));
    let mut entries = vec![of(&recipe).creating([created("name", json!("Financier exemple"))])];
    for place in 1..=4 {
        entries.push(
            of(&object("recipe-component", &id_of(0x16, 10 + place))).creating([
                created("recipeId", json!(recipe.1)),
                created("articleId", json!(butter.1)),
            ]),
        );
    }
    for place in 1..=2 {
        entries.push(
            of(&object("recipe-step", &id_of(0x16, 20 + place))).creating([
                created("recipeId", json!(recipe.1)),
                created("position", json!(place)),
            ]),
        );
    }
    entries
}

/// CPT-16.16 AC1: a recipe written in one unit with four components and two steps is one change,
/// the creation of the recipe, named by its name, which counts the other objects of the write by
/// their kind, four components then two steps, and through which its seven entries read, in the
/// order of their recording, each with the names its object had then.
#[test]
fn ac1_lists_a_recipe_written_with_its_components_and_its_steps_as_one_change_its_creation_counting_the_others_with_its_seven_entries()
 {
    let mut journal = opened();
    journal.record_by(Who::Person);
    let butter = object("article", &id_of(0x16, 2));
    journal.record(
        Who::Person,
        of(&butter).creating([created("name", json!("Beurre exemple"))]),
    );
    let written =
        journal.record_write(Who::Assistant, a_recipe_with_its_components_and_its_steps());

    let page = journal.list(first_page());

    assert_eq!(page.changes.len(), 3);
    let change = &page.changes[0];
    assert_eq!(change.write, WriteId::new(written[0].id()));
    assert_eq!(change.entry, written[0]);
    assert_eq!(change.actor, Who::Assistant.key());
    assert_eq!(
        change.object_names,
        [named(
            &object("recipe", &id_of(0x16, 1)),
            "Financier exemple"
        )]
    );
    assert_eq!(
        change.others,
        [
            ("recipe-component".to_string(), 4),
            ("recipe-step".to_string(), 2)
        ]
    );
    let entries: Vec<ChangeEntry> = change.entries.iter().map(|e| e.entry.clone()).collect();
    assert_eq!(entries, written);
    assert_eq!(
        change.entries[1].object_names,
        [
            named(&object("recipe", &id_of(0x16, 1)), "Financier exemple"),
            named(&butter, "Beurre exemple"),
        ]
    );
    assert_eq!(
        journal.reads(),
        Reads {
            pages: 1,
            values: 2,
            actors: 0,
            names: 0
        }
    );
}

/// CPT-16.16: a write is told by its lead, the entry whose identifier names it, wherever it was
/// recorded: the recipe deleted after its components and its steps, the article a merge deletes
/// after the offer it moved; a write that names none by its first entry, a deletion among them.
#[test]
fn tells_a_write_by_its_lead_wherever_it_was_recorded_otherwise_by_its_first_entry() {
    let mut journal = opened();
    let recipe = object("recipe", &id_of(0x17, 1));
    let component = object("recipe-component", &id_of(0x17, 2));
    let step = object("recipe-step", &id_of(0x17, 3));
    let deletion = journal.record_write_led_by(
        Who::Person,
        vec![
            of(&component).deleting([FieldChange::deleted("recipeId", json!(recipe.1))]),
            of(&step).deleting([FieldChange::deleted("recipeId", json!(recipe.1))]),
            of(&recipe).deleting([FieldChange::deleted("name", json!("Tarte exemple"))]),
        ],
        2,
    );
    let kept = object("article", &id_of(0x17, 4));
    let merged = object("article", &id_of(0x17, 5));
    let offer = object("offer", &id_of(0x17, 6));
    let merge = journal.record_write_led_by(
        Who::Person,
        vec![
            of(&offer).changing([changed("articleId", json!(merged.1), json!(kept.1))]),
            of(&merged).deleting([FieldChange::deleted("name", json!("Beurre exemple"))]),
        ],
        1,
    );
    let unnamed = journal.record_write(
        Who::Person,
        vec![
            of(&offer).deleting([FieldChange::deleted("articleId", json!(kept.1))]),
            of(&kept).changing([changed("name", json!("Beurre"), json!("Beurre doux"))]),
        ],
    );

    let page = journal.list(first_page());

    let told: Vec<(ChangeEntry, Vec<(String, u64)>)> = page
        .changes
        .iter()
        .map(|change| (change.entry.clone(), change.others.clone()))
        .collect();
    assert_eq!(
        told,
        [
            (unnamed[0].clone(), vec![("article".to_string(), 1)]),
            (merge[1].clone(), vec![("offer".to_string(), 1)]),
            (
                deletion[2].clone(),
                vec![
                    ("recipe-component".to_string(), 1),
                    ("recipe-step".to_string(), 1)
                ]
            ),
        ]
    );
}

/// CPT-16.16 AC2: a price added by an assistant, a write of one entry, is one change that is that
/// entry, named as the entry is, with no other object.
#[test]
fn ac2_lists_a_price_added_by_an_assistant_as_the_change_of_its_entry() {
    let mut journal = opened();
    let price = journal.record(
        Who::Assistant,
        of(&object("purchase-price", &id_of(0x18, 1))).creating([created(
            "amount",
            json!({ "numerator": "47", "denominator": "5" }),
        )]),
    );

    let page = journal.list(first_page());

    let change = &page.changes[0];
    assert_eq!(
        (&change.entry, change.others.len(), change.entries.len()),
        (&price, 0, 1)
    );
    assert_eq!(change.entries[0].entry, price);
    assert_eq!(change.write, WriteId::new(price.id()));
}

/// CPT-16.16: fifty writes a page, whatever their entries; the mark is the first entry of the last
/// write, and the next page holds the writes before it, the day it follows told.
#[test]
fn lists_fifty_writes_a_page_whatever_their_entries_and_the_next_page_after_the_first_entry_of_the_last()
 {
    let mut journal = opened();
    let writes: Vec<Vec<ChangeEntry>> = (0..CHANGES_PER_PAGE + 2)
        .map(|_| journal.record_write(Who::Person, vec![a_change_entry(), a_change_entry()]))
        .collect();

    let first = journal.list(first_page());
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: first.next,
        search: None,
    });

    assert_eq!(first.changes.len(), CHANGES_PER_PAGE);
    assert_eq!(
        first.changes.last().map(|change| change.entry.id()),
        Some(writes[2][0].id())
    );
    assert_eq!(ids_of(&second), [writes[1][0].id(), writes[0][0].id()]);
    assert_eq!(second.next, None);
    assert_eq!(second.day_followed, Some(day("2026-03-02")));
}

/// CPT-16.16 (Bram, 2026-12-07): an actor counts its writes, not its entries.
#[test]
fn counts_the_writes_of_each_actor() {
    let mut journal = opened();
    journal.record_write(Who::Assistant, a_recipe_with_its_components_and_its_steps());
    journal.record_by(Who::Person);
    journal.record_by(Who::Assistant);

    let actors = at_once(list_actors(&journal)).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(
        actors,
        [
            ActorWithItsWrites {
                actor: Who::Assistant.key(),
                write_count: 2
            },
            ActorWithItsWrites {
                actor: Who::Person.key(),
                write_count: 1
            },
        ]
    );
}

/// The objects of an example of purchases and of a recipe, as the journal names them.
struct Purchases {
    butter: (String, String),
    flour: (String, String),
    dairy: (String, String),
    butter_offer: (String, String),
    flour_offer: (String, String),
    shortbread: (String, String),
}

impl Purchases {
    fn new() -> Self {
        Self {
            butter: object("article", &id_of(0xb, 1)),
            flour: object("article", &id_of(0xb, 2)),
            dairy: object("supplier", &id_of(0xc, 1)),
            butter_offer: object("offer", &id_of(0xd, 1)),
            flour_offer: object("offer", &id_of(0xd, 2)),
            shortbread: object("recipe", &id_of(0xa, 1)),
        }
    }

    /// A price of the offer, by whom it names: the identifier of the entry recorded.
    fn priced(
        &self,
        journal: &mut Opened,
        who: Who,
        offer: &(String, String),
        number: u128,
    ) -> Uuid {
        journal
            .record(
                who,
                of(&object("purchase-price", &id_of(0xf, number))).creating([
                    created("offerId", json!(offer.1)),
                    created("amount", json!("9")),
                ]),
            )
            .id()
    }

    /// Two articles, Beurre doux exemple and Farine exemple, each with an offer of Laiterie exemple
    /// and a price, and a recipe made of the flour, written by the person; the identifiers of the
    /// entries of the butter, its offer and its price, the latest first.
    fn recorded(&self, journal: &mut Opened) -> Vec<Uuid> {
        let butter = journal
            .record(
                Who::Person,
                of(&self.butter).creating([created("name", json!("Beurre doux exemple"))]),
            )
            .id();
        journal.record(
            Who::Person,
            of(&self.flour).creating([created("name", json!("Farine exemple"))]),
        );
        journal.record(
            Who::Person,
            of(&self.dairy).creating([created("name", json!("Laiterie exemple"))]),
        );
        let offer = journal
            .record(
                Who::Person,
                of(&self.butter_offer).creating([
                    created("articleId", json!(self.butter.1)),
                    created("supplierId", json!(self.dairy.1)),
                ]),
            )
            .id();
        journal.record(
            Who::Person,
            of(&self.flour_offer).creating([
                created("articleId", json!(self.flour.1)),
                created("supplierId", json!(self.dairy.1)),
            ]),
        );
        let price = self.priced(journal, Who::Person, &self.butter_offer, 1);
        self.priced(journal, Who::Person, &self.flour_offer, 2);
        journal.record_write(
            Who::Person,
            vec![
                of(&self.shortbread).creating([created("name", json!("Sablé exemple"))]),
                of(&object("recipe-component", &id_of(0xa, 2))).creating([
                    created("recipeId", json!(self.shortbread.1)),
                    created("articleId", json!(self.flour.1)),
                ]),
            ],
        );
        vec![price, offer, butter]
    }
}

fn searched(search: &str, actor: Option<ActorKey>) -> ListChangesRequest {
    ListChangesRequest {
        actor,
        after: None,
        search: Some(search.to_string()),
    }
}

/// CPT-16.19 AC1: searched for "BÉURRE", whatever its accents and its case, the journal gives the
/// writes about Beurre doux exemple, its offer and its prices, the price added last first, each
/// named as the plain page names it, and none about the flour, the supplier or the recipe; the
/// names of the whole journal read once, and none read level by level.
#[test]
fn cpt_16_19_ac1_searched_for_a_name_gives_the_writes_about_the_article_its_offers_and_its_prices_latest_first_and_none_other()
 {
    let mut journal = opened();
    let example = Purchases::new();
    let mut found = example.recorded(&mut journal);
    let added = example.priced(&mut journal, Who::Assistant, &example.butter_offer, 3);
    found.insert(0, added);
    let plain = journal.list(first_page());
    let before = journal.reads();

    let page = journal.list(searched(" BÉURRE ", None));

    assert_eq!(ids_of(&page), found);
    let named_alike: Vec<Vec<ObjectName>> = plain
        .changes
        .iter()
        .filter(|change| found.contains(&change.entry.id()))
        .map(|change| change.object_names.clone())
        .collect();
    assert_eq!(names_of(&page), named_alike);
    assert_eq!(page.next, None);
    let after = journal.reads();
    assert_eq!(
        (
            after.pages - before.pages,
            after.names - before.names,
            after.values - before.values
        ),
        (1, 1, 0)
    );
}

/// CPT-16.19: a write is found by any of its entries, and given whole; a search of spaces alone
/// searches nothing, and a name that holds none of it finds nothing.
#[test]
fn cpt_16_19_finds_a_write_by_any_of_its_entries_whole_and_a_search_of_spaces_searches_nothing() {
    let mut journal = opened();
    let example = Purchases::new();
    example.recorded(&mut journal);

    let flour = journal.list(searched("farine", None));
    let spaces = journal.list(searched("   ", None));
    let nothing = journal.list(searched("Chocolat", None));

    let told: Vec<(String, usize)> = flour
        .changes
        .iter()
        .map(|change| (change.entry.object_kind().to_string(), change.entries.len()))
        .collect();
    assert_eq!(
        told,
        [
            ("recipe".to_string(), 2),
            ("purchase-price".to_string(), 1),
            ("offer".to_string(), 1),
            ("article".to_string(), 1),
        ]
    );
    assert_eq!(ids_of(&spaces), ids_of(&journal.list(first_page())));
    assert_eq!(ids_of(&nothing), Vec::<Uuid>::new());
}

/// CPT-16.19 AC2: an article renamed since is found by its old name in the writes made under it,
/// its creation, its offer and its price, and not in its renaming or the price added after, which
/// its new name finds; each named as it was at its entry.
#[test]
fn cpt_16_19_ac2_an_article_renamed_since_is_found_by_its_old_name_in_the_writes_made_under_it() {
    let mut journal = opened();
    let example = Purchases::new();
    let under_the_old_name = example.recorded(&mut journal);
    let renamed = journal
        .record(
            Who::Person,
            of(&example.butter).changing([changed(
                "name",
                json!("Beurre doux exemple"),
                json!("Beurre AOP exemple"),
            )]),
        )
        .id();
    let added = example.priced(&mut journal, Who::Person, &example.butter_offer, 3);

    let old = journal.list(searched("beurre doux", None));
    let new = journal.list(searched("AOP", None));

    assert_eq!(ids_of(&old), under_the_old_name);
    assert!(
        old.changes.iter().all(|change| change
            .object_names
            .contains(&named(&example.butter, "Beurre doux exemple"))),
        "{:#?}",
        names_of(&old)
    );
    assert_eq!(ids_of(&new), [added, renamed]);
}

/// CPT-16.19 AC3: a search and an actor together give only the writes of that actor the search
/// finds, in two reads, the names of the journal and the page, whatever the journal holds: no more
/// than the page of that actor without a search, the page and its levels of names.
#[test]
fn cpt_16_19_ac3_a_search_and_an_actor_give_the_writes_of_that_actor_the_search_finds_in_two_reads()
{
    let mut journal = opened();
    let example = Purchases::new();
    example.recorded(&mut journal);
    let of_the_assistant = example.priced(&mut journal, Who::Assistant, &example.butter_offer, 3);
    example.priced(&mut journal, Who::Assistant, &example.flour_offer, 4);
    example.priced(&mut journal, Who::Person, &example.butter_offer, 5);

    let start = journal.reads();
    let page = journal.list(searched("beurre", Some(Who::Assistant.key())));
    let searching = journal.reads();
    journal.list(ListChangesRequest {
        actor: Some(Who::Assistant.key()),
        after: None,
        search: None,
    });
    let plain = journal.reads();

    assert_eq!(ids_of(&page), [of_the_assistant]);
    let reads_searching = (searching.pages - start.pages)
        + (searching.names - start.names)
        + (searching.values - start.values);
    let reads_plain = (plain.pages - searching.pages) + (plain.values - searching.values);
    assert_eq!((reads_searching, reads_plain), (2, 4));
}

/// CPT-16.19: the writes a search finds come fifty a page, the next page after the mark of the
/// last, the day the page follows told.
#[test]
fn cpt_16_19_a_search_gives_fifty_writes_a_page_and_the_next_after_the_mark() {
    let mut journal = opened();
    let example = Purchases::new();
    let mut found = example.recorded(&mut journal);
    let mut prices = Vec::new();
    for number in 0..60u128 {
        prices.push(example.priced(
            &mut journal,
            Who::Person,
            &example.butter_offer,
            10 + 2 * number,
        ));
        example.priced(
            &mut journal,
            Who::Person,
            &example.flour_offer,
            11 + 2 * number,
        );
    }
    prices.reverse();
    prices.append(&mut found);

    let first = journal.list(searched("Beurre", None));
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: first.next,
        search: Some("Beurre".to_string()),
    });

    assert_eq!(ids_of(&first), prices[..CHANGES_PER_PAGE]);
    assert_eq!(ids_of(&second), prices[CHANGES_PER_PAGE..]);
    assert_eq!(second.next, None);
    assert_eq!(second.day_followed, Some(day("2026-03-02")));
}

/// CPT-16.19: the last write of a searched page found only by an entry recorded after its first,
/// a recipe written with a component of the butter: the page's mark is the recipe's entry, which
/// names no butter, and the next page still starts right after that write, with the day it
/// follows told and no mark of its own.
#[test]
fn cpt_16_19_the_page_after_a_write_found_by_an_entry_after_its_first_follows_it() {
    let mut journal = opened();
    let example = Purchases::new();
    let before = example.recorded(&mut journal);
    let tart = object("recipe", &id_of(0xa, 3));
    let recipe = journal.record_write(
        Who::Person,
        vec![
            of(&tart).creating([created("name", json!("Tarte exemple"))]),
            of(&object("recipe-component", &id_of(0xa, 4))).creating([
                created("recipeId", json!(tart.1)),
                created("articleId", json!(example.butter.1)),
            ]),
        ],
    );
    let mut prices: Vec<Uuid> = (0..CHANGES_PER_PAGE as u128 - 1)
        .map(|number| {
            example.priced(
                &mut journal,
                Who::Person,
                &example.butter_offer,
                20 + number,
            )
        })
        .collect();
    prices.reverse();
    let mark_entry = recipe[0].id();
    let first_page_ids = [prices, vec![mark_entry]].concat();

    let first = journal.list(searched("beurre", None));
    let second = journal.list(ListChangesRequest {
        actor: None,
        after: first.next,
        search: Some("beurre".to_string()),
    });

    assert_eq!(ids_of(&first), first_page_ids);
    assert!(first.next.is_some());
    assert_eq!(ids_of(&second), before);
    assert_eq!(second.next, None);
    assert_eq!(second.day_followed, Some(day("2026-03-02")));
}
