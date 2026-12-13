//! The reading of the change journal on SQLite: the contract of the reading
//! (`comptoir_journal::testing::reading_contract`, CPT-09.5 AC1), each case on a database of its
//! own, then what holds on SQLite alone: a row the domain refuses, whose read fails. The page in a
//! number of statements that does not depend on its entries (AC2) is counted in
//! `journal_reading_queries.rs`, alone in its binary.

use comptoir_journal::testing::a_change_entry;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::reading_contract::JournalReadingHarness;
use comptoir_journal::{
    Actor, ActorKey, CHANGES_PER_PAGE, ChangeEntry, ChangeJournalReading, ChangesPage,
    EntriesAsked, FieldChange, KindNaming, ListChangesPorts, ListChangesRequest, ObjectNaming,
    ObjectNamings, Reference, WriteId, list_changes,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_purchasing::{ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND};
use comptoir_recipes::{COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND};
use comptoir_sqlite::SqliteReadUnit;
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::json;
use uuid::Uuid;

/// A database of its own, holding the entries of a case, read through the read unit on its pool.
struct Sqlite {
    reading: SqliteReadUnit,
    database: TestDatabase,
}

impl JournalReadingHarness for Sqlite {
    type Reading = SqliteReadUnit;

    async fn holding(entries: Vec<ChangeEntry>) -> Self {
        let database = TestDatabase::new().await.holding_entries(entries).await;
        Self {
            reading: SqliteReadUnit::new(database.pool().clone()),
            database,
        }
    }

    fn reading(&self) -> &SqliteReadUnit {
        &self.reading
    }
}

mod contract {
    use super::Sqlite;

    comptoir_journal::journal_reading_contract!(Sqlite, #[tokio::test] async);
}

/// CPT-16.16 AC3: on SQLite, the page after the mark of a first page whose last write holds two
/// entries starts with the write before it, whole: sixty writes of a recipe created with its
/// component give fifty, then the ten before them, each with its two entries, and no mark.
#[tokio::test]
async fn the_page_after_a_mark_whose_write_holds_two_entries_starts_with_the_write_before_it() {
    let mut journal = Vec::new();
    for write in 1..=60u128 {
        let (first, second) = (
            Uuid::from_u128(0x6000 + 2 * write),
            Uuid::from_u128(0x6001 + 2 * write),
        );
        let recipe = Uuid::from_u128(0x7000 + write).to_string();
        journal.push(
            a_change_entry()
                .with_id(first)
                .in_write(WriteId::new(first))
                .of_object(RECIPE_OBJECT_KIND, &recipe)
                .creating([FieldChange::created(
                    "name",
                    json!(format!("Caramel exemple {write}")),
                )])
                .build(),
        );
        journal.push(
            a_change_entry()
                .with_id(second)
                .in_write(WriteId::new(first))
                .of_object(
                    COMPONENT_OBJECT_KIND,
                    &Uuid::from_u128(0x8000 + write).to_string(),
                )
                .creating([FieldChange::created("recipeId", json!(recipe))])
                .build(),
        );
    }
    let harness = Sqlite::holding(journal).await;
    let station_time = FixedStationTime::at(time("2026-03-02T08:30:00Z"), 1);
    let namings = ObjectNamings(&[KindNaming {
        kind: RECIPE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    }]);
    let page = async |after: Option<i64>| -> ChangesPage {
        list_changes(
            ListChangesPorts {
                journal: harness.reading(),
                namings,
                station_time: &station_time,
            },
            ListChangesRequest {
                actor: None,
                after,
                search: None,
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the page: {e}"))
    };
    let told = |page: &ChangesPage| -> Vec<(String, usize)> {
        page.changes
            .iter()
            .map(|change| (change.entry.object_id().to_string(), change.entries.len()))
            .collect()
    };
    let recipes = |writes: std::ops::RangeInclusive<u128>| -> Vec<(String, usize)> {
        writes
            .rev()
            .map(|write| (Uuid::from_u128(0x7000 + write).to_string(), 2))
            .collect()
    };

    let first = page(None).await;
    let next = page(first.next).await;

    assert_eq!(
        (told(&first).len(), first.next.is_some()),
        (CHANGES_PER_PAGE, true)
    );
    assert_eq!(told(&first), recipes(11..=60));
    assert_eq!((told(&next), next.next), (recipes(1..=10), None));
}

/// How an article, an offer and a price are named, as the app crate names them.
const NAMINGS_OF_PURCHASES: ObjectNamings = ObjectNamings(&[
    KindNaming {
        kind: ARTICLE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: OFFER_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "articleId",
            kind: ARTICLE_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: PURCHASE_PRICE_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "offerId",
            kind: OFFER_OBJECT_KIND,
        }]),
    },
]);

/// CPT-16.19 AC1 to AC3 on SQLite: an example article, Beurre doux exemple, and Farine exemple,
/// each with an offer, then sixty prices of each, one after the other, those of the butter by the
/// assistant every third, then the butter renamed Beurre AOP exemple and priced once more. The
/// search for "BEURRE" gives the writes about the butter, its offer and its prices alone, the
/// latest first, fifty then the rest after the mark; its old name gives the writes made under
/// it; with the assistant, its prices alone.
#[tokio::test]
async fn cpt_16_19_a_search_on_sqlite_gives_the_writes_found_by_their_names_then_fifty_a_page() {
    let assistant = Actor::Assistant {
        name: "Assistant exemple".to_string(),
    };
    let (butter, flour) = (example_id(0xb1), example_id(0xb2));
    let (butter_offer, flour_offer) = (example_id(0xd1), example_id(0xd2));
    let mut journal = Vec::new();
    let mut recorded = 0u128;
    let mut entry = |kind: &str, id: &str, actor: &Actor| {
        recorded += 1;
        let number = 0x9000 + recorded;
        a_change_entry()
            .with_id(Uuid::from_u128(number))
            .in_write(WriteId::new(Uuid::from_u128(number)))
            .by(actor)
            .of_object(kind, id)
    };
    let mut butter_writes = Vec::new();
    for (article, name) in [(&butter, "Beurre doux exemple"), (&flour, "Farine exemple")] {
        let created = entry(ARTICLE_OBJECT_KIND, article, &Actor::Person)
            .creating([FieldChange::created("name", json!(name))])
            .build();
        journal.push(created);
    }
    for (offer, article) in [(&butter_offer, &butter), (&flour_offer, &flour)] {
        let created = entry(OFFER_OBJECT_KIND, offer, &Actor::Person)
            .creating([FieldChange::created("articleId", json!(article))])
            .build();
        journal.push(created);
    }
    butter_writes.extend([journal[2].id(), journal[0].id()]);
    let mut of_the_assistant = Vec::new();
    for number in 0..60u128 {
        for offer in [&butter_offer, &flour_offer] {
            let actor = if offer == &butter_offer && number % 3 == 0 {
                &assistant
            } else {
                &Actor::Person
            };
            let price = entry(
                PURCHASE_PRICE_OBJECT_KIND,
                &example_id(0x1000 + 2 * number + u128::from(offer == &flour_offer)),
                actor,
            )
            .creating([FieldChange::created("offerId", json!(offer))])
            .build();
            if offer == &butter_offer {
                butter_writes.insert(0, price.id());
                if actor == &assistant {
                    of_the_assistant.insert(0, price.id());
                }
            }
            journal.push(price);
        }
    }
    let under_the_old_name = butter_writes.clone();
    let renamed = entry(ARTICLE_OBJECT_KIND, &butter, &Actor::Person)
        .changing([FieldChange::changed(
            "name",
            json!("Beurre doux exemple"),
            json!("Beurre AOP exemple"),
        )])
        .build();
    let added = entry(
        PURCHASE_PRICE_OBJECT_KIND,
        &example_id(0x2000),
        &Actor::Person,
    )
    .creating([FieldChange::created("offerId", json!(butter_offer))])
    .build();
    butter_writes.splice(0..0, [added.id(), renamed.id()]);
    journal.extend([renamed, added]);
    let harness = Sqlite::holding(journal).await;
    let station_time = FixedStationTime::at(time("2026-03-02T08:30:00Z"), 1);
    let page = async |search: &str, actor: Option<ActorKey>, after: Option<i64>| -> ChangesPage {
        list_changes(
            ListChangesPorts {
                journal: harness.reading(),
                namings: NAMINGS_OF_PURCHASES,
                station_time: &station_time,
            },
            ListChangesRequest {
                actor,
                after,
                search: Some(search.to_string()),
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the page: {e}"))
    };
    let ids = |page: &ChangesPage| -> Vec<Uuid> {
        page.changes
            .iter()
            .map(|change| change.entry.id())
            .collect()
    };

    let first = page("BEURRE", None, None).await;
    let next = page("BEURRE", None, first.next).await;
    let old = page("beurre doux", None, None).await;
    let old_next = page("beurre doux", None, old.next).await;
    let by_the_assistant = page(
        "beurre",
        Some(ActorKey::of(&assistant, example_station())),
        None,
    )
    .await;

    assert_eq!(ids(&first), butter_writes[..CHANGES_PER_PAGE]);
    assert_eq!(
        (ids(&next), next.next),
        (butter_writes[CHANGES_PER_PAGE..].to_vec(), None)
    );
    assert_eq!([ids(&old), ids(&old_next)].concat(), under_the_old_name);
    assert_eq!(ids(&by_the_assistant), of_the_assistant);
}

/// A row the domain refuses (here an object of no kind of the glossary, written by hand) fails
/// the read of a page that holds it, naming its entry and none of its values.
#[tokio::test]
async fn a_row_the_domain_refuses_fails_the_read_naming_its_entry() {
    let harness = Sqlite::holding(Vec::new()).await;
    let id = example_id(0x9e1);
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields) VALUES (?, '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'person', NULL, 'Not A Kind', 'Secret exemple', \
         'created', '[{\"name\":\"name\",\"after\":\"Valeur exemple\"}]')",
    )
    .bind(&id)
    .execute(harness.database.pool())
    .await
    .expect("the row");

    let read = harness
        .reading()
        .latest_entries(EntriesAsked {
            count: 1,
            before: None,
            actor: None,
        })
        .await;

    let failure = read.expect_err("a row the domain refuses").to_string();
    assert!(
        failure.contains(&format!("entry of the change journal {id}"))
            && !failure.contains("Secret exemple")
            && !failure.contains("Valeur exemple"),
        "{failure}"
    );
}

/// An actor whose name the domain refuses (here an assistant whose name holds a line break, written
/// by hand) fails the read of the actors, with a message that repeats none of the row.
#[tokio::test]
async fn an_actor_the_domain_refuses_fails_the_read_of_the_actors() {
    let harness = Sqlite::holding(Vec::new()).await;
    sqlx::query(
        "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
         object_kind, object_id, action, fields) VALUES (?, '2026-03-02T08:30:00.000000000Z', \
         '01930000-0000-7000-8000-000000000001', 'assistant', 'Assistant\nexemple', 'article', \
         '00000000-0000-4000-8000-0000000000a1', 'created', '[{\"name\":\"name\",\"after\":\"Beurre exemple\"}]')",
    )
    .bind(example_id(0x9e2))
    .execute(harness.database.pool())
    .await
    .expect("the row");

    let read = harness.reading().entry_actors().await;

    assert_eq!(
        read.expect_err("an actor the domain refuses").to_string(),
        "error occurred while decoding: an actor of the change journal is kept with no actor it knows"
    );
}

fn example_id(last: u128) -> String {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).to_string()
}
