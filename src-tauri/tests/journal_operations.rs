//! The operations of the change journal (CPT-09.5 AC3): a page of its changes and its actors, on
//! the journal in memory, then on SQLite as the application composes it; their answers compared as
//! JSON, the shape of the routes of the journal and of its actors of the Node server (removed in
//! CPT-05.9) but for the actor, told apart by its kind; the query the route refused, refused with
//! the field that is wrong; and the types the bindings generate. Examples of a fictional pastry
//! shop. The logo and the colour of the venue changed and undone, said by Activité (CPT-27.25 AC2).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::StationId;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::reading_contract::other_station;
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, a_change_entry};
use comptoir_journal::{Actor, ChangeEntry, ChangeRecorder, FieldChange, Source, WriteId};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{CalendarDay, StationTime};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::assistant_names::AssistantNames;
use comptoir_lib::commands::{
    create_article_inner, list_actors_inner, list_changes_inner, list_shown_changes_inner,
};
use comptoir_lib::contract::{ErrorDto, JournalQuery};
use comptoir_lib::journal::{ImportedStationNames, Journal, JournalPorts};
use comptoir_sqlite::ImportedStation;
use serde_json::{Value, json};
use support::{NOW, OnSqlite, arguments, json_of, unreadable};
use uuid::Uuid;

const ARTICLE: &str = "00000000-0000-4000-8000-0000000000a1";
const SUPPLIER: &str = "00000000-0000-4000-8000-0000000000a2";
const STATION: &str = "01930000-0000-7000-8000-000000000001";

/// The journal in memory, holding the entries of a test, today 2 March 2026 at the example venue,
/// one hour ahead of UTC.
struct InMemory {
    journal: InMemoryWriteUnit<()>,
    station_time: FixedStationTime,
    assistant_names: AssistantNames,
    imported_stations: ImportedStationNames,
}

impl InMemory {
    fn holding(entries: Vec<ChangeEntry>) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            journal: InMemoryWriteUnit::new((), recorder).holding_entries(entries),
            station_time: FixedStationTime::at(time(NOW), 1),
            assistant_names: AssistantNames::default(),
            imported_stations: ImportedStationNames::default(),
        }
    }

    /// The journal, the stations of `imported` brought by imports in that order.
    fn with_imported(mut self, imported: &[ImportedStation]) -> Self {
        self.imported_stations =
            ImportedStationNames::of(imported, example_station(), self.station_time.today());
        self
    }

    fn ports(&self) -> JournalPorts<'_, InMemoryWriteUnit<()>> {
        JournalPorts {
            journal: &self.journal,
            station_time: &self.station_time,
            station: example_station(),
            assistant_names: self.assistant_names.clone(),
            imported_stations: self.imported_stations.clone(),
        }
    }

    /// The page the query asks, as JSON, or its error.
    async fn page(&self, query: Value) -> Result<Value, Value> {
        let query: JournalQuery = arguments(query);
        as_json(list_changes_inner(&self.ports(), query).await)
    }

    /// The page the query asks as the Activité page shows it, as JSON.
    async fn shown(&self, query: Value) -> Value {
        let query: JournalQuery = arguments(query);
        as_json(list_shown_changes_inner(&self.ports(), query).await).expect("the shown page")
    }
}

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn system() -> Actor {
    Actor::System {
        name: "import".to_string(),
    }
}

fn entry_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// An article created by the person at the station at 23:30 the day before at the station, its
/// type changed by an assistant this morning, then a supplier deleted by the system on another
/// station.
fn three_changes() -> Vec<ChangeEntry> {
    vec![
        a_change_entry()
            .with_id(entry_id(0xe1))
            .at(time("2026-03-01T22:30:00Z"))
            .of_object("article", ARTICLE)
            .creating([
                FieldChange::created("name", json!("Beurre exemple")),
                FieldChange::created("type", json!("ingredient")),
            ])
            .build(),
        a_change_entry()
            .with_id(entry_id(0xe2))
            .by(&assistant())
            .at(time("2026-03-02T08:00:00.250Z"))
            .of_object("article", ARTICLE)
            .changing([FieldChange::changed(
                "type",
                json!("ingredient"),
                json!("resale"),
            )])
            .build(),
        a_change_entry()
            .with_id(entry_id(0xe3))
            .by(&system())
            .on(other_station())
            .at(time("2026-03-02T08:15:00Z"))
            .of_object("supplier", SUPPLIER)
            .deleting([
                FieldChange::deleted("name", json!("Laiterie exemple")),
                FieldChange::deleted("note", Value::Null),
            ])
            .build(),
    ]
}

/// An actor among the actors, with its count written and the hue of its badge.
fn counted(actor: Value, count_shown: &str, hue: &str) -> Value {
    json!({ "actor": actor, "countShown": count_shown, "hue": hue })
}

/// The person at a station, said as the screen says it.
fn person_actor(station: &str, said: &str) -> Value {
    json!({
        "kind": "person",
        "key": format!("person:{station}"),
        "station": station,
        "nameShown": said,
    })
}

fn assistant_actor() -> Value {
    json!({
        "kind": "assistant",
        "key": format!("assistant:{STATION}:Assistant exemple"),
        "name": "Assistant exemple",
        "station": STATION,
        "nameShown": "Assistant exemple",
    })
}

fn system_actor() -> Value {
    json!({ "kind": "system", "key": "system:import", "name": "import", "nameShown": "Import" })
}

fn invalid(field: &str, message: &str) -> Value {
    json!({ "kind": "invalid_input", "message": message, "data": { "field": field } })
}

/// AC3, and CPT-09.2 AC1 of the route tests: each change with its actor told apart by its kind,
/// its day and its time at the station, its action, its object named as it was then and its
/// fields as journaled, a value `null` kept and a value none left out; the page with today and
/// yesterday at the station, and no mark on its last page.
#[tokio::test]
async fn ac3_answers_each_change_with_its_actor_told_apart_by_its_kind_its_day_and_its_time_and_the_page_with_today_yesterday_and_next()
 {
    let journal = InMemory::holding(three_changes());

    let page = journal.page(json!({})).await;

    let butter = json!({
        "kind": "article",
        "id": ARTICLE,
        "names": [{ "kind": "article", "id": ARTICLE, "name": "Beurre exemple" }],
    });
    let dairy = json!({
        "kind": "supplier",
        "id": SUPPLIER,
        "names": [{ "kind": "supplier", "id": SUPPLIER, "name": "Laiterie exemple" }],
    });
    let dairy_deleted = json!([
        { "name": "name", "before": "Laiterie exemple" },
        { "name": "note", "before": null },
    ]);
    let butter_changed = json!([{ "name": "type", "before": "ingredient", "after": "resale" }]);
    let butter_created = json!([
        { "name": "name", "after": "Beurre exemple" },
        { "name": "type", "after": "ingredient" },
    ]);
    // Each change is a write of one entry, which it holds.
    let alone = |id: u128, action: &str, object: &Value, fields: &Value| json!([{ "id": entry_id(id).to_string(), "action": action, "object": object, "fields": fields }]);
    assert_eq!(
        page,
        Ok(json!({
            "today": "2026-03-02",
            "yesterday": "2026-03-01",
            "changes": [
                {
                    "id": entry_id(0xe3).to_string(),
                    "write": entry_id(0xe3).to_string(),
                    "happenedAt": "2026-03-02T08:15:00.000Z",
                    "day": "2026-03-02",
                    "time": "09:15",
                    "actor": system_actor(),
                    "action": "deleted",
                    "object": dairy,
                    "fields": dairy_deleted,
                    "source": null,
                    "undoes": null,
                    "undoneBy": null,
                    "entries": alone(0xe3, "deleted", &dairy, &dairy_deleted),
                },
                {
                    "id": entry_id(0xe2).to_string(),
                    "write": entry_id(0xe2).to_string(),
                    "happenedAt": "2026-03-02T08:00:00.250Z",
                    "day": "2026-03-02",
                    "time": "09:00",
                    "actor": assistant_actor(),
                    "action": "changed",
                    "object": butter,
                    "fields": butter_changed,
                    "source": null,
                    "undoes": null,
                    "undoneBy": null,
                    "entries": alone(0xe2, "changed", &butter, &butter_changed),
                },
                {
                    "id": entry_id(0xe1).to_string(),
                    "write": entry_id(0xe1).to_string(),
                    "happenedAt": "2026-03-01T22:30:00.000Z",
                    "day": "2026-03-01",
                    "time": "23:30",
                    "actor": person_actor(STATION, "Ce poste"),
                    "action": "created",
                    "object": butter,
                    "fields": butter_created,
                    "source": null,
                    "undoes": null,
                    "undoneBy": null,
                    "entries": alone(0xe1, "created", &butter, &butter_created),
                },
            ],
            "next": null,
        }))
    );
}

/// CPT-09.2 AC1: fifty changes a page, the mark of the next given as `after`, which answers the
/// rest, with no mark on the last page.
#[tokio::test]
async fn gives_fifty_changes_a_page_and_the_mark_that_asks_for_the_next_ones() {
    let entries = (1..=51)
        .map(|place| {
            a_change_entry()
                .with_id(entry_id(0x100 + place))
                .in_write(WriteId::new(entry_id(0x100 + place)))
                .build()
        })
        .collect();
    let journal = InMemory::holding(entries);

    let first = journal.page(json!({})).await.expect("the first page");
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = journal.page(json!({ "after": next })).await;

    let ids = |page: &Value| -> Vec<String> {
        page["changes"]
            .as_array()
            .expect("the changes")
            .iter()
            .map(|change| change["id"].as_str().expect("an id").to_string())
            .collect()
    };
    let first_ids = ids(&first);
    assert_eq!(
        (first_ids.len(), first_ids[0].clone(), first_ids[49].clone()),
        (
            50,
            entry_id(0x100 + 51).to_string(),
            entry_id(0x100 + 2).to_string()
        )
    );
    let second = second.expect("the second page");
    assert_eq!(
        (ids(&second), second["next"].clone()),
        (vec![entry_id(0x101).to_string()], Value::Null)
    );
}

/// CPT-09.3 AC2 and CPT-09.2 AC2: each actor once, the latest to act first, told apart by its
/// kind, each with the key that lists its changes alone.
#[tokio::test]
async fn lists_each_actor_once_with_the_key_that_lists_its_changes_alone() {
    let journal = InMemory::holding(three_changes());

    let actors = as_json(list_actors_inner(&journal.ports()).await);

    assert_eq!(
        actors,
        Ok(json!({ "actors": [
            counted(system_actor(), "1", "grey"),
            counted(assistant_actor(), "1", "blue"),
            counted(person_actor(STATION, "Ce poste"), "1", "slate"),
        ], "countShown": "3" }))
    );
    for (actor, id) in [
        (system_actor(), 0xe3),
        (assistant_actor(), 0xe2),
        (person_actor(STATION, "Ce poste"), 0xe1),
    ] {
        let page = journal
            .page(json!({ "actor": actor["key"] }))
            .await
            .expect("the page of the actor");
        let listed: Vec<&Value> = page["changes"]
            .as_array()
            .expect("the changes")
            .iter()
            .map(|change| &change["id"])
            .collect();
        assert_eq!(listed, [&json!(entry_id(id).to_string())], "{actor}");
    }
}

/// CPT-09.6 AC2 and CPT-33 of the acceptance of 0.3.0-rc.2: the person at the station of the
/// application is said `Ce poste`, the person of a station an import brought by the day of that
/// import, `Import du 20 févr.`, in a change as among the actors, one actor per station; an
/// assistant and the system keep their names.
#[tokio::test]
async fn says_the_person_at_this_station_ce_poste_and_the_person_of_another_by_the_day_of_its_import()
 {
    let mut entries = three_changes();
    entries.push(
        a_change_entry()
            .with_id(entry_id(0xe4))
            .on(other_station())
            .at(time("2026-03-02T08:30:00Z"))
            .of_object("article", ARTICLE)
            .changing([FieldChange::changed(
                "name",
                json!("Beurre exemple"),
                json!("Beurre doux exemple"),
            )])
            .build(),
    );
    let journal = InMemory::holding(entries).with_imported(&[ImportedStation {
        station: other_station(),
        imported_on: Some(day("2026-02-20")),
    }]);
    let other = "01930000-0000-7000-8000-000000000002";

    let page = journal.page(json!({})).await.expect("the page");
    let actors = as_json(list_actors_inner(&journal.ports()).await);

    let said: Vec<&Value> = page["changes"]
        .as_array()
        .expect("the changes")
        .iter()
        .map(|change| &change["actor"])
        .collect();
    assert_eq!(
        said,
        [
            &person_actor(other, "Import du 20 févr."),
            &system_actor(),
            &assistant_actor(),
            &person_actor(STATION, "Ce poste"),
        ]
    );
    assert_eq!(
        actors,
        Ok(json!({ "actors": [
            counted(person_actor(other, "Import du 20 févr."), "1", "slate"),
            counted(system_actor(), "1", "grey"),
            counted(assistant_actor(), "1", "blue"),
            counted(person_actor(STATION, "Ce poste"), "1", "slate"),
        ], "countShown": "4" }))
    );
}

/// CPT-25.11 AC1 and CPT-25.22 AC3: each actor with the number of its changes written, and every
/// change counted for the chip Tout; the person of every station in `slate`, an assistant in
/// `blue`. Two changes by this station, one by another, three by the assistant.
#[tokio::test]
async fn cpt_25_11_ac1_each_actor_has_its_count_written_and_every_station_the_hue_slate() {
    let other = "01930000-0000-7000-8000-000000000002";
    let entries: Vec<ChangeEntry> = [
        (0xf1, Who::ThisStation),
        (0xf2, Who::Assistant),
        (0xf3, Who::OtherStation),
        (0xf4, Who::Assistant),
        (0xf5, Who::ThisStation),
        (0xf6, Who::Assistant),
    ]
    .into_iter()
    .map(|(id, who)| {
        let entry = a_change_entry()
            .with_id(entry_id(id))
            .of_object("article", ARTICLE)
            .changing([FieldChange::changed(
                "name",
                json!("Beurre exemple"),
                json!("Beurre doux exemple"),
            )]);
        match who {
            Who::ThisStation => entry,
            Who::OtherStation => entry.on(other_station()),
            Who::Assistant => entry.by(&assistant()),
        }
        .build()
    })
    .collect();
    let journal = InMemory::holding(entries);

    let actors = as_json(list_actors_inner(&journal.ports()).await);

    assert_eq!(
        actors,
        Ok(json!({ "actors": [
            counted(assistant_actor(), "3", "blue"),
            counted(person_actor(STATION, "Ce poste"), "2", "slate"),
            counted(person_actor(other, "Données importées"), "1", "slate"),
        ], "countShown": "6" }))
    );
}

/// Who records a change of the example of CPT-25.11.
#[derive(Clone, Copy)]
enum Who {
    ThisStation,
    OtherStation,
    Assistant,
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day")
}

/// CPT-33 of the acceptance of 0.3.0-rc.2: each station an import brought is named by the day of
/// its import, the year written when it is not this year's; two of one day are told apart by the
/// order they were brought, not by their identifiers, `(2)` for the second; the stations brought
/// before the day was recorded are said `Données importées`, numbered the same way; this station,
/// recorded by the import of a file that had imported it, stays `Ce poste` and takes no number.
#[test]
fn names_each_station_an_import_brought_by_the_day_of_its_import_then_its_place() {
    let station = |last: u128| {
        StationId::new(Uuid::from_u128(
            0x0193_0000_0000_7000_8000_0000_0000_0000 | last,
        ))
    };
    let brought = |last: u128, on: Option<&str>| ImportedStation {
        station: station(last),
        imported_on: on.map(day),
    };
    let names = ImportedStationNames::of(
        &[
            brought(0xa4, None),
            brought(0xa3, Some("2026-02-20")),
            brought(0x01, Some("2026-02-20")),
            brought(0xa2, Some("2026-02-20")),
            brought(0xa1, None),
            brought(0xa5, Some("2025-12-20")),
            brought(0xa6, Some("2026-03-01")),
        ],
        example_station(),
        day("2026-03-02"),
    );

    let said: Vec<String> = [0xa4, 0xa3, 0x01, 0xa2, 0xa1, 0xa5, 0xa6]
        .into_iter()
        .map(|last| names.person_shown(station(last), example_station()))
        .collect();

    assert_eq!(
        said,
        [
            "Données importées",
            "Import du 20 févr.",
            "Ce poste",
            "Import du 20 févr. (2)",
            "Données importées (2)",
            "Import du 20 déc. 2025",
            "Import du 1er mars",
        ]
    );
}

/// CPT-09.2 AC1 and the route tests of the key of an actor: a mark that is no recording number as
/// a page writes it, and a key that names no actor (no station, a name with U+0000, a line break
/// or a zero width space, longer than any key), refused with the field that is wrong; the actor
/// first, as the route listed it.
#[tokio::test]
async fn refuses_a_mark_or_a_key_the_route_refused_with_the_field_that_is_wrong() {
    let journal = InMemory::holding(three_changes());
    let mark = "The mark of the next page is the one a page gave as its next: a whole number \
                above zero of at most 18 digits.";
    let key = "The key of an actor names no actor of the journal: it is person:<station>, \
               assistant:<station>:<name> or system:<name>, as a listing gives it.";

    for (what, query, refusal) in [
        (
            "a negative mark",
            json!({ "after": "-1" }),
            invalid("after", mark),
        ),
        (
            "a mark of zero",
            json!({ "after": "0" }),
            invalid("after", mark),
        ),
        (
            "a mark with a leading zero",
            json!({ "after": "012" }),
            invalid("after", mark),
        ),
        (
            "a mark with an exponent",
            json!({ "after": "1e3" }),
            invalid("after", mark),
        ),
        (
            "an empty mark",
            json!({ "after": "" }),
            invalid("after", mark),
        ),
        (
            "a mark of 19 digits",
            json!({ "after": "1".repeat(19) }),
            invalid("after", mark),
        ),
        (
            "a key whose station is no identifier",
            json!({ "actor": "person:NOT-AN-IDENTIFIER" }),
            invalid("actor", key),
        ),
        (
            "a key whose name holds U+0000",
            json!({ "actor": "system:\u{0}" }),
            invalid("actor", key),
        ),
        (
            "a key whose name holds a line break",
            json!({ "actor": format!("assistant:{STATION}:Assistant\nexemple") }),
            invalid("actor", key),
        ),
        (
            "a key whose name holds a zero width space",
            json!({ "actor": "system:import\u{200B}" }),
            invalid("actor", key),
        ),
        (
            "a key longer than any key",
            json!({ "actor": format!("system:{}", "a".repeat(141)) }),
            invalid(
                "actor",
                "Too big: expected string to have <=147 characters.",
            ),
        ),
        (
            "a wrong key and a wrong mark",
            json!({ "actor": "nobody", "after": "-1" }),
            invalid("actor", key),
        ),
    ] {
        assert_eq!(journal.page(query).await, Err(refusal), "{what}");
    }
    assert_eq!(
        journal.page(json!({ "after": "9".repeat(18) })).await,
        journal.page(json!({})).await,
        "the greatest mark"
    );
}

/// What the types of the bindings refuse is refused as the arguments are read, before any
/// operation runs: a property the query does not name, a mark or a key given as `null`, a mark
/// given as a number.
#[test]
fn refuses_before_any_operation_what_the_types_of_the_bindings_refuse() {
    for (what, query) in [
        ("a property the query does not name", json!({ "page": "2" })),
        ("an actor given as null", json!({ "actor": null })),
        ("a mark given as null", json!({ "after": null })),
        ("a mark given as a number", json!({ "after": 2 })),
    ] {
        assert!(unreadable::<JournalQuery>(query), "{what}");
    }
}

/// On SQLite, as the application composes it: an article created by the person at the station is
/// the first change, by the person at this station, today.
#[tokio::test]
async fn lists_on_sqlite_the_change_the_person_at_the_station_just_made() {
    let station = OnSqlite::new().await;
    let creation =
        arguments(json!({ "name": "Beurre exemple", "type": "ingredient", "unit": "gram" }));
    let article = create_article_inner(&station.ports().await, creation)
        .await
        .expect("the article");
    let station_of_the_writes = station
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let station_id = station_of_the_writes.uuid().to_string();
    let journal = Journal::on(
        &station.database,
        station_of_the_writes,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );

    let page = as_json(
        list_changes_inner(
            &journal.ports().await.expect("the ports"),
            arguments(json!({})),
        )
        .await,
    )
    .expect("the page");
    let actors = as_json(list_actors_inner(&journal.ports().await.expect("the ports")).await);

    let first = &page["changes"][0];
    assert_eq!(
        (
            &first["actor"],
            &first["action"],
            &first["object"]["names"],
            &first["day"],
            &page["today"],
        ),
        (
            &person_actor(&station_id, "Ce poste"),
            &json!("created"),
            &json!([{ "kind": "article", "id": article.id, "name": "Beurre exemple" }]),
            &json!("2026-03-02"),
            &json!("2026-03-02"),
        )
    );
    assert_eq!(
        actors,
        Ok(json!({
            "actors": [counted(person_actor(&station_id, "Ce poste"), "1", "slate")],
            "countShown": "1",
        }))
    );
}

/// CPT-33 of the acceptance of 0.3.0-rc.2: on SQLite, the journal names the person of a station
/// an import brought by the day the database recorded for it, read at each call.
#[tokio::test]
async fn names_on_sqlite_a_station_an_import_brought_by_the_day_recorded() {
    let station = OnSqlite::new().await;
    let this_station = station
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let other = "01930000-0000-7000-8000-000000000002";
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields, write_id) VALUES \
         ('00000000-0000-4000-8000-0000000000e1', '2026-02-20T08:00:00.000000000Z', ?1, \
          'person', NULL, 'recipe', 'recette-exemple', 'changed', '[]', \
          '00000000-0000-4000-8000-0000000000e1')",
    )
    .bind(other)
    .execute(station.database.pool())
    .await
    .expect("the entry of the other station");
    let journal = Journal::on(
        &station.database,
        this_station,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let before = as_json(list_actors_inner(&journal.ports().await.expect("the ports")).await);
    sqlx::query(
        "INSERT INTO imported_station (id, imported_on, place) VALUES (?1, '2026-02-20', 1)",
    )
    .bind(other)
    .execute(station.database.pool())
    .await
    .expect("the station brought");

    let after = as_json(list_actors_inner(&journal.ports().await.expect("the ports")).await);

    let shown = |actors: Result<Value, Value>| actors.expect("the actors")["actors"][0].clone();
    assert_eq!(
        shown(before),
        counted(person_actor(other, "Données importées"), "1", "slate")
    );
    assert_eq!(
        shown(after),
        counted(person_actor(other, "Import du 20 févr."), "1", "slate")
    );
}

/// AC3: the bindings type the actor as the operations answer it, a union told apart by its kind,
/// and the page as the Activité page is answered it (CPT-23.10): its days, each with its heading
/// and its changes written, its next and the count it adds.
#[cfg(feature = "desktop")]
#[test]
fn ac3_the_bindings_type_the_actor_as_a_union_told_apart_by_its_kind_and_the_shown_page_with_its_days_next_and_count()
 {
    let folder = tempfile::TempDir::new().expect("a temporary folder");
    let path = folder.path().join("bindings.ts");
    comptoir_lib::commands::export_bindings(&path).expect("the bindings are generated");
    let bindings = std::fs::read_to_string(&path).expect("the generated bindings");
    let declaration = |name: &str| -> String {
        let start = bindings
            .find(&format!("export type {name} ="))
            .unwrap_or_else(|| panic!("the bindings declare no {name}"));
        let rest = &bindings[start..];
        let end = rest.find(";\n\n").unwrap_or(rest.len());
        rest[..end]
            .lines()
            .filter(|line| {
                let line = line.trim_start();
                !(line.starts_with("/**") || line.starts_with('*'))
            })
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" ")
    };

    assert_eq!(
        declaration("JournalActor"),
        "export type JournalActor = { kind: \"person\"; key: string; station: string; \
         nameShown: string } | \
         { kind: \"assistant\"; key: string; name: string; station: string; nameShown: string } | \
         { kind: \"system\"; key: string; name: string; nameShown: string }"
    );
    assert_eq!(
        declaration("ShownJournalPage"),
        "export type ShownJournalPage = { days: ShownJournalDay[], next: string | null, \
         addedShown: string | null, }"
    );
    assert_eq!(
        declaration("ShownJournalDay"),
        "export type ShownJournalDay = { headingShown: string, continued: boolean, changes: \
         ShownJournalChange[], }"
    );
    assert!(
        declaration("ShownJournalChange").contains(
            "time: string, actor: JournalActor, action: JournalAction, said: JournalSaid, \
             namesShown: JournalNamesShown, detailShown: string | null,"
        ),
        "{}",
        declaration("ShownJournalChange")
    );
}

// CPT-23.10: the page as the Activité page shows it, every text written by the core. French puts
// a narrow space that never breaks before a colon and inside quotation marks, and a space that
// never breaks before the symbol of the euro.
const NARROW: &str = "\u{202F}";
const OFFER: &str = "00000000-0000-4000-8000-0000000000a3";
const RECIPE: &str = "00000000-0000-4000-8000-0000000000a4";
const COMPONENT: &str = "00000000-0000-4000-8000-0000000000a5";
const STEP: &str = "00000000-0000-4000-8000-0000000000a6";
const PRICE: &str = "00000000-0000-4000-8000-0000000000a7";
const VARIANT: &str = "00000000-0000-4000-8000-0000000000a8";

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn quantity(numerator: &str, unit: &str) -> Value {
    json!({ "value": ratio(numerator, "1"), "unit": unit })
}

/// Entries recorded in their order, a minute apart from 08:00 at UTC on the day given.
fn entries_on(
    day: &str,
    first: u128,
    changes: Vec<(&str, &str, Vec<FieldChange>, &str)>,
) -> Vec<ChangeEntry> {
    changes
        .into_iter()
        .zip(0..)
        .map(|((kind, id, fields, action), minute)| {
            let entry = a_change_entry()
                .with_id(entry_id(first + minute))
                .at(time(&format!("{day}T08:{minute:02}:00Z")))
                .of_object(kind, id);
            match action {
                "created" => entry.creating(fields),
                "deleted" => entry.deleting(fields),
                _ => entry.changing(fields),
            }
            .build()
        })
        .collect()
}

/// The changes of the page, latest first, whatever their day: each one's field `name`.
fn every(page: &Value, name: &str) -> Vec<Value> {
    page["days"]
        .as_array()
        .expect("the days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("the changes").clone())
        .map(|change| change[name].clone())
        .collect()
}

/// An article and a supplier named, an offer of one by the other: what a price is named by.
fn the_butter_of_the_dairy() -> Vec<(&'static str, &'static str, Vec<FieldChange>, &'static str)> {
    vec![
        (
            "article",
            ARTICLE,
            vec![FieldChange::created("name", json!("Beurre doux 82 %"))],
            "created",
        ),
        (
            "supplier",
            SUPPLIER,
            vec![FieldChange::created("name", json!("Laiterie exemple"))],
            "created",
        ),
        (
            "offer",
            OFFER,
            vec![
                FieldChange::created("articleId", json!(ARTICLE)),
                FieldChange::created("supplierId", json!(SUPPLIER)),
            ],
            "created",
        ),
    ]
}

/// AC1: an article's price and the day it applies from, a component's quantity in pieces and its
/// loss, a recipe's yield in pieces with its noun and a step's time, each written as the page wrote
/// them: the amount to the cent, the day short, the pieces with their plural or their noun, the
/// percentage to one decimal, the minutes.
#[tokio::test]
async fn ac1_writes_each_value_before_and_after_as_the_page_wrote_it() {
    let mut changes = the_butter_of_the_dairy();
    changes.extend([
        (
            "purchase-price",
            PRICE,
            vec![
                FieldChange::created("offerId", json!(OFFER)),
                FieldChange::created("date", json!("2026-03-02")),
                FieldChange::created("amount", ratio("47", "5")),
            ],
            "created",
        ),
        (
            "recipe",
            RECIPE,
            vec![
                FieldChange::created("name", json!("Financier")),
                FieldChange::created("yield", quantity("24", "piece")),
                FieldChange::created("yieldNoun", json!("financiers")),
            ],
            "created",
        ),
        (
            "recipe-component",
            COMPONENT,
            vec![
                FieldChange::changed("recipeId", json!(RECIPE), json!(RECIPE)),
                FieldChange::changed("articleId", json!(ARTICLE), json!(ARTICLE)),
                FieldChange::changed("quantity", quantity("1", "piece"), quantity("3", "piece")),
                FieldChange::changed("loss", ratio("5", "1"), ratio("15", "2")),
            ],
            "changed",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::changed("recipeId", json!(RECIPE), json!(RECIPE)),
                FieldChange::changed("workingTime", json!(20), json!(1500)),
                FieldChange::changed("restingTime", Value::Null, json!(5)),
                FieldChange::changed("position", json!(2), json!(2)),
            ],
            "changed",
        ),
    ]);
    let journal = InMemory::holding(entries_on("2026-03-02", 0x200, changes));

    let page = journal.shown(json!({})).await;

    assert_eq!(
        every(&page, "detailShown")[..4],
        [
            json!(format!(
                "\u{C9}tape 2{NARROW}: Travail{NARROW}: 20 min devient 1500 min, Repos{NARROW}: rien devient 5 min."
            )),
            json!(format!(
                "Beurre doux 82 %{NARROW}: 1 pi\u{E8}ce devient 3 pi\u{E8}ces, Perte{NARROW}: 5,0\u{A0}% devient 7,5\u{A0}%."
            )),
            json!(format!("Rendement{NARROW}: 24 financiers.")),
            json!(format!(
                "Laiterie exemple{NARROW}: 9,40\u{A0}\u{20AC}, \u{E0} partir du 2 mars 2026."
            )),
        ]
    );
}

/// CPT-26.18 AC2: the weight of a piece after baking typed, then given up, and the mark without
/// nutrition values set, each said on its line, `Poids après cuisson` and `Valeurs
/// nutritionnelles`.
#[tokio::test]
async fn cpt_26_18_ac2_says_the_weight_after_baking_and_the_mark_without_nutrition_values_on_their_lines()
 {
    let mut changes = vec![(
        "recipe",
        RECIPE,
        vec![
            FieldChange::created("name", json!("Paris-brest exemple")),
            FieldChange::created("yield", quantity("10", "piece")),
            FieldChange::created("yieldNoun", json!("pi\u{E8}ces")),
        ],
        "created",
    )];
    changes.extend([
        (
            "recipe",
            RECIPE,
            vec![FieldChange::changed(
                "pieceWeightAfterBaking",
                Value::Null,
                quantity("70", "gram"),
            )],
            "changed",
        ),
        (
            "recipe",
            RECIPE,
            vec![
                FieldChange::changed(
                    "pieceWeightAfterBaking",
                    quantity("70", "gram"),
                    Value::Null,
                ),
                FieldChange::changed("withoutNutritionValues", json!(false), json!(true)),
            ],
            "changed",
        ),
    ]);
    let journal = InMemory::holding(entries_on("2026-03-02", 0x280, changes));

    let page = journal.shown(json!({})).await;

    assert_eq!(
        every(&page, "detailShown")[..2],
        [
            json!(format!(
                "Poids apr\u{E8}s cuisson{NARROW}: 70 g devient rien, Valeurs nutritionnelles{NARROW}: tir\u{E9}es des composants devient aucune."
            )),
            json!(format!(
                "Poids apr\u{E8}s cuisson{NARROW}: rien devient 70 g."
            )),
        ]
    );
}

/// A name of the article changed, as many times as given.
fn renames(count: usize) -> Vec<(&'static str, &'static str, Vec<FieldChange>, &'static str)> {
    (0..count)
        .map(|_| {
            (
                "article",
                ARTICLE,
                vec![FieldChange::changed("name", json!("A"), json!("B"))],
                "changed",
            )
        })
        .collect()
}

/// AC2 and AC4: the changes grouped by their day, the latest first, today and yesterday by their
/// words and an earlier day written; a page that ends inside a day continues it on the next, which
/// says how many changes it adds with their plural; a page that starts on a new day does not.
#[tokio::test]
async fn ac2_groups_the_changes_by_day_today_and_yesterday_by_their_words_and_continues_a_day_a_page_ended_inside()
 {
    let mut entries = entries_on("2026-02-27", 0x300, renames(2));
    entries.extend(entries_on("2026-03-01", 0x310, renames(12)));
    entries.extend(entries_on("2026-03-02", 0x330, renames(40)));
    let journal = InMemory::holding(entries);

    let first = journal.shown(json!({})).await;
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = journal.shown(json!({ "after": next })).await;

    let days = |page: &Value| -> Vec<(Value, Value, usize)> {
        page["days"]
            .as_array()
            .expect("the days")
            .iter()
            .map(|day| {
                (
                    day["headingShown"].clone(),
                    day["continued"].clone(),
                    day["changes"].as_array().expect("the changes").len(),
                )
            })
            .collect()
    };
    assert_eq!(
        (days(&first), &first["addedShown"]),
        (
            vec![
                (json!("Aujourd'hui"), json!(false), 40),
                (json!("Hier"), json!(false), 10)
            ],
            &Value::Null
        )
    );
    assert_eq!(
        (days(&second), &second["addedShown"], &second["next"]),
        (
            vec![
                (json!("Hier"), json!(true), 2),
                (json!("27 f\u{E9}vr. 2026"), json!(false), 2)
            ],
            &json!("4 modifications de plus."),
            &Value::Null
        )
    );
}

/// AC2 and AC4: a page whose first change is of another day than the last of the page before
/// starts that day, and one change added is said in the singular.
#[tokio::test]
async fn ac2_a_page_that_starts_on_another_day_than_the_page_before_ended_does_not_continue_it() {
    let mut entries = entries_on("2026-03-01", 0x400, renames(1));
    entries.extend(entries_on("2026-03-02", 0x410, renames(50)));
    let journal = InMemory::holding(entries);

    let first = journal.shown(json!({})).await;
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = journal.shown(json!({ "after": next })).await;

    assert_eq!(
        (
            &second["days"][0]["headingShown"],
            &second["days"][0]["continued"],
            &second["addedShown"]
        ),
        (
            &json!("Hier"),
            &json!(false),
            &json!("1 modification de plus.")
        )
    );
}

/// AC3: a value of a shape its field does not have, as a journal written by an earlier version may
/// hold, is said by nothing rather than by a wrong one: `rien` beside a value said, the field left
/// out when neither is, the heading alone when no field is said.
#[tokio::test]
async fn ac3_says_nothing_of_a_value_of_a_shape_its_field_does_not_have() {
    let changes = vec![
        (
            "article",
            ARTICLE,
            vec![
                FieldChange::changed("type", json!("resale"), json!("ingredient")),
                FieldChange::changed("unit", json!("barrel"), json!(3)),
                FieldChange::changed(
                    "pieceWeight",
                    quantity("1", "barrel"),
                    json!({ "value": 3 }),
                ),
            ],
            "changed",
        ),
        (
            "purchase-price",
            PRICE,
            vec![
                FieldChange::created("date", json!("2026-02-30")),
                FieldChange::created("amount", json!(9.4)),
            ],
            "created",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::created("workingTime", json!("25")),
                FieldChange::created("restingTime", json!(0)),
                FieldChange::created("position", json!(3)),
            ],
            "created",
        ),
        (
            "offer",
            OFFER,
            vec![FieldChange::changed(
                "isPreferred",
                json!("yes"),
                json!(true),
            )],
            "changed",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-03-02", 0x500, changes));

    let page = journal.shown(json!({})).await;

    assert_eq!(
        every(&page, "detailShown"),
        [
            json!(format!("Retenue{NARROW}: rien devient oui.")),
            json!("\u{C9}tape 3."),
            json!("sans nom."),
            json!("rien devient Ingr\u{E9}dient."),
        ]
    );
}

/// AC4: a step deleted at the fourth place headed by its place, a detail that ends with a closing
/// quotation taking no period, and a component whose article no entry named said `sans nom`, each
/// change with the sentences of its kind.
#[tokio::test]
async fn ac4_writes_the_heading_of_a_step_the_period_of_a_detail_and_sans_nom() {
    let changes = vec![
        (
            "recipe",
            RECIPE,
            vec![FieldChange::created("name", json!("Flan vanille"))],
            "created",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::deleted("recipeId", json!(RECIPE)),
                FieldChange::deleted("text", json!("Laisser ti\u{E9}dir avant de d\u{E9}mouler.")),
                FieldChange::deleted("workingTime", Value::Null),
                FieldChange::deleted("position", json!(4)),
            ],
            "deleted",
        ),
        (
            "recipe-component",
            COMPONENT,
            vec![
                FieldChange::created("recipeId", json!(RECIPE)),
                FieldChange::created("articleId", json!(ARTICLE)),
                FieldChange::created("quantity", quantity("550", "gram")),
            ],
            "created",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-03-02", 0x600, changes));

    let page = journal.shown(json!({})).await;

    let names = |recipe: &str, component: &str| {
        json!({
            "name": "sans nom",
            "article": component,
            "supplier": "sans nom",
            "recipe": recipe,
            "component": component,
            "charge": "sans nom",
            "channel": "sans nom",
            "product": "sans nom",
        })
    };
    assert_eq!(
        (
            every(&page, "said"),
            every(&page, "namesShown")[..2].to_vec(),
            every(&page, "detailShown")[..2].to_vec()
        ),
        (
            vec![json!("component"), json!("step"), json!("recipe")],
            vec![
                names("Flan vanille", "sans nom"),
                names("Flan vanille", "sans nom")
            ],
            vec![
                json!("550 g."),
                json!(format!(
                    "\u{C9}tape 4{NARROW}: \u{AB}{NARROW}Laisser ti\u{E9}dir avant de d\u{E9}mouler.{NARROW}\u{BB}"
                )),
            ]
        )
    );
}

/// A variant is said by its kind, named by its article, its own name said by its detail; an offer
/// that becomes the preferred one of its variant, and a line that asks for a variant, say so.
#[tokio::test]
async fn a_variant_is_said_named_by_its_article_and_a_line_that_asks_for_one_says_it() {
    let changes = vec![
        (
            "article",
            ARTICLE,
            vec![FieldChange::created("name", json!("Chocolat noir exemple"))],
            "created",
        ),
        (
            "variant",
            VARIANT,
            vec![
                FieldChange::created("articleId", json!(ARTICLE)),
                FieldChange::created("name", json!("70 %")),
                FieldChange::created("pieceWeight", Value::Null),
                FieldChange::created("litreWeight", Value::Null),
            ],
            "created",
        ),
        (
            "offer",
            OFFER,
            vec![FieldChange::changed(
                "isPreferredInVariant",
                json!(false),
                json!(true),
            )],
            "changed",
        ),
        (
            "recipe-component",
            COMPONENT,
            vec![FieldChange::changed(
                "variantId",
                Value::Null,
                json!(VARIANT),
            )],
            "changed",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-03-02", 0x680, changes));

    let page = journal.shown(json!({})).await;

    let said = every(&page, "said");
    let details = every(&page, "detailShown");
    assert_eq!(said[2], json!("variant"));
    assert_eq!(
        every(&page, "namesShown")[2]["article"],
        json!("Chocolat noir exemple")
    );
    assert_eq!(
        details[..3].to_vec(),
        [
            json!(format!(
                "sans nom{NARROW}: Variante{NARROW}: toute variante devient une variante retenue."
            )),
            json!(format!(
                "Retenue dans sa variante{NARROW}: non devient oui."
            )),
            json!(format!("Nom{NARROW}: 70 %.")),
        ]
    );
}

/// AC2: the day of a change is its day at the station, not in UTC: two changes of the same day in
/// UTC, at 22:30 and 23:30, are at 23:30 and 00:30 at the venue an hour ahead, so a page that ends
/// on the second is not continued by the next, which starts on the first.
#[tokio::test]
async fn ac2_groups_by_the_day_at_the_station_across_midnight_there_on_either_side_of_a_page_edge()
{
    let entry = |number: u128, at: &str| {
        a_change_entry()
            .with_id(entry_id(number))
            .in_write(WriteId::new(entry_id(number)))
            .at(time(at))
            .of_object("article", ARTICLE)
            .changing([FieldChange::changed("name", json!("A"), json!("B"))])
            .build()
    };
    let mut entries = vec![entry(0x700, "2026-02-28T22:30:00Z")];
    entries.extend((1..=50).map(|number| entry(0x700 + number, "2026-02-28T23:30:00Z")));
    let journal = InMemory::holding(entries);

    let first = journal.shown(json!({})).await;
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = journal.shown(json!({ "after": next })).await;

    let days = |page: &Value| -> Vec<(Value, Value)> {
        page["days"]
            .as_array()
            .expect("the days")
            .iter()
            .map(|day| (day["headingShown"].clone(), day["continued"].clone()))
            .collect()
    };
    assert_eq!(
        (days(&first), days(&second)),
        (
            vec![(json!("Hier"), json!(false))],
            vec![(json!("28 f\u{E9}vr. 2026"), json!(false))]
        )
    );
    assert_eq!(second["days"][0]["changes"][0]["time"], json!("23:30"));
}

/// AC4: a detail that ends with a punctuation of its own, a period, an exclamation or a question
/// mark or an ellipsis, takes no period; one that ends otherwise takes one.
#[tokio::test]
async fn ac4_a_detail_that_ends_with_its_own_punctuation_takes_no_period() {
    let notes = [
        "Livrer le matin.",
        "Fragile\u{A0}!",
        "Livrer quand\u{A0}?",
        "\u{C0} suivre\u{2026}",
        "Livrer le matin",
    ];
    let changes = notes
        .iter()
        .map(|note| {
            (
                "supplier",
                SUPPLIER,
                vec![
                    FieldChange::created("name", json!("Laiterie exemple")),
                    FieldChange::created("note", json!(note)),
                ],
                "created",
            )
        })
        .collect();
    let journal = InMemory::holding(entries_on("2026-03-02", 0x800, changes));

    let page = journal.shown(json!({})).await;

    let said: Vec<Value> = notes
        .iter()
        .rev()
        .map(|note| {
            let ends_itself = !note.ends_with('n');
            json!(format!(
                "Note{NARROW}: {note}{}",
                if ends_itself { "" } else { "." }
            ))
        })
        .collect();
    assert_eq!(every(&page, "detailShown"), said);
}

/// AC2 and AC4 on SQLite, as the application composes it: fifty-one articles created by the person
/// at the station this morning; the page after the mark of the first continues today and says the
/// one change it adds.
#[tokio::test]
async fn ac2_on_sqlite_a_page_after_a_mark_continues_the_day_and_says_the_change_it_adds() {
    let station = OnSqlite::new().await;
    for number in 1..=51 {
        let creation = arguments(json!({
            "name": format!("Article exemple {number:02}"),
            "type": "ingredient",
            "unit": "gram",
        }));
        create_article_inner(&station.ports().await, creation)
            .await
            .expect("the article");
    }
    let station_of_the_writes = station
        .database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let journal = Journal::on(
        &station.database,
        station_of_the_writes,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let shown = |query: Value| {
        let journal = &journal;
        async move {
            as_json(
                list_shown_changes_inner(
                    &journal.ports().await.expect("the ports"),
                    arguments(query),
                )
                .await,
            )
            .expect("the shown page")
        }
    };

    let first = shown(json!({})).await;
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = shown(json!({ "after": next })).await;

    assert_eq!(
        (
            &first["days"][0]["headingShown"],
            first["days"][0]["changes"].as_array().map(Vec::len),
            &first["addedShown"],
        ),
        (&json!("Aujourd'hui"), Some(50), &Value::Null)
    );
    let added = &second["days"][0]["changes"][0];
    assert_eq!(
        (
            &second["days"][0]["headingShown"],
            &second["days"][0]["continued"],
            &added["namesShown"]["name"],
            &added["detailShown"],
            &second["addedShown"],
            &second["next"],
        ),
        (
            &json!("Aujourd'hui"),
            &json!(true),
            &json!("Article exemple 01"),
            &json!(
                "Ingr\u{E9}dient, se dose en grammes, Ic\u{F4}ne\u{202F}: Bl\u{E9}, c\u{E9}r\u{E9}ale."
            ),
            &json!("1 modification de plus."),
            &Value::Null,
        )
    );
}

/// CPT-24.5 AC3: a recipe created from a photo, its component and an article made with it, each
/// journaled with the source `photo`: the page answers the source, and the detail of each opens
/// with `Depuis une photo.`, alone when nothing else is said; an entry without a source is said as
/// before.
#[tokio::test]
async fn ac3_an_entry_from_a_photo_opens_its_detail_with_depuis_une_photo() {
    let mut entries = entries_on(
        "2026-03-02",
        0x300,
        vec![
            (
                "article",
                ARTICLE,
                vec![FieldChange::created("name", json!("Beurre doux 82 %"))],
                "created",
            ),
            (
                "recipe",
                RECIPE,
                vec![
                    FieldChange::created("name", json!("Financier")),
                    FieldChange::created("yield", quantity("24", "piece")),
                    FieldChange::created("yieldNoun", json!("financiers")),
                ],
                "created",
            ),
            (
                "article",
                SUPPLIER,
                vec![FieldChange::changed(
                    "name",
                    json!("Sucre"),
                    json!("Sucre glace"),
                )],
                "changed",
            ),
        ],
    );
    let from_a_photo: Vec<ChangeEntry> = entries
        .drain(..2)
        .map(|entry| entry.from_source(Some(Source::Photo)))
        .collect();
    let journal = InMemory::holding(from_a_photo.into_iter().chain(entries).collect());

    let shown = journal.shown(json!({})).await;
    let page = journal.page(json!({})).await.expect("a page");

    assert_eq!(
        every(&shown, "detailShown"),
        vec![
            json!(format!("Nom{NARROW}: Sucre devient Sucre glace.")),
            json!(format!(
                "Depuis une photo. Rendement{NARROW}: 24 financiers."
            )),
            json!("Depuis une photo."),
        ]
    );
    let sources: Vec<Value> = page["changes"]
        .as_array()
        .expect("the changes")
        .iter()
        .map(|change| change["source"].clone())
        .collect();
    assert_eq!(sources, vec![Value::Null, json!("photo"), json!("photo")]);
}

/// Entry 34 of the acceptance of rc.5: an assistant the person gave a name is said by it, in the
/// list of the actors as in each change, and the detail of its changes opens with the name it
/// declared, which the journal keeps; an assistant said by the name it declared has its detail
/// as it was.
#[tokio::test]
async fn an_assistant_given_a_name_is_said_by_it_and_its_detail_opens_with_the_name_it_declared() {
    let unnamed = InMemory::holding(three_changes());
    let detail_as_it_was = unnamed.shown(json!({})).await["days"][0]["changes"][1]["detailShown"]
        .as_str()
        .expect("the detail of the change of the assistant")
        .to_string();
    assert!(!detail_as_it_was.starts_with("D\u{e9}clar\u{e9}"));

    let mut journal = InMemory::holding(three_changes());
    journal
        .assistant_names
        .give("Assistant exemple", "Commis exemple");
    let shown = journal.shown(json!({})).await;
    let actors = as_json(list_actors_inner(&journal.ports()).await).expect("the actors");

    let change = &shown["days"][0]["changes"][1];
    assert_eq!(change["actor"]["nameShown"], json!("Commis exemple"));
    assert_eq!(change["actor"]["name"], json!("Assistant exemple"));
    assert_eq!(
        change["detailShown"],
        json!(format!(
            "D\u{e9}clar\u{e9} comme Assistant exemple. {detail_as_it_was}"
        ))
    );
    assert_eq!(
        actors["actors"][1]["actor"]["nameShown"],
        json!("Commis exemple")
    );
}

const CHARGE: &str = "00000000-0000-4000-8000-0000000000c1";
const CHARGE_AMOUNT: &str = "00000000-0000-4000-8000-0000000000c2";
const RATE: &str = "00000000-0000-4000-8000-0000000000c3";
const HOURS: &str = "00000000-0000-4000-8000-0000000000c4";
const VENUE: &str = "00000000-0000-4000-8000-0000000000c5";

/// CPT-12.8 AC4: a change of the venue, of a fixed charge, of an amount of a charge, of a target
/// hourly rate and of production hours is each said by its own sentences, named (a charge by its
/// name, an amount by its charge, a dated value by its day as a sentence says it, the venue by its
/// name or `sans nom`) and its detail written; the system that made the venue is said in French.
#[tokio::test]
async fn cpt_12_8_ac4_each_change_of_the_venue_and_its_settings_is_named_and_said() {
    let opening = Actor::System {
        name: "opening".to_string(),
    };
    let made = a_change_entry()
        .with_id(entry_id(0x7ff))
        .by(&opening)
        .at(time("2026-12-01T07:59:00Z"))
        .of_object("venue", VENUE)
        .creating([
            FieldChange::created("name", Value::Null),
            FieldChange::created("timeZone", json!("Europe/Paris")),
            FieldChange::created("subjectToVat", json!(true)),
        ])
        .build();
    let changes = vec![
        (
            "venue",
            VENUE,
            vec![FieldChange::changed(
                "name",
                Value::Null,
                json!("P\u{E2}tisserie exemple"),
            )],
            "changed",
        ),
        (
            "fixed-charge",
            CHARGE,
            vec![FieldChange::created(
                "name",
                json!("Entretien des machines"),
            )],
            "created",
        ),
        (
            "fixed-charge-amount",
            CHARGE_AMOUNT,
            vec![
                FieldChange::created("chargeId", json!(CHARGE)),
                FieldChange::created("date", json!("2026-12-01")),
                FieldChange::created("amount", ratio("420", "1")),
                FieldChange::created("period", json!("year")),
            ],
            "created",
        ),
        (
            "fixed-charge-amount",
            CHARGE_AMOUNT,
            vec![
                FieldChange::changed("amount", ratio("420", "1"), ratio("40", "1")),
                FieldChange::changed("period", json!("year"), json!("month")),
            ],
            "changed",
        ),
        (
            "target-hourly-rate",
            RATE,
            vec![
                FieldChange::created("date", json!("2026-11-01")),
                FieldChange::created("amount", ratio("20", "1")),
            ],
            "created",
        ),
        (
            "target-hourly-rate",
            RATE,
            vec![FieldChange::changed(
                "amount",
                ratio("20", "1"),
                ratio("21", "1"),
            )],
            "changed",
        ),
        (
            "production-hours",
            HOURS,
            vec![
                FieldChange::deleted("date", json!("2026-09-01")),
                FieldChange::deleted("hoursPerWeek", ratio("30", "1")),
                FieldChange::deleted("weeksPerYear", json!(46)),
            ],
            "deleted",
        ),
    ];
    let mut entries = vec![made];
    entries.extend(entries_on("2026-12-01", 0x800, changes));
    let journal = InMemory::holding(entries);

    let page = journal.shown(json!({})).await;

    let euros = |amount: &str| format!("{amount}\u{A0}\u{20AC}");
    let said: Vec<Value> = every(&page, "said");
    let objects: Vec<Value> = every(&page, "namesShown")
        .iter()
        .map(|names| json!([names["name"], names["charge"]]))
        .collect();
    assert_eq!(
        said,
        [
            "productionHours",
            "targetHourlyRate",
            "targetHourlyRate",
            "fixedChargeAmount",
            "fixedChargeAmount",
            "fixedCharge",
            "venue",
            "venue",
        ]
        .map(|said| json!(said))
    );
    assert_eq!(
        objects,
        [
            json!(["1er sept. 2026", "sans nom"]),
            json!(["1er nov. 2026", "sans nom"]),
            json!(["1er nov. 2026", "sans nom"]),
            json!(["sans nom", "Entretien des machines"]),
            json!(["sans nom", "Entretien des machines"]),
            json!(["Entretien des machines", "Entretien des machines"]),
            json!(["P\u{E2}tisserie exemple", "sans nom"]),
            json!(["sans nom", "sans nom"]),
        ]
    );
    assert_eq!(
        every(&page, "detailShown"),
        [
            json!("30 h par semaine, 46 semaines par an."),
            json!(format!("{} devient {}.", euros("20,00"), euros("21,00"))),
            json!(format!("{}.", euros("20,00"))),
            json!(format!(
                "{} par an devient {} par mois.",
                euros("420,00"),
                euros("40,00")
            )),
            json!(format!(
                "{} par an, \u{E0} partir du 1er d\u{E9}c. 2026.",
                euros("420,00")
            )),
            Value::Null,
            json!(format!(
                "Nom{NARROW}: rien devient P\u{E2}tisserie exemple."
            )),
            json!(format!(
                "Fuseau horaire{NARROW}: Europe/Paris, Assujettie \u{E0} la TVA{NARROW}: oui."
            )),
        ]
    );
    let actor = every(&page, "actor").last().cloned().expect("an actor");
    assert_eq!(actor["nameShown"], json!("Ouverture"));
    assert_eq!(actor["name"], json!("opening"));
}

const APPLIANCE: &str = "00000000-0000-4000-8000-0000000000c6";
const KWH_PRICE: &str = "00000000-0000-4000-8000-0000000000c7";

/// CPT-11.8: a change of an appliance and of a price of the kWh is each said by its own sentences,
/// named (an appliance by its name, a price by its day as a sentence says it) and its detail
/// written, a power in kW, a utilisation in percent as typed and a price as its bill gives it.
#[tokio::test]
async fn cpt_11_8_each_change_of_an_appliance_and_of_the_price_of_the_kwh_is_named_and_said() {
    let changes = vec![
        (
            "appliance",
            APPLIANCE,
            vec![
                FieldChange::created("name", json!("Four ventil\u{E9}")),
                FieldChange::created("power", ratio("6", "1")),
                FieldChange::created("utilisation", ratio("60", "1")),
            ],
            "created",
        ),
        (
            "appliance",
            APPLIANCE,
            vec![
                FieldChange::changed("power", ratio("6", "1"), ratio("15", "2")),
                FieldChange::changed("utilisation", ratio("60", "1"), ratio("125", "2")),
            ],
            "changed",
        ),
        (
            "kwh-price",
            KWH_PRICE,
            vec![
                FieldChange::created("date", json!("2026-08-01")),
                FieldChange::created("amount", ratio("629", "2500")),
            ],
            "created",
        ),
        (
            "kwh-price",
            KWH_PRICE,
            vec![FieldChange::changed(
                "amount",
                ratio("629", "2500"),
                ratio("1", "4"),
            )],
            "changed",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-12-01", 0x900, changes));

    let page = journal.shown(json!({})).await;

    let euros = |amount: &str| format!("{amount}\u{A0}\u{20AC}");
    let names: Vec<Value> = every(&page, "namesShown")
        .iter()
        .map(|names| names["name"].clone())
        .collect();
    assert_eq!(
        every(&page, "said"),
        ["kwhPrice", "kwhPrice", "appliance", "appliance"].map(|said| json!(said))
    );
    assert_eq!(
        names,
        [
            "1er ao\u{FB}t 2026",
            "1er ao\u{FB}t 2026",
            "Four ventil\u{E9}",
            "Four ventil\u{E9}",
        ]
        .map(|name| json!(name))
    );
    assert_eq!(
        every(&page, "detailShown"),
        [
            json!(format!("{} devient {}.", euros("0,2516"), euros("0,25"))),
            json!(format!("{}.", euros("0,2516"))),
            json!(format!(
                "Puissance{NARROW}: 6\u{A0}kW devient 7,5\u{A0}kW, Utilisation{NARROW}: 60\u{A0}% \
                 devient 62,5\u{A0}%."
            )),
            json!(format!(
                "Puissance{NARROW}: 6\u{A0}kW, Utilisation{NARROW}: 60\u{A0}%."
            )),
        ]
    );
}

const OTHER_APPLIANCE: &str = "00000000-0000-4000-8000-0000000000c8";

/// CPT-11.10: the appliance of a step is said by its name, a name without an appliance as it is
/// written and an appliance of the venue by the name it had at the entry, before and after: a step
/// linked to "Four ventilé", moved to another appliance after the first was renamed, then left
/// without one.
#[tokio::test]
async fn cpt_11_10_the_appliance_of_a_step_is_said_by_its_name_before_and_after() {
    let changes = vec![
        (
            "recipe",
            RECIPE,
            vec![FieldChange::created("name", json!("Tartelette exemple"))],
            "created",
        ),
        (
            "appliance",
            APPLIANCE,
            vec![FieldChange::created("name", json!("Four ventil\u{E9}"))],
            "created",
        ),
        (
            "appliance",
            OTHER_APPLIANCE,
            vec![FieldChange::created("name", json!("Four mixte"))],
            "created",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::created("recipeId", json!(RECIPE)),
                FieldChange::created("position", json!(2)),
                FieldChange::created("text", json!("Cuire.")),
                FieldChange::created("appliance", json!("four ventil\u{E9}")),
                FieldChange::created("applianceId", Value::Null),
                FieldChange::created("applianceTime", json!(25)),
            ],
            "created",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::changed("appliance", json!("four ventil\u{E9}"), Value::Null),
                FieldChange::changed("applianceId", Value::Null, json!(APPLIANCE)),
            ],
            "changed",
        ),
        (
            "appliance",
            APPLIANCE,
            vec![FieldChange::changed(
                "name",
                json!("Four ventil\u{E9}"),
                json!("Four \u{E0} air"),
            )],
            "changed",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::changed("appliance", Value::Null, Value::Null),
                FieldChange::changed("applianceId", json!(APPLIANCE), json!(OTHER_APPLIANCE)),
            ],
            "changed",
        ),
        (
            "recipe-step",
            STEP,
            vec![
                FieldChange::changed("appliance", Value::Null, Value::Null),
                FieldChange::changed("applianceId", json!(OTHER_APPLIANCE), Value::Null),
                FieldChange::changed("applianceTime", json!(25), Value::Null),
            ],
            "changed",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-12-01", 0xa00, changes));

    let page = journal.shown(json!({})).await;

    let details = every(&page, "detailShown");
    assert_eq!(
        [&details[0], &details[1], &details[3], &details[4]],
        [
            &json!(format!(
                "Appareil{NARROW}: Four mixte devient rien, Temps d'appareil{NARROW}: 25 min \
                 devient rien."
            )),
            &json!(format!(
                "Appareil{NARROW}: Four \u{E0} air devient Four mixte."
            )),
            &json!(format!(
                "Appareil{NARROW}: four ventil\u{E9} devient Four ventil\u{E9}."
            )),
            &json!(format!(
                "\u{C9}tape 2{NARROW}: \u{AB}{NARROW}Cuire.{NARROW}\u{BB}, Appareil{NARROW}: \
                 four ventil\u{E9}, Temps d'appareil{NARROW}: 25 min."
            )),
        ]
    );
    let recipes: Vec<Value> = every(&page, "namesShown")
        .iter()
        .map(|names| names["recipe"].clone())
        .collect();
    assert_eq!(recipes[0], json!("Tartelette exemple"));
    assert_eq!(recipes[4], json!("Tartelette exemple"));
}

/// Entries of one write, recorded in their order at one time, the write named by the first.
fn one_write(
    first: u128,
    at: &str,
    by: &Actor,
    changes: Vec<(&str, String, Vec<FieldChange>)>,
) -> Vec<ChangeEntry> {
    let write = WriteId::new(entry_id(first));
    changes
        .into_iter()
        .zip(0..)
        .map(|((kind, id, fields), place)| {
            a_change_entry()
                .with_id(entry_id(first + place))
                .by(by)
                .at(time(at))
                .in_write(write)
                .of_object(kind, &id)
                .creating(fields)
                .build()
        })
        .collect()
}

/// CPT-16.16 AC1: a recipe written by an assistant in one unit with four components and two steps
/// is one change on both pages, the creation of the recipe, whose detail closes with "4
/// composants, 2 étapes.", named by its write, and through which its seven entries read in the
/// order of their recording.
#[tokio::test]
async fn cpt_16_16_ac1_a_recipe_written_with_four_components_and_two_steps_is_one_change_that_counts_them()
 {
    let mut entries = one_write(
        0x1610,
        "2026-03-02T07:00:00Z",
        &Actor::Person,
        vec![(
            "article",
            ARTICLE.to_string(),
            vec![FieldChange::created("name", json!("Beurre doux 82 %"))],
        )],
    );
    let mut recipe = vec![(
        "recipe",
        RECIPE.to_string(),
        vec![
            FieldChange::created("name", json!("Financier")),
            FieldChange::created("yield", quantity("24", "piece")),
            FieldChange::created("yieldNoun", json!("financiers")),
        ],
    )];
    for place in 1..=4_u128 {
        recipe.push((
            "recipe-component",
            entry_id(0x1630 + place).to_string(),
            vec![
                FieldChange::created("recipeId", json!(RECIPE)),
                FieldChange::created("articleId", json!(ARTICLE)),
                FieldChange::created("quantity", quantity("30", "piece")),
            ],
        ));
    }
    for place in 1..=2 {
        recipe.push((
            "recipe-step",
            entry_id(0x1640 + place as u128).to_string(),
            vec![
                FieldChange::created("recipeId", json!(RECIPE)),
                FieldChange::created("position", json!(place)),
            ],
        ));
    }
    entries.extend(one_write(
        0x1620,
        "2026-03-02T08:10:00Z",
        &assistant(),
        recipe,
    ));
    let journal = InMemory::holding(entries);

    let shown = journal.shown(json!({})).await;
    let page = journal.page(json!({})).await.expect("the page");

    let change = &shown["days"][0]["changes"][0];
    assert_eq!(
        (
            every(&shown, "id").len(),
            &change["write"],
            &change["actor"],
            &change["said"],
            &change["action"],
            &change["namesShown"]["name"],
            &change["detailShown"],
        ),
        (
            2,
            &json!(entry_id(0x1620).to_string()),
            &assistant_actor(),
            &json!("recipe"),
            &json!("created"),
            &json!("Financier"),
            &json!(format!(
                "Rendement{NARROW}: 24 financiers. 4 composants, 2 \u{E9}tapes."
            )),
        )
    );
    let read: Vec<Value> = page["changes"][0]["entries"]
        .as_array()
        .expect("the entries of the write")
        .iter()
        .map(|entry| entry["id"].clone())
        .collect();
    let written: Vec<Value> = (0..7)
        .map(|place| json!(entry_id(0x1620 + place).to_string()))
        .collect();
    assert_eq!(read, written);
    assert_eq!(
        page["changes"][0]["entries"][1]["object"]["names"][0]["name"],
        json!("Financier")
    );
}

/// CPT-16.16 AC2: a price added by an assistant, a write of one entry, is said word for word as
/// its entry was said: its supplier, its amount and its day, and nothing counted.
#[tokio::test]
async fn cpt_16_16_ac2_a_price_added_by_an_assistant_is_said_as_its_entry_was() {
    let mut entries: Vec<ChangeEntry> = the_butter_of_the_dairy()
        .into_iter()
        .zip(0..)
        .flat_map(|((kind, id, fields, _), place)| {
            one_write(
                0x1650 + place,
                "2026-03-02T07:00:00Z",
                &Actor::Person,
                vec![(kind, id.to_string(), fields)],
            )
        })
        .collect();
    entries.extend(one_write(
        0x1660,
        "2026-03-02T08:12:00Z",
        &assistant(),
        vec![(
            "purchase-price",
            PRICE.to_string(),
            vec![
                FieldChange::created("offerId", json!(OFFER)),
                FieldChange::created("date", json!("2026-03-02")),
                FieldChange::created("amount", ratio("47", "5")),
            ],
        )],
    ));
    let journal = InMemory::holding(entries);

    let shown = journal.shown(json!({})).await;

    let change = &shown["days"][0]["changes"][0];
    assert_eq!(
        (
            &change["id"],
            &change["write"],
            &change["said"],
            &change["action"],
            &change["namesShown"]["article"],
            &change["detailShown"],
        ),
        (
            &json!(entry_id(0x1660).to_string()),
            &json!(entry_id(0x1660).to_string()),
            &json!("purchasePrice"),
            &json!("created"),
            &json!("Beurre doux 82 %"),
            &json!(format!(
                "Laiterie exemple{NARROW}: 9,40\u{A0}\u{20AC}, \u{E0} partir du 2 mars 2026."
            )),
        )
    );
}

/// CPT-16.20: Activité says the deletion of a channel and of an appliance as it says their other
/// writes, `deleted`, named by the name each had, its detail every field the page shows, the
/// position a channel's deletion keeps for its undo left out.
#[tokio::test]
async fn cpt_16_20_says_the_deletion_of_a_channel_and_of_an_appliance_named_by_their_names() {
    let changes = vec![
        (
            "channel",
            "00000000-0000-4000-8000-0000000000c3",
            vec![
                FieldChange::deleted("name", json!("\u{C9}v\u{E9}nement")),
                FieldChange::deleted("defaultVatRate", ratio("10", "1")),
                FieldChange::deleted("flatAmountPerPiece", Value::Null),
                FieldChange::deleted("targetMarginRate", ratio("40", "1")),
                FieldChange::deleted("position", json!(4)),
            ],
            "deleted",
        ),
        (
            "appliance",
            "00000000-0000-4000-8000-0000000000f4",
            vec![
                FieldChange::deleted("name", json!("Cellule de refroidissement")),
                FieldChange::deleted("power", ratio("6", "5")),
                FieldChange::deleted("utilisation", ratio("100", "1")),
            ],
            "deleted",
        ),
    ];
    let journal = InMemory::holding(entries_on("2026-03-02", 0x700, changes));

    let page = journal.shown(json!({})).await;

    let names: Vec<Value> = every(&page, "namesShown")
        .iter()
        .map(|names| names["name"].clone())
        .collect();
    assert_eq!(
        (every(&page, "said"), every(&page, "action"), names),
        (
            vec![json!("appliance"), json!("channel")],
            vec![json!("deleted"), json!("deleted")],
            vec![
                json!("Cellule de refroidissement"),
                json!("\u{C9}v\u{E9}nement")
            ],
        )
    );
    assert_eq!(
        every(&page, "detailShown"),
        [
            json!(format!(
                "Puissance{NARROW}: 1,2\u{A0}kW, Utilisation{NARROW}: 100\u{A0}%."
            )),
            json!(format!(
                "TVA par d\u{E9}faut{NARROW}: 10\u{A0}%, Marge cible{NARROW}: 40\u{A0}%."
            )),
        ]
    );
}

/// Askings of `Assistant exemple` on a day, from a minute: requests created, each a write of its
/// own, which ask the person rather than change the data.
fn askings_on(day: &str, first: u128, from: u32, count: u32) -> Vec<ChangeEntry> {
    (0..count)
        .map(|at| {
            a_change_entry()
                .with_id(entry_id(first + u128::from(at)))
                .by(&assistant())
                .at(time(&format!("{day}T07:{:02}:00Z", from + at)))
                .of_object(
                    "request",
                    &entry_id(0xA00 + first + u128::from(at)).to_string(),
                )
                .creating([FieldChange::created("asks", json!("deletion"))])
                .build()
        })
        .collect()
}

/// CPT-16.11: the journal's read leaves the askings out, so a page is fifty changes shown, its
/// mark and the day it continues those of a change shown: askings recorded where a page would end
/// neither shorten it nor make the next page continue a day it does not show.
#[tokio::test]
async fn cpt_16_11_askings_at_the_end_of_a_page_neither_shorten_it_nor_glue_the_next_day() {
    let mut entries = entries_on("2026-03-01", 0x500, renames(5));
    entries.extend(askings_on("2026-03-01", 0x520, 30, 3));
    entries.extend(entries_on("2026-03-02", 0x540, renames(47)));
    let journal = InMemory::holding(entries);

    let first = journal.shown(json!({})).await;
    let next = first["next"].as_str().expect("a mark").to_string();
    let second = journal.shown(json!({ "after": next })).await;

    let days = |page: &Value| -> Vec<(Value, Value, usize)> {
        page["days"]
            .as_array()
            .expect("the days")
            .iter()
            .map(|day| {
                (
                    day["headingShown"].clone(),
                    day["continued"].clone(),
                    day["changes"].as_array().expect("the changes").len(),
                )
            })
            .collect()
    };
    assert_eq!(
        days(&first),
        vec![
            (json!("Aujourd'hui"), json!(false), 47),
            (json!("Hier"), json!(false), 3)
        ]
    );
    assert_eq!(
        (days(&second), &second["addedShown"], &second["next"]),
        (
            vec![(json!("Hier"), json!(true), 2)],
            &json!("2 modifications de plus."),
            &Value::Null
        )
    );
    for page in [&first, &second] {
        assert!(every(page, "said").iter().all(|said| said != "request"));
    }
}

/// CPT-16.11: an assistant that only asked has no chip, and the askings of one that also changed
/// the data are not counted among its writes nor in the count of every write.
#[tokio::test]
async fn cpt_16_11_the_actors_leave_the_askings_out_of_their_chips_and_counts() {
    let mut entries = three_changes();
    entries.extend(askings_on("2026-03-02", 0x600, 10, 4));
    let journal = InMemory::holding(entries);

    let actors = as_json(list_actors_inner(&journal.ports()).await);

    assert_eq!(
        actors,
        Ok(json!({ "actors": [
            counted(system_actor(), "1", "grey"),
            counted(assistant_actor(), "1", "blue"),
            counted(person_actor(STATION, "Ce poste"), "1", "slate"),
        ], "countShown": "3" }))
    );
}

/// CPT-27.21 AC4: on the example data with its forecast, its venue not subject to VAT, the
/// market deleted then its deletion undone from the banner: Activité says the deletion of the
/// sale by its name, `a supprimé la vente` then `Marché du samedi` on the screen, then its undo.
#[tokio::test]
async fn cpt_27_21_ac4_activite_says_the_sale_of_the_forecast_deleted_by_its_name_then_its_undo() {
    let options = comptoir_lib::example_data::LoadOptions {
        forecast: true,
        subject_to_vat: false,
    };
    let station = forecast_support::ForecastStation::loaded(options).await;
    let market = comptoir_example_data::forecast_id::sale(2);
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            comptoir_lib::commands::delete_forecast_sale_inner(&ports, market)
                .await
                .expect("the market deleted");
            comptoir_lib::commands::undo_forecast_deletion_inner(
                ports.unit,
                ports.actor,
                comptoir_forecast::DeletedForecastObject::Sale(comptoir_forecast::SaleId::from(
                    market,
                )),
            )
            .await
            .expect("its deletion undone");
        }
    );
    let journal = Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );

    let page = as_json(
        list_shown_changes_inner(
            &journal.ports().await.expect("the ports"),
            serde_json::from_value(json!({})).expect("a query"),
        )
        .await,
    )
    .expect("the page");

    let of_the_sale: Vec<(Value, Value, Value, bool)> = (page["days"].as_array())
        .expect("its days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("its changes").clone())
        .filter(|change| change["said"] == json!("forecastSale"))
        .take(2)
        .map(|change| {
            (
                change["action"].clone(),
                change["namesShown"]["name"].clone(),
                change["verbShown"].clone(),
                change["undoes"].is_string(),
            )
        })
        .collect();
    assert_eq!(
        of_the_sale,
        [
            (
                json!("created"),
                json!("March\u{E9} du samedi"),
                Value::Null,
                true
            ),
            (
                json!("deleted"),
                json!("March\u{E9} du samedi"),
                Value::Null,
                false
            ),
        ],
        "the undo, then the deletion it undoes, newest first, before the sales the set added"
    );
}

/// The two latest changes of the venue Activité shows: their action, the name, the detail, the
/// write and whether each is an undo.
async fn venue_changes_shown(journal: &Journal) -> Vec<(Value, Value, Value, Value, bool)> {
    let page = as_json(
        list_shown_changes_inner(
            &journal.ports().await.expect("the ports"),
            serde_json::from_value(json!({})).expect("a query"),
        )
        .await,
    )
    .expect("the page");
    (page["days"].as_array())
        .expect("its days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("its changes").clone())
        .filter(|change| change["said"] == json!("venue"))
        .take(2)
        .map(|change| {
            (
                change["action"].clone(),
                change["namesShown"]["name"].clone(),
                change["detailShown"].clone(),
                change["write"].clone(),
                change["undoes"].is_string(),
            )
        })
        .collect()
}

/// CPT-27.25 AC2: on the example data, the logo changed to the croissant and the colour to the
/// second of the set, then the write undone from Activité: the cupcake on plum comes back, and
/// Activité says the change of the venue by its name, its logo and its colour before and after,
/// then its undo.
#[tokio::test]
async fn cpt_27_25_ac2_the_logo_and_the_colour_changed_then_undone_come_back_and_activite_says_both()
 {
    let station = forecast_support::ForecastStation::loaded(
        comptoir_lib::example_data::LoadOptions::default(),
    )
    .await;
    let journal = Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let venue = station.venue.ports().await;
    let second = comptoir_profitability::VenueColour::ALL[1].key();
    comptoir_lib::commands::change_venue_inner(
        &venue,
        arguments(json!({ "logo": "croissant", "colour": second })),
    )
    .await
    .expect("the logo and the colour changed");
    let before_the_undo = venue_changes_shown(&journal).await;
    let write: Uuid = (before_the_undo[0].3.as_str())
        .expect("the write")
        .parse()
        .expect("a UUID");

    comptoir_lib::commands::undo_write_inner(
        &journal.ports().await.expect("the ports"),
        venue.unit,
        venue.actor,
        write,
    )
    .await
    .expect("the change undone");

    let read = json_of(
        comptoir_lib::commands::read_venue_inner(&venue)
            .await
            .expect("the venue"),
    );
    assert_eq!(
        (&read["logo"], &read["colour"]),
        (&json!("cupcake"), &json!("plum"))
    );
    let after_the_undo = venue_changes_shown(&journal).await;
    let said = |shown: &[(Value, Value, Value, Value, bool)]| -> Vec<(Value, Value, Value, bool)> {
        shown
            .iter()
            .map(|(action, name, detail, _, undoes)| {
                (action.clone(), name.clone(), detail.clone(), *undoes)
            })
            .collect()
    };
    let changed = (
        json!("changed"),
        json!("P\u{E2}tisserie exemple"),
        json!("Logo\u{202F}: Cupcake devient Croissant, Couleur\u{202F}: Prune devient Framboise."),
    );
    assert_eq!(
        said(&before_the_undo)[0],
        (
            changed.0.clone(),
            changed.1.clone(),
            changed.2.clone(),
            false
        )
    );
    assert_eq!(
        said(&after_the_undo),
        [
            (
                json!("changed"),
                json!("P\u{E2}tisserie exemple"),
                json!(
                    "Logo\u{202F}: Croissant devient Cupcake, Couleur\u{202F}: Framboise devient Prune."
                ),
                true
            ),
            (changed.0, changed.1, changed.2, false),
        ],
        "the undo, then the change it undoes, newest first"
    );
}

/// The latest changes of the article Activité shows, newest first: their action, the name, the
/// detail and the write.
async fn article_changes_shown(journal: &Journal, name: &str) -> Vec<(Value, Value, Value)> {
    let page = as_json(
        list_shown_changes_inner(
            &journal.ports().await.expect("the ports"),
            serde_json::from_value(json!({})).expect("a query"),
        )
        .await,
    )
    .expect("the page");
    (page["days"].as_array())
        .expect("its days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("its changes").clone())
        .filter(|change| change["namesShown"]["name"] == json!(name))
        .take(2)
        .map(|change| {
            (
                change["action"].clone(),
                change["detailShown"].clone(),
                change["write"].clone(),
            )
        })
        .collect()
}

/// CPT-26.17 AC3: on the example data, the citron vert typed with no allergen, no trace and seven
/// values from a reference table: Activité says each field on its line, "Allergènes" becoming
/// "aucun" and "Valeurs pour 100 g" their energy; the write undone, the citron vert reads "Pas
/// saisis" again.
#[tokio::test]
async fn cpt_26_17_ac3_the_citron_vert_typed_then_undone_activite_says_each_field_on_its_line() {
    use comptoir_example_data::article_id;
    let station = forecast_support::ForecastStation::loaded(
        comptoir_lib::example_data::LoadOptions::default(),
    )
    .await;
    let journal = Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let purchasing = station.purchasing.ports().await;
    let change = arguments(json!({
        "allergens": [], "traces": [],
        "nutrition": {
            "energy": "30", "fat": "0,2", "saturates": "0", "carbohydrate": "1,9",
            "sugars": "1,7", "protein": "0,7", "salt": "0",
        },
        "valuesSource": "reference_table",
    }));
    comptoir_lib::commands::change_article_on_its_page_inner(
        &purchasing,
        article_id::CITRON_VERT,
        change,
    )
    .await
    .expect("the citron vert typed");
    let before_the_undo = article_changes_shown(&journal, "Citron vert").await;
    let write: Uuid = (before_the_undo[0].2.as_str())
        .expect("the write")
        .parse()
        .expect("a UUID");

    comptoir_lib::commands::undo_write_inner(
        &journal.ports().await.expect("the ports"),
        purchasing.unit,
        purchasing.actor,
        write,
    )
    .await
    .expect("the change undone");

    let page = json_of(
        comptoir_lib::commands::read_article_on_its_page_inner(
            &purchasing,
            article_id::CITRON_VERT,
        )
        .await
        .expect("the citron vert"),
    );
    assert_eq!(
        (&page["facts"]["allergens"], &page["facts"]["values"]),
        (
            &json!({
                "state": "not_typed",
                "shown": "Pas saisis",
                "note": "Pas encore dit, ce qui n'est pas \u{AB}\u{202F}aucun\u{202F}\u{BB}. La recette \u{AB}\u{202F}Tartelette citron meringu\u{E9}e\u{202F}\u{BB} reste incompl\u{E8}te tant qu'il ne l'est pas.",
            }),
            &json!({ "state": "not_typed", "shown": "Pas saisis" })
        )
    );
    let typed = "Allerg\u{E8}nes\u{202F}: pas saisis devient aucun, Valeurs pour 100 g\u{202F}: pas saisies devient 30 kcal, D'apr\u{E8}s\u{202F}: rien devient Table de r\u{E9}f\u{E9}rence du 30 nov. 2026.";
    let undone = "Allerg\u{E8}nes\u{202F}: aucun devient pas saisis, Valeurs pour 100 g\u{202F}: 30 kcal devient pas saisies, D'apr\u{E8}s\u{202F}: Table de r\u{E9}f\u{E9}rence du 30 nov. 2026 devient rien.";
    let after_the_undo = article_changes_shown(&journal, "Citron vert").await;
    let said: Vec<(Value, Value)> = after_the_undo
        .iter()
        .map(|(action, detail, _)| (action.clone(), detail.clone()))
        .collect();
    assert_eq!(
        said,
        [
            (json!("changed"), json!(undone)),
            (json!("changed"), json!(typed)),
        ],
        "the undo, then the change it undoes, newest first"
    );
}

/// CPT-26.17: the traces, the values and the name on the label of the chocolat noir 64 % changed,
/// as an example: Activité says the traces by their groups, the values by their energy and the
/// value that moved, and the name on the label as the label writes it.
#[tokio::test]
async fn cpt_26_17_activite_says_the_traces_the_values_and_the_name_on_the_label_each_on_its_line()
{
    use comptoir_example_data::article_id;
    let station = forecast_support::ForecastStation::loaded(
        comptoir_lib::example_data::LoadOptions::default(),
    )
    .await;
    let journal = Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let purchasing = station.purchasing.ports().await;
    let change = arguments(json!({
        "traces": ["nuts", "peanuts"],
        "nutrition": {
            "energy": "565", "fat": "41", "saturates": "25", "carbohydrate": "38",
            "sugars": "34", "protein": "8,1", "salt": "0,03",
        },
        "valuesSource": "supplier_label",
        "labelName": "chocolat noir (cacao, sucre, *lait*)",
    }));

    comptoir_lib::commands::change_article_on_its_page_inner(
        &purchasing,
        article_id::CHOCOLAT,
        change,
    )
    .await
    .expect("the chocolat changed");

    let shown = article_changes_shown(&journal, "Chocolat noir 64 %").await;
    assert_eq!(
        shown[0].1,
        json!(
            "Traces\u{202F}: fruits \u{E0} coque devient arachides, fruits \u{E0} coque, Valeurs pour 100 g\u{202F}: 565 kcal, sel 0,02 g devient 565 kcal, sel 0,03 g, Nom sur l'\u{E9}tiquette\u{202F}: chocolat noir 64 % (p\u{E2}te de cacao, sucre, beurre de cacao, \u{E9}mulsifiant : l\u{E9}cithine de soja, lait entier en poudre) devient chocolat noir (cacao, sucre, lait)."
        )
    );
}
