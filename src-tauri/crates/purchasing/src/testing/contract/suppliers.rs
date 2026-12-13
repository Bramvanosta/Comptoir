//! The contract of the suppliers: their repository and their reads (`supplier-repository`) and
//! the writes of a supplier with their entries (`journaled-supplier-writes`). The cases that run
//! units at the same time start them together; a store of a database takes them one after the
//! other, as its write unit holds the lock of writing from its first statement.

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{
    ChangeAction, ChangeEntry, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteId,
    WriteUnit,
};
use comptoir_kernel::Refusal;
use futures_util::future::join_all;
use serde_json::{Value, json};

use super::{
    NOW, PurchasingHarness, an_actor, example_id, in_a_unit, read, recorder, tried_in_a_unit,
};
use crate::testing::a_supplier;
use crate::{
    ChangeSupplierOutcome, ChangeSupplierPorts, ChangeSupplierRequest, CreateSupplierOutcome,
    CreateSupplierPorts, CreateSupplierRequest, DeleteSupplierOutcome, DeleteSupplierPorts,
    DeleteSupplierRequest, Supplier, SupplierAddition, SupplierChange, SupplierId, SupplierReading,
    SupplierReplacement, SupplierRepository, change_supplier, create_supplier, delete_supplier,
};

/// How many additions of one name the case of the additions at the same time starts.
const SAME_TIME_ADDITIONS: usize = 8;

fn id(last: u128) -> SupplierId {
    example_id(last).into()
}

async fn harness<H: PurchasingHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

async fn find<H: PurchasingHarness>(harness: &H, id: SupplierId) -> Option<Supplier> {
    read(harness.unit().find_supplier(id).await, "the supplier")
}

async fn find_named<H: PurchasingHarness>(harness: &H, name: &str) -> Option<Supplier> {
    let name = a_supplier().named(name).build().name().clone();
    read(
        harness.unit().find_supplier_by_name(&name).await,
        "the supplier by its name",
    )
}

async fn add<H: PurchasingHarness>(harness: &H, supplier: &Supplier) -> SupplierAddition {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_supplier(supplier).await
    })
    .await
}

// The repository of the suppliers.

/// CPT-06.3 AC1: lists an added supplier with its name and its note, and finds it by its
/// identifier and by its name.
pub async fn lists_an_added_supplier_and_finds_it_by_its_identifier_and_by_its_name<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let mill = a_supplier()
        .with_id(id(0x301))
        .named("Moulin exemple")
        .noted("Livre le mardi.\nCommande avant midi.")
        .build();

    let addition = add(&harness, &mill).await;

    assert_eq!(addition, SupplierAddition::Added);
    let listed = read(harness.unit().list_suppliers().await, "the list");
    let listed = listed.into_iter().find(|s| s.id() == mill.id());
    assert_eq!(listed.as_ref(), Some(&mill));
    let fields = listed.map(|s| (s.name().value().to_string(), s.note().map(str::to_string)));
    assert_eq!(
        fields,
        Some((
            "Moulin exemple".to_string(),
            Some("Livre le mardi.\nCommande avant midi.".to_string())
        ))
    );
    assert_eq!(find(&harness, mill.id()).await.as_ref(), Some(&mill));
    assert_eq!(find_named(&harness, "MOULIN exemple").await, Some(mill));
}

/// Keeps a supplier without a note, and a note of 2000 characters.
pub async fn keeps_a_supplier_without_a_note_and_a_note_of_2000_characters<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let without_note = a_supplier()
        .with_id(id(0x302))
        .named("Sans note exemple")
        .build();
    let long_note = a_supplier()
        .with_id(id(0x303))
        .named("Longue note exemple")
        .noted(&"é".repeat(2000))
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_supplier(&without_note).await?;
        stores.add_supplier(&long_note).await
    })
    .await;

    let kept = find(&harness, without_note.id()).await;
    assert_eq!(kept.as_ref().map(Supplier::note), Some(None));
    assert_eq!(kept, Some(without_note));
    assert_eq!(find(&harness, long_note.id()).await, Some(long_note));
}

/// Lists every supplier kept, each once (beyond the TypeScript, which lists one).
pub async fn lists_every_supplier_kept_each_once<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let kept: Vec<Supplier> = (0x370..0x373)
        .map(|n| {
            a_supplier()
                .with_id(id(n))
                .named(&format!("Liste exemple {n}"))
                .build()
        })
        .collect();
    for supplier in &kept {
        add(&harness, supplier).await;
    }

    let mut listed = read(harness.unit().list_suppliers().await, "the list");

    listed.sort_by_key(|s| s.id().to_string());
    assert_eq!(listed, kept);
}

/// A supplier added under the identifier of another fails its unit, which keeps nothing, and the
/// first stays: an identifier is made by the core, so a second one is a fault, never a value
/// (beyond the TypeScript).
pub async fn fails_the_unit_of_a_supplier_added_under_an_identifier_a_supplier_has_and_keeps_the_first<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let first = a_supplier()
        .with_id(id(0x375))
        .named("Premier exemple")
        .build();
    let second = a_supplier()
        .with_id(id(0x375))
        .named("Second exemple")
        .build();
    add(&harness, &first).await;

    let tried = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_supplier(&second).await
    })
    .await;

    assert!(
        matches!(tried, Err(WriteFailure::Failed(_))),
        "the unit did not fail: {tried:?}"
    );
    assert_eq!(find(&harness, first.id()).await, Some(first));
    assert_eq!(find_named(&harness, "Second exemple").await, None);
}

/// Finds no supplier by an identifier or a name no supplier has.
pub async fn finds_no_supplier_by_an_identifier_or_a_name_no_supplier_has<H: PurchasingHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(find(&harness, id(0x304)).await, None);
    assert_eq!(find_named(&harness, "Absent exemple").await, None);
}

/// CPT-06.3 AC1: refuses a supplier whose name a supplier has in another letter case, an accented
/// letter too, and keeps the first.
pub async fn refuses_a_supplier_whose_name_a_supplier_has_in_another_letter_case_and_keeps_the_first<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let first = a_supplier()
        .with_id(id(0x305))
        .named("Épicerie exemple")
        .build();
    add(&harness, &first).await;

    let second = a_supplier()
        .with_id(id(0x306))
        .named("éPICERIE EXEMPLE")
        .build();
    let addition = add(&harness, &second).await;

    assert_eq!(addition, SupplierAddition::NameAlreadyUsed);
    assert_eq!(find_named(&harness, "Épicerie exemple").await, Some(first));
    assert_eq!(find(&harness, id(0x306)).await, None);
}

/// CPT-06.3 AC1, AC3 of CPT-06.14: keeps one of the suppliers added with one name at the same time,
/// and refuses the others, every unit ending.
pub async fn keeps_one_of_the_suppliers_added_with_one_name_at_the_same_time_and_refuses_the_others<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let same_time: Vec<Supplier> = (0..SAME_TIME_ADDITIONS)
        .map(|n| {
            a_supplier()
                .with_id(id(0x310 + n as u128))
                .named("Même instant exemple")
                .build()
        })
        .collect();

    let additions = join_all(same_time.iter().map(|supplier| add(&harness, supplier))).await;

    let count = |kind: SupplierAddition| additions.iter().filter(|a| **a == kind).count();
    assert_eq!(
        (
            count(SupplierAddition::Added),
            count(SupplierAddition::NameAlreadyUsed)
        ),
        (1, SAME_TIME_ADDITIONS - 1)
    );
}

/// CPT-06.3 AC1: refuses to replace a supplier by one whose name another supplier has in another
/// letter case, and keeps both as they were.
pub async fn refuses_to_replace_a_supplier_by_one_whose_name_another_supplier_has_and_keeps_both<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let dairy = a_supplier()
        .with_id(id(0x320))
        .named("Laiterie exemple")
        .build();
    let farm = a_supplier()
        .with_id(id(0x321))
        .named("Ferme exemple")
        .build();
    let renamed = a_supplier()
        .with_id(farm.id())
        .named("LAITERIE exemple")
        .build();

    let replacement = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_supplier(&dairy).await?;
        stores.add_supplier(&farm).await?;
        stores.replace_supplier(&renamed).await
    })
    .await;

    assert_eq!(replacement, SupplierReplacement::NameAlreadyUsed);
    assert_eq!(find(&harness, farm.id()).await, Some(farm));
    assert_eq!(find(&harness, dairy.id()).await, Some(dairy));
}

/// Replaces the name of a supplier, its own in another letter case too, and its note, then removes
/// the note, read for its change.
pub async fn replaces_the_name_of_a_supplier_and_its_note_then_removes_the_note_read_for_its_change<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let market = a_supplier()
        .with_id(id(0x322))
        .named("Marché exemple")
        .build();
    let rewritten = a_supplier()
        .with_id(id(0x322))
        .named("MARCHÉ exemple")
        .noted("Le jeudi.")
        .build();
    add(&harness, &market).await;

    let replacement = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let before = stores.find_supplier_for_change(market.id()).await?;
        Ok((before, stores.replace_supplier(&rewritten).await?))
    })
    .await;
    let kept_with_its_note = find(&harness, market.id()).await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_supplier(&market).await
    })
    .await;

    assert_eq!(
        replacement,
        (Some(market.clone()), SupplierReplacement::Replaced)
    );
    assert_eq!(kept_with_its_note, Some(rewritten));
    assert_eq!(find(&harness, market.id()).await, Some(market));
}

/// Says that no supplier has the identifier of a replacement, reads none for a change, and keeps
/// nothing.
pub async fn says_that_no_supplier_has_the_identifier_of_a_replacement_reads_none_for_a_change_and_keeps_nothing<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let unknown = a_supplier()
        .with_id(id(0x324))
        .named("Inconnu exemple")
        .build();

    let outcome = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let read = stores.find_supplier_for_change(unknown.id()).await?;
        Ok((read, stores.replace_supplier(&unknown).await?))
    })
    .await;

    assert_eq!(outcome, (None, SupplierReplacement::UnknownSupplier));
    assert_eq!(find(&harness, unknown.id()).await, None);
}

/// CPT-06.3 AC5: removes a supplier, which leaves the list, and says that it removed none the
/// second time.
pub async fn removes_a_supplier_which_leaves_the_list_and_says_that_it_removed_none_the_second_time<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let grocer = a_supplier()
        .with_id(id(0x325))
        .named("Primeur exemple")
        .build();
    add(&harness, &grocer).await;

    let removals = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.remove_supplier(grocer.id()).await?,
            stores.remove_supplier(grocer.id()).await?,
        ])
    })
    .await;

    assert_eq!(removals, [true, false]);
    let listed = read(harness.unit().list_suppliers().await, "the list");
    assert!(!listed.contains(&grocer), "the supplier is still listed");
    assert_eq!(find(&harness, grocer.id()).await, None);
}

// The writes of a supplier with their entries.

fn entry_id(last: u128) -> uuid::Uuid {
    example_id(0x4e00 | last)
}

/// The entry of a write of a supplier by the example actor, now.
fn entry(
    n: u128,
    object_id: SupplierId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> ChangeEntry {
    let change = ObjectChange {
        object_kind: "supplier".to_string(),
        object_id: object_id.to_string(),
        action,
        fields,
    };
    ChangeEntry::of(
        entry_id(n),
        &an_actor(),
        example_station(),
        time(NOW),
        change,
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    // Each entry the first of its write, unless a case says otherwise.
    .in_write(Some(WriteId::new(entry_id(n))))
}

async fn create<H: PurchasingHarness>(
    harness: &H,
    ids: &TheseIds,
    name: &str,
    note: Option<&str>,
) -> Result<Supplier, Refusal<CreateSupplierOutcome>> {
    let ports = CreateSupplierPorts {
        suppliers: harness.unit(),
        writes: harness.unit(),
        ids,
    };
    let request = CreateSupplierRequest {
        name: name.to_string(),
        note: note.map(str::to_string),
        actor: an_actor(),
    };
    read(create_supplier(ports, request).await, "the creation")
}

async fn change_note<H: PurchasingHarness>(
    harness: &H,
    id: SupplierId,
    note: Option<&str>,
) -> Result<(), ChangeSupplierOutcome> {
    let ports = ChangeSupplierPorts {
        suppliers: harness.unit(),
        writes: harness.unit(),
    };
    let change = SupplierChange {
        note: Some(note.map(str::to_string)),
        ..SupplierChange::default()
    };
    let request = ChangeSupplierRequest {
        id,
        change,
        actor: an_actor(),
    };
    let changed = read(change_supplier(ports, request).await, "the change");
    changed.map(|_| ()).map_err(|refusal| refusal.outcome)
}

async fn delete<H: PurchasingHarness>(
    harness: &H,
    id: SupplierId,
) -> Result<(), DeleteSupplierOutcome> {
    let ports = DeleteSupplierPorts {
        writes: harness.unit(),
    };
    let request = DeleteSupplierRequest {
        id,
        actor: an_actor(),
    };
    let deleted = read(delete_supplier(ports, request).await, "the deletion");
    deleted.map_err(|refusal| refusal.outcome)
}

async fn entries<H: PurchasingHarness>(harness: &H) -> Vec<ChangeEntry> {
    let recorded = harness.recorded().await;
    recorded.into_iter().map(|r| r.entry).collect()
}

/// Keeps neither the row of a supplier nor an entry written through its stores when its work fails
/// after both.
pub async fn keeps_neither_the_supplier_nor_an_entry_when_the_work_fails_after_both<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new([entry_id(1)]))).await;
    let supplier = a_supplier()
        .with_id(id(0x4f1))
        .named("Défait exemple")
        .build();
    let failure = harness.a_failure();
    let failure_said = failure.to_string();

    let unit = harness
        .unit()
        .run(
            &an_actor(),
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_supplier(&supplier).await?;
                entries.record(ObjectChange {
                    object_kind: "supplier".to_string(),
                    object_id: supplier.id().to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("name", json!("Défait exemple"))],
                });
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    match unit {
        Err(WriteFailure::Failed(e)) => assert_eq!(e.to_string(), failure_said),
        other => panic!("the unit did not fail with the failure of its work: {other:?}"),
    }
    assert_eq!(find(&harness, supplier.id()).await, None);
    assert_eq!(entries(&harness).await, []);
}

/// CPT-06.3 AC1, AC5: keeps the row of a supplier and the entry of each write together: created
/// with its name and its note, the note changed with its value before and after, deleted.
pub async fn keeps_the_supplier_and_the_entry_of_each_write_together_created_changed_deleted<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new((2..=4).map(entry_id)))).await;
    let supplier_id = id(0x4f2);
    let ids = TheseIds::new([supplier_id.into()]);

    let created = create(&harness, &ids, "Crémerie exemple", Some("Livre le mardi.")).await;
    let listed = read(harness.unit().list_suppliers().await, "the list");
    let changed = change_note(&harness, supplier_id, None).await;
    let kept = find(&harness, supplier_id).await;
    let deleted = delete(&harness, supplier_id).await;

    let creamery = || a_supplier().with_id(supplier_id).named("Crémerie exemple");
    assert_eq!(created, Ok(creamery().noted("Livre le mardi.").build()));
    assert_eq!((changed, deleted), (Ok(()), Ok(())));
    assert!(listed.contains(&creamery().noted("Livre le mardi.").build()));
    assert_eq!(kept, Some(creamery().build()));
    assert_eq!(find(&harness, supplier_id).await, None);
    assert_eq!(
        entries(&harness).await,
        [
            entry(
                2,
                supplier_id,
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Crémerie exemple")),
                    FieldChange::created("note", json!("Livre le mardi.")),
                ],
            ),
            entry(
                3,
                supplier_id,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "note",
                    json!("Livre le mardi."),
                    Value::Null
                )],
            ),
            entry(
                4,
                supplier_id,
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("name", json!("Crémerie exemple")),
                    FieldChange::deleted("note", Value::Null),
                ],
            ),
        ]
    );
}

/// CPT-06.3 AC1: refuses the name of a supplier in another letter case with that supplier, the
/// unit ending, and journals nothing.
pub async fn refuses_the_name_of_a_supplier_in_another_letter_case_with_that_supplier_and_journals_nothing<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new([entry_id(5), entry_id(6)]))).await;
    let ids = TheseIds::new([id(0x4f3).into(), id(0x4f4).into()]);
    create(&harness, &ids, "Thés exemple", None).await.ok();

    let refused = create(&harness, &ids, "THÉS exemple", None).await;

    let first = a_supplier()
        .with_id(id(0x4f3))
        .named("Thés exemple")
        .build();
    assert_eq!(
        refused,
        Err(Refusal {
            outcome: CreateSupplierOutcome::NameAlreadyUsed {
                existing: Some(first),
            },
            message: "the name is already used by the supplier \"Thés exemple\"".to_string(),
        })
    );
    let journaled: Vec<String> = entries(&harness)
        .await
        .iter()
        .map(|e| e.object_id().to_string())
        .collect();
    assert_eq!(journaled, [id(0x4f3).to_string()]);
}

/// AC4 of CPT-06.14: applies two changes of one supplier made at the same time one after the other,
/// each journaling the true value before.
pub async fn applies_two_changes_of_one_supplier_made_at_the_same_time_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let supplier_id = id(0x4f5);
    let ids = TheseIds::new([supplier_id.into()]);
    create(&harness, &ids, "Verger exemple", None).await.ok();

    let notes = ["Le mardi.", "Le jeudi."];
    let changes = join_all(notes.map(|note| change_note(&harness, supplier_id, Some(note)))).await;

    assert_eq!(changes, [Ok(()), Ok(())], "both changed");
    let changed: Vec<Vec<FieldChange>> = entries(&harness)
        .await
        .into_iter()
        .filter(|e| e.action() == ChangeAction::Changed)
        .map(|e| e.fields().to_vec())
        .collect();
    let chained = |first: &str, second: &str| {
        vec![
            vec![FieldChange::changed("note", Value::Null, json!(first))],
            vec![FieldChange::changed("note", json!(first), json!(second))],
        ]
    };
    assert!(
        changed == chained(notes[0], notes[1]) || changed == chained(notes[1], notes[0]),
        "the entries do not chain: {changed:?}"
    );
}

/// The tests of every case of this suite for a harness: `suppliers_contract!(Harness, #[test]
/// with at_once)` or `suppliers_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! suppliers_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(suppliers; [$($form)*];
            lists_an_added_supplier_and_finds_it_by_its_identifier_and_by_its_name,
            keeps_a_supplier_without_a_note_and_a_note_of_2000_characters,
            lists_every_supplier_kept_each_once,
            fails_the_unit_of_a_supplier_added_under_an_identifier_a_supplier_has_and_keeps_the_first,
            finds_no_supplier_by_an_identifier_or_a_name_no_supplier_has,
            refuses_a_supplier_whose_name_a_supplier_has_in_another_letter_case_and_keeps_the_first,
            keeps_one_of_the_suppliers_added_with_one_name_at_the_same_time_and_refuses_the_others,
            refuses_to_replace_a_supplier_by_one_whose_name_another_supplier_has_and_keeps_both,
            replaces_the_name_of_a_supplier_and_its_note_then_removes_the_note_read_for_its_change,
            says_that_no_supplier_has_the_identifier_of_a_replacement_reads_none_for_a_change_and_keeps_nothing,
            removes_a_supplier_which_leaves_the_list_and_says_that_it_removed_none_the_second_time,
            keeps_neither_the_supplier_nor_an_entry_when_the_work_fails_after_both,
            keeps_the_supplier_and_the_entry_of_each_write_together_created_changed_deleted,
            refuses_the_name_of_a_supplier_in_another_letter_case_with_that_supplier_and_journals_nothing,
            applies_two_changes_of_one_supplier_made_at_the_same_time_one_after_the_other,
        );
    };
}
