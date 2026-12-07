//! Purchasing's offers on SQLite: the contract suite of the offers (`comptoir_purchasing::testing::
//! contract::offers`), each case on a database of its own, then what holds on SQLite alone: an
//! offer added while its article or its supplier is deleted from another connection, each order in
//! a test of its own, where PostgreSQL's cases waited for a lock; the rows the table refuses; a row
//! the domain refuses, whose read fails.

mod holding;
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_purchasing::testing::contract::{an_example_write, example_id};
use comptoir_purchasing::testing::{InMemoryArticleSales, a_supplier, an_article, an_offer, day};
use comptoir_purchasing::{
    AddOfferOutcome, AddOfferPorts, AddOfferRequest, ArticleId, ArticleRepository, ArticleUse,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, DeleteSupplierOutcome,
    DeleteSupplierPorts, DeleteSupplierRequest, OfferDetails, OfferId, OfferOfArticle,
    OfferOfSupplier, OfferReading, OfferRepository, SupplierRepository, SupplierUses, add_offer,
    delete_article, delete_supplier,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use holding::{journaled, recorded_objects};
use support::{OffersUseAnArticle, Sqlite, insert_past_the_checks, refused_with, sqlite};

mod contract {
    use super::support::Sqlite;

    comptoir_purchasing::offers_contract!(Sqlite, #[tokio::test] async);
}

const ARTICLE: &str = "00000000-0000-4000-8000-0000000005a1";
const SUPPLIER: &str = "00000000-0000-4000-8000-0000000005f1";
const OTHER_SUPPLIER: &str = "00000000-0000-4000-8000-0000000005f2";
const AN_OFFER: &str = "00000000-0000-4000-8000-0000000005b1";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

/// Keeps the example article "Farine exemple" and the example suppliers "Grossiste exemple" and
/// "Moulin exemple", through a unit.
async fn article_and_suppliers(harness: &Sqlite) {
    let article = an_article().with_id(uuid(ARTICLE).into()).build();
    let suppliers = [
        a_supplier().with_id(uuid(SUPPLIER).into()).build(),
        a_supplier()
            .with_id(uuid(OTHER_SUPPLIER).into())
            .named("Moulin exemple")
            .build(),
    ];
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.add_article(&article).await?;
                for supplier in &suppliers {
                    stores.add_supplier(supplier).await?;
                }
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the article and the suppliers: {e}"));
}

/// Adds an offer of 1 kg named "plaque" of the example article from the example supplier, under the
/// identifier of `AN_OFFER`.
async fn add_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<OfferOfArticle, Refusal<AddOfferOutcome>> {
    let ids = TheseIds::new([uuid(AN_OFFER)]);
    let ports = AddOfferPorts { writes, ids: &ids };
    let request = AddOfferRequest {
        article_id: uuid(ARTICLE).into(),
        supplier_id: uuid(SUPPLIER).into(),
        pack_size: Quantity::of(1, Unit::Kilogram),
        pack_name: Some("plaque".to_string()),
        details: OfferDetails::default(),
        actor: Actor::Person,
        variant_id: None,
    };
    add_offer(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the addition: {e}"))
}

async fn delete_the_article_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<(), Refusal<DeleteArticleOutcome>> {
    let ports = DeleteArticlePorts {
        writes,
        uses: &OffersUseAnArticle,
        sales: &InMemoryArticleSales::default(),
    };
    let request = DeleteArticleRequest {
        id: uuid(ARTICLE).into(),
        actor: Actor::Person,
    };
    delete_article(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the deletion: {e}"))
}

async fn delete_the_supplier_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<(), Refusal<DeleteSupplierOutcome>> {
    let ports = DeleteSupplierPorts { writes };
    let request = DeleteSupplierRequest {
        id: uuid(SUPPLIER).into(),
        actor: Actor::Person,
    };
    delete_supplier(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the deletion: {e}"))
}

/// The offers of the example article as they are kept.
async fn kept_offers(harness: &Sqlite) -> Vec<OfferId> {
    let read = harness
        .unit
        .offers_of_article(uuid(ARTICLE).into(), &day("2026-03-02"))
        .await
        .expect("the offers");
    read.iter().map(|o| o.offer.id()).collect()
}

/// AC4, CPT-06.3 AC5: the deletion of an article holds the lock first; the addition of an offer of
/// it, from another connection, begins then, waits, and is answered that no article has the
/// identifier: never a failure of the foreign key in front of a caller.
#[tokio::test]
async fn an_offer_added_while_its_article_is_deleted_after_the_deletion_is_answered_unknown_article()
 {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;

    let (deletion, addition) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| delete_the_article_through(holding).await,
        async || add_through(&*harness.unit).await,
    )
    .await;

    assert_eq!(deletion, Ok(()));
    assert_eq!(
        addition.map_err(|refusal| refusal.outcome),
        Err(AddOfferOutcome::UnknownArticle)
    );
    assert_eq!(kept_offers(&harness).await, []);
    assert_eq!(journaled(&harness, AN_OFFER).await, []);
}

/// AC4, CPT-06.3 AC5: the addition of an offer holds the lock first; the deletion of its article,
/// from another connection, begins then, waits, and is refused naming the offer.
#[tokio::test]
async fn an_article_deleted_while_an_offer_of_it_is_added_after_the_addition_is_refused_naming_the_offer()
 {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;

    let (addition, deletion) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| add_through(holding).await,
        async || delete_the_article_through(&*harness.unit).await,
    )
    .await;

    let offer: OfferId = uuid(AN_OFFER).into();
    assert!(addition.is_ok(), "the addition: {addition:?}");
    assert_eq!(
        deletion.map_err(|refusal| refusal.outcome),
        Err(DeleteArticleOutcome::ArticleInUse {
            uses: vec![ArticleUse::Offer {
                id: offer,
                name: "Grossiste exemple, plaque, 1 kg".to_string(),
            }],
        })
    );
    assert_eq!(kept_offers(&harness).await, [offer]);
    let recorded = recorded_objects(&harness).await;
    assert_eq!(recorded.last().map(String::as_str), Some(AN_OFFER));
}

/// CPT-06.3 AC5 on PostgreSQL, "deletes the supplier and answers the addition that no supplier has
/// the identifier": the deletion of a supplier holds the lock first; the addition of an offer from
/// it, from another connection, waits and is answered `unknown_supplier`, never a failure of the
/// foreign key.
#[tokio::test]
async fn an_offer_added_while_its_supplier_is_deleted_after_the_deletion_is_answered_unknown_supplier()
 {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;

    let (deletion, addition) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| delete_the_supplier_through(holding).await,
        async || add_through(&*harness.unit).await,
    )
    .await;

    assert_eq!(deletion, Ok(()));
    assert_eq!(
        addition,
        Err(Refusal {
            outcome: AddOfferOutcome::UnknownSupplier,
            message: format!("no supplier has the identifier {SUPPLIER}"),
        })
    );
    assert_eq!(kept_offers(&harness).await, []);
}

/// CPT-06.3 AC5 on PostgreSQL, "keeps the offer and refuses the deletion, which names the offer,
/// when the addition holds the supplier first", and the lock of the supplier kept from deletion:
/// the addition holds the lock first; the deletion of its supplier waits and is refused naming the
/// offer.
#[tokio::test]
async fn a_supplier_deleted_while_an_offer_from_it_is_added_after_the_addition_is_refused_naming_the_offer()
 {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;

    let (addition, deletion) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| add_through(holding).await,
        async || delete_the_supplier_through(&*harness.unit).await,
    )
    .await;

    let offer: OfferId = uuid(AN_OFFER).into();
    assert!(addition.is_ok(), "the addition: {addition:?}");
    let plaque = an_offer()
        .with_id(offer)
        .of_article(uuid(ARTICLE).into())
        .from_supplier(uuid(SUPPLIER).into())
        .in_a_pack_named("plaque")
        .build();
    assert_eq!(
        deletion.map_err(|refusal| refusal.outcome),
        Err(DeleteSupplierOutcome::SupplierInUse {
            offers: vec![OfferOfSupplier {
                offer_id: offer,
                article_id: uuid(ARTICLE).into(),
                article_name: "Farine exemple T55".to_string(),
                pack: plaque.pack().clone(),
            }],
        })
    );
    assert_eq!(kept_offers(&harness).await, [offer]);
}

/// A row of an offer as it is written past the application.
struct Row<'a> {
    id: &'a str,
    article: &'a str,
    supplier: &'a str,
    numerator: &'a str,
    denominator: &'a str,
    unit: &'a str,
    name: Option<&'a str>,
    is_preferred: i64,
}

/// A row the domain takes: 1 kg of the example article from the example supplier, without a name,
/// not preferred.
fn a_row(id: &str) -> Row<'_> {
    Row {
        id,
        article: ARTICLE,
        supplier: SUPPLIER,
        numerator: "1",
        denominator: "1",
        unit: "kilogram",
        name: None,
        is_preferred: 0,
    }
}

async fn insert(harness: &Sqlite, row: &Row<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO offer (id, article_id, supplier_id, pack_size_numerator, \
         pack_size_denominator, pack_size_unit, pack_name, is_preferred) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.article)
    .bind(row.supplier)
    .bind(row.numerator)
    .bind(row.denominator)
    .bind(row.unit)
    .bind(row.name)
    .bind(row.is_preferred)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

fn an_id(last: u128) -> String {
    example_id(0x5e0 | last).to_string()
}

/// AC2, CPT-06.3 AC3: a direct write of a second preferred offer of one article is refused by the
/// partial unique index, a second offer that is not preferred is taken, and so is the preferred
/// offer of another article.
#[tokio::test]
async fn the_table_refuses_a_second_preferred_offer_of_one_article_and_takes_one_that_is_not() {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;
    let butter = an_article()
        .with_id(example_id(0x5a2).into())
        .named("Beurre exemple")
        .build();
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.add_article(&butter).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the butter: {e}"));
    let [first, second, third, fourth] = [1, 2, 3, 4].map(an_id);

    insert(
        &harness,
        &Row {
            is_preferred: 1,
            ..a_row(&first)
        },
    )
    .await
    .expect("the first preferred offer");
    insert(&harness, &a_row(&second))
        .await
        .expect("an offer that is not preferred");
    let second_preferred = Row {
        supplier: OTHER_SUPPLIER,
        is_preferred: 1,
        ..a_row(&third)
    };
    let refused = refused_with(
        insert(&harness, &second_preferred).await,
        "a second preferred",
    );
    let butter_id = butter.id().to_string();
    let of_another_article = Row {
        article: &butter_id,
        is_preferred: 1,
        ..a_row(&fourth)
    };
    insert(&harness, &of_another_article)
        .await
        .expect("the preferred offer of another article");

    assert_eq!(refused, "UNIQUE constraint failed: offer.article_id");
}

/// What the domain refuses, written past the application: the table refuses it too, naming its
/// constraint. The rows of the TypeScript (a pack size of zero, below zero, a denominator of zero,
/// below zero, a unit that is not one, an empty name), then what SQLite's columns of text add: the
/// digits of a ratio and their forty at most, whether it is preferred, and each identifier in any
/// other spelling than the one the application writes.
#[tokio::test]
async fn the_table_refuses_what_the_domain_refuses() {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;
    let forty_one = "1".repeat(41);
    let id = an_id(1);
    let row = || a_row(&id);
    let upper = "00000000-0000-4000-8000-0000000005A1";
    let rows = [
        (
            "a pack size of zero",
            Row {
                numerator: "0",
                ..row()
            },
            "offer_pack_size_above_zero",
        ),
        (
            "a pack size below zero",
            Row {
                numerator: "-1",
                ..row()
            },
            "offer_pack_size_above_zero",
        ),
        (
            "a pack size of forty-one digits",
            Row {
                numerator: &forty_one,
                ..row()
            },
            "offer_pack_size_above_zero",
        ),
        (
            "a pack size that is not digits",
            Row {
                numerator: "1.5",
                ..row()
            },
            "offer_pack_size_above_zero",
        ),
        (
            "a denominator of zero",
            Row {
                denominator: "00",
                ..row()
            },
            "offer_pack_size_denominator_above_zero",
        ),
        (
            "a denominator below zero",
            Row {
                denominator: "-1",
                ..row()
            },
            "offer_pack_size_denominator_above_zero",
        ),
        (
            "a denominator of forty-one digits",
            Row {
                denominator: &forty_one,
                ..row()
            },
            "offer_pack_size_denominator_above_zero",
        ),
        (
            "a unit that is not one",
            Row {
                unit: "dozen",
                ..row()
            },
            "offer_pack_size_unit_known",
        ),
        (
            "an empty name of the pack",
            Row {
                name: Some(""),
                ..row()
            },
            "offer_pack_name_not_empty",
        ),
        (
            "a preference of 2",
            Row {
                is_preferred: 2,
                ..row()
            },
            "offer_is_preferred_a_boolean",
        ),
        (
            "an identifier in upper case",
            Row {
                id: "00000000-0000-4000-8000-0000000005E1",
                ..row()
            },
            "offer_id_a_uuid",
        ),
        (
            "an identifier that is no UUID",
            Row {
                id: "not-a-uuid",
                ..row()
            },
            "offer_id_a_uuid",
        ),
        (
            "an article in upper case",
            Row {
                article: upper,
                ..row()
            },
            "offer_article_id_a_uuid",
        ),
        (
            "a supplier without hyphens",
            Row {
                supplier: "000000000000400080000000000005f1",
                ..row()
            },
            "offer_supplier_id_a_uuid",
        ),
    ];
    for (what, row, constraint) in rows {
        let message = refused_with(insert(&harness, &row).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    insert(&harness, &row())
        .await
        .expect("an offer the domain takes");
}

/// The foreign keys refuse an offer of an article or from a supplier that is not kept, and the
/// deletion of an article and of a supplier that have an offer.
#[tokio::test]
async fn the_table_refuses_an_offer_of_what_is_not_kept_and_the_deletion_of_what_has_an_offer() {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;
    insert(&harness, &a_row(&an_id(1)))
        .await
        .expect("an offer the domain takes");
    let nobody = "00000000-0000-4000-8000-0000000005f9";
    let delete = async |statement: &'static str, id: &str| {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(harness.database.pool())
            .await
            .map(|_| ())
    };

    let refused = [
        (
            "an offer of an article not kept",
            insert(
                &harness,
                &Row {
                    article: nobody,
                    ..a_row(&an_id(2))
                },
            )
            .await,
        ),
        (
            "an offer from a supplier not kept",
            insert(
                &harness,
                &Row {
                    supplier: nobody,
                    ..a_row(&an_id(3))
                },
            )
            .await,
        ),
        (
            "the deletion of the article",
            delete("DELETE FROM article WHERE id = ?", ARTICLE).await,
        ),
        (
            "the deletion of the supplier",
            delete("DELETE FROM supplier WHERE id = ?", SUPPLIER).await,
        ),
    ];

    for (what, result) in refused {
        assert_eq!(
            refused_with(result, what),
            "FOREIGN KEY constraint failed",
            "{what}"
        );
    }
}

/// A row written past the application that the domain refuses, kept by the table, makes every read
/// of it fail, naming the offer and never a value of the row: the name of its pack holds a control
/// character. A row kept past the checks whose identifier is spelled otherwise than the application
/// writes it, and whose pack is in a unit that is none, fails the read of the offers of its article
/// on its identifier, without repeating it.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    article_and_suppliers(&harness).await;
    let id = an_id(1);
    let preferred = Row {
        name: Some("\u{7}plaque"),
        is_preferred: 1,
        ..a_row(&id)
    };
    insert(&harness, &preferred)
        .await
        .expect("a row the table takes");
    let offer: OfferId = uuid(&id).into();
    let today = day("2026-03-02");
    let in_a_unit = async |read: &str| {
        let unit = harness
            .unit
            .run(
                &Actor::Person,
                async |stores: &mut SqliteStores, _: &mut Entries| {
                    let failed = match read {
                        "for a change" => stores.find_offer_for_change(offer).await.map(|_| ()),
                        "of the article" => stores
                            .list_offers_of_article(uuid(ARTICLE).into())
                            .await
                            .map(|_| ()),
                        "as uses" => stores
                            .offer_uses_of_article(uuid(ARTICLE).into())
                            .await
                            .map(|_| ()),
                        _ => stores
                            .offers_of_supplier(uuid(SUPPLIER).into())
                            .await
                            .map(|_| ()),
                    };
                    Ok(Outcome::Undo(failed))
                },
            )
            .await;
        unit.unwrap_or_else(|e| panic!("the unit: {e}"))
    };
    let article: ArticleId = uuid(ARTICLE).into();
    let reads = [
        (
            "the read by identifier",
            harness.unit.find_offer(offer).await.map(|_| ()),
        ),
        (
            "the offers of the article",
            harness
                .unit
                .offers_of_article(article, &today)
                .await
                .map(|_| ()),
        ),
        (
            "the preferred offers",
            harness.unit.preferred_offers(&today).await.map(|_| ()),
        ),
        ("the read for a change", in_a_unit("for a change").await),
        ("the list of the article", in_a_unit("of the article").await),
        ("the uses of the article", in_a_unit("as uses").await),
        (
            "the offers of the supplier",
            in_a_unit("of the supplier").await,
        ),
    ];
    let said = format!("the offer {id} is kept in a row the domain refuses: the name of a pack");
    for (read, result) in reads {
        let Err(e) = result else {
            panic!("{read} gave a value");
        };
        let message = e.to_string();
        assert!(
            message.contains(&said),
            "{read} fails with another message: {message}"
        );
        assert!(
            !message.contains("plaque"),
            "{read} repeats the name: {message}"
        );
    }

    let harness = sqlite().await;
    article_and_suppliers(&harness).await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO offer (id, article_id, supplier_id, pack_size_numerator, \
         pack_size_denominator, pack_size_unit, is_preferred) VALUES (?, ?, ?, '1', '1', 'dozen', 0)",
        &["00000000-0000-4000-8000-0000000005E2", ARTICLE, SUPPLIER],
    )
    .await;
    let Err(e) = harness.unit.offers_of_article(article, &today).await else {
        panic!("the read gave a value");
    };
    let message = e.to_string();
    assert!(
        message.contains(
            "a row of the table offer is one the domain refuses: its identifier is not a UUID"
        ),
        "the read fails with another message: {message}"
    );
    assert!(
        !message.contains("5E2"),
        "the read repeats the identifier: {message}"
    );
}
