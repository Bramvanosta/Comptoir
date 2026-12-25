//! The contract every adapter of the reading of the journal (`ChangeJournalReading`) passes, run on
//! the journal of the write unit in memory and on SQLite: the cases of the reading of
//! `change-journal.contract.test.ts` (CPT-09.2 and CPT-09.3, removed in CPT-05.9), the accounts
//! made the person at a station, and the cases added for what the TypeScript did not tell. An
//! adapter gives a harness: a journal that holds the entries a case gives, recorded in their order,
//! and its reading. Each case has a journal of its own. Examples of a fictional pastry shop.

use std::fmt;

use serde_json::{Value, json};
use uuid::Uuid;

use super::change_entry_builder::a_change_entry;
use super::contract::{changes_of_every_kind, example_station, time};
use crate::application::journal_reading::{
    ActorWithItsWrites, ChangeJournalReading, EntriesAsked, EntryNamingValues, NamingField,
    UndoOfAWrite, ValueAsked, WritesAsked,
};
use crate::domain::actor::Actor;
use crate::domain::actor_key::ActorKey;
use crate::domain::change_entry::{ASKED_OBJECT_KIND, ChangeEntry, FieldChange, RecordedEntry};
use crate::domain::station::StationId;
use crate::domain::write::{JournalWrite, WriteId};

/// What the contract needs of an adapter of the reading of the journal.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait JournalReadingHarness: Sized {
    type Reading: ChangeJournalReading<Error: fmt::Display>;

    /// A journal of its own that holds these entries, recorded in their order, each a recording
    /// number above those before it.
    async fn holding(entries: Vec<ChangeEntry>) -> Self;
    fn reading(&self) -> &Self::Reading;
}

/// A station other than the example station.
pub fn other_station() -> StationId {
    StationId::new(Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0002))
}

/// The identifier of an example entry: `00000000-0000-4000-8000-0000000000c3` is `entry_id(0xc3)`.
fn entry_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// An example entry of this identifier.
fn entry(last: u128) -> ChangeEntry {
    a_change_entry().with_id(entry_id(last)).build()
}

/// The entries asked, or a panic: the case cannot go on.
async fn latest<H: JournalReadingHarness>(
    harness: &H,
    asked: EntriesAsked<'_>,
) -> Vec<RecordedEntry> {
    harness
        .reading()
        .latest_entries(asked)
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"))
}

async fn values_at<H: JournalReadingHarness>(
    harness: &H,
    asked: &[ValueAsked],
) -> Vec<Option<Value>> {
    harness
        .reading()
        .entry_values_at(asked)
        .await
        .unwrap_or_else(|e| panic!("the values: {e}"))
}

fn latest_of(count: usize) -> EntriesAsked<'static> {
    EntriesAsked {
        count,
        before: None,
        actor: None,
    }
}

fn entries_of(recorded: Vec<RecordedEntry>) -> Vec<ChangeEntry> {
    recorded.into_iter().map(|r| r.entry).collect()
}

/// CPT-09.2 AC1: "gives the latest entries first, as many as asked, each with a recording number
/// that grows, whatever their time and identifiers".
pub async fn ac1_gives_the_latest_entries_first_as_many_as_asked_each_with_a_recording_number_that_grows_whatever_their_time_and_identifiers<
    H: JournalReadingHarness,
>() {
    // Recorded in the order of identifiers that sort the other way, at one time.
    let recorded: Vec<ChangeEntry> = [0xc3, 0xc2, 0xc1].map(entry).into();
    let harness = H::holding(recorded.clone()).await;

    let read = latest(&harness, latest_of(2)).await;

    let numbers: Vec<i64> = read.iter().map(|r| r.recording_number).collect();
    assert_eq!(entries_of(read), [recorded[2].clone(), recorded[1].clone()]);
    assert!(
        numbers[1] < numbers[0],
        "the numbers {numbers:?} do not grow"
    );
}

/// CPT-09.2 AC1: "gives only the entries recorded before a recording number when one is given".
pub async fn ac1_gives_only_the_entries_recorded_before_a_recording_number_when_one_is_given<
    H: JournalReadingHarness,
>() {
    let recorded: Vec<ChangeEntry> = [0xc4, 0xc5, 0xc6].map(entry).into();
    let harness = H::holding(recorded.clone()).await;
    let second = latest(&harness, latest_of(2)).await[1].recording_number;

    let before = latest(
        &harness,
        EntriesAsked {
            count: 1,
            before: Some(second),
            actor: None,
        },
    )
    .await;

    assert_eq!(entries_of(before), [recorded[0].clone()]);
}

/// The actors of the filter, each with the station it acts on: where the TypeScript had two
/// accounts, the person at the example station and the person at another station; an assistant
/// acts on a station.
fn actors_of_the_filter() -> Vec<(&'static str, Actor, StationId)> {
    let assistant = |name: &str| Actor::Assistant {
        name: name.to_string(),
    };
    vec![
        (
            "the person at the station",
            Actor::Person,
            example_station(),
        ),
        (
            "the person at another station",
            Actor::Person,
            other_station(),
        ),
        (
            "an assistant",
            assistant("Assistant exemple"),
            example_station(),
        ),
        (
            "another assistant on the same station",
            assistant("Autre assistant"),
            example_station(),
        ),
        (
            "the same assistant on the other station",
            assistant("Assistant exemple"),
            other_station(),
        ),
        (
            "the system",
            Actor::System {
                name: "example:reading".to_string(),
            },
            example_station(),
        ),
        // Recorded after the system, under its name: only the kind tells the two apart.
        (
            "an assistant named as the system",
            assistant("example:reading"),
            example_station(),
        ),
    ]
}

/// CPT-09.2 AC2: "gives only the entries of %s when one is given", each actor of the table one
/// row, on a journal of its own. Two entries by each actor, those of the second round recorded
/// last, so that a page counted before it is filtered holds the entries of other actors.
pub async fn ac2_gives_only_the_entries_of_an_actor_when_one_is_given<H: JournalReadingHarness>() {
    let actors = actors_of_the_filter();
    let id_of = |round: u128, place: usize| entry_id(0x1000 + round * 0x10 + place as u128);
    let mut recorded = Vec::new();
    for round in [1, 2] {
        for (place, (_, actor, station)) in actors.iter().enumerate() {
            recorded.push(
                a_change_entry()
                    .with_id(id_of(round, place))
                    .by(actor)
                    .on(*station)
                    .build(),
            );
        }
    }
    for (asked, (who, actor, station)) in actors.iter().enumerate() {
        let harness = H::holding(recorded.clone()).await;
        let key = ActorKey::of(actor, *station);

        let read = latest(
            &harness,
            EntriesAsked {
                count: 2,
                before: None,
                actor: Some(&key),
            },
        )
        .await;

        let ids: Vec<Uuid> = read.iter().map(|r| r.entry.id()).collect();
        assert_eq!(ids, [id_of(2, asked), id_of(1, asked)], "{who}");
    }
}

/// (Added) the system is one actor whatever the station it acted on: its key lists its entries of
/// every station, and those of nobody else.
pub async fn ac2_gives_the_entries_of_the_system_whatever_the_station_it_acted_on<
    H: JournalReadingHarness,
>() {
    let system = Actor::System {
        name: "import".to_string(),
    };
    let recorded = vec![
        a_change_entry()
            .with_id(entry_id(0x2c1))
            .by(&system)
            .on(example_station())
            .build(),
        a_change_entry()
            .with_id(entry_id(0x2c2))
            .on(other_station())
            .build(),
        a_change_entry()
            .with_id(entry_id(0x2c3))
            .by(&system)
            .on(other_station())
            .build(),
    ];
    let harness = H::holding(recorded).await;
    let key = ActorKey::of(&system, example_station());

    let read = latest(
        &harness,
        EntriesAsked {
            count: 10,
            before: None,
            actor: Some(&key),
        },
    )
    .await;

    let ids: Vec<Uuid> = read.iter().map(|r| r.entry.id()).collect();
    assert_eq!(ids, [entry_id(0x2c3), entry_id(0x2c1)]);
}

/// CPT-09.3 AC2: "gives each actor once, the one whose latest entry was recorded last first". The
/// first actor records first and last, the assistant twice; (added) the system acts on two
/// stations, and is listed once; (CPT-25.11) each with a number, (CPT-16.16) that of its writes:
/// the assistant's last write holds two entries, and the first actor's two entries, of one time
/// but not recorded one after the other, are two writes.
pub async fn ac2_gives_each_actor_once_the_one_whose_latest_entry_was_recorded_last_first<
    H: JournalReadingHarness,
>() {
    let first = (Actor::Person, example_station());
    let second = (Actor::Person, other_station());
    let assistant = (
        Actor::Assistant {
            name: "Assistant des acteurs".to_string(),
        },
        example_station(),
    );
    let system = Actor::System {
        name: "example:actors".to_string(),
    };
    let recorded = [
        first.clone(),
        assistant.clone(),
        (system.clone(), other_station()),
        assistant.clone(),
        (system.clone(), example_station()),
        second.clone(),
        first.clone(),
    ];
    let mut entries: Vec<ChangeEntry> = recorded
        .iter()
        .enumerate()
        .map(|(place, (actor, station))| {
            a_change_entry()
                .with_id(entry_id(0xe10 + place as u128))
                .by(actor)
                .on(*station)
                .build()
        })
        .collect();
    let write = WriteId::new(entry_id(0xe13));
    entries[3] = entries[3].clone().in_write(Some(write));
    entries.insert(
        4,
        a_change_entry()
            .with_id(entry_id(0xe1f))
            .by(&assistant.0)
            .on(assistant.1)
            .in_write(write)
            .build(),
    );
    let harness = H::holding(entries).await;

    let actors = harness
        .reading()
        .entry_actors()
        .await
        .unwrap_or_else(|e| panic!("the actors: {e}"));

    let key = |(actor, station): &(Actor, StationId)| ActorKey::of(actor, *station);
    let counted = |actor: ActorKey, write_count: u64| ActorWithItsWrites { actor, write_count };
    assert_eq!(
        actors,
        [
            counted(key(&first), 2),
            counted(key(&second), 1),
            counted(
                ActorKey::System {
                    name: "example:actors".to_string()
                },
                2
            ),
            counted(key(&assistant), 2),
        ]
    );
}

/// The writes asked, or a panic: the case cannot go on.
async fn writes<H: JournalReadingHarness>(
    harness: &H,
    asked: WritesAsked<'_>,
) -> Vec<JournalWrite> {
    harness
        .reading()
        .latest_writes(asked)
        .await
        .unwrap_or_else(|e| panic!("the latest writes: {e}"))
}

/// The identifiers of the entries of each write, in the order read.
fn ids_by_write(writes: &[JournalWrite]) -> Vec<Vec<Uuid>> {
    writes
        .iter()
        .map(|write| write.entries().iter().map(|r| r.entry.id()).collect())
        .collect()
}

/// Three writes of the person, of two, three and one entries, then one of an assistant, each
/// entry in the write of its first, all at one time.
fn three_writes_and_one_of_an_assistant() -> Vec<ChangeEntry> {
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };
    let in_write = |first: u128, last: u128, actor: &Actor| -> Vec<ChangeEntry> {
        (first..=last)
            .map(|id| {
                a_change_entry()
                    .with_id(entry_id(id))
                    .by(actor)
                    .in_write(WriteId::new(entry_id(first)))
                    .build()
            })
            .collect()
    };
    [
        in_write(0x4a1, 0x4a2, &Actor::Person),
        in_write(0x4b1, 0x4b3, &Actor::Person),
        in_write(0x4c1, 0x4c1, &Actor::Person),
        in_write(0x4d1, 0x4d2, &assistant),
    ]
    .concat()
}

/// CPT-16.16 AC1: "gives the latest writes first, as many as asked, each whole with its entries in
/// the order of their recording, named by its first entry".
pub async fn gives_the_latest_writes_first_as_many_as_asked_each_whole_with_its_entries_in_the_order_of_their_recording<
    H: JournalReadingHarness,
>() {
    let harness = H::holding(three_writes_and_one_of_an_assistant()).await;

    let read = writes(
        &harness,
        WritesAsked {
            count: 3,
            before: None,
            actor: None,
            holding: None,
        },
    )
    .await;

    assert_eq!(
        ids_by_write(&read),
        [
            vec![entry_id(0x4d1), entry_id(0x4d2)],
            vec![entry_id(0x4c1)],
            vec![entry_id(0x4b1), entry_id(0x4b2), entry_id(0x4b3)],
        ]
    );
    let ids: Vec<WriteId> = read.iter().map(JournalWrite::id).collect();
    assert_eq!(
        ids,
        [0x4d1, 0x4c1, 0x4b1].map(|first| WriteId::new(entry_id(first)))
    );
}

/// CPT-16.16 AC3: "gives the writes recorded before the first entry of a write, and those of an
/// actor alone when one is given".
pub async fn gives_the_writes_before_a_mark_and_those_of_an_actor_alone<
    H: JournalReadingHarness,
>() {
    let harness = H::holding(three_writes_and_one_of_an_assistant()).await;
    let all = writes(
        &harness,
        WritesAsked {
            count: 10,
            before: None,
            actor: None,
            holding: None,
        },
    )
    .await;
    let mark = all[2].entries()[0].recording_number;
    let person = ActorKey::of(&Actor::Person, example_station());

    let before = writes(
        &harness,
        WritesAsked {
            count: 10,
            before: Some(mark),
            actor: None,
            holding: None,
        },
    )
    .await;
    let of_the_person = writes(
        &harness,
        WritesAsked {
            count: 2,
            before: None,
            actor: Some(&person),
            holding: None,
        },
    )
    .await;

    assert_eq!(
        ids_by_write(&before),
        [vec![entry_id(0x4a1), entry_id(0x4a2)]]
    );
    assert_eq!(
        ids_by_write(&of_the_person),
        [
            vec![entry_id(0x4c1)],
            vec![entry_id(0x4b1), entry_id(0x4b2), entry_id(0x4b3)],
        ]
    );
}

/// CPT-16.16: "gives as one write the entries kept before writes were kept of one time, one station
/// and one actor recorded one after the other, and as two those another actor's entry parts".
pub async fn gives_as_one_write_the_older_entries_of_one_time_station_and_actor_recorded_one_after_the_other<
    H: JournalReadingHarness,
>() {
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };
    let older = |id: u128, actor: &Actor| a_change_entry().with_id(entry_id(id)).by(actor).build();
    let harness = H::holding(vec![
        older(0x4e1, &Actor::Person),
        older(0x4e2, &Actor::Person),
        older(0x4e3, &Actor::Person),
        older(0x4e4, &assistant),
        older(0x4e5, &Actor::Person),
        a_change_entry()
            .with_id(entry_id(0x4e6))
            .at(time("2026-03-02T08:31:00Z"))
            .build(),
    ])
    .await;

    let read = writes(
        &harness,
        WritesAsked {
            count: 10,
            before: None,
            actor: None,
            holding: None,
        },
    )
    .await;

    assert_eq!(
        ids_by_write(&read),
        [
            vec![entry_id(0x4e6)],
            vec![entry_id(0x4e5)],
            vec![entry_id(0x4e4)],
            vec![entry_id(0x4e1), entry_id(0x4e2), entry_id(0x4e3)],
        ]
    );
    assert_eq!(read[3].id(), WriteId::new(entry_id(0x4e1)));
}

/// CPT-16.19: "gives only the writes that hold an entry a search found, each whole, counting them
/// alone, before a mark and of an actor as without a search".
pub async fn gives_only_the_writes_holding_an_entry_found_each_whole_counting_them_alone<
    H: JournalReadingHarness,
>() {
    let harness = H::holding(three_writes_and_one_of_an_assistant()).await;
    let all = writes(
        &harness,
        WritesAsked {
            count: 10,
            before: None,
            actor: None,
            holding: None,
        },
    )
    .await;
    let number_of = |write: usize, entry: usize| all[write].entries()[entry].recording_number;
    // The second entry of the write of three, and the first of the assistant's.
    let mut found = vec![number_of(2, 1), number_of(0, 0)];
    found.sort_unstable();
    let person = ActorKey::of(&Actor::Person, example_station());
    let searched = |count: usize, before: Option<i64>| WritesAsked {
        count,
        before,
        actor: None,
        holding: Some(&found),
    };

    let first = writes(&harness, searched(1, None)).await;
    let every = writes(&harness, searched(10, None)).await;
    let of_the_person = writes(
        &harness,
        WritesAsked {
            actor: Some(&person),
            ..searched(10, None)
        },
    )
    .await;
    let before_the_assistant = writes(&harness, searched(10, Some(number_of(0, 0)))).await;
    let none = writes(
        &harness,
        WritesAsked {
            holding: Some(&[]),
            ..searched(10, None)
        },
    )
    .await;

    let of_the_assistant = vec![entry_id(0x4d1), entry_id(0x4d2)];
    let of_three = vec![entry_id(0x4b1), entry_id(0x4b2), entry_id(0x4b3)];
    assert_eq!(
        ids_by_write(&first),
        std::slice::from_ref(&of_the_assistant)
    );
    assert_eq!(ids_by_write(&every), [of_the_assistant, of_three.clone()]);
    assert_eq!(
        ids_by_write(&of_the_person),
        std::slice::from_ref(&of_three)
    );
    assert_eq!(ids_by_write(&before_the_assistant), [of_three]);
    assert_eq!(ids_by_write(&none), Vec::<Vec<Uuid>>::new());
}

/// CPT-16.19: "gives every entry of a kind named, in the order of its recording, with the values it
/// holds of the fields that name its kind, a value before for a deletion, and none of another kind".
pub async fn gives_every_entry_of_a_kind_named_with_the_values_of_the_fields_that_name_it<
    H: JournalReadingHarness,
>() {
    let article = "00000000-0000-4000-8000-0000000000f1";
    let offer = "00000000-0000-4000-8000-0000000000f2";
    let entry = |last: u128, kind: &str, id: &str| {
        a_change_entry().with_id(entry_id(last)).of_object(kind, id)
    };
    let harness = H::holding(vec![
        entry(0x5a1, "article", article)
            .creating([
                FieldChange::created("name", json!("Beurre exemple")),
                FieldChange::created("type", json!("ingredient")),
            ])
            .build(),
        entry(0x5a2, "note", "00000000-0000-4000-8000-0000000000f3")
            .creating([FieldChange::created("name", json!("Note exemple"))])
            .build(),
        entry(0x5a3, "offer", offer)
            .creating([
                FieldChange::created("articleId", json!(article)),
                FieldChange::created("packName", json!("plaque")),
            ])
            .build(),
        entry(0x5a4, "article", article)
            .changing([FieldChange::changed(
                "type",
                json!("ingredient"),
                json!("resale"),
            )])
            .build(),
        entry(0x5a5, "offer", offer)
            .changing([FieldChange::changed(
                "articleId",
                json!(article),
                Value::Null,
            )])
            .build(),
        entry(0x5a6, "article", article)
            .deleting([FieldChange::deleted("name", json!("Beurre exemple"))])
            .build(),
    ])
    .await;
    let mut numbers: Vec<i64> = latest(&harness, latest_of(10))
        .await
        .iter()
        .map(|recorded| recorded.recording_number)
        .collect();
    numbers.reverse();

    let read = harness
        .reading()
        .naming_values(&[
            NamingField {
                object_kind: "article",
                field: "name",
            },
            NamingField {
                object_kind: "offer",
                field: "articleId",
            },
        ])
        .await
        .unwrap_or_else(|e| panic!("the values that name: {e}"));

    let held =
        |at: usize, kind: &str, id: &str, values: Vec<(&str, Option<Value>)>| EntryNamingValues {
            recording_number: numbers[at],
            object_kind: kind.to_string(),
            object_id: id.to_string(),
            values: values
                .into_iter()
                .map(|(field, value)| (field.to_string(), value))
                .collect(),
        };
    assert_eq!(
        read,
        [
            held(
                0,
                "article",
                article,
                vec![("name", Some(json!("Beurre exemple")))]
            ),
            held(2, "offer", offer, vec![("articleId", Some(json!(article)))]),
            held(3, "article", article, vec![]),
            held(4, "offer", offer, vec![("articleId", Some(Value::Null))]),
            held(
                5,
                "article",
                article,
                vec![("name", Some(json!("Beurre exemple")))]
            ),
        ]
    );
}

fn asked(kind: &str, id: &str, field: &str, at_or_before: i64) -> ValueAsked {
    ValueAsked {
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        field: field.to_string(),
        at_or_before,
    }
}

/// CPT-09.2 AC3: "gives the value a field had at an entry, from the latest entry of its object up
/// to it that holds one, a value before for a deletion, in the order asked". An example article,
/// created, changed in another field, renamed, its note removed, deleted. The password, a secret
/// of the TypeScript, is a field no entry holds; (added) a value of every kind is read as it was
/// written, and nothing asked is nothing answered.
pub async fn ac3_gives_the_value_a_field_had_at_an_entry_from_the_latest_entry_of_its_object_up_to_it_that_holds_one_a_value_before_for_a_deletion_in_the_order_asked<
    H: JournalReadingHarness,
>() {
    let article = "00000000-0000-4000-8000-0000000000f9";
    let step = |last: u128| {
        a_change_entry()
            .with_id(entry_id(last))
            .of_object("article", article)
    };
    let weight = json!({ "value": 0.30000000000000004, "tags": ["exemple", { "level": 2 }] });
    let steps = vec![
        step(0x2a1)
            .creating([
                FieldChange::created("name", json!("Beurre exemple")),
                FieldChange::created("note", json!("doux")),
                FieldChange::created("weight", weight.clone()),
            ])
            .build(),
        step(0x2a2)
            .changing([FieldChange::changed(
                "type",
                json!("ingredient"),
                json!("resale"),
            )])
            .build(),
        step(0x2a3)
            .changing([FieldChange::changed(
                "name",
                json!("Beurre exemple"),
                json!("Beurre doux exemple"),
            )])
            .build(),
        step(0x2a4)
            .changing([FieldChange::changed("note", json!("doux"), Value::Null)])
            .build(),
        step(0x2a5)
            .deleting([
                FieldChange::deleted("name", json!("Beurre doux exemple")),
                FieldChange::deleted("note", Value::Null),
            ])
            .build(),
    ];
    let harness = H::holding(steps).await;
    let mut numbers: Vec<i64> = latest(&harness, latest_of(5))
        .await
        .iter()
        .map(|r| r.recording_number)
        .collect();
    numbers.reverse();
    let [created, changed, renamed, note_removed, deleted] = numbers[..] else {
        panic!("five entries were recorded, {} read", numbers.len());
    };
    let at = |field: &str, at_or_before: i64| asked("article", article, field, at_or_before);

    let values = values_at(
        &harness,
        &[
            at("name", renamed),
            at("name", changed),
            at("name", created),
            at("name", created - 1),
            at("name", deleted),
            at("note", note_removed),
            at("note", changed),
            at("password", deleted),
            asked(
                "article",
                "00000000-0000-4000-8000-0000000000fa",
                "name",
                deleted,
            ),
            at("weight", deleted),
        ],
    )
    .await;

    assert_eq!(
        values,
        [
            Some(json!("Beurre doux exemple")),
            Some(json!("Beurre exemple")),
            Some(json!("Beurre exemple")),
            None,
            Some(json!("Beurre doux exemple")),
            Some(Value::Null),
            Some(json!("doux")),
            None,
            None,
            Some(weight),
        ]
    );
    assert_eq!(values_at(&harness, &[]).await, []);
}

/// CPT-09.2 AC3: "gives the value of the object of its kind alone, and the value before of an
/// object whose deletion is its only entry". An article and a supplier that share an identifier,
/// the supplier recorded last, and an article created before the journal, so that its deletion is
/// its only entry.
pub async fn ac3_gives_the_value_of_the_object_of_its_kind_alone_and_the_value_before_of_an_object_whose_deletion_is_its_only_entry<
    H: JournalReadingHarness,
>() {
    let shared = "00000000-0000-4000-8000-0000000000fb";
    let older = "00000000-0000-4000-8000-0000000000fc";
    let recorded = vec![
        a_change_entry()
            .with_id(entry_id(0x2b1))
            .of_object("article", shared)
            .creating([FieldChange::created("name", json!("Beurre exemple"))])
            .build(),
        a_change_entry()
            .with_id(entry_id(0x2b2))
            .of_object("supplier", shared)
            .creating([FieldChange::created("name", json!("Laiterie exemple"))])
            .build(),
        a_change_entry()
            .with_id(entry_id(0x2b3))
            .of_object("article", older)
            .deleting([FieldChange::deleted("name", json!("Crème exemple"))])
            .build(),
    ];
    let harness = H::holding(recorded).await;
    let last = latest(&harness, latest_of(1)).await[0].recording_number;

    let values = values_at(
        &harness,
        &[
            asked("article", shared, "name", last),
            asked("supplier", shared, "name", last),
            asked("article", older, "name", last),
        ],
    )
    .await;

    assert_eq!(
        values,
        [
            Some(json!("Beurre exemple")),
            Some(json!("Laiterie exemple")),
            Some(json!("Crème exemple")),
        ]
    );
}

/// (Added) each entry is read as it was recorded: every actor, every action, every kind of value,
/// the values before too, its station and its time to the nanosecond.
pub async fn gives_each_entry_as_it_was_recorded_every_actor_action_and_value<
    H: JournalReadingHarness,
>() {
    let actors = [
        Actor::Person,
        Actor::Assistant {
            name: "Assistant exemple".to_string(),
        },
        Actor::System {
            name: "import".to_string(),
        },
    ];
    let mut recorded = Vec::new();
    for actor in &actors {
        for change in changes_of_every_kind() {
            let place = recorded.len() as u128;
            recorded.push(
                ChangeEntry::of(
                    entry_id(0x3a0 + place),
                    actor,
                    other_station(),
                    time("2026-03-02T08:30:00.123456789Z"),
                    change,
                )
                .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
            );
        }
    }
    let harness = H::holding(recorded.clone()).await;

    let mut read = entries_of(latest(&harness, latest_of(recorded.len())).await);
    read.reverse();

    assert_eq!(read, recorded);
}

/// CPT-16.9: "gives the undos of the writes asked, and the undos of those undos, each once with
/// the write it undoes, and no other undo".
pub async fn gives_the_undos_of_the_writes_asked_and_of_their_undos_at_any_depth<
    H: JournalReadingHarness,
>() {
    let write = |first: u128| WriteId::new(entry_id(first));
    let of_a_write = |first: u128, last: u128, undoes: Option<u128>| -> Vec<ChangeEntry> {
        (first..=last)
            .map(|id| {
                let built = a_change_entry()
                    .with_id(entry_id(id))
                    .in_write(write(first));
                match undoes {
                    Some(undone) => built.undoing(write(undone)),
                    None => built,
                }
                .build()
            })
            .collect()
    };
    // A price added (0x5a1), undone in a write of two entries (0x5b1), that undo undone (0x5c1);
    // another write (0x5d1) undone (0x5e1), not asked.
    let harness = H::holding(
        [
            of_a_write(0x5a1, 0x5a1, None),
            of_a_write(0x5b1, 0x5b2, Some(0x5a1)),
            of_a_write(0x5c1, 0x5c1, Some(0x5b1)),
            of_a_write(0x5d1, 0x5d1, None),
            of_a_write(0x5e1, 0x5e1, Some(0x5d1)),
        ]
        .concat(),
    )
    .await;

    let mut read = harness
        .reading()
        .undos_of(&[write(0x5a1)])
        .await
        .unwrap_or_else(|e| panic!("the undos: {e}"));
    read.sort_by_key(|pair| pair.undo.uuid());
    let nothing = harness
        .reading()
        .undos_of(&[write(0x5c1)])
        .await
        .unwrap_or_else(|e| panic!("the undos: {e}"));

    assert_eq!(
        read,
        [
            UndoOfAWrite {
                undo: write(0x5b1),
                undone: write(0x5a1),
            },
            UndoOfAWrite {
                undo: write(0x5c1),
                undone: write(0x5b1),
            },
        ]
    );
    assert_eq!(nothing, []);
}

/// CPT-16.11: an asking, an object of the kind asked created (`ChangeEntry::is_an_asking`), is left
/// out of the latest writes, of those a search found, and of the actors and their counts: an
/// assistant that only asked is no actor, and the askings of one that also changed the data are
/// not among its writes. A request changed, its decision, is read as any write.
pub async fn leaves_the_askings_out_of_the_writes_and_of_the_actors<H: JournalReadingHarness>() {
    let asking_by = |last: u128, name: &str| {
        a_change_entry()
            .with_id(entry_id(last))
            .by(&Actor::Assistant {
                name: name.to_string(),
            })
            .of_object(ASKED_OBJECT_KIND, &entry_id(last + 0x100).to_string())
            .creating([FieldChange::created("asks", json!("deletion"))])
            .in_write(WriteId::new(entry_id(last)))
            .build()
    };
    let decided = a_change_entry()
        .with_id(entry_id(0x4f1))
        .of_object(ASKED_OBJECT_KIND, &entry_id(0x5e2).to_string())
        .changing([FieldChange::changed(
            "state",
            json!("waiting"),
            json!("refused"),
        )])
        .in_write(WriteId::new(entry_id(0x4f1)))
        .build();
    let mut entries = three_writes_and_one_of_an_assistant();
    entries.insert(2, asking_by(0x4e1, "Assistant exemple"));
    entries.push(asking_by(0x4e2, "Assistant exemple"));
    entries.push(asking_by(0x4e3, "Assistant qui demande"));
    entries.push(decided);
    let harness = H::holding(entries).await;
    let every = WritesAsked {
        count: 10,
        before: None,
        actor: None,
        holding: None,
    };

    let read = writes(&harness, every).await;
    let actors = harness
        .reading()
        .entry_actors()
        .await
        .unwrap_or_else(|e| panic!("the actors: {e}"));

    assert_eq!(
        ids_by_write(&read),
        [
            vec![entry_id(0x4f1)],
            vec![entry_id(0x4d1), entry_id(0x4d2)],
            vec![entry_id(0x4c1)],
            vec![entry_id(0x4b1), entry_id(0x4b2), entry_id(0x4b3)],
            vec![entry_id(0x4a1), entry_id(0x4a2)],
        ]
    );
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };
    let counted = |actor: ActorKey, write_count: u64| ActorWithItsWrites { actor, write_count };
    assert_eq!(
        actors,
        [
            counted(ActorKey::of(&Actor::Person, example_station()), 4),
            counted(ActorKey::of(&assistant, example_station()), 1),
        ]
    );
}

/// CPT-16.5: "gives the latest entry of each object of the kind asked, whatever the other
/// objects and kinds hold after it, and none for an object without an entry".
pub async fn gives_the_latest_entry_of_each_object_asked_of_its_kind_alone<
    H: JournalReadingHarness,
>() {
    let object = |last: u128| entry_id(last + 0x100).to_string();
    let of = |last: u128, kind: &str, of_object: u128| {
        a_change_entry()
            .with_id(entry_id(last))
            .of_object(kind, &object(of_object))
            .in_write(WriteId::new(entry_id(last)))
            .build()
    };
    let decided = a_change_entry()
        .with_id(entry_id(0x6a3))
        .on(other_station())
        .of_object(ASKED_OBJECT_KIND, &object(0x6a1))
        .changing([FieldChange::changed(
            "state",
            json!("waiting"),
            json!("refused"),
        )])
        .in_write(WriteId::new(entry_id(0x6a3)))
        .build();
    // Two requests asked (0x6a1, 0x6a2), the first refused on another station (0x6a3), then an
    // object of another kind under the identifier of the first (0x6a4).
    let harness = H::holding(vec![
        of(0x6a1, ASKED_OBJECT_KIND, 0x6a1),
        of(0x6a2, ASKED_OBJECT_KIND, 0x6a2),
        decided.clone(),
        of(0x6a4, "recipe", 0x6a1),
    ])
    .await;

    let mut read = harness
        .reading()
        .latest_entries_of_the_objects(
            ASKED_OBJECT_KIND,
            &[object(0x6a1), object(0x6a2), object(0x6a9)],
        )
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));
    read.sort_by_key(|recorded| recorded.recording_number);
    let none = harness
        .reading()
        .latest_entries_of_the_objects(ASKED_OBJECT_KIND, &[])
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));

    assert_eq!(
        entries_of(read),
        [of(0x6a2, ASKED_OBJECT_KIND, 0x6a2), decided]
    );
    assert_eq!(none, []);
}

/// CPT-26.19: "gives the latest entry of each object asked that holds one of the fields, passing
/// over its later entries that hold none, and none for an object no entry of which holds one".
pub async fn gives_the_latest_entry_of_each_object_asked_that_holds_one_of_the_fields<
    H: JournalReadingHarness,
>() {
    let object = |last: u128| entry_id(last + 0x100).to_string();
    let entry = |last: u128, kind: &str, of_object: u128, field: &str| {
        a_change_entry()
            .with_id(entry_id(last))
            .of_object(kind, &object(of_object))
            .changing([FieldChange::changed(field, json!(null), json!("x"))])
            .in_write(WriteId::new(entry_id(last)))
            .build()
    };
    // The article 0x6b1 typed its allergens (0x6b1), then its traces (0x6b2), then was renamed
    // (0x6b3); the article 0x6b4 only renamed; an object of another kind holding the allergens
    // under the identifier of the first (0x6b5).
    let traces = entry(0x6b2, "article", 0x6b1, "traces");
    let harness = H::holding(vec![
        entry(0x6b1, "article", 0x6b1, "allergens"),
        traces.clone(),
        entry(0x6b3, "article", 0x6b1, "name"),
        entry(0x6b4, "article", 0x6b4, "name"),
        entry(0x6b5, "recipe", 0x6b1, "allergens"),
    ])
    .await;

    let read = harness
        .reading()
        .latest_entries_holding(
            "article",
            &[object(0x6b1), object(0x6b4), object(0x6b9)],
            &["allergens", "traces"],
        )
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));
    let none = harness
        .reading()
        .latest_entries_holding("article", &[], &["allergens"])
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));

    assert_eq!(entries_of(read), [traces]);
    assert_eq!(none, []);
}

/// CPT-26.19: "gives the latest entry of each object an entry names as owned by one of the owners,
/// a change that names no owner included, an object removed by its deletion, with its owner".
pub async fn gives_the_latest_entry_of_each_object_owned_by_one_of_the_owners_with_its_owner<
    H: JournalReadingHarness,
>() {
    let owner = |last: u128| entry_id(last + 0x200).to_string();
    let object = |last: u128| entry_id(last + 0x100).to_string();
    let entry = |last: u128, of_object: u128| {
        a_change_entry()
            .with_id(entry_id(last))
            .in_write(WriteId::new(entry_id(last)))
            .of_object("recipe-component", &object(of_object))
    };
    let created = |last: u128, of_object: u128, of_owner: u128| {
        entry(last, of_object)
            .creating([
                FieldChange::created("recipeId", json!(owner(of_owner))),
                FieldChange::created("note", json!("x")),
            ])
            .build()
    };
    // The component 0x6c1 of the recipe 0x6c1 created, then changed (0x6c2, naming no owner);
    // 0x6c3 of the same recipe created, then deleted (0x6c4); 0x6c5 of another recipe; an entry
    // of another kind naming the first recipe (0x6c6).
    let changed = entry(0x6c2, 0x6c1)
        .changing([FieldChange::changed("note", json!("x"), json!("y"))])
        .build();
    let deleted = entry(0x6c4, 0x6c3)
        .deleting([FieldChange::deleted("recipeId", json!(owner(0x6c1)))])
        .build();
    let other_kind = a_change_entry()
        .with_id(entry_id(0x6c6))
        .in_write(WriteId::new(entry_id(0x6c6)))
        .of_object("recipe-step", &object(0x6c6))
        .creating([FieldChange::created("recipeId", json!(owner(0x6c1)))])
        .build();
    let harness = H::holding(vec![
        created(0x6c1, 0x6c1, 0x6c1),
        changed.clone(),
        created(0x6c3, 0x6c3, 0x6c1),
        deleted.clone(),
        created(0x6c5, 0x6c5, 0x6c5),
        other_kind,
    ])
    .await;

    let mut read = harness
        .reading()
        .latest_entries_of_what_is_owned("recipe-component", "recipeId", &[owner(0x6c1)])
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));
    read.sort_by_key(|owned| owned.latest.recording_number);
    let none = harness
        .reading()
        .latest_entries_of_what_is_owned("recipe-component", "recipeId", &[])
        .await
        .unwrap_or_else(|e| panic!("the latest entries: {e}"));

    let owners: Vec<&str> = read.iter().map(|owned| owned.owner.as_str()).collect();
    assert_eq!(owners, [owner(0x6c1), owner(0x6c1)]);
    assert_eq!(
        entries_of(read.into_iter().map(|owned| owned.latest).collect()),
        [changed, deleted]
    );
    assert_eq!(none, []);
}

/// The tests of the cases of the contract, for a harness, in one of two forms: `async` tests under
/// an attribute that runs them (`#[tokio::test] async`), or tests that run each case with a
/// function (`#[test] with at_once`).
#[doc(hidden)]
#[macro_export]
macro_rules! __journal_reading_tests {
    ([$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::reading_contract::$case::<$harness>().await;
            }
        )*
    };
    ([$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::reading_contract::$case::<$harness>());
            }
        )*
    };
}

/// The cases of the contract of the reading of the journal, listed once, as tests for a harness:
/// `journal_reading_contract!(Sqlite, #[tokio::test] async)` or
/// `journal_reading_contract!(InMemory, #[test] with at_once)`.
#[macro_export]
macro_rules! journal_reading_contract {
    ($($form:tt)*) => {
        $crate::__journal_reading_tests!([$($form)*];
            ac1_gives_the_latest_entries_first_as_many_as_asked_each_with_a_recording_number_that_grows_whatever_their_time_and_identifiers,
            ac1_gives_only_the_entries_recorded_before_a_recording_number_when_one_is_given,
            ac2_gives_only_the_entries_of_an_actor_when_one_is_given,
            ac2_gives_the_entries_of_the_system_whatever_the_station_it_acted_on,
            ac2_gives_each_actor_once_the_one_whose_latest_entry_was_recorded_last_first,
            gives_the_latest_writes_first_as_many_as_asked_each_whole_with_its_entries_in_the_order_of_their_recording,
            gives_the_writes_before_a_mark_and_those_of_an_actor_alone,
            gives_as_one_write_the_older_entries_of_one_time_station_and_actor_recorded_one_after_the_other,
            gives_only_the_writes_holding_an_entry_found_each_whole_counting_them_alone,
            gives_every_entry_of_a_kind_named_with_the_values_of_the_fields_that_name_it,
            ac3_gives_the_value_a_field_had_at_an_entry_from_the_latest_entry_of_its_object_up_to_it_that_holds_one_a_value_before_for_a_deletion_in_the_order_asked,
            ac3_gives_the_value_of_the_object_of_its_kind_alone_and_the_value_before_of_an_object_whose_deletion_is_its_only_entry,
            gives_each_entry_as_it_was_recorded_every_actor_action_and_value,
            gives_the_undos_of_the_writes_asked_and_of_their_undos_at_any_depth,
            leaves_the_askings_out_of_the_writes_and_of_the_actors,
            gives_the_latest_entry_of_each_object_asked_of_its_kind_alone,
            gives_the_latest_entry_of_each_object_asked_that_holds_one_of_the_fields,
            gives_the_latest_entry_of_each_object_owned_by_one_of_the_owners_with_its_owner,
        );
    };
}
