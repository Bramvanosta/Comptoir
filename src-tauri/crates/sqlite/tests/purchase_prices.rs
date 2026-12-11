//! Purchasing's purchase prices on SQLite: the contract suite of the prices (`comptoir_purchasing::
//! testing::contract::purchase_prices`), each case on a database of its own, then what holds on
//! SQLite alone: a price added while its offer is deleted, and a correction and a removal of one
//! price, from two connections, each order in a test of its own, where PostgreSQL's cases waited
//! for a lock; how a price is kept; the rows the table refuses; a row the domain refuses, whose
//! read fails.

mod holding;
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, Outcome, WriteUnit, journaled_ratio,
};
use comptoir_kernel::{Amount, Ratio};
use comptoir_purchasing::testing::contract::{an_example_write, station_time};
use comptoir_purchasing::testing::{a_supplier, an_article, an_offer, day};
use comptoir_purchasing::{
    AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest, ArticleRepository,
    CorrectPurchasePriceOutcome, CorrectPurchasePricePorts, CorrectPurchasePriceRequest,
    DeleteOfferOutcome, DeleteOfferPorts, DeleteOfferRequest, OfferId, OfferRepository,
    PurchasePriceId, PurchasePriceReading, PurchasePriceRepository, RemovePurchasePriceOutcome,
    RemovePurchasePricePorts, RemovePurchasePriceRequest, SupplierRepository, add_purchase_price,
    correct_purchase_price, delete_offer, remove_purchase_price,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use holding::{journaled, recorded_objects};
use serde_json::json;
use support::{OffersUseAnArticle, Sqlite, insert_past_the_checks, refused_with, sqlite};

mod contract {
    use super::support::Sqlite;

    comptoir_purchasing::purchase_prices_contract!(Sqlite, #[tokio::test] async);
    comptoir_purchasing::every_purchase_price_contract!(Sqlite, #[tokio::test] async);
}

const ARTICLE: &str = "00000000-0000-4000-8000-0000000008a1";
const SUPPLIER: &str = "00000000-0000-4000-8000-0000000008f1";
const OFFER: &str = "00000000-0000-4000-8000-0000000008b1";
const OTHER_OFFER: &str = "00000000-0000-4000-8000-0000000008b2";
const A_PRICE: &str = "00000000-0000-4000-8000-0000000008d1";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

fn price_id() -> PurchasePriceId {
    uuid(A_PRICE).into()
}

/// Keeps the example article, the example supplier and two offers, the first the preferred one.
async fn offers(harness: &Sqlite) {
    let article = an_article().with_id(uuid(ARTICLE).into()).build();
    let supplier = a_supplier().with_id(uuid(SUPPLIER).into()).build();
    let of_the_article = |id| {
        an_offer()
            .with_id(uuid(id).into())
            .of_article(article.id())
            .from_supplier(supplier.id())
    };
    let offers = [
        of_the_article(OFFER).preferred().build(),
        of_the_article(OTHER_OFFER).build(),
    ];
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.add_article(&article).await?;
                stores.add_supplier(&supplier).await?;
                for offer in &offers {
                    stores.add_offer(offer).await?;
                }
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the offers: {e}"));
}

/// Adds a price of 89 € dated 12 November 2025 to the offer, under the identifier of `A_PRICE`.
async fn add_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
    offer: &str,
) -> Result<(), AddPurchasePriceOutcome> {
    let ids = TheseIds::new([uuid(A_PRICE)]);
    let ports = AddPurchasePricePorts {
        writes,
        ids: &ids,
        station_time: &station_time(),
    };
    let request = AddPurchasePriceRequest {
        offer_id: uuid(offer).into(),
        date: day("2025-11-12"),
        amount: Amount::of_cents(8900),
        actor: Actor::Person,
    };
    let added = add_purchase_price(ports, request).await;
    let added = added.unwrap_or_else(|e| panic!("the addition: {e}"));
    added.map(|_| ()).map_err(|refusal| refusal.outcome)
}

async fn delete_the_other_offer_through<
    U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
>(
    writes: &U,
) -> Result<(), DeleteOfferOutcome> {
    let ports = DeleteOfferPorts {
        writes,
        uses: &OffersUseAnArticle,
    };
    let request = DeleteOfferRequest {
        id: uuid(OTHER_OFFER).into(),
        actor: Actor::Person,
    };
    let deleted = delete_offer(ports, request).await;
    let deleted = deleted.unwrap_or_else(|e| panic!("the deletion: {e}"));
    deleted.map_err(|refusal| refusal.outcome)
}

async fn correct_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<(), CorrectPurchasePriceOutcome> {
    let ports = CorrectPurchasePricePorts { writes };
    let request = CorrectPurchasePriceRequest {
        id: price_id(),
        amount: Amount::of_cents(8450),
        actor: Actor::Person,
    };
    let corrected = correct_purchase_price(ports, request).await;
    let corrected = corrected.unwrap_or_else(|e| panic!("the correction: {e}"));
    corrected.map(|_| ()).map_err(|refusal| refusal.outcome)
}

async fn remove_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<(), RemovePurchasePriceOutcome> {
    let ports = RemovePurchasePricePorts { writes };
    let request = RemovePurchasePriceRequest {
        id: price_id(),
        actor: Actor::Person,
    };
    let removed = remove_purchase_price(ports, request).await;
    let removed = removed.unwrap_or_else(|e| panic!("the removal: {e}"));
    removed.map_err(|refusal| refusal.outcome)
}

async fn prices_of(harness: &Sqlite, offer: &str) -> usize {
    let offer: OfferId = uuid(offer).into();
    let prices = harness.unit.purchase_prices_of_offer(offer).await;
    prices.expect("the prices").len()
}

fn amount_of(cents: i64) -> serde_json::Value {
    journaled_ratio(Some(Amount::of_cents(cents).euros()))
}

fn created(offer: &str, cents: i64) -> (ChangeAction, Vec<FieldChange>) {
    (
        ChangeAction::Created,
        vec![
            FieldChange::created("offerId", json!(offer)),
            FieldChange::created("date", json!("2025-11-12")),
            FieldChange::created("amount", amount_of(cents)),
        ],
    )
}

fn deleted(offer: &str, cents: i64) -> (ChangeAction, Vec<FieldChange>) {
    (
        ChangeAction::Deleted,
        vec![
            FieldChange::deleted("offerId", json!(offer)),
            FieldChange::deleted("date", json!("2025-11-12")),
            FieldChange::deleted("amount", amount_of(cents)),
        ],
    )
}

/// CPT-06.4 on PostgreSQL, "keeps the price, then deletes it with its offer, each with its entry,
/// when the addition holds the article first": never a price without its offer, never a failure of
/// the foreign key.
#[tokio::test]
async fn a_price_added_before_its_offer_is_deleted_goes_with_the_offer_each_with_its_entry() {
    let harness = sqlite().await;
    offers(&harness).await;

    let (addition, deletion) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| add_through(holding, OTHER_OFFER).await,
        async || delete_the_other_offer_through(&*harness.unit).await,
    )
    .await;

    assert_eq!((addition, deletion), (Ok(()), Ok(())));
    assert_eq!(prices_of(&harness, OTHER_OFFER).await, 0);
    assert_eq!(
        journaled(&harness, A_PRICE).await,
        [created(OTHER_OFFER, 8900), deleted(OTHER_OFFER, 8900)]
    );
    let recorded = recorded_objects(&harness).await;
    assert_eq!(
        recorded.get(1..),
        Some(&[A_PRICE, A_PRICE, OTHER_OFFER].map(String::from)[..])
    );
}

/// CPT-06.4 on PostgreSQL, "deletes the offer and answers the addition that no offer has the
/// identifier, when the deletion holds the article first".
#[tokio::test]
async fn a_price_added_while_its_offer_is_deleted_after_the_deletion_is_answered_unknown_offer() {
    let harness = sqlite().await;
    offers(&harness).await;

    let (deletion, addition) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| delete_the_other_offer_through(holding).await,
        async || add_through(&*harness.unit, OTHER_OFFER).await,
    )
    .await;

    assert_eq!(
        (deletion, addition),
        (Ok(()), Err(AddPurchasePriceOutcome::UnknownOffer))
    );
    assert_eq!(prices_of(&harness, OTHER_OFFER).await, 0);
    assert_eq!(journaled(&harness, A_PRICE).await, []);
}

/// CPT-06.4 AC3 on PostgreSQL, "corrects the price, then removes it, when the correction holds the
/// article first": the entry of the removal holds the amount the correction gave.
#[tokio::test]
async fn a_price_corrected_then_removed_from_another_connection_journals_the_corrected_amount() {
    let harness = sqlite().await;
    offers(&harness).await;
    add_through(&*harness.unit, OFFER).await.expect("the price");

    let (correction, removal) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| correct_through(holding).await,
        async || remove_through(&*harness.unit).await,
    )
    .await;

    assert_eq!((correction, removal), (Ok(()), Ok(())));
    assert_eq!(prices_of(&harness, OFFER).await, 0);
    assert_eq!(
        journaled(&harness, A_PRICE).await.get(1..),
        Some(
            &[
                (
                    ChangeAction::Changed,
                    vec![FieldChange::changed(
                        "amount",
                        amount_of(8900),
                        amount_of(8450)
                    )]
                ),
                deleted(OFFER, 8450),
            ][..]
        )
    );
}

/// CPT-06.4 AC3 on PostgreSQL, "removes the price and answers the correction that no price has the
/// identifier, when the removal holds the article first": no correction is journaled.
#[tokio::test]
async fn a_price_removed_then_corrected_from_another_connection_answers_the_correction_unknown() {
    let harness = sqlite().await;
    offers(&harness).await;
    add_through(&*harness.unit, OFFER).await.expect("the price");

    let (removal, correction) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| remove_through(holding).await,
        async || correct_through(&*harness.unit).await,
    )
    .await;

    assert_eq!(
        (removal, correction),
        (
            Ok(()),
            Err(CorrectPurchasePriceOutcome::UnknownPurchasePrice)
        )
    );
    assert_eq!(prices_of(&harness, OFFER).await, 0);
    assert_eq!(
        journaled(&harness, A_PRICE).await.get(1..),
        Some(&[deleted(OFFER, 8900)][..])
    );
}

/// Keeps the date as the text of a calendar day and the amount as its two whole numbers, each in
/// its column, the amount a correction gave in place of the first.
#[tokio::test]
async fn keeps_the_date_as_a_calendar_day_and_the_amount_as_its_two_whole_numbers_each_in_its_column()
 {
    let harness = sqlite().await;
    offers(&harness).await;
    add_through(&*harness.unit, OFFER).await.expect("the price");
    let corrected = comptoir_purchasing::testing::a_purchase_price()
        .with_id(price_id())
        .of_offer(uuid(OFFER).into())
        .of(Amount::of_euros(Ratio::of(7, 3)))
        .build();
    harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.replace_purchase_price(&corrected).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the correction: {e}"));

    let row: (String, String, String, String, String) = sqlx::query_as(
        "SELECT offer_id, date, typeof(date), amount_numerator, amount_denominator \
         FROM purchase_price WHERE id = ?",
    )
    .bind(A_PRICE)
    .fetch_one(harness.database.pool())
    .await
    .expect("the row");

    let kept = |text: &str| text.to_string();
    assert_eq!(
        row,
        (
            kept(OFFER),
            kept("2025-11-12"),
            kept("text"),
            kept("7"),
            kept("3")
        )
    );
}

async fn insert(
    harness: &Sqlite,
    id: &str,
    offer: &str,
    date: &str,
    amount: [&str; 2],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO purchase_price (id, offer_id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(offer)
    .bind(date)
    .bind(amount[0])
    .bind(amount[1])
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A row written past the application: what it is, its identifier, its offer, its date, its
/// amount, and the constraint that refuses it.
type Refused<'a> = (&'a str, &'a str, &'a str, &'a str, [&'a str; 2], &'a str);

/// What the domain refuses, written past the application: the table refuses it too, naming its
/// constraint. The rows of the TypeScript (an amount below zero, a denominator of zero, below
/// zero, a date before 2000), then what SQLite's columns of text add: the digits of a ratio and
/// their forty at most, a day the calendar does not have, a date of another shape, each identifier
/// in any other spelling than the one the application writes. An amount of zero and the first day
/// of 2000 are taken.
#[tokio::test]
async fn the_table_refuses_what_the_domain_refuses() {
    let harness = sqlite().await;
    offers(&harness).await;
    let forty_one = "1".repeat(41);
    let rows: [Refused; 17] = [
        (
            "an amount below zero",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["-1", "1"],
            "purchase_price_amount_not_below_zero",
        ),
        (
            "an amount of forty-one digits",
            A_PRICE,
            OFFER,
            "2025-11-12",
            [&forty_one, "1"],
            "purchase_price_amount_not_below_zero",
        ),
        (
            "an amount that is not digits",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["8.5", "1"],
            "purchase_price_amount_not_below_zero",
        ),
        (
            "an empty amount",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["", "1"],
            "purchase_price_amount_not_below_zero",
        ),
        (
            "a denominator of zero",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["89", "00"],
            "purchase_price_amount_denominator_above_zero",
        ),
        (
            "a denominator below zero",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["89", "-1"],
            "purchase_price_amount_denominator_above_zero",
        ),
        (
            "a denominator of forty-one digits",
            A_PRICE,
            OFFER,
            "2025-11-12",
            ["89", &forty_one],
            "purchase_price_amount_denominator_above_zero",
        ),
        (
            "a date before 2000",
            A_PRICE,
            OFFER,
            "1999-12-31",
            ["89", "1"],
            "purchase_price_date_not_before_2000",
        ),
        (
            "a day the calendar does not have",
            A_PRICE,
            OFFER,
            "2026-02-30",
            ["89", "1"],
            "purchase_price_date_a_calendar_day",
        ),
        (
            "a day of a February that is not leap",
            A_PRICE,
            OFFER,
            "2025-02-29",
            ["89", "1"],
            "purchase_price_date_a_calendar_day",
        ),
        (
            "a date without its zeros",
            A_PRICE,
            OFFER,
            "2026-3-2",
            ["89", "1"],
            "purchase_price_date_a_calendar_day",
        ),
        (
            "a date with a time",
            A_PRICE,
            OFFER,
            "2026-03-02 00:00",
            ["89", "1"],
            "purchase_price_date_a_calendar_day",
        ),
        (
            "a date with slashes",
            A_PRICE,
            OFFER,
            "2026/03/02",
            ["89", "1"],
            "purchase_price_date_a_calendar_day",
        ),
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-0000000008D1",
            OFFER,
            "2025-11-12",
            ["89", "1"],
            "purchase_price_id_a_uuid",
        ),
        (
            "an identifier in braces",
            "{00000000-0000-4000-8000-0000000008d1}",
            OFFER,
            "2025-11-12",
            ["89", "1"],
            "purchase_price_id_a_uuid",
        ),
        (
            "an offer in upper case",
            A_PRICE,
            "00000000-0000-4000-8000-0000000008B1",
            "2025-11-12",
            ["89", "1"],
            "purchase_price_offer_id_a_uuid",
        ),
        (
            "an offer without hyphens",
            A_PRICE,
            "000000000000400080000000000008b1",
            "2025-11-12",
            ["89", "1"],
            "purchase_price_offer_id_a_uuid",
        ),
    ];
    for (what, id, offer, date, amount, constraint) in rows {
        let message = refused_with(insert(&harness, id, offer, date, amount).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    insert(&harness, A_PRICE, OFFER, "2000-01-01", ["0", "1"])
        .await
        .expect("an amount of zero on the first day of 2000");
    insert(
        &harness,
        "00000000-0000-4000-8000-0000000008d2",
        OFFER,
        "2024-02-29",
        ["89", "1"],
    )
    .await
    .expect("the last day of a leap February");
}

/// CPT-06.4 AC3: the unique constraint refuses a second price of one offer for one date, and takes
/// the same date for another offer; the foreign key refuses a price of an offer that is not kept,
/// and the deletion of an offer that has a price: the prices do not go with their offer by
/// themselves.
#[tokio::test]
async fn the_table_refuses_a_second_price_for_a_date_a_price_of_no_offer_and_the_deletion_of_an_offer_with_a_price()
 {
    let harness = sqlite().await;
    offers(&harness).await;
    let at =
        |last: u128| comptoir_purchasing::testing::contract::example_id(0x8d0 | last).to_string();
    let date = "2025-11-12";
    insert(&harness, &at(1), OFFER, date, ["89", "1"])
        .await
        .expect("the first price");
    insert(&harness, &at(2), OTHER_OFFER, date, ["89", "1"])
        .await
        .expect("the same date for another offer");

    let second = insert(&harness, &at(3), OFFER, date, ["90", "1"]).await;
    let of_no_offer = insert(
        &harness,
        &at(4),
        "00000000-0000-4000-8000-0000000008b9",
        date,
        ["89", "1"],
    )
    .await;
    let deletion = sqlx::query("DELETE FROM offer WHERE id = ?")
        .bind(OFFER)
        .execute(harness.database.pool())
        .await
        .map(|_| ());

    assert_eq!(
        refused_with(second, "a second price for the date"),
        "UNIQUE constraint failed: purchase_price.offer_id, purchase_price.date"
    );
    assert_eq!(
        refused_with(of_no_offer, "a price of no offer"),
        "FOREIGN KEY constraint failed"
    );
    assert_eq!(
        refused_with(deletion, "the deletion of an offer with a price"),
        "FOREIGN KEY constraint failed"
    );
}

/// A row kept past the checks of the table that the domain refuses, a day the calendar does not
/// have, makes every read of it fail, naming the price and never a value of the row; a row whose
/// identifier is spelled otherwise than the application writes it, and whose date the domain
/// refuses too, fails the list on its identifier, without repeating it.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    offers(&harness).await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO purchase_price (id, offer_id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, ?, '89', '1')",
        &[A_PRICE, OFFER, "2026-02-30"],
    )
    .await;
    let offer: OfferId = uuid(OFFER).into();
    let for_a_change = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let read = stores.find_purchase_price_for_change(price_id()).await;
                Ok(Outcome::Undo(read.map(|_| ())))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let today = day("2026-03-02");
    let reads = [
        (
            "the prices of the offer",
            harness
                .unit
                .purchase_prices_of_offer(offer)
                .await
                .map(|_| ()),
        ),
        ("the read for a change", for_a_change),
        (
            "the offers with their current price",
            comptoir_purchasing::OfferReading::offers_of_article(
                &*harness.unit,
                uuid(ARTICLE).into(),
                &today,
            )
            .await
            .map(|_| ()),
        ),
    ];
    let said = format!(
        "the purchase price {A_PRICE} is kept in a row the domain refuses: its date is no calendar day"
    );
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
            !message.contains("02-30"),
            "{read} repeats the date: {message}"
        );
    }

    let harness = sqlite().await;
    offers(&harness).await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO purchase_price (id, offer_id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, ?, '89', '1')",
        &["00000000-0000-4000-8000-0000000008D1", OFFER, "2026-02-30"],
    )
    .await;
    let Err(e) = harness.unit.purchase_prices_of_offer(offer).await else {
        panic!("the list gave a value");
    };
    let message = e.to_string();
    assert!(
        message.contains(
            "a row of the table purchase_price is one the domain refuses: its identifier is not a UUID"
        ),
        "the list fails with another message: {message}"
    );
    assert!(
        !message.contains("8D1"),
        "the list repeats the identifier: {message}"
    );
}
