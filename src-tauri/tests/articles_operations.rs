//! The operations of the articles, on Purchasing in memory: each case of the route tests of the
//! TypeScript (removed in CPT-06.20) that is not about HTTP, kept, its body the arguments of the
//! command, its answer the command's, and its refusal the typed error with the route's code as its
//! kind, compared as JSON. What the types of the bindings refuse (a property they do not name, a
//! word that is none) is refused as the arguments are read, before any operation runs. The recipes
//! that use an article are told to the in-memory uses, standing for Recipes.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::{Actor, ActorKind, ChangeAction};
use comptoir_kernel::Unit;
use comptoir_lib::commands::{add_component_inner, create_recipe_inner, create_variants_inner};
use comptoir_lib::commands::{
    change_article_inner, change_article_on_its_page_inner, create_article_inner,
    create_supplier_inner, delete_article_inner, list_articles_inner, list_shown_articles_inner,
    read_article_inner, read_article_on_its_page_inner, read_article_uses_inner,
};
use comptoir_lib::contract::{ArticleChange, ArticleCreation, ArticleFilter, ErrorDto};
use comptoir_purchasing::ArticleUse;
use comptoir_purchasing::testing::InMemoryArticleUses;
use serde_json::{Value, json};
use support::{
    InMemory, OnSqlite, arguments, example_id, id_of, json_of, of, offer_added, price_added,
    unreadable,
};

const FIRST_ARTICLE: &str = "00000000-0000-4000-8000-000000000001";
/// The identifier of what is created after the first article: here, a supplier.
const SECOND_OBJECT: &str = "00000000-0000-4000-8000-000000000002";
/// An identifier no object has.
const UNKNOWN: &str = "00000000-0000-4000-8000-0000000000b9";

fn flour() -> Value {
    json!({ "name": "Farine exemple T55", "type": "ingredient", "unit": "gram" })
}

fn sixty_grams() -> Value {
    json!({ "value": { "numerator": "60", "denominator": "1" }, "unit": "gram" })
}

/// Sixty grams as a person types them.
fn sixty_grams_typed() -> Value {
    json!({ "value": "60", "unit": "gram" })
}

/// A body with these fields besides, or in place of its own.
fn with(body: Value, fields: Value) -> Value {
    let mut body = body;
    if let (Some(body), Some(fields)) = (body.as_object_mut(), fields.as_object()) {
        body.extend(fields.clone());
    }
    body
}

/// Creates an article as the person at the station: what the command answered, as JSON.
async fn created(station: &InMemory, body: Value) -> Result<Value, Value> {
    let creation: ArticleCreation = arguments(body);
    as_json(create_article_inner(&station.ports(), creation).await)
}

async fn changed(station: &InMemory, id: &str, body: Value) -> Result<Value, Value> {
    let change: ArticleChange = arguments(body);
    as_json(change_article_inner(&station.ports(), id_of(id), change).await)
}

async fn deleted(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(delete_article_inner(&station.ports(), id_of(id)).await)
}

async fn read(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(read_article_inner(&station.ports(), id_of(id)).await)
}

async fn uses(station: &InMemory, id: &str) -> Result<Value, Value> {
    as_json(read_article_uses_inner(&station.ports(), id_of(id)).await)
}

async fn supplier_created(station: &InMemory, name: &str) -> String {
    let creation = arguments(json!({ "name": name }));
    create_supplier_inner(&station.ports(), creation)
        .await
        .expect("the supplier")
        .id
}

/// An answer, or its error, as they travel.
fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

/// The refusal of a text a person typed, about `field`, and why.
fn typed(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

#[test]
fn refuses_a_property_the_route_does_not_know_in_a_creation_and_in_a_change_before_any_operation() {
    assert!(unreadable::<ArticleCreation>(with(
        flour(),
        json!({ "colour": "white" })
    )));
    assert!(unreadable::<ArticleChange>(json!({ "colour": "white" })));
}

#[test]
fn refuses_before_any_operation_what_the_types_of_the_bindings_refuse() {
    for (what, wrong) in [
        ("a type that is not one", json!({ "type": "furniture" })),
        ("a unit that is not one", json!({ "unit": "cup" })),
        (
            "a weight in a unit that is not one",
            json!({ "litreWeight": { "value": "1", "unit": "pound" } }),
        ),
        (
            "a weight given as a ratio, not as typed",
            json!({ "litreWeight": { "value": { "numerator": "1", "denominator": "1" }, "unit": "gram" } }),
        ),
        (
            "a weight of a piece given as null in a creation",
            json!({ "pieceWeight": null }),
        ),
        (
            "a weight of a litre given as null in a creation",
            json!({ "litreWeight": null }),
        ),
    ] {
        assert!(
            unreadable::<ArticleCreation>(with(flour(), wrong)),
            "{what}"
        );
    }
    for (what, change) in [
        ("a name given as null", json!({ "name": null })),
        ("a type given as null", json!({ "type": null })),
        ("a unit given as null", json!({ "unit": null })),
    ] {
        assert!(unreadable::<ArticleChange>(change), "{what}");
    }
}

#[tokio::test]
async fn refuses_what_the_route_read_and_refused_with_the_field_that_is_wrong_and_keeps_nothing() {
    let digits = "1".repeat(41);
    for (what, wrong, field, reason, message) in [
        (
            "a name the article would take, among more spaces than the text read",
            json!({ "name": format!("{}{}", "a".repeat(120), " ".repeat(81)) }),
            "name",
            "too_long",
            "Too big: expected string to have <=200 characters.".to_string(),
        ),
        (
            "a weight of more than 40 characters",
            json!({ "pieceWeight": { "value": digits, "unit": "gram" } }),
            "pieceWeight.value",
            "not_a_number",
            format!(
                "\"{}...\" is not a decimal number: expected one such as 9,40 or 1 250,5.",
                "1".repeat(40)
            ),
        ),
        (
            "a weight left blank at the creation, which the form says is missing",
            json!({ "pieceWeight": { "value": "  ", "unit": "gram" } }),
            "pieceWeight.value",
            "empty",
            "\"\" is not a decimal number: expected one such as 9,40 or 1 250,5.".to_string(),
        ),
        (
            "a weight that is no number",
            json!({ "pieceWeight": { "value": "abc", "unit": "gram" } }),
            "pieceWeight.value",
            "not_a_number",
            "\"abc\" is not a decimal number: expected one such as 9,40 or 1 250,5.".to_string(),
        ),
        (
            "a weight whose point could separate thousands",
            json!({ "litreWeight": { "value": "1.250", "unit": "gram" } }),
            "litreWeight.value",
            "ambiguous",
            "\"1.250\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250.".to_string(),
        ),
    ] {
        let station = InMemory::new();

        let creation = created(&station, with(flour(), wrong)).await;

        assert_eq!(creation, Err(typed(field, reason, &message)), "{what}");
        assert_eq!(station.entries().len(), 0, "{what}");
    }
}

#[tokio::test]
async fn refuses_a_change_whose_weight_or_name_the_route_refused_with_the_field_that_is_wrong() {
    let station = InMemory::new();
    created(
        &station,
        with(flour(), json!({ "pieceWeight": sixty_grams_typed() })),
    )
    .await
    .expect("the flour");

    let name = changed(&station, FIRST_ARTICLE, json!({ "name": "a".repeat(201) })).await;
    let weight = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "litreWeight": { "value": "1/2", "unit": "gram" } }),
    )
    .await;
    let piece_weight = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "pieceWeight": { "value": "  ", "unit": "gram" } }),
    )
    .await;

    assert_eq!(
        name,
        Err(typed(
            "name",
            "too_long",
            "Too big: expected string to have <=200 characters."
        ))
    );
    assert_eq!(
        weight,
        Err(typed(
            "litreWeight.value",
            "not_a_number",
            "\"1/2\" is not a decimal number: expected one such as 9,40 or 1 250,5."
        ))
    );
    // A weight whose value is left blank is removed, as `null` removes it.
    assert_eq!(
        piece_weight.expect("the change")["pieceWeight"],
        Value::Null
    );
    assert_eq!(station.entries().len(), 2);
}

#[tokio::test]
async fn reads_a_name_of_120_characters_among_spaces_up_to_the_longest_text_read_which_the_article_trims()
 {
    let station = InMemory::new();
    let name = "a".repeat(120);

    let creation = created(
        &station,
        with(
            flour(),
            json!({ "name": format!("{}{name}{}", " ".repeat(40), " ".repeat(40)) }),
        ),
    )
    .await;

    assert_eq!(creation.expect("the article")["name"], json!(name));
}

#[tokio::test]
async fn counts_the_text_read_in_utf_16_code_units_as_the_route_did_not_in_bytes_nor_in_characters()
{
    let station = InMemory::new();
    // 200 code units of 320 bytes: 40 spaces, 120 letters of two bytes each, 40 spaces.
    let accented = "é".repeat(120);
    // 202 code units of 101 characters: each emoji is two code units.
    let emoji = "🍵".repeat(101);

    let creation = created(
        &station,
        with(
            flour(),
            json!({ "name": format!("{}{accented}{}", " ".repeat(40), " ".repeat(40)) }),
        ),
    )
    .await;
    let refused = created(&station, with(flour(), json!({ "name": emoji }))).await;

    assert_eq!(creation.expect("the article")["name"], json!(accented));
    assert_eq!(
        refused,
        Err(typed(
            "name",
            "too_long",
            "Too big: expected string to have <=200 characters."
        ))
    );
}

#[tokio::test]
async fn answers_the_reason_an_article_whose_preferred_offer_has_no_price_has_no_unit_price() {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let supplier = supplier_created(&station, "Grossiste exemple").await;
    let ports = station.ports();
    offer_added(
        &ports,
        FIRST_ARTICLE,
        &supplier,
        of(1, Unit::Kilogram),
        None,
    )
    .await;

    let listed = list_articles_inner(&ports).await.map(json_of);

    assert_eq!(
        listed.expect("the articles")["articles"][0]["unitPrice"],
        json!({ "outcome": "not_priced", "reason": "no_price" })
    );
}

#[tokio::test]
async fn reads_a_weight_typed_in_40_characters_among_spaces_the_most_a_number_is_read_in() {
    let station = InMemory::new();
    // Trimmed before it is counted: the spaces around it are not among the 40.
    let typed = format!("  0,{}  ", "9".repeat(38));

    let creation = created(
        &station,
        with(
            flour(),
            json!({ "pieceWeight": { "value": typed, "unit": "gram" } }),
        ),
    )
    .await;

    assert_eq!(
        creation.expect("the article")["pieceWeight"],
        json!({
            "value": { "numerator": "9".repeat(38), "denominator": format!("1{}", "0".repeat(38)) },
            "unit": "gram",
        })
    );
}

#[tokio::test]
async fn answers_what_the_article_refuses_as_an_invalid_input_with_the_field_it_is_about() {
    let station = InMemory::new();
    let no_weight = json!({ "value": "0", "unit": "gram" });
    let in_litres = json!({ "value": "1", "unit": "litre" });

    created(&station, flour()).await.expect("the flour");
    let unnamed = created(&station, with(flour(), json!({ "name": "   " }))).await;
    let weightless = created(
        &station,
        with(
            flour(),
            json!({ "name": "Sucre exemple", "pieceWeight": no_weight }),
        ),
    )
    .await;
    let weighed = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "pieceWeight": sixty_grams_typed(), "litreWeight": in_litres }),
    )
    .await;

    assert_eq!(
        unnamed,
        Err(typed(
            "name",
            "empty",
            "The name of an article is empty: expected 1 to 120 characters."
        ))
    );
    assert_eq!(
        weightless,
        Err(typed(
            "pieceWeight",
            "not_above_zero",
            "The weight of a piece is a mass above zero, such as 60 g."
        ))
    );
    assert_eq!(
        weighed,
        Err(typed(
            "litreWeight",
            "not_a_mass",
            "The weight of a litre is a mass, in grams or kilograms, such as 60 g: it was given in litre."
        ))
    );
    assert_eq!(station.entries().len(), 1);
}

#[tokio::test]
async fn cpt_23_6_ac3_keeps_a_name_typed_among_spaces_trimmed_its_runs_made_one_and_refuses_one_empty_or_longer_than_120_characters_on_the_name()
 {
    let station = InMemory::new();
    let too_long = "a".repeat(121);

    let creation = created(
        &station,
        with(flour(), json!({ "name": "  Farine   exemple  T55 " })),
    )
    .await;
    let renamed = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "name": "\tFarine  exemple   T65  " }),
    )
    .await;
    let empty = created(&station, with(flour(), json!({ "name": "" }))).await;
    let longer = created(&station, with(flour(), json!({ "name": too_long }))).await;
    let renamed_empty = changed(&station, FIRST_ARTICLE, json!({ "name": "   " })).await;
    let renamed_longer = changed(&station, FIRST_ARTICLE, json!({ "name": too_long })).await;

    assert_eq!(
        creation.expect("the article")["name"],
        json!("Farine exemple T55")
    );
    assert_eq!(
        renamed.expect("the article")["name"],
        json!("Farine exemple T65")
    );
    let refused_empty = typed(
        "name",
        "empty",
        "The name of an article is empty: expected 1 to 120 characters.",
    );
    let refused_longer = typed(
        "name",
        "too_long",
        "The name of an article has more than 120 characters.",
    );
    assert_eq!(empty, Err(refused_empty.clone()));
    assert_eq!(renamed_empty, Err(refused_empty));
    assert_eq!(longer, Err(refused_longer.clone()));
    assert_eq!(renamed_longer, Err(refused_longer));
    assert_eq!(station.entries().len(), 2);
}

#[tokio::test]
async fn cpt_06_2_ac2_refuses_a_name_another_article_has_in_another_letter_case_with_that_article()
{
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");

    let refused = created(
        &station,
        with(flour(), json!({ "name": "FARINE exemple t55" })),
    )
    .await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "article_name_already_used",
            "message": "The name is already used by the article \"Farine exemple T55\".",
            "data": { "article": { "id": FIRST_ARTICLE, "name": "Farine exemple T55" } },
        }))
    );
}

#[tokio::test]
async fn cpt_10_deletes_an_article_with_its_offer() {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let supplier = supplier_created(&station, "Moulin exemple").await;
    offer_added(
        &station.ports(),
        FIRST_ARTICLE,
        &supplier,
        of(25, Unit::Kilogram),
        Some("sac"),
    )
    .await;

    let deleted = deleted(&station, FIRST_ARTICLE).await;

    assert_eq!(deleted, Ok(Value::Null));
    assert!(read(&station, FIRST_ARTICLE).await.is_err());
}

#[tokio::test]
async fn cpt_06_2_ac3_and_cpt_06_16_ac4_changes_only_the_fields_given_removes_a_weight_given_as_null_and_journals_each_change_by_the_person_at_the_station()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");

    let weighed = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "pieceWeight": sixty_grams_typed() }),
    )
    .await;
    let unchanged = changed(&station, FIRST_ARTICLE, json!({})).await;
    let unweighed = changed(&station, FIRST_ARTICLE, json!({ "pieceWeight": null })).await;

    let flour = with(
        flour(),
        json!({ "id": FIRST_ARTICLE, "pieceWeight": null, "litreWeight": null, "icon": "farine" }),
    );
    let weighed_flour = with(flour.clone(), json!({ "pieceWeight": sixty_grams() }));
    assert_eq!(weighed, Ok(weighed_flour.clone()));
    assert_eq!(unchanged, Ok(weighed_flour));
    assert_eq!(unweighed, Ok(flour));
    let entries: Vec<_> = station
        .entries()
        .into_iter()
        .map(|recorded| {
            let entry = recorded.entry;
            let fields: Vec<_> = entry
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
            (entry.actor().kind(), entry.action(), fields)
        })
        .collect();
    assert_eq!(entries.len(), 3);
    assert_eq!(
        entries[0..1]
            .iter()
            .map(|(actor, action, _)| (*actor, *action))
            .collect::<Vec<_>>(),
        [(ActorKind::Person, ChangeAction::Created)]
    );
    assert_eq!(
        entries[1..],
        [
            (
                ActorKind::Person,
                ChangeAction::Changed,
                vec![(
                    "pieceWeight".to_string(),
                    Some(Value::Null),
                    Some(sixty_grams())
                )]
            ),
            (
                ActorKind::Person,
                ChangeAction::Changed,
                vec![(
                    "pieceWeight".to_string(),
                    Some(sixty_grams()),
                    Some(Value::Null)
                )]
            ),
        ]
    );
}

#[tokio::test]
async fn creates_an_article_with_the_weight_of_a_litre_sets_it_and_removes_it_given_as_null() {
    let station = InMemory::new();
    let a_litre_weighs =
        json!({ "value": { "numerator": "103", "denominator": "100" }, "unit": "kilogram" });

    let creation = created(
        &station,
        with(
            flour(),
            json!({ "litreWeight": { "value": "1,03", "unit": "kilogram" } }),
        ),
    )
    .await;
    let unweighed = changed(&station, FIRST_ARTICLE, json!({ "litreWeight": null })).await;
    let weighed = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "litreWeight": sixty_grams_typed() }),
    )
    .await;

    let flour = with(
        flour(),
        json!({ "id": FIRST_ARTICLE, "pieceWeight": null, "icon": "farine" }),
    );
    assert_eq!(
        creation,
        Ok(with(
            flour.clone(),
            json!({ "litreWeight": a_litre_weighs })
        ))
    );
    assert_eq!(
        unweighed,
        Ok(with(flour.clone(), json!({ "litreWeight": null })))
    );
    assert_eq!(
        weighed,
        Ok(with(flour, json!({ "litreWeight": sixty_grams() })))
    );
    let litre_weights: Vec<_> = station
        .entries()
        .iter()
        .filter_map(|recorded| {
            let field = recorded
                .entry
                .fields()
                .iter()
                .find(|field| field.name() == "litreWeight")?;
            Some((
                field.name().to_string(),
                field.before().cloned(),
                field.after().cloned(),
            ))
        })
        .collect();
    assert_eq!(
        litre_weights,
        [
            (
                "litreWeight".to_string(),
                None,
                Some(a_litre_weighs.clone())
            ),
            (
                "litreWeight".to_string(),
                Some(a_litre_weighs),
                Some(Value::Null)
            ),
            (
                "litreWeight".to_string(),
                Some(Value::Null),
                Some(sixty_grams())
            ),
        ]
    );
}

#[tokio::test]
async fn changes_the_type_of_an_article_and_keeps_its_unit_as_it_is() {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");

    let changed = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "type": "packaging", "unit": "gram" }),
    )
    .await
    .expect("the change");

    assert_eq!(
        (&changed["name"], &changed["type"], &changed["unit"]),
        (
            &json!("Farine exemple T55"),
            &json!("packaging"),
            &json!("gram")
        )
    );
    assert_eq!(read(&station, FIRST_ARTICLE).await, Ok(changed));
}

/// CPT-6: another unit changes through a change of the dose of the article, which says and writes
/// what follows; a plain change refuses it on `unit`, and keeps nothing.
#[tokio::test]
async fn cpt_6_refuses_another_unit_on_unit_which_changes_through_the_dose() {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let before = read(&station, FIRST_ARTICLE).await;

    let refused = changed(
        &station,
        FIRST_ARTICLE,
        json!({ "type": "packaging", "unit": "kilogram" }),
    )
    .await
    .expect_err("refused");

    assert_eq!(refused["kind"], json!("invalid_input"));
    assert_eq!(refused["data"]["field"], json!("unit"));
    assert_eq!(read(&station, FIRST_ARTICLE).await, before);
}

#[tokio::test]
async fn cpt_06_5_ac1_lists_the_articles_each_with_the_number_of_its_offers_its_preferred_offer_and_its_unit_price_or_the_reason_it_has_none()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let supplier = supplier_created(&station, "Grossiste exemple").await;
    created(&station, with(flour(), json!({ "name": "Sucre exemple" })))
        .await
        .expect("the sugar");
    // The identifiers given in the order of the creations: the flour, the supplier, the sugar,
    // then the offers.
    let (sugar_id, offer_id) = (example_id(3).to_string(), example_id(4).to_string());
    let ports = station.ports();
    offer_added(
        &ports,
        FIRST_ARTICLE,
        &supplier,
        of(10, Unit::Kilogram),
        Some("sac"),
    )
    .await;
    offer_added(&ports, FIRST_ARTICLE, &supplier, of(60, Unit::Gram), None).await;
    price_added(&ports, &offer_id, "2025-11-12", "89").await;

    let listed = list_articles_inner(&ports).await.map(json_of);

    let ten_kilograms =
        json!({ "value": { "numerator": "10", "denominator": "1" }, "unit": "kilogram" });
    let unknown_weights = json!({ "pieceWeight": null, "litreWeight": null });
    assert_eq!(
        listed,
        Ok(json!({
            "articles": [
                with(with(with(flour(), unknown_weights.clone()), json!({ "id": FIRST_ARTICLE, "icon": "farine" })), json!({
                    "offerCount": 2,
                    "preferredOffer": {
                        "id": offer_id,
                        "supplier": { "id": SECOND_OBJECT, "name": "Grossiste exemple" },
                        "packSize": ten_kilograms,
                        "packName": "sac",
                    },
                    "unitPrice": {
                        "outcome": "priced",
                        "amount": { "numerator": "89", "denominator": "10" },
                        "per": { "value": { "numerator": "1", "denominator": "1" }, "unit": "kilogram" },
                        "offerId": offer_id,
                        "priceDate": "2025-11-12",
                    },
                })),
                with(with(flour(), unknown_weights), json!({
                    "id": sugar_id,
                    "name": "Sucre exemple",
                    "icon": "sucre",
                    "offerCount": 0,
                    "preferredOffer": null,
                    "unitPrice": { "outcome": "not_priced", "reason": "no_offer" },
                })),
            ],
        }))
    );
}

#[tokio::test]
async fn answers_the_unit_price_of_an_article_whose_pack_does_not_convert_with_the_conversion_it_lacks()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let supplier = supplier_created(&station, "Grossiste exemple").await;
    let ports = station.ports();
    let offer = offer_added(&ports, FIRST_ARTICLE, &supplier, of(6, Unit::Piece), None).await;
    price_added(&ports, &offer, "2025-11-12", "3").await;

    let listed = list_articles_inner(&ports).await.map(json_of);

    assert_eq!(
        listed.expect("the articles")["articles"][0]["unitPrice"],
        json!({
            "outcome": "not_priced",
            "reason": "pack_does_not_convert",
            "missingConversion": { "from": "piece", "to": "mass" },
        })
    );
}

#[tokio::test]
async fn answers_the_code_of_an_unknown_article_to_a_change_and_a_deletion_of_an_identifier_no_article_has()
 {
    let station = InMemory::new();
    let unknown = "00000000-0000-4000-8000-0000000000c9";
    let refusal = json!({
        "kind": "unknown_article",
        "message": format!("No article has the identifier {unknown}."),
    });

    let change = changed(&station, unknown, json!({ "name": "Sucre exemple" })).await;
    let deletion = deleted(&station, unknown).await;

    assert_eq!(change, Err(refusal.clone()));
    assert_eq!(deletion, Err(refusal));
}

#[tokio::test]
async fn reads_an_article_and_answers_the_code_of_its_own_to_an_identifier_no_article_has_read_in_lower_case()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");
    let unknown = "00000000-0000-4000-8000-0000000000C9";

    let found = read(&station, FIRST_ARTICLE).await;
    let not_found = read(&station, unknown).await;

    assert_eq!(
        found,
        Ok(with(
            flour(),
            json!({ "id": FIRST_ARTICLE, "pieceWeight": null, "litreWeight": null, "icon": "farine" })
        ))
    );
    assert_eq!(
        not_found,
        Err(json!({
            "kind": "unknown_article",
            "message": format!("No article has the identifier {}.", unknown.to_lowercase()),
        }))
    );
}

/// Six example recipes that use the flour, told in the order of their names, as Recipes answers
/// them, each by an identifier with a letter.
fn six_recipes() -> Vec<ArticleUse> {
    ["Abricot", "Brioche", "Kouign", "Mousse", "zeste", "éclair"]
        .into_iter()
        .zip(0xa1..)
        .map(|(name, last)| ArticleUse::Recipe {
            id: example_id(last).into(),
            name: format!("{name} exemple"),
        })
        .collect()
}

fn as_a_recipe(recipe: &ArticleUse) -> Value {
    json!({ "kind": "recipe", "id": json_id(recipe), "name": recipe.name() })
}

fn json_id(recipe: &ArticleUse) -> String {
    match recipe {
        ArticleUse::Offer { id, .. } => id.to_string(),
        ArticleUse::Recipe { id, .. } => id.to_string(),
    }
}

#[tokio::test]
async fn cpt_07_2_ac4_names_what_uses_an_article_as_its_deletion_names_it_its_offer_then_its_recipes_read_from_an_identifier_in_upper_case()
 {
    let recipes = six_recipes();
    let station =
        InMemory::used(InMemoryArticleUses::default().used_by(example_id(1).into(), &recipes));
    created(&station, flour()).await.expect("the flour");
    created(&station, with(flour(), json!({ "name": "Sucre exemple" })))
        .await
        .expect("the sugar");
    let supplier = supplier_created(&station, "Moulin exemple").await;
    let offer = offer_added(
        &station.ports(),
        FIRST_ARTICLE,
        &supplier,
        of(500, Unit::Gram),
        Some("sachet"),
    )
    .await;

    let of_the_flour = uses(&station, &FIRST_ARTICLE.to_uppercase()).await;
    let of_the_sugar = uses(&station, &example_id(2).to_string()).await;

    let mut expected =
        vec![json!({ "kind": "offer", "id": offer, "name": "Moulin exemple, sachet, 500 g" })];
    expected.extend(recipes.iter().map(as_a_recipe));
    assert_eq!(
        of_the_flour,
        Ok(json!({ "uses": expected, "recipesShown": "6 recettes", "offersShown": "1 offre" }))
    );
    assert_eq!(
        of_the_sugar,
        Ok(json!({ "uses": [], "recipesShown": "0 recette", "offersShown": "0 offre" }))
    );
}

#[tokio::test]
async fn cpt_07_2_ac4_answers_the_code_of_an_unknown_article_to_the_uses_of_an_identifier_no_article_has_and_refuses_one_that_is_none_before_any_operation()
 {
    let station = InMemory::new();
    let unknown = "00000000-0000-4000-8000-0000000000C9";

    assert_eq!(
        uses(&station, unknown).await,
        Err(json!({
            "kind": "unknown_article",
            "message": format!("No article has the identifier {}.", unknown.to_lowercase()),
        }))
    );
    assert!(unreadable::<uuid::Uuid>(json!("farine")));
}

#[tokio::test]
async fn cpt_06_16_ac2_cpt_23_6_refuses_the_deletion_of_an_article_used_by_more_than_three_with_every_use_names_three_and_how_many_more_and_writes_them_all_as_french_joins_them()
 {
    let recipes = six_recipes();
    let station =
        InMemory::used(InMemoryArticleUses::default().used_by(example_id(1).into(), &recipes));
    created(&station, flour()).await.expect("the flour");
    let supplier = supplier_created(&station, "Moulin exemple").await;
    offer_added(
        &station.ports(),
        FIRST_ARTICLE,
        &supplier,
        of(500, Unit::Gram),
        Some("sachet"),
    )
    .await;

    let refused = deleted(&station, FIRST_ARTICLE).await;

    // CPT-10: its offer, which would go with it, is not named.
    let every_use: Vec<Value> = recipes.iter().map(as_a_recipe).collect();
    assert_eq!(
        refused,
        Err(json!({
            "kind": "article_in_use",
            "message": "The article \"Farine exemple T55\" cannot be deleted: it is used by the recipe \"Abricot exemple\", the recipe \"Brioche exemple\", the recipe \"Kouign exemple\" and 3 more.",
            "data": {
                "uses": every_use,
                "usesShown": "la recette «\u{202f}Abricot exemple\u{202f}», \
                    la recette «\u{202f}Brioche exemple\u{202f}», \
                    la recette «\u{202f}Kouign exemple\u{202f}», \
                    la recette «\u{202f}Mousse exemple\u{202f}», \
                    la recette «\u{202f}zeste exemple\u{202f}» \
                    et la recette «\u{202f}éclair exemple\u{202f}»",
            },
        }))
    );
    assert!(read(&station, FIRST_ARTICLE).await.is_ok());
}

#[tokio::test]
async fn cpt_07_1_ac4_refuses_that_an_article_a_recipe_uses_becomes_packaging_with_the_recipe_and_keeps_it()
 {
    let recipe = ArticleUse::Recipe {
        id: example_id(0xa1).into(),
        name: "Cake exemple aux noix".to_string(),
    };
    let station = InMemory::used(
        InMemoryArticleUses::default()
            .used_as_an_ingredient_by(example_id(1).into(), std::slice::from_ref(&recipe)),
    );
    created(&station, with(flour(), json!({ "name": "Noix exemple" })))
        .await
        .expect("the nut");

    let refused = changed(&station, FIRST_ARTICLE, json!({ "type": "packaging" })).await;

    assert_eq!(
        refused,
        Err(json!({
            "kind": "article_used_as_an_ingredient",
            "message": "The article \"Noix exemple\" cannot become packaging: it is used by the recipe \"Cake exemple aux noix\".",
            "data": {
                "uses": [as_a_recipe(&recipe)],
                "recipesUsingIt": "la recette «\u{202f}Cake exemple aux noix\u{202f}» l'utilise",
            },
        }))
    );
    assert_eq!(
        read(&station, FIRST_ARTICLE).await.expect("the nut")["type"],
        json!("ingredient")
    );
}

#[tokio::test]
async fn deletes_an_article_nothing_uses_which_is_then_unknown_the_deletion_journaled_by_the_person_at_the_station()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");

    let deletion = deleted(&station, FIRST_ARTICLE).await;

    assert_eq!(deletion, Ok(Value::Null));
    assert!(read(&station, FIRST_ARTICLE).await.is_err());
    let last = station.entries().pop().expect("an entry").entry;
    assert_eq!(
        (last.actor(), last.action()),
        (&Actor::Person, ChangeAction::Deleted)
    );
}

/// Creates an example article of a type in a unit, as the person at the station: its identifier.
async fn article_of(station: &InMemory, name: &str, article_type: &str, unit: &str) -> String {
    let body = json!({ "name": name, "type": article_type, "unit": unit });
    created(station, body).await.expect("the article")["id"]
        .as_str()
        .expect("an identifier")
        .to_string()
}

/// An offer of the article by the supplier, in a pack, priced from a day: its identifier.
async fn priced_offer(
    station: &InMemory,
    article: &str,
    supplier: &str,
    pack: (i64, Unit, Option<&str>),
    day: &str,
    euros: &str,
) -> String {
    let ports = station.ports();
    let offer = offer_added(&ports, article, supplier, of(pack.0, pack.1), pack.2).await;
    price_added(&ports, &offer, day, euros).await;
    offer
}

/// The list of the articles the filter keeps, as the screen asks it.
async fn shown(station: &InMemory, filter: Value) -> Value {
    let filter: ArticleFilter = arguments(filter);
    as_json(list_shown_articles_inner(&station.ports(), filter).await).expect("the articles")
}

/// Every article, as the screen asks for it with no search and every type.
fn no_filter() -> Value {
    json!({ "search": "", "type": null, "without": null })
}

/// The names of the articles of a list, in its order.
fn names_shown(list: &Value) -> Vec<String> {
    list["articles"]
        .as_array()
        .expect("the articles")
        .iter()
        .map(|article| article["name"].as_str().expect("a name").to_string())
        .collect()
}

#[test]
fn cpt_23_4_refuses_a_filter_without_its_search_or_its_type_or_with_a_property_it_does_not_know() {
    assert!(unreadable::<ArticleFilter>(
        json!({ "type": null, "without": null })
    ));
    assert!(unreadable::<ArticleFilter>(
        json!({ "search": "", "without": null })
    ));
    assert!(unreadable::<ArticleFilter>(
        json!({ "search": "", "type": null })
    ));
    assert!(unreadable::<ArticleFilter>(
        json!({ "search": "", "type": "furniture", "without": null })
    ));
    assert!(unreadable::<ArticleFilter>(
        json!({ "search": "", "type": null, "without": null, "unit": "gram" })
    ));
}

#[tokio::test]
async fn cpt_23_4_ac1_lists_the_articles_without_a_price_first_then_those_with_one_each_group_in_the_order_of_french()
 {
    let station = InMemory::new();
    let supplier = supplier_created(&station, "Grossiste exemple").await;
    // The order of French and the order of the core, by code point once folded, differ: an
    // accented first letter comes after `z` in the second.
    for name in ["Zeste exemple", "Éclair exemple", "abricot exemple"] {
        let article = article_of(&station, name, "ingredient", "gram").await;
        priced_offer(
            &station,
            &article,
            &supplier,
            (1, Unit::Kilogram, None),
            "2026-02-12",
            "9.40",
        )
        .await;
    }
    let ports = station.ports();
    for name in ["Sucre exemple", "Échalote exemple"] {
        article_of(&station, name, "ingredient", "gram").await;
    }
    let butter = article_of(&station, "beurre exemple", "ingredient", "gram").await;
    offer_added(&ports, &butter, &supplier, of(1, Unit::Kilogram), None).await;

    let list = shown(&station, no_filter()).await;

    assert_eq!(
        names_shown(&list),
        [
            "beurre exemple",
            "Échalote exemple",
            "Sucre exemple",
            "abricot exemple",
            "Éclair exemple",
            "Zeste exemple",
        ]
    );
    assert_eq!(list["count"], json!(6));
    assert_eq!(list["countShown"], json!("6 articles"));
    assert_eq!(list["keptShown"], json!("6 articles"));
    assert_eq!(list["withoutPriceShown"], json!("3"));
}

#[tokio::test]
async fn cpt_23_4_ac2_keeps_the_articles_of_the_type_whose_name_holds_the_search_whatever_its_accents_its_ligatures_and_its_case()
 {
    let station = InMemory::new();
    for (name, article_type) in [
        ("Crème fraîche exemple", "ingredient"),
        ("Crème glacée exemple", "resold_as_it_is"),
        ("Boîte à crème exemple", "packaging"),
        ("Œufs exemple", "ingredient"),
        ("Oeufs frais exemple", "ingredient"),
    ] {
        article_of(&station, name, article_type, "gram").await;
    }
    let filter = |search: &str, article_type: Value| json!({ "search": search, "type": article_type, "without": null });

    let creams = shown(&station, filter("CREME", Value::Null)).await;
    let ingredients = shown(&station, filter("crème", json!("ingredient"))).await;
    let packaging = shown(&station, filter("", json!("packaging"))).await;
    let eggs = shown(&station, filter("  œufs ", json!("ingredient"))).await;
    let none = shown(&station, filter("tarte", Value::Null)).await;
    let every = shown(&station, filter("   ", Value::Null)).await;

    assert_eq!(
        names_shown(&creams),
        [
            "Boîte à crème exemple",
            "Crème fraîche exemple",
            "Crème glacée exemple"
        ]
    );
    assert_eq!(names_shown(&ingredients), ["Crème fraîche exemple"]);
    assert_eq!(names_shown(&packaging), ["Boîte à crème exemple"]);
    assert_eq!(names_shown(&eggs), ["Œufs exemple", "Oeufs frais exemple"]);
    assert_eq!(names_shown(&none), Vec::<String>::new());
    assert_eq!(names_shown(&every).len(), 5);
    // The counts are of every article, whatever the filter keeps, but the one of those kept.
    assert_eq!(ingredients["count"], json!(5));
    assert_eq!(ingredients["countShown"], json!("5 articles"));
    assert_eq!(ingredients["withoutPriceShown"], json!("5"));
    assert_eq!(ingredients["keptShown"], json!("1 article"));
    assert_eq!(none["count"], json!(5));
    assert_eq!(none["keptShown"], json!("0 article"));
}

#[tokio::test]
async fn cpt_15_13_leaves_out_the_article_without_names_neither_kept_nor_counted_among_those_kept()
{
    let station = InMemory::new();
    let butter = article_of(&station, "Beurre doux exemple", "ingredient", "gram").await;
    article_of(&station, "Beurre demi-sel exemple", "ingredient", "gram").await;
    article_of(&station, "Gobelet exemple", "packaging", "piece").await;

    let found = shown(
        &station,
        json!({ "search": "beurre", "type": "ingredient", "without": butter }),
    )
    .await;

    assert_eq!(names_shown(&found), ["Beurre demi-sel exemple"]);
    assert_eq!(found["keptShown"], json!("1 article"));
    assert_eq!(found["countShown"], json!("3 articles"));
}

#[tokio::test]
async fn cpt_23_4_ac3_answers_each_unit_price_written_for_its_reference_quantity_with_its_day_or_the_kind_of_its_reason()
 {
    let station = InMemory::new();
    let supplier = supplier_created(&station, "Grossiste exemple").await;
    let in_grams = article_of(&station, "a en grammes", "ingredient", "gram").await;
    let in_kilograms = article_of(&station, "b en kilogrammes", "ingredient", "kilogram").await;
    let in_millilitres = article_of(&station, "c en millilitres", "ingredient", "millilitre").await;
    let in_litres = article_of(&station, "d en litres", "ingredient", "litre").await;
    let in_pieces = article_of(&station, "e en pièces", "packaging", "piece").await;
    let below_a_cent = article_of(&station, "f sous le centime", "packaging", "piece").await;
    let without_offer = article_of(&station, "g sans offre", "ingredient", "gram").await;
    let without_price = article_of(&station, "h sans prix", "ingredient", "gram").await;
    let lacking_a_piece = article_of(&station, "i sans poids de pièce", "ingredient", "gram").await;
    let lacking_a_litre = article_of(&station, "j sans poids de litre", "ingredient", "gram").await;
    let not_converting = article_of(&station, "k sans conversion", "ingredient", "piece").await;
    for (article, pack, euros) in [
        (&in_grams, (1, Unit::Kilogram, Some("plaque")), "9.40"),
        (&in_kilograms, (25, Unit::Kilogram, Some("sac")), "23"),
        (&in_millilitres, (500, Unit::Millilitre, None), "2"),
        (&in_litres, (2, Unit::Litre, Some("bidon")), "9.20"),
        (&in_pieces, (100, Unit::Piece, Some("lot")), "28"),
        (&below_a_cent, (1000, Unit::Piece, None), "3"),
        (&lacking_a_piece, (6, Unit::Piece, None), "3"),
        (&lacking_a_litre, (1, Unit::Litre, None), "3"),
        (&not_converting, (1, Unit::Litre, None), "3"),
    ] {
        priced_offer(&station, article, &supplier, pack, "2026-02-12", euros).await;
    }
    let ports = station.ports();
    offer_added(
        &ports,
        &without_price,
        &supplier,
        of(1, Unit::Kilogram),
        None,
    )
    .await;

    let list = shown(&station, no_filter()).await;

    let line_of = |id: &str| {
        list["articles"]
            .as_array()
            .expect("the articles")
            .iter()
            .find(|article| article["id"] == json!(id))
            .cloned()
            .expect("the article")
    };
    let priced = |shown: &str| {
        let (amount, unit) = shown.split_once(" / ").expect("an amount, then its unit");
        json!({
            "outcome": "priced",
            "shown": shown,
            "since": "12 févr. 2026",
            "amountShown": amount,
            "referenceUnitShown": unit,
            "sinceBeside": "12 févr.",
            // 12 February is 18 days before the day at the station.
            "daysOld": 18,
            "sinceShown": "depuis le 12 févr.",
        })
    };
    let not_priced = |reason: &str| json!({ "outcome": "not_priced", "reason": reason });
    for (article, unit_price) in [
        (&in_grams, priced("9,40\u{a0}€ / kg")),
        (&in_kilograms, priced("0,92\u{a0}€ / kg")),
        (&in_millilitres, priced("4,00\u{a0}€ / l")),
        (&in_litres, priced("4,60\u{a0}€ / l")),
        (&in_pieces, priced("0,28\u{a0}€ / pièce")),
        (&below_a_cent, priced("0,003\u{a0}€ / pièce")),
        (&without_offer, not_priced("no_offer")),
        (&without_price, not_priced("no_price")),
        (&lacking_a_piece, not_priced("missing_piece_weight")),
        (&lacking_a_litre, not_priced("missing_litre_weight")),
        (&not_converting, not_priced("pack_does_not_convert")),
    ] {
        assert_eq!(line_of(article)["unitPrice"], unit_price, "{article}");
    }
    assert_eq!(
        line_of(&in_grams),
        json!({
            "id": in_grams,
            "name": "a en grammes",
            "type": "ingredient",
            "icon": "wheat",
            "offerCount": 1,
            "offersShown": "1 offre",
            "variantCount": 0,
            "variantsShown": null,
            "preferredOffer": {
                "supplierName": "Grossiste exemple",
                "packName": "plaque",
                "packSize": "1 kg",
                "variantName": null,
            },
            "unitPrice": priced("9,40\u{a0}€ / kg"),
            "allergensShown": { "shown": "Pas saisis", "tone": "warn" },
            "energyShown": null,
            "toComplete": true,
        })
    );
    assert_eq!(
        line_of(&in_pieces)["preferredOffer"]["packSize"],
        json!("100 pièces")
    );
    assert_eq!(line_of(&without_offer)["preferredOffer"], Value::Null);
    assert_eq!(line_of(&without_offer)["offersShown"], json!("0 offre"));
    // Every article but one has a unit price written; four have none.
    assert_eq!(list["withoutPriceShown"], json!("5"));
}

#[tokio::test]
async fn cpt_23_5_ac3_refuses_that_an_article_recipes_use_becomes_packaging_with_the_names_of_the_recipes_joined_as_french_joins_them()
 {
    let recipes: Vec<ArticleUse> = six_recipes().into_iter().take(3).collect();
    let station = InMemory::used(
        InMemoryArticleUses::default().used_as_an_ingredient_by(example_id(1).into(), &recipes),
    );
    created(&station, flour()).await.expect("the flour");

    let refused = changed(&station, FIRST_ARTICLE, json!({ "type": "packaging" }))
        .await
        .expect_err("refused");
    let one = InMemory::used(
        InMemoryArticleUses::default()
            .used_as_an_ingredient_by(example_id(1).into(), &recipes[..1]),
    );
    created(&one, flour()).await.expect("the flour");
    let refused_for_one = changed(&one, FIRST_ARTICLE, json!({ "type": "packaging" }))
        .await
        .expect_err("refused");

    assert_eq!(
        refused["data"]["recipesUsingIt"],
        json!(
            "les recettes «\u{202f}Abricot exemple\u{202f}», «\u{202f}Brioche exemple\u{202f}» et «\u{202f}Kouign exemple\u{202f}» l'utilisent"
        )
    );
    assert_eq!(
        refused["data"]["uses"],
        json!(recipes.iter().map(as_a_recipe).collect::<Vec<_>>())
    );
    assert_eq!(
        refused_for_one["data"]["recipesUsingIt"],
        json!("la recette «\u{202f}Abricot exemple\u{202f}» l'utilise")
    );
}

#[tokio::test]
async fn cpt_23_5_answers_the_article_on_its_page_with_the_values_of_its_conversions_written_after_a_read_and_after_a_change()
 {
    let station = InMemory::new();
    let litre = json!({ "value": "1,0315", "unit": "kilogram" });
    created(
        &station,
        with(
            flour(),
            json!({ "pieceWeight": sixty_grams_typed(), "litreWeight": litre }),
        ),
    )
    .await
    .expect("the flour");

    let mut read =
        as_json(read_article_on_its_page_inner(&station.ports(), id_of(FIRST_ARTICLE)).await);
    // Its facts for the label, not typed, which the cases of CPT-26.17 read.
    let facts = read
        .as_mut()
        .ok()
        .and_then(|page| page.as_object_mut())
        .and_then(|page| page.remove("facts"));
    let change: ArticleChange = arguments(json!({
        "pieceWeight": { "value": "2,5", "unit": "kilogram" },
        "litreWeight": null,
    }));
    let changed = as_json(
        change_article_on_its_page_inner(&station.ports(), id_of(FIRST_ARTICLE), change).await,
    );

    assert_eq!(
        read,
        Ok(json!({
            "id": FIRST_ARTICLE,
            "name": "Farine exemple T55",
            "type": "ingredient",
            "icon": "farine",
            "unit": "gram",
            "referenceUnit": "kilogram",
            "pieceWeight": { "value": "60", "unit": "gram" },
            "litreWeight": { "value": "1,032", "unit": "kilogram" },
            "conversions": ["pieceWeight", "litreWeight"],
            "variants": [],
        }))
    );
    let facts = facts.expect("the facts of an ingredient");
    assert_eq!(
        (&facts["allergens"], &facts["values"]),
        (
            &json!({
                "state": "not_typed",
                "shown": "Pas saisis",
                "note": "Pas encore dit, ce qui n'est pas \u{AB}\u{202F}aucun\u{202F}\u{BB}.",
            }),
            &json!({ "state": "not_typed", "shown": "Pas saisis" })
        )
    );
    assert_eq!(
        changed.expect("changed")["pieceWeight"],
        json!({ "value": "2,5", "unit": "kilogram" })
    );
    assert_eq!(
        as_json(read_article_on_its_page_inner(&station.ports(), id_of(FIRST_ARTICLE)).await)
            .expect("the flour")["litreWeight"],
        Value::Null
    );
}

#[tokio::test]
async fn cpt_23_6_answers_the_conversions_an_article_can_hold_by_its_unit_and_those_it_holds_whatever_its_unit()
 {
    let station = InMemory::new();
    let page_of = |id: String| {
        let ports = station.ports();
        async move { as_json(read_article_on_its_page_inner(&ports, id_of(&id)).await) }
    };
    let mut answers = Vec::new();
    for (name, unit, weights) in [
        ("Farine exemple", "gram", json!({})),
        ("Oeuf exemple", "piece", json!({})),
        ("Lait exemple", "litre", json!({})),
        (
            "Oeuf exemple pesé",
            "piece",
            json!({ "litreWeight": { "value": "1,03", "unit": "kilogram" } }),
        ),
        (
            "Lait exemple pesé",
            "millilitre",
            json!({ "pieceWeight": sixty_grams_typed() }),
        ),
    ] {
        let creation = with(
            json!({ "name": name, "type": "ingredient", "unit": unit }),
            weights,
        );
        let id = created(&station, creation).await.expect("the article")["id"]
            .as_str()
            .expect("an identifier")
            .to_string();
        let page = page_of(id).await.expect("the page");
        answers.push((page["referenceUnit"].clone(), page["conversions"].clone()));
    }

    assert_eq!(
        answers,
        [
            (json!("kilogram"), json!(["pieceWeight", "litreWeight"])),
            (json!("piece"), json!(["pieceWeight"])),
            (json!("litre"), json!(["litreWeight"])),
            (json!("piece"), json!(["pieceWeight", "litreWeight"])),
            (json!("litre"), json!(["pieceWeight", "litreWeight"])),
        ]
    );
}

/// The key of the icon of an answer.
fn icon_of(answer: &Result<Value, Value>) -> Option<&str> {
    answer
        .as_ref()
        .ok()
        .and_then(|article| article["icon"].as_str())
}

/// The refusal of a key that is none of the catalogue of the icons, on its field.
fn not_an_icon(key: &str) -> Value {
    json_of(ErrorDto::invalid_input(
        "icon",
        &format!("the icon \"{key}\" is none of the catalogue"),
    ))
}

#[tokio::test]
async fn cpt_25_7_ac2_an_article_created_without_an_icon_reads_with_the_one_its_name_suggests_or_its_types()
 {
    let station = InMemory::new();
    let butter = created(
        &station,
        json!({ "name": "Beurre doux 82 %", "type": "ingredient", "unit": "gram" }),
    )
    .await;
    let unnamed = created(
        &station,
        json!({ "name": "Exemple 42", "type": "packaging", "unit": "piece" }),
    )
    .await;

    assert_eq!(icon_of(&butter), Some("beurre"));
    assert_eq!(icon_of(&unnamed), Some("package"));
    assert_eq!(
        icon_of(&read(&station, FIRST_ARTICLE).await),
        Some("beurre")
    );
    let page =
        as_json(read_article_on_its_page_inner(&station.ports(), id_of(FIRST_ARTICLE)).await);
    assert_eq!(icon_of(&page), Some("beurre"));
    let listed = json_of(
        list_articles_inner(&station.ports())
            .await
            .expect("the list"),
    );
    let shown = json_of(
        list_shown_articles_inner(
            &station.ports(),
            arguments(json!({ "search": "", "type": null, "without": null })),
        )
        .await
        .expect("the list shown"),
    );
    let icons = |list: &Value| -> Vec<Value> {
        let mut icons: Vec<Value> = list["articles"]
            .as_array()
            .expect("the articles")
            .iter()
            .map(|article| article["icon"].clone())
            .collect();
        icons.sort_by_key(ToString::to_string);
        icons
    };
    assert_eq!(icons(&listed), [json!("beurre"), json!("package")]);
    assert_eq!(icons(&shown), [json!("beurre"), json!("package")]);
}

#[tokio::test]
async fn cpt_25_7_ac3_an_icon_changed_to_a_key_of_the_catalogue_is_read_and_journaled_and_another_key_is_refused_on_its_field()
 {
    let station = InMemory::new();
    created(&station, flour()).await.expect("the flour");

    let lemon = changed(&station, FIRST_ARTICLE, json!({ "icon": "citron" })).await;
    let unknown = changed(&station, FIRST_ARTICLE, json!({ "icon": "Citron" })).await;
    let created_unknown = created(
        &station,
        json!({ "name": "Sucre exemple", "type": "ingredient", "unit": "gram", "icon": "exemple" }),
    )
    .await;

    assert_eq!(icon_of(&lemon), Some("citron"));
    assert_eq!(
        icon_of(&read(&station, FIRST_ARTICLE).await),
        Some("citron")
    );
    assert_eq!(unknown, Err(not_an_icon("Citron")));
    assert_eq!(created_unknown, Err(not_an_icon("exemple")));
    let changes: Vec<_> = station
        .entries()
        .into_iter()
        .filter(|recorded| recorded.entry.action() == ChangeAction::Changed)
        .map(|recorded| {
            recorded
                .entry
                .fields()
                .iter()
                .map(|field| {
                    (
                        field.name().to_string(),
                        field.before().cloned(),
                        field.after().cloned(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        changes,
        [vec![(
            "icon".to_string(),
            Some(json!("farine")),
            Some(json!("citron"))
        )]]
    );
}

/// An article and its first offer, as the sheet "Nouvel article" sends them: a sack of 25 kg from
/// the supplier given, at 23,50 € before tax.
fn with_a_first_offer(supplier: &str, offer: Value) -> Value {
    let first_offer = with(
        json!({ "supplierId": supplier, "packSize": { "value": "25", "unit": "kilogram" }, "packName": "sac", "amount": "23,50" }),
        offer,
    );
    with(flour(), json!({ "firstOffer": first_offer }))
}

/// What the journal holds, each entry its object's kind and its action, in their order.
fn journaled(station: &InMemory) -> Vec<(String, ChangeAction)> {
    station
        .writes()
        .into_iter()
        .map(|write| (write.object_kind, write.action))
        .collect()
}

#[tokio::test]
async fn cpt_25_13_ac1_an_article_created_with_its_first_offer_keeps_the_offer_retained_and_its_price_in_one_unit_journaled()
 {
    let station = InMemory::new();
    let supplier = supplier_created(&station, "Minoterie exemple").await;

    let article = created(&station, with_a_first_offer(&supplier, json!({})))
        .await
        .expect("the article");

    let id = article["id"].as_str().expect("an id").to_string();
    let offers = as_json(
        comptoir_lib::commands::list_offers_of_article_inner(&station.ports(), id_of(&id)).await,
    )
    .expect("the offers");
    let offer = &offers["offers"][0];
    assert_eq!(
        offers["offers"].as_array().map(Vec::len),
        Some(1),
        "{offers}"
    );
    assert_eq!(
        (
            &offer["supplier"]["id"],
            &offer["packName"],
            &offer["isPreferred"],
            &offer["currentPrice"]["date"],
            &offer["currentPrice"]["amount"],
        ),
        (
            &json!(supplier),
            &json!("sac"),
            &json!(true),
            &json!("2026-03-02"),
            &json!({ "numerator": "47", "denominator": "2" }),
        ),
        "{offers}"
    );
    assert_eq!(
        journaled(&station),
        [
            ("supplier".to_string(), ChangeAction::Created),
            ("article".to_string(), ChangeAction::Created),
            ("offer".to_string(), ChangeAction::Created),
            ("purchase-price".to_string(), ChangeAction::Created),
        ]
    );
}

#[tokio::test]
async fn cpt_25_13_ac2_an_offer_the_core_refuses_writes_nothing_and_names_the_field_of_the_offer() {
    let unknown = example_id(0x5f).to_string();
    for (what, offer, refusal) in [
        (
            "a pack of zero",
            json!({ "packSize": { "value": "0", "unit": "kilogram" } }),
            json!({ "kind": "invalid_input", "field": "packSize" }),
        ),
        (
            "a pack that is no quantity",
            json!({ "packSize": { "value": "vingt", "unit": "kilogram" } }),
            json!({ "kind": "invalid_input", "field": "packSize.value" }),
        ),
        (
            "an amount below zero",
            json!({ "amount": "-1" }),
            json!({ "kind": "invalid_input", "field": "amount" }),
        ),
        (
            "an amount that is no number",
            json!({ "amount": "neuf" }),
            json!({ "kind": "invalid_input", "field": "amount" }),
        ),
        (
            "a supplier no one has",
            json!({ "supplierId": unknown }),
            json!({ "kind": "unknown_supplier", "field": null }),
        ),
    ] {
        let station = InMemory::new();
        let supplier = supplier_created(&station, "Minoterie exemple").await;

        let refused = created(&station, with_a_first_offer(&supplier, offer))
            .await
            .expect_err(what);

        assert_eq!(
            json!({ "kind": refused["kind"], "field": refused["data"]["field"] }),
            refusal,
            "{what}: {refused}"
        );
        assert_eq!(
            journaled(&station),
            [("supplier".to_string(), ChangeAction::Created)],
            "{what}"
        );
        let articles = as_json(list_articles_inner(&station.ports()).await).expect("the articles");
        assert_eq!(articles, json!({ "articles": [] }), "{what}");
    }
}

#[tokio::test]
async fn cpt_25_13_ac2_a_name_another_article_has_refuses_the_article_with_its_offer_and_writes_nothing()
 {
    let station = InMemory::new();
    let supplier = supplier_created(&station, "Minoterie exemple").await;
    created(&station, flour()).await.expect("the first flour");

    let refused = created(&station, with_a_first_offer(&supplier, json!({})))
        .await
        .expect_err("a name used");

    assert_eq!(
        refused["kind"],
        json!("article_name_already_used"),
        "{refused}"
    );
    assert_eq!(
        journaled(&station),
        [
            ("supplier".to_string(), ChangeAction::Created),
            ("article".to_string(), ChangeAction::Created),
        ]
    );
}

#[tokio::test]
async fn cpt_25_13_ac3_an_article_created_without_an_offer_is_created_as_before_and_an_offer_without_a_price_has_none()
 {
    let station = InMemory::new();
    let supplier = supplier_created(&station, "Minoterie exemple").await;

    let without = created(&station, flour()).await.expect("the article");
    let without_a_price = created(
        &station,
        json!({
            "name": "Farine exemple T65",
            "type": "ingredient",
            "unit": "gram",
            "firstOffer": { "supplierId": supplier, "packSize": { "value": "25", "unit": "kilogram" } },
        }),
    )
    .await;

    assert_eq!(without["name"], json!("Farine exemple T55"));
    let offers_of = async |article: &Value| {
        let id = article["id"].as_str().expect("an id").to_string();
        as_json(
            comptoir_lib::commands::list_offers_of_article_inner(&station.ports(), id_of(&id))
                .await,
        )
        .expect("the offers")
    };
    assert_eq!(offers_of(&without).await["offers"], json!([]));
    let without_a_price = without_a_price.expect("the article with an offer");
    assert_eq!(
        offers_of(&without_a_price).await["offers"][0]["currentPrice"],
        Value::Null
    );
    assert_eq!(
        journaled(&station),
        [
            ("supplier".to_string(), ChangeAction::Created),
            ("article".to_string(), ChangeAction::Created),
            ("article".to_string(), ChangeAction::Created),
            ("offer".to_string(), ChangeAction::Created),
        ]
    );
}

// CPT-15.11: the merge of two articles, and its preview, on SQLite as the application composes
// them, on the example data with "Beurre doux" made beside "Beurre doux 82 %".

/// CPT-15.11 AC3: "Beurre doux", with Laiterie exemple's motte and a recipe that holds both
/// articles, merged into "Beurre doux 82 %": the preview names the recipe among those that will
/// hold "Beurre doux 82 %" twice, the merge answers it too, and the unit is said on Activité as one
/// change since CPT-16.16, the deletion of "Beurre doux", which counts the offer and the component
/// it moved.
#[tokio::test]
async fn cpt_15_11_ac3_the_merge_previewed_names_the_recipe_holding_both_and_each_entry_of_the_merge_is_said_on_activite()
 {
    use comptoir_example_data::{article_id, offer_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    let recipe = set
        .recipe_holding("Tarte exemple", &[beurre_doux, article_id::BEURRE])
        .await;
    let entries_before = set.entries().await;

    let previewed = set
        .merge_previewed(article_id::BEURRE, beurre_doux, None)
        .await;
    let entries_previewed = set.entries().await;
    let merged = set.merged(article_id::BEURRE, beurre_doux, None).await;

    let tart = json!([{ "id": recipe, "name": "Tarte exemple" }]);
    let expected = json!({
        "keptArticleId": article_id::BEURRE,
        "mergedArticleId": beurre_doux,
        "title": "Fusionner Beurre doux",
        "text": "Beurre doux dispara\u{EE}t\u{202F}: ses recettes et ses offres passent \u{E0} l'article que tu gardes.",
        "changes": [
            {
                "label": "Tarte exemple",
                "detail": "Beurre doux devient Beurre doux 82 %",
                "value": "au moins 1,88\u{A0}\u{20AC} / kg",
            },
            { "label": "Offres reprises", "detail": null, "value": "Laiterie exemple, motte de 5 kg" },
            {
                "label": "Offre retenue",
                "detail": "celle de Beurre doux 82 %",
                "value": "Laiterie exemple",
            },
        ],
        "offersMoved": [{ "offerId": motte, "shown": "Laiterie exemple, motte de 5 kg" }],
        "preferredOfferId": offer_id::BEURRE_LAITERIE,
        "recipesFollowing": tart,
        "recipesHoldingBoth": tart,
        "holdingBothSaid": "La recette \u{AB}\u{202F}Tarte exemple\u{202F}\u{BB} contient les deux articles\u{202F}: elle gardera deux lignes de Beurre doux 82 %.",
        "note": "Du m\u{EA}me type, Ingr\u{E9}dient. Ses offres et ses prix restent les siens.",
        "footnote": "La recette \u{AB}\u{202F}Tarte exemple\u{202F}\u{BB} contient les deux articles\u{202F}: elle gardera deux lignes de Beurre doux 82 %. La fusion s'annule depuis Activit\u{E9}.",
    });
    assert_eq!(json_of(previewed.expect("the preview")), expected);
    assert_eq!(entries_previewed, entries_before);
    assert_eq!(json_of(merged.expect("the merge")), expected);
    let said = set.said().await;
    let said: Vec<Value> = said[..2].iter().map(moves_support::said_of).collect();
    let names = |article: &str, supplier: &str, recipe: &str, name: &str| {
        json!({
            "article": article, "channel": "sans nom", "charge": "sans nom",
            "component": article, "name": name, "product": "sans nom", "recipe": recipe,
            "supplier": supplier,
        })
    };
    // The latest first: the merge, told by the deletion of the article merged, the last entry of
    // the unit, named by the name it had, counting the motte moved and the component pointed;
    // then the last component the tart was made with.
    assert_eq!(
        said,
        [
            json!({
                "actor": "person", "said": "article", "action": "deleted",
                "names": names("Beurre doux", "sans nom", "sans nom", "Beurre doux"),
                "detail": "Ingr\u{E9}dient, se dose en grammes, Ic\u{F4}ne\u{202F}: Beurre. 1 offre, 1 composant.",
            }),
            json!({
                "actor": "person", "said": "component", "action": "created",
                "names": names("Beurre doux 82 %", "sans nom", "Tarte exemple", "sans nom"),
                "detail": "100 g.",
            }),
        ]
    );
}

/// CPT-15.11 AC2: each merge the domain refuses, previewed then sent, is refused with its kind, its
/// whole message in French and the field of the form it is about, the channels that keep the
/// article merged named, and nothing is kept.
#[tokio::test]
async fn cpt_15_11_ac2_a_merge_the_domain_refuses_is_refused_previewed_and_sent_with_its_kind_its_message_in_french_and_its_field_and_nothing_is_kept()
 {
    use comptoir_example_data::{article_id, channel_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    let egg = set
        .article(json!({ "name": "\u{152}uf exemple", "type": "ingredient", "unit": "piece" }))
        .await;
    let lemonade = set
        .article(json!({ "name": "Limonade exemple", "type": "resold_as_it_is", "unit": "piece" }))
        .await;
    let sugar = set
        .article(json!({ "name": "Sucre exemple", "type": "ingredient", "unit": "gram" }))
        .await;
    create_variants_inner(
        &set.purchasing.ports().await,
        sugar,
        arguments(json!({ "firstName": "Blanc", "name": "Roux" })),
    )
    .await
    .expect("the variants");
    let unknown = id_of(UNKNOWN);
    let cases = [
        (
            (article_id::BEURRE, article_id::BEURRE, None),
            json!({
                "kind": "same_article",
                "message": "C'est le m\u{EA}me article\u{202F}: choisis-en un autre \u{E0} garder.",
                "data": { "field": "keptArticleId" },
            }),
        ),
        (
            (lemonade, beurre_doux, None),
            json!({
                "kind": "articles_of_different_types",
                "message": "Les deux articles ne sont pas du m\u{EA}me type\u{202F}: garde un article du m\u{EA}me type.",
                "data": { "field": "keptArticleId" },
            }),
        ),
        (
            (sugar, beurre_doux, None),
            json!({
                "kind": "article_with_variants",
                "message": "L'article gard\u{E9} a des variantes\u{202F}: un article qui en a ne se fusionne pas.",
                "data": { "field": "keptArticleId" },
            }),
        ),
        (
            (egg, beurre_doux, None),
            json!({
                "kind": "pack_does_not_convert",
                "message": "Le conditionnement d'une offre de l'article fusionn\u{E9} ne se convertit pas dans l'unit\u{E9} de l'article gard\u{E9}\u{202F}: il lui manque le poids d'une pi\u{E8}ce.",
                "data": { "field": "keptArticleId", "offerId": motte, "from": "mass", "to": "piece" },
            }),
        ),
        (
            (lemonade, article_id::LIMONADE, None),
            json!({
                "kind": "article_on_a_channel",
                "message": "L'article fusionn\u{E9} ne peut pas \u{EA}tre supprim\u{E9} tant qu'il est vendu ou emballe un produit sur les canaux \u{AB}\u{202F}Commande\u{202F}\u{BB} et \u{AB}\u{202F}March\u{E9}\u{202F}\u{BB}\u{202F}: retire-le d'abord de ces canaux.",
                "data": {
                    "field": "mergedArticleId",
                    "channels": [
                        { "id": channel_id::COMMANDE, "name": "Commande" },
                        { "id": channel_id::MARCHE, "name": "March\u{E9}" },
                    ],
                    "channelsShown": "\u{AB}\u{202F}Commande\u{202F}\u{BB} et \u{AB}\u{202F}March\u{E9}\u{202F}\u{BB}",
                },
            }),
        ),
        (
            (unknown, beurre_doux, None),
            json!({
                "kind": "unknown_article",
                "message": format!("Aucun article n'a l'identifiant {UNKNOWN}."),
            }),
        ),
        (
            (article_id::BEURRE, beurre_doux, Some(unknown)),
            json!({
                "kind": "unknown_offer",
                "message": "L'offre choisie n'est une offre d'aucun des deux articles.",
            }),
        ),
    ];
    let entries_before = set.entries().await;

    for ((kept, merged, preferred), refusal) in cases {
        let previewed = set.merge_previewed(kept, merged, preferred).await;
        let sent = set.merged(kept, merged, preferred).await;
        assert_eq!(
            (
                json_of(previewed.expect_err("refused")),
                json_of(sent.expect_err("refused"))
            ),
            (refusal.clone(), refusal),
        );
    }

    assert_eq!(set.entries().await, entries_before);
    let offers = set.offers_of(beurre_doux).await;
    assert_eq!(offers["offers"][0]["id"], json!(motte));
}

/// CPT-15.17 AC1 and AC2: "Oeufs exemple", counted in pieces and used as 2 pieces in "Omelette
/// exemple", merged into "Oeufs entiers exemple", dosed by mass without the weight of a piece:
/// previewed then sent, refused as `quantity_does_not_convert` on the article merged, the recipe
/// named, its sentence in French, and nothing is kept; with the weight of a piece the preview
/// answers the merge.
#[tokio::test]
async fn cpt_15_17_a_merge_that_would_leave_a_quantity_unconverted_is_refused_previewed_and_sent_naming_the_recipe_and_nothing_is_kept()
 {
    let set = moves_support::MovesOnSqlite::new().await;
    let eggs = set
        .article(json!({
            "name": "Oeufs exemple", "type": "ingredient", "unit": "piece",
            "pieceWeight": { "value": "50", "unit": "gram" },
        }))
        .await;
    let whole_eggs = set
        .article(json!({ "name": "Oeufs entiers exemple", "type": "ingredient", "unit": "gram" }))
        .await;
    let weighed = set
        .article(json!({
            "name": "Oeufs pes\u{E9}s exemple", "type": "ingredient", "unit": "gram",
            "pieceWeight": { "value": "55", "unit": "gram" },
        }))
        .await;
    let creation =
        json!({ "name": "Omelette exemple", "yield": { "value": "1", "unit": "kilogram" } });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let omelette = id_of(&created.expect("the recipe").id);
    let component = json!({
        "articleId": eggs,
        "quantity": { "value": "2", "unit": "piece" },
    });
    add_component_inner(&set.recipes.ports(), omelette, arguments(component))
        .await
        .expect("the component");
    let entries_before = set.entries().await;

    let previewed = set.merge_previewed(whole_eggs, eggs, None).await;
    let sent = set.merged(whole_eggs, eggs, None).await;
    let with_a_piece_weight = set.merge_previewed(weighed, eggs, None).await;

    let refusal = json!({
        "kind": "quantity_does_not_convert",
        "message": "La quantit\u{E9} de l'article fusionn\u{E9} dans la recette \u{AB}\u{202F}Omelette exemple\u{202F}\u{BB} ne se convertit pas dans l'unit\u{E9} de l'article gard\u{E9}\u{202F}: il lui manque le poids d'une pi\u{E8}ce.",
        "data": {
            "field": "mergedArticleId",
            "recipes": [{ "id": omelette, "name": "Omelette exemple" }],
            "recipesShown": "\u{AB}\u{202F}Omelette exemple\u{202F}\u{BB}",
        },
    });
    assert_eq!(json_of(previewed.expect_err("refused")), refusal);
    assert_eq!(json_of(sent.expect_err("refused")), refusal);
    let merge = with_a_piece_weight.expect("the merge previewed");
    let following: Vec<&str> = merge
        .recipes_following
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    assert_eq!(following, ["Omelette exemple"]);
    assert_eq!(set.entries().await, entries_before);
}

/// CPT-15.17: the sentence of the refusal is in the plural when several quantities do not
/// convert, even in one recipe, says each weight the article kept lacks once, and says that a
/// volume does not convert to pieces, which no weight converts, rather than a weight missing.
#[tokio::test]
async fn cpt_15_17_the_refusal_says_each_weight_lacking_once_in_the_number_of_the_quantities_and_a_volume_never_in_pieces()
 {
    let set = moves_support::MovesOnSqlite::new().await;
    let cream = set
        .article(json!({
            "name": "Cr\u{E8}me exemple", "type": "ingredient", "unit": "piece",
            "pieceWeight": { "value": "200", "unit": "gram" },
            "litreWeight": { "value": "1010", "unit": "gram" },
        }))
        .await;
    let by_mass = set
        .article(
            json!({ "name": "Cr\u{E8}me en masse exemple", "type": "ingredient", "unit": "gram" }),
        )
        .await;
    let in_pieces = set
        .article(json!({
            "name": "Cr\u{E8}me en pots exemple", "type": "ingredient", "unit": "piece",
            "pieceWeight": { "value": "200", "unit": "gram" },
            "litreWeight": { "value": "1010", "unit": "gram" },
        }))
        .await;
    let creation = json!({ "name": "Flan exemple", "yield": { "value": "1", "unit": "kilogram" } });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let flan = id_of(&created.expect("the recipe").id);
    for quantity in [
        json!({ "value": "2", "unit": "piece" }),
        json!({ "value": "1", "unit": "piece" }),
        json!({ "value": "1", "unit": "litre" }),
    ] {
        let component = json!({ "articleId": cream, "quantity": quantity });
        add_component_inner(&set.recipes.ports(), flan, arguments(component))
            .await
            .expect("the component");
    }

    let into_a_mass = set.merge_previewed(by_mass, cream, None).await;
    let into_pieces = set.merge_previewed(in_pieces, cream, None).await;

    let message = |refused: Result<_, ErrorDto>| {
        json_of(refused.expect_err("refused"))["message"]
            .as_str()
            .expect("a sentence")
            .to_string()
    };
    assert_eq!(
        message(into_a_mass),
        "Les quantit\u{E9}s de l'article fusionn\u{E9} dans la recette \u{AB}\u{202F}Flan exemple\u{202F}\u{BB} ne se convertissent pas dans l'unit\u{E9} de l'article gard\u{E9}\u{202F}: il lui manque le poids d'une pi\u{E8}ce et le poids d'un litre."
    );
    assert_eq!(
        message(into_pieces),
        "La quantit\u{E9} de l'article fusionn\u{E9} dans la recette \u{AB}\u{202F}Flan exemple\u{202F}\u{BB} ne se convertit pas dans l'unit\u{E9} de l'article gard\u{E9}\u{202F}: un volume ne se convertit pas en pi\u{E8}ces."
    );
}

/// CPT-15.11, for CPT-15.13 AC4: "Beurre doux 82 %" merged into a "Beurre doux" whose motte costs
/// 40,00 € the 5 kg, its preferred offer kept: each recipe of the example data that holds "Beurre
/// doux 82 %" follows it, its line saying its cost per unit once merged, the tart cheaper than at
/// the 9,40 € the kg of Laiterie exemple's plaque.
#[tokio::test]
async fn cpt_15_11_the_merge_previewed_says_the_cost_of_each_recipe_that_follows_once_merged() {
    use comptoir_example_data::{article_id, recipe_id};
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    let motte = set.motte_of(beurre_doux).await;
    comptoir_lib::commands::add_purchase_price_inner(
        &set.purchasing.ports().await,
        motte,
        arguments(json!({ "date": "2026-10-01", "amount": "40,00" })),
    )
    .await
    .expect("the price");

    let previewed = set
        .merge_previewed(beurre_doux, article_id::BEURRE, None)
        .await;

    let previewed = json_of(previewed.expect("the preview"));
    let tart_id = recipe_id::TARTELETTE.to_string();
    let tart = previewed["recipesFollowing"]
        .as_array()
        .expect("the recipes")
        .iter()
        .position(|recipe| recipe["id"] == json!(tart_id))
        .expect("the tart follows");
    assert_eq!(
        previewed["changes"][tart],
        json!({
            "label": "Tartelette citron meringu\u{E9}e",
            "detail": "Beurre doux 82 % devient Beurre doux",
            "value": "3,70\u{A0}\u{20AC} / pi\u{E8}ce",
        })
    );
    let following = previewed["recipesFollowing"].as_array().map(Vec::len);
    let costed = previewed["changes"]
        .as_array()
        .expect("the lines")
        .iter()
        .filter(|line| line["detail"] == "Beurre doux 82 % devient Beurre doux")
        .filter(|line| line["value"].is_string())
        .count();
    assert_eq!(following, Some(costed));
}

/// CPT-15.13 AC4: the sheet of a merge says under the article kept that it is of the same type and
/// keeps its offers and prices, and under what changes, no recipe holding both articles, what such
/// a recipe keeps and that the merge is undone from Activité.
#[tokio::test]
async fn cpt_15_13_ac4_the_merge_previewed_says_its_note_and_without_a_recipe_holding_both_its_footnote()
 {
    use comptoir_example_data::article_id;
    let set = moves_support::MovesOnSqlite::new().await;
    let beurre_doux = set.beurre_doux().await;
    set.recipe_holding("Recette exemple", &[beurre_doux]).await;

    let previewed = set
        .merge_previewed(article_id::BEURRE, beurre_doux, None)
        .await;

    let previewed = json_of(previewed.expect("the preview"));
    assert_eq!(
        previewed["note"],
        json!("Du m\u{EA}me type, Ingr\u{E9}dient. Ses offres et ses prix restent les siens.")
    );
    assert_eq!(previewed["holdingBothSaid"], Value::Null);
    assert_eq!(
        previewed["footnote"],
        json!(
            "Une recette qui contient les deux garde ses deux lignes. La fusion s'annule depuis Activit\u{E9}."
        )
    );
}

// ---------- CPT-26.17: the allergens and values of an article on the commands ----------

/// The articles of the example data listed, read on their page and changed through the operations
/// of the commands, on the ports given: in memory or on SQLite, answering alike.
mod facts {
    use std::fmt::Display;

    use comptoir_example_data::article_id;
    use comptoir_lib::commands::{
        change_article_on_its_page_inner, list_shown_articles_inner, read_article_on_its_page_inner,
    };
    use comptoir_lib::contract::ArticleChange;
    use comptoir_lib::purchasing::{PurchasingPorts, PurchasingUnit};
    use comptoir_purchasing::{ArticleSales, ArticleUses, ArticleUsesReading};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use super::support::{arguments, json_of};

    /// The rows of the list of every article, by name, and the list itself.
    pub async fn listed<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>) -> Value
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let filter = arguments(json!({ "search": "", "type": null, "without": null }));
        json_of(
            list_shown_articles_inner(ports, filter)
                .await
                .expect("the list"),
        )
    }

    /// What a row of the list says of its facts: its allergens, its energy and whether it is to
    /// complete.
    pub fn row_of(list: &Value, name: &str) -> Value {
        let row = list["articles"]
            .as_array()
            .expect("the articles")
            .iter()
            .find(|row| row["name"] == json!(name))
            .unwrap_or_else(|| panic!("the row of {name}"));
        json!({
            "allergensShown": row["allergensShown"],
            "energyShown": row["energyShown"],
            "toComplete": row["toComplete"],
        })
    }

    pub async fn page<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>, id: Uuid) -> Value
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        json_of(
            read_article_on_its_page_inner(ports, id)
                .await
                .expect("the page"),
        )
    }

    /// The change asked, as the sheet sends it: the page it answers, or its refusal, as JSON.
    pub async fn changed<U, A, R, C, E>(
        ports: &PurchasingPorts<'_, U, A, R, C>,
        id: Uuid,
        change: Value,
    ) -> Result<Value, Value>
    where
        U: PurchasingUnit<E>,
        A: ArticleUses<U::Stores, Error = E>,
        C: ArticleSales<U::Stores, Error = E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let change: ArticleChange = arguments(change);
        change_article_on_its_page_inner(ports, id, change)
            .await
            .map(json_of)
            .map_err(json_of)
    }

    /// AC1: the rows of the chocolat, the sucre, the farine, the citron vert and the boîte, and the
    /// count of the articles to complete.
    pub async fn ac1<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let list = listed(ports).await;
        let row = |shown: Value, tone: &str, energy: Value, to_complete: bool| {
            json!({
                "allergensShown": { "shown": shown, "tone": tone },
                "energyShown": energy,
                "toComplete": to_complete,
            })
        };

        assert_eq!(
            [
                row_of(&list, "Chocolat noir 64 %"),
                row_of(&list, "Sucre semoule"),
                row_of(&list, "Farine T55"),
                row_of(&list, "Citron vert"),
                row_of(&list, "Chocolat en poudre"),
            ],
            [
                row(
                    json!("Soja, lait, traces de fruits \u{E0} coque"),
                    "plain",
                    json!("565 kcal"),
                    false
                ),
                row(json!("aucun"), "muted", json!("400 kcal"), false),
                row(
                    json!("Gluten (bl\u{E9})"),
                    "plain",
                    json!("349 kcal"),
                    false
                ),
                row(json!("Pas saisis"), "warn", Value::Null, true),
                row(json!("Traces de lait"), "plain", json!("400 kcal"), false),
            ]
        );
        assert_eq!(
            row_of(&list, "Bo\u{EE}te \u{E0} tartelette"),
            json!({ "allergensShown": null, "energyShown": null, "toComplete": false })
        );
        assert_eq!(list["toCompleteShown"], json!("1"));
    }

    /// The lines of the values of the chocolat noir 64 %.
    fn chocolate_lines() -> Value {
        json!([
            { "label": "\u{C9}nergie", "value": "565 kcal", "detail": null },
            { "label": "Mati\u{E8}res grasses", "value": "41 g", "detail": "dont satur\u{E9}es 25 g" },
            { "label": "Glucides", "value": "38 g", "detail": "dont sucres 34 g" },
            { "label": "Prot\u{E9}ines", "value": "8,1 g", "detail": null },
            { "label": "Sel", "value": "0,02 g", "detail": null },
        ])
    }

    /// AC2: the inspector of the chocolat noir 64 %, its allergens, its values and where they come
    /// from; the farine T55 says its cereal; and the form of the sheet holds what is typed and
    /// offers the six cereals and the eight nuts with their words.
    pub async fn ac2<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let chocolate = page(ports, article_id::CHOCOLAT).await;
        let flour = page(ports, article_id::FARINE).await;

        assert_eq!(
            chocolate["facts"]["allergens"],
            json!({
                "state": "typed",
                "countShown": "2 sur 14",
                "contained": [
                    { "key": "soybeans", "icon": "bean", "shown": "Soja" },
                    { "key": "milk", "icon": "milk", "shown": "Lait" },
                ],
                "traces": [
                    { "key": "nuts", "icon": "nut", "shown": "traces de fruits \u{E0} coque" },
                ],
                "noneShown": null,
            })
        );
        assert_eq!(
            chocolate["facts"]["values"],
            json!({
                "state": "typed",
                "lines": chocolate_lines(),
                "source": {
                    "source": "\u{C9}tiquette du fournisseur",
                    "detail": "Chocolatier exemple, sac de 5 kg",
                    "day": "30 nov. 2026",
                },
            })
        );
        assert_eq!(
            flour["facts"]["allergens"]["contained"],
            json!([{ "key": "gluten", "icon": "wheat", "shown": "Gluten (bl\u{E9})" }])
        );
        let form = &chocolate["facts"]["form"];
        assert_eq!(
            (
                &form["labelName"],
                &form["allergens"],
                &form["traces"],
                &form["values"]["protein"],
                &form["valuesSource"]
            ),
            (
                &json!(
                    "chocolat noir 64 % (p\u{E2}te de cacao, sucre, beurre de cacao, \u{E9}mulsifiant : l\u{E9}cithine de *soja*, *lait* entier en poudre)"
                ),
                &json!(["soybeans", "milk"]),
                &json!(["nuts"]),
                &json!("8,1"),
                &json!("supplier_label"),
            )
        );
        let words = |choices: &Value| -> Vec<Value> {
            choices
                .as_array()
                .expect("the choices")
                .iter()
                .map(|choice| choice["name"].clone())
                .collect()
        };
        assert_eq!(
            words(&form["cerealChoices"]),
            [
                "Bl\u{E9}",
                "Seigle",
                "Orge",
                "Avoine",
                "\u{C9}peautre",
                "Kamut"
            ]
        );
        assert_eq!(
            words(&form["nutChoices"]),
            [
                "Amandes",
                "Noisettes",
                "Noix",
                "Noix de cajou",
                "Noix de p\u{E9}can",
                "Noix du Br\u{E9}sil",
                "Pistaches",
                "Noix de macadamia"
            ]
        );
        assert_eq!(form["allergenChoices"].as_array().map(Vec::len), Some(14));
        assert_eq!(flour["facts"]["form"]["cereals"], json!(["wheat"]));
    }

    /// CPT-26.4: the four sources of "D'après", a supplier's label or sheet naming the preferred
    /// offer the values keep the day they are saved, the two others none, and none for an article
    /// without an offer.
    pub async fn sources<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let lime = page(ports, article_id::CITRON_VERT).await;
        let puree = page(ports, article_id::PUREE_DE_FRAMBOISE).await;
        let named = "Primeur exemple, filet de 1 kg, l'offre retenue le jour de l'enregistrement";
        assert_eq!(
            lime["facts"]["form"]["sourceChoices"],
            json!([
                { "key": "supplier_label", "name": "\u{C9}tiquette du fournisseur", "detail": named },
                { "key": "supplier_sheet", "name": "Fiche technique du fournisseur", "detail": named },
                { "key": "reference_table", "name": "Table de r\u{E9}f\u{E9}rence", "detail": null },
                { "key": "estimated", "name": "Estim\u{E9}", "detail": null },
            ])
        );
        let details: Vec<&Value> = (puree["facts"]["form"]["sourceChoices"].as_array())
            .expect("the sources")
            .iter()
            .map(|choice| &choice["detail"])
            .collect();
        assert_eq!(details, [&Value::Null; 4]);
    }

    /// The seven values of a citron vert from a reference table, as an example, the salt left out
    /// when asked.
    pub fn lime_values(with_the_salt: bool) -> Value {
        let mut values = json!({
            "energy": "30", "fat": "0,2", "saturates": "0", "carbohydrate": "1,9",
            "sugars": "1,7", "protein": "0,7",
        });
        if with_the_salt {
            values["salt"] = json!("0");
        }
        values
    }

    /// AC3, on the article: the citron vert changed with none and seven values reads "aucun sur
    /// 14" and its values, and is no longer to complete.
    pub async fn ac3<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        A: ArticleUses<U::Stores, Error = E>,
        C: ArticleSales<U::Stores, Error = E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let changed = changed(
            ports,
            article_id::CITRON_VERT,
            json!({
                "allergens": [], "traces": [],
                "nutrition": lime_values(true), "valuesSource": "reference_table",
            }),
        )
        .await
        .expect("the change");

        assert_eq!(
            (
                &changed["facts"]["allergens"],
                &changed["facts"]["values"]["lines"][0],
                &changed["facts"]["values"]["source"]["source"],
                &changed["facts"]["values"]["source"]["detail"],
            ),
            (
                &json!({
                    "state": "typed",
                    "countShown": "aucun sur 14",
                    "contained": [],
                    "traces": [],
                    "noneShown": "Ne contient aucun des 14, ni trace.",
                }),
                &json!({ "label": "\u{C9}nergie", "value": "30 kcal", "detail": null }),
                &json!("Table de r\u{E9}f\u{E9}rence"),
                &Value::Null,
            )
        );
        let list = listed(ports).await;
        assert_eq!(
            (
                row_of(&list, "Citron vert"),
                list["toCompleteShown"].clone()
            ),
            (
                json!({
                    "allergensShown": { "shown": "aucun", "tone": "muted" },
                    "energyShown": "30 kcal",
                    "toComplete": false,
                }),
                Value::Null
            )
        );
    }

    /// CPT-26.3: the citron vert not typed says "Pas saisis" under its allergens, with what that
    /// means and the recipe it leaves incomplete, and under its values; the boîte à tartelette,
    /// a packaging, has no facts; the chocolat, typed, names no recipe.
    pub async fn not_typed<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let lime = page(ports, article_id::CITRON_VERT).await;
        let box_ = page(ports, article_id::BOITE_A_TARTELETTE).await;
        let chocolate = page(ports, article_id::CHOCOLAT).await;

        assert_eq!(
            (&lime["facts"]["allergens"], &lime["facts"]["values"]),
            (
                &json!({
                    "state": "not_typed",
                    "shown": "Pas saisis",
                    "note": "Pas encore dit, ce qui n'est pas \u{AB}\u{202F}aucun\u{202F}\u{BB}. La recette \u{AB}\u{202F}Tartelette citron meringu\u{E9}e\u{202F}\u{BB} reste incompl\u{E8}te tant qu'il ne l'est pas.",
                }),
                &json!({ "state": "not_typed", "shown": "Pas saisis" }),
            )
        );
        assert_eq!(box_["facts"], Value::Null);
        assert_eq!(chocolate["facts"]["allergens"]["state"], json!("typed"));
    }

    fn refused(kind: &str, field: &str, message: &str) -> Value {
        json!({ "kind": kind, "message": message, "data": { "field": field } })
    }

    /// AC4: six values refused `incomplete_values` on `salt`, gluten without a cereal
    /// `kinds_missing` on `cereals`, a key none of the cereals `invalid_allergen` on `cereals`, a
    /// trace also contained `invalid_traces`, and allergens, values or a name on the label for a
    /// packaging `not_a_food` on the field given; each with the core's sentence, nothing written.
    pub async fn ac4<U, A, R, C, E>(ports: &PurchasingPorts<'_, U, A, R, C>)
    where
        U: PurchasingUnit<E>,
        A: ArticleUses<U::Stores, Error = E>,
        C: ArticleSales<U::Stores, Error = E>,
        R: ArticleUsesReading<Error: Display>,
        E: Display,
    {
        let lime = article_id::CITRON_VERT;
        let a_box = article_id::BOITE_A_TARTELETTE;
        let box_said = |what: &str| {
            format!(
                "The article \"Bo\u{EE}te \u{E0} tartelette\" is packaging, which holds no {what}."
            )
        };
        let cases = [
            (
                lime,
                json!({ "nutrition": lime_values(false), "valuesSource": "reference_table" }),
                refused(
                    "incomplete_values",
                    "salt",
                    "The values are typed together, with their source, or not at all: the salt missing.",
                ),
            ),
            (
                lime,
                json!({ "allergens": ["gluten"] }),
                refused(
                    "kinds_missing",
                    "cereals",
                    "The article contains Gluten: say which, among bl\u{E9}, seigle, orge, avoine, \u{E9}peautre, kamut.",
                ),
            ),
            (
                lime,
                json!({ "allergens": ["gluten"], "cereals": ["rice"] }),
                refused(
                    "invalid_allergen",
                    "cereals",
                    "The cereal \"rice\" is none of the six of Annex II.",
                ),
            ),
            (
                lime,
                json!({ "allergens": ["milk"], "traces": ["milk"] }),
                refused(
                    "invalid_traces",
                    "traces",
                    "An allergen the article contains is not also a trace: Lait.",
                ),
            ),
            (
                a_box,
                json!({ "allergens": [] }),
                refused("not_a_food", "allergens", &box_said("allergens")),
            ),
            (
                a_box,
                json!({ "nutrition": lime_values(true), "valuesSource": "estimated" }),
                refused("not_a_food", "nutrition", &box_said("nutrition values")),
            ),
            (
                a_box,
                json!({ "labelName": "bo\u{EE}te" }),
                refused("not_a_food", "labelName", &box_said("name on a label")),
            ),
        ];
        let before = listed(ports).await;
        for (id, change, refusal) in cases {
            let answered = changed(ports, id, change.clone()).await;
            assert_eq!(answered, Err(refusal), "{change}");
        }
        assert_eq!(listed(ports).await, before, "nothing written");
    }
}

#[tokio::test]
async fn cpt_26_17_ac1_the_articles_are_listed_with_their_allergens_their_energy_and_those_to_complete()
 {
    facts::ac1(&InMemory::of_the_example_data().ports()).await;
    facts::ac1(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[tokio::test]
async fn cpt_26_17_ac2_the_page_of_an_article_gives_its_allergens_its_values_their_source_and_its_form()
 {
    facts::ac2(&InMemory::of_the_example_data().ports()).await;
    facts::ac2(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[tokio::test]
async fn cpt_26_17_ac3_the_citron_vert_typed_with_none_and_seven_values_reads_aucun_and_its_values()
{
    facts::ac3(&InMemory::of_the_example_data().ports()).await;
    facts::ac3(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[tokio::test]
async fn cpt_26_17_ac4_each_refusal_of_the_facts_is_its_kind_of_the_typed_error_on_its_field() {
    facts::ac4(&InMemory::of_the_example_data().ports()).await;
    facts::ac4(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[tokio::test]
async fn cpt_26_3_ac3_the_citron_vert_not_typed_says_pas_saisis_and_names_the_recipe_it_leaves_incomplete()
 {
    use comptoir_example_data::{article_id, recipe_id};

    // In memory, the tartelette is told to hold the citron vert, as the recipes of the set do.
    let tartelette = ArticleUse::Recipe {
        id: recipe_id::TARTELETTE.into(),
        name: "Tartelette citron meringu\u{E9}e".to_string(),
    };
    let uses =
        InMemoryArticleUses::default().used_by(article_id::CITRON_VERT.into(), &[tartelette]);
    facts::not_typed(&InMemory::of_the_example_data_used(uses).ports()).await;
    facts::not_typed(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[tokio::test]
async fn cpt_26_4_the_sources_of_the_sheet_name_the_preferred_offer_of_the_day() {
    facts::sources(&InMemory::of_the_example_data().ports()).await;
    facts::sources(&OnSqlite::of_the_example_data().await.ports().await).await;
}

#[test]
fn cpt_26_4_the_name_on_the_label_is_written_as_it_is_typed() {
    use comptoir_lib::commands::preview_label_name_inner;
    use comptoir_lib::contract::LabelNameTyped;
    use serde_json::{Value, json};

    use support::json_of;

    let shown = |name: &str, label_name: &str, allergens: &[&str], cereals: &[&str]| -> Value {
        let typed = LabelNameTyped {
            name: name.to_string(),
            label_name: label_name.to_string(),
            allergens: allergens.iter().map(ToString::to_string).collect(),
            cereals: cereals.iter().map(ToString::to_string).collect(),
            nut_kinds: Vec::new(),
        };
        match preview_label_name_inner(typed) {
            Ok(shown) => json_of(shown),
            Err(refused) => json_of(refused),
        }
    };
    let run = |text: &str, bold: bool| json!({ "text": text, "bold": bold });

    assert_eq!(
        shown(
            "Farine T55",
            "farine de *bl\u{E9}*",
            &["gluten"],
            &["wheat"]
        ),
        json!({ "runs": [run("farine de ", false), run("bl\u{E9}", true)], "note": null })
    );
    assert_eq!(
        shown("Citron vert", "", &[], &[]),
        json!({ "runs": [run("citron vert", false)], "note": null })
    );
    let plain = shown(
        "Chocolat noir 64 %",
        "chocolat noir 64 %",
        &["soybeans", "milk"],
        &[],
    );
    assert_eq!(
        plain["runs"],
        json!([
            run("chocolat noir 64 % (", false),
            run("soja", true),
            run(", ", false),
            run("lait", true),
            run(")", false),
        ])
    );
    assert_eq!(
        plain["note"],
        json!(
            "Aucun mot entre ast\u{E9}risques\u{202F}: ses allerg\u{E8}nes suivent son nom entre parenth\u{E8}ses, en gras. Les recettes qui l'utilisent le disent \u{E0} compl\u{E9}ter sur leur onglet \u{C9}tiquette, tant que son nom ne les nomme pas."
        )
    );
    let refused = shown("Farine T55", "farine de *bl\u{E9}", &["gluten"], &["wheat"]);
    assert_eq!(
        (&refused["kind"], &refused["data"]),
        (
            &json!("invalid_label_name"),
            &json!({ "field": "labelName" })
        )
    );
}
