//! Purchasing's articles on SQLite: the contract suite of the articles (`comptoir_purchasing::
//! testing::contract::articles`), each case on a database of its own, then what holds on SQLite
//! alone: two units on two connections, the second asking for the lock while the first holds it,
//! where PostgreSQL's cases waited for a lock; the rows the table refuses, those of the allergens
//! and the values of an article included (CPT-26.16); a row the domain refuses, whose read fails.

mod support;

use std::sync::{Arc, Mutex};

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_purchasing::testing::an_article;
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::{
    Article, ArticleId, ArticleReading, ArticleReplacement, ArticleRepository,
    ArticlesByIdentifier, ArticlesKeptFromDeletion,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::HELD;
use support::{Sqlite, insert_past_the_checks, refused_with, sqlite};
use tokio::sync::oneshot;

mod contract {
    use super::support::Sqlite;

    comptoir_purchasing::articles_contract!(Sqlite, #[tokio::test] async);
}

async fn added(harness: &Sqlite, articles: &[&Article]) {
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                for article in articles {
                    stores.add_article(article).await?;
                }
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the additions: {e}"));
}

/// CPT-06.2 AC2 on PostgreSQL, "lets the unique constraint refuse one of two renames to one name
/// made at the same time": AC3 and AC4. The first unit renames, then holds the lock of writing
/// until the second, from another connection, has asked for it, and a while more; the second
/// begins once the first ended, reads the name it kept, is refused as a value, and its unit ends
/// and still writes.
#[tokio::test]
async fn of_two_renames_to_one_name_from_two_connections_the_second_is_refused_as_a_value_and_its_unit_still_writes()
 {
    let harness = sqlite().await;
    let honey = an_article()
        .with_id(example_id(0x130).into())
        .named("Miel exemple")
        .build();
    let jam = an_article()
        .with_id(example_id(0x131).into())
        .named("Confiture exemple")
        .build();
    added(&harness, &[&honey, &jam]).await;
    let (has_renamed, first_has_renamed) = oneshot::channel();
    let (begins, second_begins) = oneshot::channel::<()>();
    let first_unit = Arc::clone(&harness.unit);
    let syrup = an_article()
        .with_id(honey.id())
        .named("Sirop exemple")
        .build();

    let first = tokio::spawn(async move {
        first_unit
            .run(
                &Actor::Person,
                async |stores: &mut SqliteStores, entries: &mut Entries| {
                    stores.find_article_for_change(syrup.id()).await?;
                    let replacement = stores.replace_article(&syrup).await?;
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
    let renamed = |name: &str| an_article().with_id(jam.id()).named(name).build();
    let _ = begins.send(());
    let second = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.find_article_for_change(jam.id()).await?;
                let refused = stores.replace_article(&renamed("SIROP exemple")).await?;
                let replaced = stores.replace_article(&renamed("Gelée exemple")).await?;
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
            ArticleReplacement::Replaced,
            [
                ArticleReplacement::NameAlreadyUsed,
                ArticleReplacement::Replaced
            ]
        )
    );
    let name_of = async |id| {
        let article = harness.unit.find_article(id).await.expect("the article");
        article.map(|a| a.name().value().to_string())
    };
    assert_eq!(name_of(honey.id()).await.as_deref(), Some("Sirop exemple"));
    assert_eq!(name_of(jam.id()).await.as_deref(), Some("Gelée exemple"));
}

/// CPT-07.1 on PostgreSQL, "lets two units keep one article from deletion at the same time, and
/// holds back the unit that reads it for a change until both ended": on SQLite one unit writes at a
/// time, so two units never keep an article together. A unit that keeps an article from deletion
/// holds the lock until a deletion from another connection has asked for it, and a while more; the
/// deletion reads the article for a change only once that unit ended.
#[tokio::test]
async fn an_article_kept_from_deletion_holds_back_a_deletion_from_another_connection_until_its_unit_ended()
 {
    let harness = sqlite().await;
    let flour_id: ArticleId = example_id(0x720).into();
    let flour = an_article()
        .with_id(flour_id)
        .named("Farine exemple 20")
        .build();
    added(&harness, &[&flour]).await;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let say = |seen: &Mutex<Vec<String>>, what: &str| {
        seen.lock().expect("the order").push(what.to_string());
    };
    let (keeps, first_keeps) = oneshot::channel();
    let (begins, deletion_begins) = oneshot::channel::<()>();
    let first_unit = Arc::clone(&harness.unit);
    let first_seen = Arc::clone(&seen);

    let first = tokio::spawn(async move {
        first_unit
            .run(
                &Actor::Person,
                async |stores: &mut SqliteStores, _: &mut Entries| {
                    stores.find_article_kept_from_deletion(flour_id).await?;
                    say(&first_seen, "the first unit keeps the article");
                    let _ = keeps.send(());
                    let _ = deletion_begins.await;
                    tokio::time::sleep(HELD).await;
                    say(&first_seen, "the first unit ends");
                    Ok(Outcome::Commit(()))
                },
            )
            .await
    });
    first_keeps.await.expect("the first unit keeps the article");
    say(&seen, "the deletion begins");
    let _ = begins.send(());
    let read = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let read = stores.find_article_for_change(flour_id).await?;
                say(&seen, "the deletion reads the article for a change");
                Ok(Outcome::Undo(read))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the deletion: {e}"));
    first
        .await
        .expect("the first unit ends")
        .unwrap_or_else(|e| panic!("the first unit: {e}"));

    assert_eq!(read, Some(flour));
    assert_eq!(
        *seen.lock().expect("the order"),
        [
            "the first unit keeps the article",
            "the deletion begins",
            "the first unit ends",
            "the deletion reads the article for a change",
        ]
    );
}

const INSERT: &str = "INSERT INTO article (id, name, folded_name, type, unit, \
     piece_weight_numerator, piece_weight_denominator, piece_weight_unit, litre_weight_numerator, \
     litre_weight_denominator, litre_weight_unit) VALUES (?, ?, lower(?), ?, ?, ?, ?, ?, ?, ?, ?)";

/// A row of an article as it is written past the application: its identifier, its name, its type,
/// its unit, and the three columns of each weight.
struct Row<'a> {
    id: &'a str,
    name: &'a str,
    kind: &'a str,
    unit: &'a str,
    piece: [Option<&'a str>; 3],
    litre: [Option<&'a str>; 3],
}

const AN_ID: &str = "00000000-0000-4000-8000-0000000001ee";

/// A row the domain takes: an ingredient dosed in grams, without any weight.
fn a_row(name: &str) -> Row<'_> {
    Row {
        id: AN_ID,
        name,
        kind: "ingredient",
        unit: "gram",
        piece: [None; 3],
        litre: [None; 3],
    }
}

async fn insert(harness: &Sqlite, row: &Row<'_>) -> Result<(), sqlx::Error> {
    let [pn, pd, pu] = row.piece;
    let [ln, ld, lu] = row.litre;
    sqlx::query(INSERT)
        .bind(row.id)
        .bind(row.name)
        .bind(row.name)
        .bind(row.kind)
        .bind(row.unit)
        .bind(pn)
        .bind(pd)
        .bind(pu)
        .bind(ln)
        .bind(ld)
        .bind(lu)
        .execute(harness.database.pool())
        .await
        .map(|_| ())
}

/// What the domain refuses, written past the application: the table refuses it too, naming its
/// constraint. For each weight alike: the rows of the TypeScript (below zero, zero, not a mass),
/// then what SQLite's columns of text add (the digits of a ratio, their forty at most, the
/// denominator above zero, a weight half kept); then an identifier in any other spelling than the
/// one the application writes, and the closed lists of the types and of the units.
#[tokio::test]
async fn the_table_refuses_what_the_domain_refuses() {
    let harness = sqlite().await;
    let forty_one = "1".repeat(41);
    let forty_one = forty_one.as_str();
    let of_a_weight: [(&str, [Option<&str>; 3], &str); 15] = [
        (
            "below zero",
            [Some("-5"), Some("1"), Some("gram")],
            "above_zero",
        ),
        (
            "of zero",
            [Some("0"), Some("1"), Some("kilogram")],
            "above_zero",
        ),
        (
            "that is not a mass",
            [Some("5"), Some("1"), Some("litre")],
            "unit_of_mass",
        ),
        (
            "in pieces",
            [Some("5"), Some("1"), Some("piece")],
            "unit_of_mass",
        ),
        (
            "whose numerator has forty-one digits",
            [Some(forty_one), Some("1"), Some("gram")],
            "above_zero",
        ),
        (
            "whose numerator is not digits",
            [Some("1.5"), Some("1"), Some("gram")],
            "above_zero",
        ),
        (
            "whose numerator is empty",
            [Some(""), Some("1"), Some("gram")],
            "above_zero",
        ),
        (
            "whose denominator is zero",
            [Some("5"), Some("00"), Some("gram")],
            "denominator_above_zero",
        ),
        (
            "whose denominator is below zero",
            [Some("5"), Some("-2"), Some("gram")],
            "denominator_above_zero",
        ),
        (
            "whose denominator has forty-one digits",
            [Some("5"), Some(forty_one), Some("gram")],
            "denominator_above_zero",
        ),
        (
            "whose denominator is not digits",
            [Some("5"), Some("2e1"), Some("gram")],
            "denominator_above_zero",
        ),
        ("without its unit", [Some("5"), Some("1"), None], "whole"),
        (
            "without its denominator",
            [Some("5"), None, Some("gram")],
            "whole",
        ),
        (
            "without its numerator",
            [None, Some("1"), Some("gram")],
            "whole",
        ),
        ("with its unit alone", [None, None, Some("gram")], "whole"),
    ];
    for weight in ["piece", "litre"] {
        for (what, columns, constraint) in of_a_weight {
            let what = format!("a {weight} weight {what}");
            let mut row = a_row(&what);
            if weight == "piece" {
                row.piece = columns;
            } else {
                row.litre = columns;
            }
            let message = refused_with(insert(&harness, &row).await, &what);
            let expected = format!("CHECK constraint failed: article_{weight}_weight_{constraint}");
            assert_eq!(message, expected, "{what}");
        }
    }
    let ids = [
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-0000000001EE",
        ),
        (
            "an identifier without hyphens",
            "00000000000040008000000000000001ee",
        ),
        (
            "an identifier in braces",
            "{00000000-0000-4000-8000-0000000001ee}",
        ),
        (
            "an identifier as a URN",
            "urn:uuid:00000000-0000-4000-8000-0000000001ee",
        ),
        (
            "an identifier with its hyphens moved",
            "000000000-000-4000-8000-0000000001ee",
        ),
        ("an identifier that is no UUID", "not-a-uuid"),
    ];
    for (what, id) in ids {
        let row = Row { id, ..a_row(what) };
        let message = refused_with(insert(&harness, &row).await, what);
        assert_eq!(
            message, "CHECK constraint failed: article_id_a_uuid",
            "{what}"
        );
    }
    let lists = [
        (
            "an unknown type",
            Row {
                kind: "ustensile",
                ..a_row("Type exemple")
            },
            "article_type_known",
        ),
        (
            "an unknown unit",
            Row {
                unit: "pinch",
                ..a_row("Unité exemple")
            },
            "article_unit_known",
        ),
    ];
    for (what, row, constraint) in lists {
        let message = refused_with(insert(&harness, &row).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    let flour = Row {
        id: "00000000-0000-4000-8000-0000000001ef",
        ..a_row("Farine exemple")
    };
    insert(&harness, &flour)
        .await
        .expect("an article the domain takes");
    let same_name = refused_with(
        insert(&harness, &a_row("FARINE exemple")).await,
        "a name used",
    );
    assert_eq!(same_name, "UNIQUE constraint failed: article.folded_name");
    let listed = harness.unit.list_articles().await.expect("the list");
    assert_eq!(listed.len(), 1, "only the article the domain takes");
}

/// The answer of a read that must fail, as its message.
fn failed<T: std::fmt::Debug>(result: Result<T, sqlx::Error>, read: &str) -> String {
    match result {
        Ok(value) => panic!("{read} gave a value: {value:?}"),
        Err(e) => e.to_string(),
    }
}

/// AC2: a row written past the application that the domain refuses makes every read of it fail,
/// naming the article and never a value of the row: its name is no name. A row kept past the
/// checks of the table whose identifier is spelled otherwise than the application writes it fails
/// the list, which reads it, without repeating the identifier either.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    let name = "\u{7}Cloche exemple";
    insert(&harness, &a_row(name))
        .await
        .expect("a row the table takes");
    let id: ArticleId = uuid::Uuid::parse_str(AN_ID).expect("an identifier").into();
    let said =
        format!("the article {AN_ID} is kept in a row the domain refuses: the name of an article");
    let kept_from_deletion = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                stores.find_article_kept_from_deletion(id).await?;
                Ok(Outcome::Undo(()))
            },
        )
        .await
        .map_err(|e| match e {
            WriteFailure::Failed(e) => e,
            other => panic!("the unit: {other}"),
        });
    let reads = [
        (
            "the read by identifier",
            failed(harness.unit.find_article(id).await, "the read"),
        ),
        (
            "the list",
            failed(harness.unit.list_articles().await, "the list"),
        ),
        (
            "the read by identifiers",
            failed(harness.unit.find_articles_by_ids(&[id]).await, "the read"),
        ),
        (
            "the read kept from deletion",
            failed(kept_from_deletion, "the read"),
        ),
    ];
    for (read, message) in reads {
        assert!(
            message.contains(&said),
            "{read} fails with another message: {message}"
        );
        assert!(
            !message.contains("Cloche"),
            "{read} repeats the name: {message}"
        );
    }

    let harness = sqlite().await;
    let upper = "00000000-0000-4000-8000-0000000001EE";
    insert_past_the_checks(
        &harness,
        "INSERT INTO article (id, name, folded_name, type, unit) VALUES (?, ?, ?, ?, ?)",
        &[
            upper,
            "Farine exemple",
            "farine exemple",
            "ingredient",
            "gram",
        ],
    )
    .await;
    let message = failed(harness.unit.list_articles().await, "the list");
    assert!(
        message.contains(
            "a row of the table article is one the domain refuses: its identifier is not a UUID"
        ),
        "the list fails with another message: {message}"
    );
    assert!(
        !message.contains("1EE"),
        "the list repeats the identifier: {message}"
    );
}

/// Runs a statement written past the application, its binds as texts or nulls.
async fn written(
    harness: &Sqlite,
    statement: &str,
    binds: &[Option<&str>],
) -> Result<(), sqlx::Error> {
    let mut query = sqlx::query(sqlx::AssertSqlSafe(statement.to_owned()));
    for bind in binds {
        query = query.bind(*bind);
    }
    query.execute(harness.database.pool()).await.map(|_| ())
}

const INSERT_ALLERGEN: &str =
    "INSERT INTO article_allergen (id, allergen, presence) VALUES (?, ?, ?)";
const INSERT_KIND: &str = "INSERT INTO article_allergen_kind (id, allergen, kind) VALUES (?, ?, ?)";
const INSERT_VALUES: &str = "INSERT INTO article_values (id, energy_numerator, \
     energy_denominator, fat_numerator, fat_denominator, saturates_numerator, \
     saturates_denominator, carbohydrate_numerator, carbohydrate_denominator, sugars_numerator, \
     sugars_denominator, protein_numerator, protein_denominator, salt_numerator, \
     salt_denominator, source, day, offer_id) \
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

/// The columns of a row of values the domain takes, as an example: 565 kcal, 41 g of fat of which
/// 25 g saturates, 38 g of carbohydrate of which 34 g sugars, 8,1 g of protein and 0,02 g of
/// salt, from a reference table on 30 November 2026, without an offer.
fn values_row() -> [Option<&'static str>; 17] {
    [
        Some("565"),
        Some("1"),
        Some("41"),
        Some("1"),
        Some("25"),
        Some("1"),
        Some("38"),
        Some("1"),
        Some("34"),
        Some("1"),
        Some("81"),
        Some("10"),
        Some("1"),
        Some("50"),
        Some("reference_table"),
        Some("2026-11-30"),
        None,
    ]
}

const AN_OFFER: &str = "00000000-0000-4000-8000-0000000002b1";

/// CPT-26.16 AC3: what the domain refuses of the allergens and the values of an article, written
/// past the application, the tables refuse too, naming their constraint: the saturates above the
/// fat, an allergen both contained and a trace, a cereal of an article whose gluten is not
/// contained; then what SQLite's columns of text and its closed lists add. What the domain takes is
/// kept, and reads back.
#[tokio::test]
async fn ac3_the_tables_of_the_allergens_and_the_values_refuse_what_the_domain_refuses() {
    let harness = sqlite().await;
    insert(&harness, &a_row("Chocolat exemple"))
        .await
        .expect("an article the domain takes");
    let packaging = Row {
        id: "00000000-0000-4000-8000-0000000001ef",
        kind: "packaging",
        ..a_row("Boîte exemple")
    };
    insert(&harness, &packaging).await.expect("a packaging");
    let values = |changed: &[(usize, Option<&'static str>)]| {
        let mut row = values_row();
        for &(at, column) in changed {
            row[at] = column;
        }
        row
    };
    let of_values: [(&str, [Option<&str>; 17], &str); 12] = [
        (
            "the saturates above the fat",
            values(&[(4, Some("42"))]),
            "CHECK constraint failed: article_values_saturates_within_the_fat",
        ),
        (
            "the sugars above the carbohydrate",
            values(&[(8, Some("77")), (9, Some("2"))]),
            "CHECK constraint failed: article_values_sugars_within_the_carbohydrate",
        ),
        (
            "an energy below zero",
            values(&[(0, Some("-565"))]),
            "CHECK constraint failed: article_values_energy_not_below_zero",
        ),
        (
            "a salt below zero",
            values(&[(12, Some("-1"))]),
            "CHECK constraint failed: article_values_salt_not_below_zero",
        ),
        (
            "a protein whose numerator is not digits",
            values(&[(10, Some("8.1")), (11, Some("1"))]),
            "CHECK constraint failed: article_values_protein_not_below_zero",
        ),
        (
            "a fat whose denominator is zero",
            values(&[(3, Some("0"))]),
            "CHECK constraint failed: article_values_fat_denominator_above_zero",
        ),
        (
            "a value without its denominator",
            values(&[(1, None)]),
            "NOT NULL constraint failed: article_values.energy_denominator",
        ),
        (
            "a source none of the four",
            values(&[(14, Some("label"))]),
            "CHECK constraint failed: article_values_source_known",
        ),
        (
            "a day the calendar does not have",
            values(&[(15, Some("2026-02-30"))]),
            "CHECK constraint failed: article_values_day_a_calendar_day",
        ),
        (
            "an offer for a reference table",
            values(&[(16, Some(AN_OFFER))]),
            "CHECK constraint failed: article_values_offer_of_a_supplier_source",
        ),
        (
            "an offer that is no UUID",
            values(&[(14, Some("supplier_label")), (16, Some("not-a-uuid"))]),
            "CHECK constraint failed: article_values_offer_id_a_uuid",
        ),
        (
            "the values of no article",
            values(&[]),
            "FOREIGN KEY constraint failed",
        ),
    ];
    for (what, row, constraint) in of_values {
        let id = if what == "the values of no article" {
            "00000000-0000-4000-8000-0000000001f0"
        } else {
            AN_ID
        };
        let mut binds = vec![Some(id)];
        binds.extend(row);
        let message = refused_with(written(&harness, INSERT_VALUES, &binds).await, what);
        assert_eq!(message, constraint, "{what}");
    }

    let typed = "UPDATE article SET allergens_typed = 1 WHERE id = ?";
    let refused = refused_with(
        written(
            &harness,
            INSERT_ALLERGEN,
            &[Some(AN_ID), Some("milk"), Some("contained")],
        )
        .await,
        "an allergen of an article not typed",
    );
    assert_eq!(refused, "FOREIGN KEY constraint failed");
    written(&harness, typed, &[Some(AN_ID)])
        .await
        .expect("an article typed");
    let packaging_typed = refused_with(
        written(&harness, typed, &[Some(packaging.id)]).await,
        "a packaging typed",
    );
    assert_eq!(
        packaging_typed,
        "CHECK constraint failed: article_allergens_typed_of_a_food"
    );
    for (allergen, presence) in [
        ("milk", "contained"),
        ("soybeans", "contained"),
        ("nuts", "trace"),
    ] {
        written(
            &harness,
            INSERT_ALLERGEN,
            &[Some(AN_ID), Some(allergen), Some(presence)],
        )
        .await
        .unwrap_or_else(|e| panic!("{allergen} {presence}: {e}"));
    }
    let of_allergens = [
        (
            "an allergen both contained and a trace",
            INSERT_ALLERGEN,
            [Some("milk"), Some("trace")],
            "UNIQUE constraint failed: article_allergen.id, article_allergen.allergen",
        ),
        (
            "an allergen none of the fourteen",
            INSERT_ALLERGEN,
            [Some("cocoa"), Some("contained")],
            "CHECK constraint failed: article_allergen_known",
        ),
        (
            "an allergen neither contained nor a trace",
            INSERT_ALLERGEN,
            [Some("eggs"), Some("maybe")],
            "CHECK constraint failed: article_allergen_contained_or_a_trace",
        ),
        (
            "a cereal of an article whose gluten is not contained",
            INSERT_KIND,
            [Some("gluten"), Some("wheat")],
            "FOREIGN KEY constraint failed",
        ),
        (
            "a nut of an article whose fruits à coque are a trace",
            INSERT_KIND,
            [Some("nuts"), Some("hazelnuts")],
            "FOREIGN KEY constraint failed",
        ),
        (
            "a cereal given as a nut",
            INSERT_KIND,
            [Some("nuts"), Some("wheat")],
            "CHECK constraint failed: article_allergen_kind_known",
        ),
        (
            "a kind of milk",
            INSERT_KIND,
            [Some("milk"), Some("wheat")],
            "CHECK constraint failed: article_allergen_kind_known",
        ),
    ];
    for (what, statement, [first, second], constraint) in of_allergens {
        let message = refused_with(
            written(&harness, statement, &[Some(AN_ID), first, second]).await,
            what,
        );
        assert_eq!(message, constraint, "{what}");
    }
    let of_the_label = [
        (
            "a name on the label of a packaging",
            packaging.id,
            Some("boîte"),
            "CHECK constraint failed: article_label_name_of_a_food",
        ),
        (
            "an empty name on the label",
            AN_ID,
            Some(""),
            "CHECK constraint failed: article_label_name_a_line",
        ),
        (
            "a name on the label not trimmed",
            AN_ID,
            Some(" chocolat"),
            "CHECK constraint failed: article_label_name_a_line",
        ),
    ];
    for (what, id, label_name, constraint) in of_the_label {
        let message = refused_with(
            written(
                &harness,
                "UPDATE article SET label_name = ? WHERE id = ?",
                &[label_name, Some(id)],
            )
            .await,
            what,
        );
        assert_eq!(message, constraint, "{what}");
    }

    let mut binds = vec![Some(AN_ID)];
    binds.extend(values(&[(4, Some("41"))]));
    written(&harness, INSERT_VALUES, &binds)
        .await
        .expect("the saturates equal to the fat");
    written(
        &harness,
        "UPDATE article SET label_name = ? WHERE id = ?",
        &[Some("chocolat (*soja*, *lait*)"), Some(AN_ID)],
    )
    .await
    .expect("a name on the label");
    let id: ArticleId = uuid::Uuid::parse_str(AN_ID).expect("an identifier").into();
    let article = harness
        .unit
        .find_article(id)
        .await
        .expect("the read")
        .expect("the article");
    let typed = article.allergens().as_typed().expect("typed");
    assert_eq!(
        (typed.contained(), typed.traces()),
        (
            vec![
                comptoir_purchasing::Allergen::Soybeans,
                comptoir_purchasing::Allergen::Milk
            ],
            vec![comptoir_purchasing::Allergen::Nuts]
        )
    );
    let values = article.values().expect("its values");
    assert_eq!(
        (
            values.values().saturates(),
            values.values().protein(),
            values.offer()
        ),
        (
            &comptoir_kernel::Ratio::from(41),
            &comptoir_kernel::Ratio::of(81, 10),
            None
        )
    );
    assert_eq!(article.name_on_the_label().marked(), ["soja", "lait"]);
}
