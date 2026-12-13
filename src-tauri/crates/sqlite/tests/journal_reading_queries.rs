//! AC2 of CPT-09.5 and AC3 of CPT-16.16: a page of the journal on SQLite asks as many statements
//! whatever the number of its entries and of its writes, the page and one per level of names. The
//! statements are counted by `comptoir_sqlite::testing::statements`, this test alone in its
//! binary: both cases are one test, run one after the other.

use comptoir_journal::testing::a_change_entry;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::{
    Actor, ActorKey, CHANGES_PER_PAGE, ChangeEntry, ChangesPage, FieldChange, KindNaming,
    ListChangesPorts, ListChangesRequest, ObjectName, ObjectNaming, ObjectNamings, Reference,
    WriteId, list_changes,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND, SUPPLIER_OBJECT_KIND,
};
use comptoir_recipes::{
    CATEGORY_OBJECT_KIND, COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND,
};
use comptoir_sqlite::SqliteReadUnit;
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::json;
use uuid::Uuid;

/// How each kind of object of M1 is named, as the app crate names them (`OBJECT_NAMINGS`): a price
/// three levels above the names of its article and its supplier.
const NAMINGS_OF_M1: ObjectNamings = ObjectNamings(&[
    KindNaming {
        kind: ARTICLE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: SUPPLIER_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: OFFER_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[
            Reference {
                field: "articleId",
                kind: ARTICLE_OBJECT_KIND,
            },
            Reference {
                field: "supplierId",
                kind: SUPPLIER_OBJECT_KIND,
            },
        ]),
    },
    KindNaming {
        kind: PURCHASE_PRICE_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "offerId",
            kind: OFFER_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: RECIPE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: COMPONENT_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[
            Reference {
                field: "recipeId",
                kind: RECIPE_OBJECT_KIND,
            },
            Reference {
                field: "articleId",
                kind: ARTICLE_OBJECT_KIND,
            },
            Reference {
                field: "nestedRecipeId",
                kind: RECIPE_OBJECT_KIND,
            },
        ]),
    },
    KindNaming {
        kind: STEP_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "recipeId",
            kind: RECIPE_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: CATEGORY_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
]);

fn example_id(last: u128) -> String {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last).to_string()
}

/// A journal of an example pastry shop: an object of every kind of M1 created, the article renamed
/// `renames` times, then the amount of the price corrected, an entry that holds no offer: it is
/// named through the price's creation, then its offer, then its article and its supplier. Each
/// entry is a write of its own.
fn journal_of_every_kind(renames: usize) -> Vec<ChangeEntry> {
    let [
        article,
        supplier,
        offer,
        price,
        recipe,
        component,
        step,
        category,
    ] = [0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8].map(example_id);
    let mut next_entry = 0x5000_u128;
    let mut entry = |kind: &str, id: &str| {
        next_entry += 1;
        a_change_entry()
            .with_id(Uuid::from_u128(next_entry))
            .in_write(WriteId::new(Uuid::from_u128(next_entry)))
            .of_object(kind, id)
    };
    let mut journal = vec![
        entry(ARTICLE_OBJECT_KIND, &article)
            .creating([FieldChange::created("name", json!("Sel exemple"))])
            .build(),
        entry(SUPPLIER_OBJECT_KIND, &supplier)
            .creating([FieldChange::created("name", json!("Saline exemple"))])
            .build(),
        entry(OFFER_OBJECT_KIND, &offer)
            .creating([
                FieldChange::created("articleId", json!(article)),
                FieldChange::created("supplierId", json!(supplier)),
            ])
            .build(),
        entry(PURCHASE_PRICE_OBJECT_KIND, &price)
            .creating([
                FieldChange::created("offerId", json!(offer)),
                FieldChange::created("amount", json!({ "numerator": "1", "denominator": "1" })),
            ])
            .build(),
        entry(RECIPE_OBJECT_KIND, &recipe)
            .creating([FieldChange::created("name", json!("Caramel exemple"))])
            .build(),
        entry(COMPONENT_OBJECT_KIND, &component)
            .creating([
                FieldChange::created("recipeId", json!(recipe)),
                FieldChange::created("articleId", json!(article)),
            ])
            .build(),
        entry(STEP_OBJECT_KIND, &step)
            .creating([FieldChange::created("recipeId", json!(recipe))])
            .build(),
        entry(CATEGORY_OBJECT_KIND, &category)
            .creating([FieldChange::created("name", json!("Confiseries exemple"))])
            .build(),
    ];
    for number in 1..=renames {
        let before = if number == 1 {
            "Sel exemple".to_string()
        } else {
            format!("Sel exemple {}", number - 1)
        };
        journal.push(
            entry(ARTICLE_OBJECT_KIND, &article)
                .changing([FieldChange::changed(
                    "name",
                    json!(before),
                    json!(format!("Sel exemple {number}")),
                )])
                .build(),
        );
    }
    journal.push(
        entry(PURCHASE_PRICE_OBJECT_KIND, &price)
            .changing([FieldChange::changed(
                "amount",
                json!({ "numerator": "1", "denominator": "1" }),
                json!({ "numerator": "3", "denominator": "2" }),
            )])
            .build(),
    );
    journal
}

/// A journal of `writes` writes of an example pastry shop, each a recipe created with one
/// component of an article created before them.
fn journal_of_writes_of_two_entries(writes: u128) -> Vec<ChangeEntry> {
    let article = example_id(0xb1);
    let mut journal = vec![
        a_change_entry()
            .with_id(Uuid::from_u128(0x6000))
            .in_write(WriteId::new(Uuid::from_u128(0x6000)))
            .of_object(ARTICLE_OBJECT_KIND, &article)
            .creating([FieldChange::created("name", json!("Sucre exemple"))])
            .build(),
    ];
    for write in 1..=writes {
        let recipe = Uuid::from_u128(0x7000 + write).to_string();
        let first = Uuid::from_u128(0x6000 + 2 * write);
        let second = Uuid::from_u128(0x6000 + 2 * write + 1);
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
                .creating([
                    FieldChange::created("recipeId", json!(recipe)),
                    FieldChange::created("articleId", json!(article)),
                ])
                .build(),
        );
    }
    journal
}

/// The first page of the journal asked, read once to open the pool, then read again with the
/// statements it asked counted.
async fn first_page_counted(
    journal: Vec<ChangeEntry>,
    request: ListChangesRequest,
) -> (ChangesPage, usize) {
    let database = TestDatabase::new().await.holding_entries(journal).await;
    let reading = SqliteReadUnit::new(database.pool().clone());
    let station_time = FixedStationTime::at(time("2026-03-02T08:30:00Z"), 1);
    let read = async || {
        list_changes(
            ListChangesPorts {
                journal: &reading,
                namings: NAMINGS_OF_M1,
                station_time: &station_time,
            },
            request.clone(),
        )
        .await
        .unwrap_or_else(|e| panic!("the page: {e}"))
    };
    read().await;
    comptoir_sqlite::testing::statements::counted(read).await
}

/// The number of changes of the first page of the journal, the statements it asked, and the names
/// of its first change.
async fn first_page_of(journal: Vec<ChangeEntry>) -> (usize, usize, Vec<ObjectName>) {
    let (page, asked) = first_page_counted(journal, ListChangesRequest::default()).await;
    let names = page.changes[0].object_names.clone();
    (page.changes.len(), asked, names)
}

/// The number of changes of the first page asked of a journal of writes of two entries, the number
/// of entries of each, whether it gives a mark, and the statements it asked.
async fn first_page_of_writes(
    writes: u128,
    request: ListChangesRequest,
) -> (usize, Vec<usize>, bool, usize) {
    let (page, asked) = first_page_counted(journal_of_writes_of_two_entries(writes), request).await;
    let entries = page
        .changes
        .iter()
        .map(|change| change.entries.len())
        .collect();
    (page.changes.len(), entries, page.next.is_some(), asked)
}

/// CPT-09.5 AC2: a page of fifty entries of every kind of M1, each a write, asks four statements,
/// the page and three levels of names, as a page of ten does. The latest change, a correction of a
/// price, is named by the names its article and its supplier had then. CPT-16.16 AC3: a page of
/// fifty writes of two entries each, out of sixty, gives the mark of the next page in as many
/// statements as a page of three writes, the page and two levels of names. CPT-16.19 AC3: the
/// same pages searched for "caramel" with the person at the station give the writes of the
/// recipes alone, in two statements whatever the journal holds, the names of the journal and the
/// page: no more than the page without a search.
#[tokio::test]
async fn ac2_reads_a_page_of_fifty_entries_of_every_kind_of_m1_in_four_statements_and_ac3_a_page_of_fifty_writes_of_sixty_whatever_the_number_of_entries()
 {
    let three = first_page_of_writes(3, ListChangesRequest::default()).await;
    let sixty = first_page_of_writes(60, ListChangesRequest::default()).await;
    let searched = || ListChangesRequest {
        actor: Some(ActorKey::of(&Actor::Person, example_station())),
        after: None,
        search: Some("caramel".to_string()),
    };
    let three_searched = first_page_of_writes(3, searched()).await;
    let sixty_searched = first_page_of_writes(60, searched()).await;

    assert_eq!(
        (three, sixty),
        (
            (4, vec![2, 2, 2, 1], false, 3),
            (CHANGES_PER_PAGE, vec![2; CHANGES_PER_PAGE], true, 3),
        )
    );
    assert_eq!(
        (three_searched, sixty_searched),
        (
            (3, vec![2, 2, 2], false, 2),
            (CHANGES_PER_PAGE, vec![2; CHANGES_PER_PAGE], true, 2),
        )
    );

    let named = |id: u128, kind: &str, name: &str| ObjectName {
        kind: kind.to_string(),
        id: example_id(id),
        name: Some(name.to_string()),
    };

    let small = first_page_of(journal_of_every_kind(1)).await;
    let full = first_page_of(journal_of_every_kind(60)).await;

    assert_eq!(
        (small, full),
        (
            (
                10,
                4,
                vec![
                    named(0xa1, ARTICLE_OBJECT_KIND, "Sel exemple 1"),
                    named(0xa2, SUPPLIER_OBJECT_KIND, "Saline exemple"),
                ]
            ),
            (
                50,
                4,
                vec![
                    named(0xa1, ARTICLE_OBJECT_KIND, "Sel exemple 60"),
                    named(0xa2, SUPPLIER_OBJECT_KIND, "Saline exemple"),
                ]
            ),
        )
    );
}
