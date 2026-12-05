//! The operations of the suppliers, on Purchasing in memory: each case of the route tests of the
//! TypeScript (removed in CPT-06.20) that is not about HTTP, kept, its body the arguments of the
//! command, its answer the command's, and its refusal the typed error with the route's code as its
//! kind, compared as JSON. What the types of the bindings refuse (a property they do not name, a
//! name missing, a note that is no text, a note given as `null` to a creation) is refused as the
//! arguments are read, before any operation runs.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::{ActorKind, ChangeAction};
use comptoir_kernel::Unit;
use comptoir_lib::commands::{
    change_supplier_inner, create_article_inner, create_supplier_inner, delete_supplier_inner,
    list_shown_suppliers_inner, list_suppliers_inner, read_supplier_inner,
};
use comptoir_lib::contract::{ErrorDto, SupplierChange, SupplierCreation};
use serde_json::{Value, json};
use support::{InMemory, arguments, id_of, json_of, of, offer_added, unreadable};

const FIRST_SUPPLIER: &str = "00000000-0000-4000-8000-000000000001";
/// The identifier of what is created after the first supplier: here, an article.
const SECOND_OBJECT: &str = "00000000-0000-4000-8000-000000000002";
const A_NOTE: &str = "Livre le mardi.\nCommande avant midi.";

fn wholesaler() -> Value {
    json!({ "name": "Grossiste exemple" })
}

/// Creates a supplier as the person at the station: what the command answered, as JSON.
async fn created(station: &InMemory, body: Value) -> Result<Value, Value> {
    let creation: SupplierCreation = arguments(body);
    as_json(create_supplier_inner(&station.ports(), creation).await)
}

async fn changed(station: &InMemory, id: &str, body: Value) -> Result<Value, Value> {
    let change: SupplierChange = arguments(body);
    as_json(change_supplier_inner(&station.ports(), id_of(id), change).await)
}

async fn deleted(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(delete_supplier_inner(&station.ports(), id_of(id)).await)
}

async fn read(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(read_supplier_inner(&station.ports(), id_of(id)).await)
}

async fn listed(station: &InMemory) -> Result<Value, Value> {
    as_json(list_suppliers_inner(&station.ports()).await)
}

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

fn invalid(field: &str, message: &str) -> Value {
    json!({ "kind": "invalid_input", "message": message, "data": { "field": field } })
}

/// The refusal of a text a person typed, about `field`, and why.
fn refused_as(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

/// A field of an entry: its name, and its value before and after, `None` where it has none.
type Field = (String, Option<Value>, Option<Value>);

/// The entries of the journal: who wrote, about what kind of object, what it did, and its fields.
fn entries_of(station: &InMemory) -> Vec<(ActorKind, String, ChangeAction, Vec<Field>)> {
    station
        .entries()
        .into_iter()
        .map(|recorded| {
            let entry = recorded.entry;
            let fields = entry
                .fields()
                .iter()
                .map(|field| {
                    (
                        field.name().to_string(),
                        field.before().cloned(),
                        field.after().cloned(),
                    )
                })
                .collect();
            (
                entry.actor().kind(),
                entry.object_kind().to_string(),
                entry.action(),
                fields,
            )
        })
        .collect()
}

fn field(name: &str, before: Option<Value>, after: Option<Value>) -> Field {
    (name.to_string(), before, after)
}

#[test]
fn refuses_a_property_the_route_does_not_know_in_a_creation_and_in_a_change_before_any_operation() {
    assert!(unreadable::<SupplierCreation>(
        json!({ "name": "Grossiste exemple", "city": "Exemple" })
    ));
    assert!(unreadable::<SupplierChange>(json!({ "city": "Exemple" })));
}

#[test]
fn refuses_before_any_operation_a_creation_the_types_of_the_bindings_refuse() {
    for (what, body) in [
        ("no name", json!({})),
        (
            "a note that is no text",
            json!({ "name": "Grossiste exemple", "note": 12 }),
        ),
        (
            "a note given as null, which only a change removes",
            json!({ "name": "Grossiste exemple", "note": null }),
        ),
    ] {
        assert!(unreadable::<SupplierCreation>(body), "{what}");
    }
}

#[tokio::test]
async fn refuses_the_creation_of_a_supplier_with_a_text_longer_than_the_route_read_with_the_field_that_is_wrong()
 {
    for (what, body, refusal) in [
        (
            "a name among more spaces than the text read",
            json!({ "name": format!("a{}", " ".repeat(200)) }),
            refused_as(
                "name",
                "too_long",
                "Too big: expected string to have <=200 characters.",
            ),
        ),
        (
            "a note among more spaces than the text read, which the supplier would take",
            json!({ "name": "Grossiste exemple", "note": format!("a{}", " ".repeat(4000)) }),
            invalid(
                "note",
                "Too big: expected string to have <=4000 characters.",
            ),
        ),
    ] {
        let station = InMemory::new();

        let creation = created(&station, body).await;

        assert_eq!(creation, Err(refusal), "{what}");
        assert!(station.entries().is_empty(), "{what}");
    }
}

#[tokio::test]
async fn refuses_a_change_whose_name_or_note_is_longer_than_the_route_read() {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");

    let name = changed(&station, FIRST_SUPPLIER, json!({ "name": "a".repeat(201) })).await;
    let note = changed(
        &station,
        FIRST_SUPPLIER,
        json!({ "note": "a".repeat(4001) }),
    )
    .await;

    assert_eq!(
        name,
        Err(refused_as(
            "name",
            "too_long",
            "Too big: expected string to have <=200 characters."
        ))
    );
    assert_eq!(
        note,
        Err(invalid(
            "note",
            "Too big: expected string to have <=4000 characters."
        ))
    );
    assert_eq!(station.entries().len(), 1);
}

#[tokio::test]
async fn reads_a_note_of_2000_characters_whose_line_breaks_are_each_written_in_two_characters_which_the_supplier_writes_in_one()
 {
    let station = InMemory::new();
    let lines = vec!["a"; 1000];

    let creation = created(
        &station,
        json!({ "name": "Grossiste exemple", "note": format!("{}a", lines.join("\r\n")) }),
    )
    .await;

    assert_eq!(
        creation.expect("the supplier")["note"],
        json!(format!("{}a", lines.join("\n")))
    );
}

#[tokio::test]
async fn answers_what_the_supplier_refuses_as_an_invalid_input_with_the_field_it_is_about() {
    let station = InMemory::new();

    created(&station, wholesaler()).await.expect("the supplier");
    let unnamed = created(&station, json!({ "name": "   " })).await;
    let noted = changed(
        &station,
        FIRST_SUPPLIER,
        json!({ "note": "a".repeat(2001) }),
    )
    .await;
    let with_a_tab = created(
        &station,
        json!({ "name": "Moulin exemple", "note": "Livre\tle mardi" }),
    )
    .await;

    assert_eq!(
        unnamed,
        Err(refused_as(
            "name",
            "empty",
            "The name of a supplier is empty: expected 1 to 120 characters."
        ))
    );
    assert_eq!(
        noted,
        Err(invalid(
            "note",
            "The note of a supplier has more than 2000 characters."
        ))
    );
    assert_eq!(
        with_a_tab,
        Err(invalid(
            "note",
            "The note of a supplier holds a control or format character other than a line break, such as a tab."
        ))
    );
    assert_eq!(station.entries().len(), 1);
}

#[tokio::test]
async fn cpt_23_6_ac3_keeps_a_name_typed_among_spaces_trimmed_its_runs_made_one_and_refuses_one_empty_or_longer_than_120_characters_on_the_name()
 {
    let station = InMemory::new();
    let too_long = "a".repeat(121);

    let creation = created(&station, json!({ "name": "  Grossiste   exemple  " })).await;
    let renamed = changed(
        &station,
        FIRST_SUPPLIER,
        json!({ "name": " Moulin  du   Nord exemple " }),
    )
    .await;
    let empty = created(&station, json!({ "name": "" })).await;
    let longer = created(&station, json!({ "name": too_long })).await;
    let renamed_empty = changed(&station, FIRST_SUPPLIER, json!({ "name": "   " })).await;
    let renamed_longer = changed(&station, FIRST_SUPPLIER, json!({ "name": too_long })).await;

    assert_eq!(
        creation.expect("the supplier")["name"],
        json!("Grossiste exemple")
    );
    assert_eq!(
        renamed.expect("the supplier")["name"],
        json!("Moulin du Nord exemple")
    );
    let refused_empty = refused_as(
        "name",
        "empty",
        "The name of a supplier is empty: expected 1 to 120 characters.",
    );
    let refused_longer = refused_as(
        "name",
        "too_long",
        "The name of a supplier has more than 120 characters.",
    );
    assert_eq!(empty, Err(refused_empty.clone()));
    assert_eq!(renamed_empty, Err(refused_empty));
    assert_eq!(longer, Err(refused_longer.clone()));
    assert_eq!(renamed_longer, Err(refused_longer));
    assert_eq!(station.entries().len(), 2);
}

#[tokio::test]
async fn cpt_06_3_ac1_and_cpt_06_16_ac4_creates_a_supplier_with_a_name_and_a_note_lists_it_and_journals_its_creation_by_the_person_at_the_station()
 {
    let station = InMemory::new();

    let creation = created(
        &station,
        json!({ "name": "Grossiste exemple", "note": A_NOTE }),
    )
    .await;
    let list = listed(&station).await;

    let supplier = json!({ "id": FIRST_SUPPLIER, "name": "Grossiste exemple", "note": A_NOTE });
    assert_eq!(creation, Ok(supplier.clone()));
    let mut listed_supplier = supplier;
    listed_supplier["offerCount"] = json!(0);
    assert_eq!(list, Ok(json!({ "suppliers": [listed_supplier] })));
    assert_eq!(
        entries_of(&station),
        [(
            ActorKind::Person,
            "supplier".to_string(),
            ChangeAction::Created,
            vec![
                field("name", None, Some(json!("Grossiste exemple"))),
                field("note", None, Some(json!(A_NOTE))),
            ]
        )]
    );
}

#[tokio::test]
async fn cpt_06_3_ac1_refuses_a_name_another_supplier_has_in_another_letter_case_with_that_supplier()
 {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");

    let refused = created(&station, json!({ "name": "GROSSISTE exemple" })).await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "supplier_name_already_used",
            "message": "The name is already used by the supplier \"Grossiste exemple\".",
            "data": { "supplier": { "id": FIRST_SUPPLIER, "name": "Grossiste exemple" } },
        }))
    );
}

#[tokio::test]
async fn cpt_06_3_ac5_refuses_the_deletion_of_a_supplier_that_has_an_offer_with_its_offers_and_keeps_it()
 {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");
    let article =
        arguments(json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" }));
    create_article_inner(&station.ports(), article)
        .await
        .expect("the article");
    offer_added(
        &station.ports(),
        SECOND_OBJECT,
        FIRST_SUPPLIER,
        of(25, Unit::Kilogram),
        Some("sac"),
    )
    .await;

    let refused = deleted(&station, FIRST_SUPPLIER).await;

    let twenty_five_kilograms =
        json!({ "value": { "numerator": "25", "denominator": "1" }, "unit": "kilogram" });
    assert_eq!(
        refused,
        Err(json!({
            "kind": "supplier_in_use",
            "message": "The supplier \"Grossiste exemple\" cannot be deleted: it is used by the offer \"Farine exemple T55, sac, 25 kg\".",
            "data": { "offers": [{
                // What is created after the article: the offer.
                "offerId": "00000000-0000-4000-8000-000000000003",
                "articleId": SECOND_OBJECT,
                "articleName": "Farine exemple T55",
                "pack": "sac, 25 kg",
                "packShown": "sac de 25 kg",
                "packSize": twenty_five_kilograms,
                "packName": "sac",
            }],
            "offersShown": "1 offre",
            "removalShown": "Supprime-la d'abord depuis la page de son article" },
        }))
    );
    assert!(read(&station, FIRST_SUPPLIER).await.is_ok());
}

#[tokio::test]
async fn cpt_23_6_writes_the_offers_of_a_supplier_in_use_and_what_to_do_of_them_agreeing_with_their_number()
 {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");
    let article =
        arguments(json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" }));
    create_article_inner(&station.ports(), article)
        .await
        .expect("the article");
    for (size, name) in [(25, "sac"), (10, "carton")] {
        offer_added(
            &station.ports(),
            SECOND_OBJECT,
            FIRST_SUPPLIER,
            of(size, Unit::Kilogram),
            Some(name),
        )
        .await;
    }

    let refused = deleted(&station, FIRST_SUPPLIER)
        .await
        .expect_err("two offers");

    assert_eq!(
        (
            &refused["data"]["offersShown"],
            &refused["data"]["removalShown"]
        ),
        (
            &json!("2 offres"),
            &json!("Supprime-les d'abord depuis la page de leur article")
        )
    );
}

#[tokio::test]
async fn cpt_06_3_ac5_deletes_a_supplier_without_an_offer_which_is_then_unknown() {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");

    let deletion = deleted(&station, FIRST_SUPPLIER).await;

    assert_eq!(deletion, Ok(Value::Null));
    assert_eq!(listed(&station).await, Ok(json!({ "suppliers": [] })));
}

#[tokio::test]
async fn changes_only_the_fields_given_removes_a_note_given_as_null_or_empty_and_journals_each_change_by_the_person_at_the_station()
 {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");

    let noted = changed(&station, FIRST_SUPPLIER, json!({ "note": A_NOTE })).await;
    let unchanged = changed(&station, FIRST_SUPPLIER, json!({})).await;
    let renamed = changed(
        &station,
        FIRST_SUPPLIER,
        json!({ "name": "Moulin exemple" }),
    )
    .await;
    let without_note = changed(&station, FIRST_SUPPLIER, json!({ "note": null })).await;
    changed(&station, FIRST_SUPPLIER, json!({ "note": A_NOTE }))
        .await
        .expect("noted again");
    let emptied = changed(&station, FIRST_SUPPLIER, json!({ "note": " " })).await;

    let supplier =
        |name: &str, note: Value| json!({ "id": FIRST_SUPPLIER, "name": name, "note": note });
    assert_eq!(noted, Ok(supplier("Grossiste exemple", json!(A_NOTE))));
    assert_eq!(unchanged, Ok(supplier("Grossiste exemple", json!(A_NOTE))));
    assert_eq!(renamed, Ok(supplier("Moulin exemple", json!(A_NOTE))));
    assert_eq!(without_note, Ok(supplier("Moulin exemple", Value::Null)));
    assert_eq!(emptied, Ok(supplier("Moulin exemple", Value::Null)));
    let changes = |name: &str, before: Value, after: Value| {
        (
            ActorKind::Person,
            "supplier".to_string(),
            ChangeAction::Changed,
            vec![field(name, Some(before), Some(after))],
        )
    };
    assert_eq!(
        entries_of(&station)[1..],
        [
            changes("note", Value::Null, json!(A_NOTE)),
            changes("name", json!("Grossiste exemple"), json!("Moulin exemple")),
            changes("note", json!(A_NOTE), Value::Null),
            changes("note", Value::Null, json!(A_NOTE)),
            changes("note", json!(A_NOTE), Value::Null),
        ]
    );
}

#[tokio::test]
async fn answers_the_code_of_an_unknown_supplier_to_a_change_and_a_deletion_of_an_identifier_no_supplier_has()
 {
    let station = InMemory::new();
    let unknown = "00000000-0000-4000-8000-0000000000f9";
    let refusal = json!({
        "kind": "unknown_supplier",
        "message": format!("No supplier has the identifier {unknown}."),
    });

    let change = changed(&station, unknown, json!({ "name": "Moulin exemple" })).await;
    let deletion = deleted(&station, unknown).await;

    assert_eq!(change, Err(refusal.clone()));
    assert_eq!(deletion, Err(refusal));
}

#[tokio::test]
async fn reads_a_supplier_and_answers_the_code_of_its_own_to_an_identifier_no_supplier_has_read_in_lower_case()
 {
    let station = InMemory::new();
    created(&station, wholesaler()).await.expect("the supplier");
    let unknown = "00000000-0000-4000-8000-0000000000F9";

    let found = read(&station, FIRST_SUPPLIER).await;
    let not_found = read(&station, unknown).await;

    assert_eq!(
        found,
        Ok(json!({ "id": FIRST_SUPPLIER, "name": "Grossiste exemple", "note": null }))
    );
    assert_eq!(
        not_found,
        Err(json!({
            "kind": "unknown_supplier",
            "message": format!("No supplier has the identifier {}.", unknown.to_lowercase()),
        }))
    );
}

#[tokio::test]
async fn cpt_23_4_lists_the_suppliers_in_the_order_of_french_each_with_the_number_of_its_offers_written()
 {
    let station = InMemory::new();
    // The order of French and the order of the core, by code point once folded, differ: an
    // accented first letter comes after `g` in the second.
    let mut ids = Vec::new();
    for name in [
        "grossiste exemple",
        "Épicerie exemple",
        "Chocolatier exemple",
    ] {
        let answer = created(&station, json!({ "name": name })).await;
        ids.push(answer.expect("the supplier")["id"].clone());
    }
    let article = create_article_inner(
        &station.ports(),
        arguments(json!({ "name": "Farine exemple", "type": "ingredient", "unit": "gram" })),
    )
    .await
    .expect("the article")
    .id;
    let sugar = create_article_inner(
        &station.ports(),
        arguments(json!({ "name": "Sucre exemple", "type": "ingredient", "unit": "gram" })),
    )
    .await
    .expect("the article")
    .id;
    let wholesaler = ids[0].as_str().expect("an identifier").to_string();
    let chocolatier = ids[2].as_str().expect("an identifier").to_string();
    offer_added(
        &station.ports(),
        &article,
        &wholesaler,
        of(1, Unit::Kilogram),
        None,
    )
    .await;
    for offered in [&article, &sugar] {
        offer_added(
            &station.ports(),
            offered,
            &chocolatier,
            of(1, Unit::Kilogram),
            None,
        )
        .await;
    }

    let shown = as_json(list_shown_suppliers_inner(&station.ports()).await);

    assert_eq!(
        shown,
        Ok(json!({
            "suppliers": [
                { "id": ids[2], "name": "Chocolatier exemple", "note": null, "offersShown": "2 offres", "hasOffers": true },
                { "id": ids[1], "name": "Épicerie exemple", "note": null, "offersShown": "0 offre", "hasOffers": false },
                { "id": ids[0], "name": "grossiste exemple", "note": null, "offersShown": "1 offre", "hasOffers": true },
            ],
            "countShown": "3 fournisseurs",
        }))
    );
    // The tool of the local MCP server keeps the order of the core.
    let listed = listed(&station).await.expect("the suppliers");
    let names: Vec<&Value> = listed["suppliers"]
        .as_array()
        .expect("the suppliers")
        .iter()
        .map(|supplier| &supplier["name"])
        .collect();
    assert_eq!(
        names,
        [
            &json!("Chocolatier exemple"),
            &json!("grossiste exemple"),
            &json!("Épicerie exemple")
        ]
    );
}
