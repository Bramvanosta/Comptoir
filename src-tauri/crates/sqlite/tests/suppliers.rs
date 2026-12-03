//! Purchasing's suppliers on SQLite: the contract suite of the suppliers (`comptoir_purchasing::
//! testing::contract::suppliers`), each case on a database of its own, then what holds on SQLite
//! alone: two renames on two connections, the second asking for the lock while the first holds it,
//! where PostgreSQL's case waited for a lock; the rows the table refuses; a row the domain refuses,
//! whose read fails.

mod support;

use std::sync::Arc;

use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_purchasing::testing::a_supplier;
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::{SupplierId, SupplierReading, SupplierReplacement, SupplierRepository};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::HELD;
use support::{Sqlite, insert_past_the_checks, refused_with, sqlite};
use tokio::sync::oneshot;

mod contract {
    use super::support::Sqlite;

    comptoir_purchasing::suppliers_contract!(Sqlite, #[tokio::test] async);
}

const AN_ID: &str = "00000000-0000-4000-8000-0000000003ee";

/// CPT-06.3 AC1 on PostgreSQL, "lets the unique constraint refuse one of two renames to one name
/// made at the same time": AC3 and AC4. The first unit renames, then holds the lock of writing
/// until the second, from another connection, has asked for it, and a while more; the second
/// begins once the first ended, reads the name it kept, is refused as a value, and its unit ends
/// and still writes.
#[tokio::test]
async fn of_two_renames_to_one_name_from_two_connections_the_second_is_refused_as_a_value_and_its_unit_still_writes()
 {
    let harness = sqlite().await;
    let baker_id: SupplierId = example_id(0x330).into();
    let roaster_id: SupplierId = example_id(0x331).into();
    let named = |id, name: &str| a_supplier().with_id(id).named(name).build();
    let (baker, roaster) = (
        named(baker_id, "Fournil exemple"),
        named(roaster_id, "Brûlerie exemple"),
    );
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.add_supplier(&baker).await?;
                stores.add_supplier(&roaster).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the additions: {e}"));
    let (has_renamed, first_has_renamed) = oneshot::channel();
    let (begins, second_begins) = oneshot::channel::<()>();
    let first_unit = Arc::clone(&harness.unit);
    let counter = named(baker_id, "Comptoir exemple");

    let first = tokio::spawn(async move {
        first_unit
            .run(
                &Actor::Person,
                async |stores: &mut SqliteStores, entries: &mut Entries| {
                    stores.find_supplier_for_change(counter.id()).await?;
                    let replacement = stores.replace_supplier(&counter).await?;
                    entries.record(an_example_write());
                    let _ = has_renamed.send(());
                    let _ = second_begins.await;
                    tokio::time::sleep(HELD).await;
                    Ok(Outcome::Commit(replacement))
                },
            )
            .await
    });
    first_has_renamed.await.expect("the first unit renamed");
    let _ = begins.send(());
    let second = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.find_supplier_for_change(roaster_id).await?;
                let refused = stores
                    .replace_supplier(&named(roaster_id, "COMPTOIR exemple"))
                    .await?;
                let replaced = stores
                    .replace_supplier(&named(roaster_id, "Torréfacteur exemple"))
                    .await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit([refused, replaced]))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the second unit: {e}"));
    let first = first
        .await
        .expect("the first unit ends")
        .unwrap_or_else(|e| panic!("the first unit: {e}"));

    assert_eq!(
        (first, second),
        (
            SupplierReplacement::Replaced,
            [
                SupplierReplacement::NameAlreadyUsed,
                SupplierReplacement::Replaced
            ]
        )
    );
    let name_of = async |id| {
        let supplier = harness.unit.find_supplier(id).await.expect("the supplier");
        supplier.map(|s| s.name().value().to_string())
    };
    assert_eq!(name_of(baker_id).await.as_deref(), Some("Comptoir exemple"));
    assert_eq!(
        name_of(roaster_id).await.as_deref(),
        Some("Torréfacteur exemple")
    );
}

/// Inserts a row of a supplier past the application.
async fn insert(
    harness: &Sqlite,
    id: &str,
    name: &str,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO supplier (id, name, folded_name, note) VALUES (?, ?, lower(?), ?)")
        .bind(id)
        .bind(name)
        .bind(name)
        .bind(note)
        .execute(harness.database.pool())
        .await
        .map(|_| ())
}

/// What the application reads as no note, written past the application: the table refuses it; an
/// identifier in any other spelling than the one the application writes; a second name that folds
/// alike.
#[tokio::test]
async fn the_table_refuses_an_empty_note_an_identifier_spelled_otherwise_and_a_name_used_already() {
    let harness = sqlite().await;

    let empty = insert(&harness, AN_ID, "Refusé exemple", Some("")).await;
    assert_eq!(
        refused_with(empty, "an empty note"),
        "CHECK constraint failed: supplier_note_not_empty"
    );
    let ids = [
        "00000000-0000-4000-8000-0000000003EE",
        "00000000000040008000000000000003ee",
        "{00000000-0000-4000-8000-0000000003ee}",
        "not-a-uuid",
    ];
    for id in ids {
        let refused = insert(&harness, id, "Identifiant exemple", None).await;
        assert_eq!(
            refused_with(refused, id),
            "CHECK constraint failed: supplier_id_a_uuid",
            "{id}"
        );
    }
    insert(&harness, AN_ID, "Moulin exemple", None)
        .await
        .expect("a supplier the domain takes");
    let other_id = "00000000-0000-4000-8000-0000000003ef";
    let same_name = insert(&harness, other_id, "MOULIN exemple", None).await;
    assert_eq!(
        refused_with(same_name, "a name used"),
        "UNIQUE constraint failed: supplier.folded_name"
    );
}

/// AC2: a row written past the application that the domain refuses, kept by the table, makes its
/// read fail, naming the supplier and never a value of the row: a name holding a control
/// character, a note too long. A row kept past the checks of the table whose identifier is spelled
/// otherwise than the application writes it fails the list, without repeating the identifier.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail() {
    let long_note = format!("Note exemple {}", "é".repeat(2000));
    let rows = [
        ("Moulin\u{7}exemple", None, "the name of a supplier"),
        ("Moulin exemple", Some(long_note.as_str()), "the note"),
    ];
    for (name, note, why) in rows {
        let harness = sqlite().await;
        insert(&harness, AN_ID, name, note)
            .await
            .expect("a row the table takes");
        let said = format!("the supplier {AN_ID} is kept in a row the domain refuses: {why}");
        let id: SupplierId = uuid::Uuid::parse_str(AN_ID).expect("an identifier").into();
        let reads = [
            (
                "the read by identifier",
                harness.unit.find_supplier(id).await.map(|_| ()),
            ),
            ("the list", harness.unit.list_suppliers().await.map(|_| ())),
        ];
        for (read, result) in reads {
            let Err(e) = result else {
                panic!("{read} of {name:?} gave a value");
            };
            let message = e.to_string();
            assert!(
                message.contains(&said),
                "{read} fails with another message: {message}"
            );
            assert!(
                !message.contains("Moulin") && !message.contains("Note exemple"),
                "{read} repeats a value of the row: {message}"
            );
        }
    }

    let harness = sqlite().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO supplier (id, name, folded_name) VALUES (?, ?, ?)",
        &[
            "00000000-0000-4000-8000-0000000003EE",
            "Moulin exemple",
            "moulin exemple",
        ],
    )
    .await;
    let Err(e) = harness.unit.list_suppliers().await else {
        panic!("the list gave a value");
    };
    let message = e.to_string();
    assert!(
        message.contains(
            "a row of the table supplier is one the domain refuses: its identifier is not a UUID"
        ),
        "the list fails with another message: {message}"
    );
    assert!(
        !message.contains("3EE"),
        "the list repeats the identifier: {message}"
    );
}
