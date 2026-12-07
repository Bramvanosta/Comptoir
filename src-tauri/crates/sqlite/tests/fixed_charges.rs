//! The fixed charges of Profitability on SQLite (CPT-12.7 AC1 to AC3): the contract suite of the
//! charges (`comptoir_profitability::testing::contract::fixed_charges`), each case on a database of
//! its own, then what holds on SQLite alone: two units on two connections that add an amount on
//! one day, or that delete a charge and add an amount to it, each order in a test of its own; how
//! a charge and its amounts are kept; the rows the tables refuse; a row the domain refuses, whose
//! read fails. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the holding")]
mod holding;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{Actor, ChangeAction, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, ChargePeriod, CreateFixedChargeRequest, DeleteFixedChargeRequest,
    FIXED_CHARGE_AMOUNT_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND, FixedChargeField, FixedChargeId,
    FixedChargeOutcome, FixedChargePorts, FixedChargeReading, FixedChargeWithIdsPorts,
    TypedFixedChargeAmount, add_fixed_charge_amount, create_fixed_charge,
    date_already_has_an_amount_message, delete_fixed_charge,
};
use comptoir_sqlite::SqliteStores;
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use holding::journaled;
use support::{
    ProfitabilityOnSqlite as Sqlite, insert_past_the_checks, profitability_on_sqlite as sqlite,
    refused_with,
};

mod contract {
    use super::support::ProfitabilityOnSqlite;

    comptoir_profitability::fixed_charges_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

const CHARGE: &str = "00000000-0000-4000-8000-000000000c71";
const FIRST_AMOUNT: &str = "00000000-0000-4000-8000-000000000a71";
const SECOND_AMOUNT: &str = "00000000-0000-4000-8000-000000000a72";
const THIRD_AMOUNT: &str = "00000000-0000-4000-8000-000000000a73";
const AN_AMOUNT_ADDED: &str = "00000000-0000-4000-8000-000000000a74";
const ANOTHER_AMOUNT_ADDED: &str = "00000000-0000-4000-8000-000000000a75";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

fn charge_id() -> FixedChargeId {
    uuid(CHARGE).into()
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

fn typed(date: &str, cents: i64, period: ChargePeriod) -> TypedFixedChargeAmount {
    TypedFixedChargeAmount {
        date: day(date),
        amount: Amount::of_cents(cents),
        period,
    }
}

/// Creates the example charge, `Loyer exemple`, 680,00 € a month from 1 September 2026, then
/// gives it 700,00 € from 1 November and 576,00 € a year from 1 December: three amounts.
async fn a_charge_with_three_amounts(harness: &Sqlite) {
    let ids = TheseIds::new([uuid(CHARGE), uuid(FIRST_AMOUNT)]);
    let ports = FixedChargeWithIdsPorts {
        writes: &*harness.unit,
        ids: &ids,
    };
    let request = CreateFixedChargeRequest {
        name: "Loyer exemple".to_string(),
        first_amount: typed("2026-09-01", 68000, ChargePeriod::Month),
        actor: Actor::Person,
    };
    create_fixed_charge(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the creation: {e}"))
        .unwrap_or_else(|refusal| panic!("the creation: {}", refusal.message));
    for (id, amount) in [
        (
            SECOND_AMOUNT,
            typed("2026-11-01", 70000, ChargePeriod::Month),
        ),
        (THIRD_AMOUNT, typed("2026-12-01", 57600, ChargePeriod::Year)),
    ] {
        add_through(&*harness.unit, id, amount)
            .await
            .unwrap_or_else(|outcome| panic!("the amount {id}: {outcome:?}"));
    }
}

/// Adds an amount to the example charge under the identifier `id`, through its use case.
async fn add_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
    id: &str,
    amount: TypedFixedChargeAmount,
) -> Result<(), (FixedChargeOutcome, String)> {
    let ids = TheseIds::new([uuid(id)]);
    let ports = FixedChargeWithIdsPorts { writes, ids: &ids };
    let request = AddFixedChargeAmountRequest {
        charge_id: charge_id(),
        amount,
        actor: Actor::Person,
    };
    let added = add_fixed_charge_amount(ports, request).await;
    let added = added.unwrap_or_else(|e| panic!("the addition: {e}"));
    added
        .map(|_| ())
        .map_err(|refusal| (refusal.outcome, refusal.message))
}

async fn delete_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
) -> Result<(), FixedChargeOutcome> {
    let request = DeleteFixedChargeRequest {
        id: charge_id(),
        actor: Actor::Person,
    };
    let deleted = delete_fixed_charge(FixedChargePorts { writes }, request).await;
    let deleted = deleted.unwrap_or_else(|e| panic!("the deletion: {e}"));
    deleted.map_err(|refusal| refusal.outcome)
}

/// The amounts the charge has, by their identifiers, from the latest.
async fn amounts_of_the_charge(harness: &Sqlite) -> Vec<String> {
    let charges = harness.unit.list_fixed_charges().await;
    let charges = charges.unwrap_or_else(|e| panic!("the charges: {e}"));
    charges
        .iter()
        .filter(|charge| charge.id() == charge_id())
        .flat_map(|charge| {
            charge
                .amounts()
                .iter()
                .map(|amount| amount.id().to_string())
        })
        .collect()
}

async fn rows_in(harness: &Sqlite, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(harness.database.pool())
        .await
        .expect("the count")
}

/// AC2: two units on two connections add an amount on 1 November to the charge: the first is
/// written, the second waits for the lock, reads the charge the first kept, and is refused on the
/// date naming the day, as a value; no constraint fails in front of it, and the journal holds the
/// first alone.
#[tokio::test]
async fn ac2_two_amounts_added_on_one_day_from_two_connections_keep_the_first_and_refuse_the_second_naming_the_day()
 {
    let harness = sqlite().await;
    a_charge_with_three_amounts(&harness).await;
    let on_the_10th = || typed("2026-11-10", 71000, ChargePeriod::Month);

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            add_through(holding, AN_AMOUNT_ADDED, on_the_10th()).await
        },
        async || add_through(&*harness.unit, ANOTHER_AMOUNT_ADDED, on_the_10th()).await,
    )
    .await;

    let date = day("2026-11-10");
    assert_eq!(first, Ok(()));
    assert_eq!(
        second,
        Err((
            FixedChargeOutcome::DateAlreadyHasAnAmount { date },
            date_already_has_an_amount_message(&date)
        ))
    );
    assert_eq!(
        FixedChargeOutcome::DateAlreadyHasAnAmount { date }.field(),
        Some(FixedChargeField::Date)
    );
    assert!(second.expect_err("a refusal").1.contains("2026-11-10"));
    assert_eq!(
        amounts_of_the_charge(&harness).await,
        [THIRD_AMOUNT, AN_AMOUNT_ADDED, SECOND_AMOUNT, FIRST_AMOUNT]
    );
    assert_eq!(journaled(&harness, AN_AMOUNT_ADDED).await.len(), 1);
    assert_eq!(journaled(&harness, ANOTHER_AMOUNT_ADDED).await, []);
}

/// AC3: a charge with three amounts deleted goes with them in its unit, the journal holding the
/// deletion of each amount, from the latest, then of the charge, in recording numbers that follow
/// each other; no row is left in either table.
#[tokio::test]
async fn ac3_a_charge_deleted_goes_with_its_three_amounts_each_journaled_before_the_charge() {
    let harness = sqlite().await;
    a_charge_with_three_amounts(&harness).await;
    let before = harness.database.recorded().await.len();

    delete_through(&*harness.unit).await.expect("the deletion");

    assert_eq!(rows_in(&harness, "fixed_charge").await, 0);
    assert_eq!(rows_in(&harness, "fixed_charge_amount").await, 0);
    let recorded = harness.database.recorded().await;
    let deletion = &recorded[before..];
    assert_eq!(
        deletion
            .iter()
            .map(|r| (r.entry.object_kind(), r.entry.object_id(), r.entry.action()))
            .collect::<Vec<_>>(),
        [
            (
                FIXED_CHARGE_AMOUNT_OBJECT_KIND,
                THIRD_AMOUNT,
                ChangeAction::Deleted
            ),
            (
                FIXED_CHARGE_AMOUNT_OBJECT_KIND,
                SECOND_AMOUNT,
                ChangeAction::Deleted
            ),
            (
                FIXED_CHARGE_AMOUNT_OBJECT_KIND,
                FIRST_AMOUNT,
                ChangeAction::Deleted
            ),
            (FIXED_CHARGE_OBJECT_KIND, CHARGE, ChangeAction::Deleted),
        ]
    );
    let numbers: Vec<i64> = deletion.iter().map(|r| r.recording_number).collect();
    assert!(
        numbers.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "{numbers:?}"
    );
}

/// AC3: an amount added while its charge is deleted, before the deletion, goes with the charge,
/// its entry and its deletion's journaled; never an amount without its charge, never a failure of
/// the foreign key.
#[tokio::test]
async fn ac3_an_amount_added_before_its_charge_is_deleted_goes_with_the_charge_each_with_its_entry()
{
    let harness = sqlite().await;
    a_charge_with_three_amounts(&harness).await;

    let (addition, deletion) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| {
            add_through(
                holding,
                AN_AMOUNT_ADDED,
                typed("2027-01-01", 0, ChargePeriod::Month),
            )
            .await
        },
        async || delete_through(&*harness.unit).await,
    )
    .await;

    assert_eq!((addition, deletion), (Ok(()), Ok(())));
    assert_eq!(rows_in(&harness, "fixed_charge_amount").await, 0);
    assert_eq!(
        journaled(&harness, AN_AMOUNT_ADDED)
            .await
            .into_iter()
            .map(|(action, _)| action)
            .collect::<Vec<_>>(),
        [ChangeAction::Created, ChangeAction::Deleted]
    );
}

/// AC3: an amount added once its charge is deleted is answered that no charge has the identifier,
/// and nothing of it is written or journaled.
#[tokio::test]
async fn ac3_an_amount_added_after_its_charge_is_deleted_is_answered_unknown_charge() {
    let harness = sqlite().await;
    a_charge_with_three_amounts(&harness).await;

    let (deletion, addition) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| delete_through(holding).await,
        async || {
            add_through(
                &*harness.unit,
                AN_AMOUNT_ADDED,
                typed("2027-01-01", 0, ChargePeriod::Month),
            )
            .await
            .map_err(|(outcome, _)| outcome)
        },
    )
    .await;

    assert_eq!(
        (deletion, addition),
        (Ok(()), Err(FixedChargeOutcome::UnknownFixedCharge))
    );
    assert_eq!(rows_in(&harness, "fixed_charge_amount").await, 0);
    assert_eq!(journaled(&harness, AN_AMOUNT_ADDED).await, []);
}

/// A charge is kept with its name as written and folded as a search folds it, and an amount with
/// its date as the text of a calendar day, its amount as its two whole numbers and its period,
/// each in its column.
#[tokio::test]
async fn keeps_the_folded_name_the_date_the_amount_as_two_whole_numbers_and_the_period_each_in_its_column()
 {
    let harness = sqlite().await;
    let ids = TheseIds::new([uuid(CHARGE), uuid(FIRST_AMOUNT)]);
    let request = CreateFixedChargeRequest {
        name: "Électricité de l'Œuvre".to_string(),
        first_amount: typed("2026-09-01", 57650, ChargePeriod::Year),
        actor: Actor::Person,
    };
    let ports = FixedChargeWithIdsPorts {
        writes: &*harness.unit,
        ids: &ids,
    };
    create_fixed_charge(ports, request)
        .await
        .expect("the unit")
        .expect("the charge");

    let charge: (String, String) =
        sqlx::query_as("SELECT name, folded_name FROM fixed_charge WHERE id = ?")
            .bind(CHARGE)
            .fetch_one(harness.database.pool())
            .await
            .expect("the charge");
    let amount: (String, String, String, String, String, String) = sqlx::query_as(
        "SELECT charge_id, date, typeof(date), amount_numerator, amount_denominator, period \
         FROM fixed_charge_amount WHERE id = ?",
    )
    .bind(FIRST_AMOUNT)
    .fetch_one(harness.database.pool())
    .await
    .expect("the amount");

    let kept = |text: &str| text.to_string();
    assert_eq!(
        charge,
        (
            kept("Électricité de l'Œuvre"),
            kept("electricite de l'oeuvre")
        )
    );
    assert_eq!(
        amount,
        (
            kept(CHARGE),
            kept("2026-09-01"),
            kept("text"),
            kept("1153"),
            kept("2"),
            kept("year")
        )
    );
}

async fn insert_charge(
    harness: &Sqlite,
    id: &str,
    name: &str,
    folded: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO fixed_charge (id, name, folded_name) VALUES (?, ?, ?)")
        .bind(id)
        .bind(name)
        .bind(folded)
        .execute(harness.database.pool())
        .await
        .map(|_| ())
}

async fn insert_amount(
    harness: &Sqlite,
    id: &str,
    charge: &str,
    date: &str,
    amount: [&str; 2],
    period: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO fixed_charge_amount \
         (id, charge_id, date, amount_numerator, amount_denominator, period) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(charge)
    .bind(date)
    .bind(amount[0])
    .bind(amount[1])
    .bind(period)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// An amount written past the application: what it is, its charge, its date, its amount, its
/// period, and the constraint that refuses it.
type RefusedAmount<'a> = (&'a str, &'a str, &'a str, [&'a str; 2], &'a str, &'a str);

/// What the domain refuses, written past the application: the tables refuse it too, naming their
/// constraint. An amount of zero is taken.
#[tokio::test]
async fn the_tables_refuse_what_the_domain_refuses() {
    let harness = sqlite().await;
    let charges: [(&str, &str, &str, &str); 3] = [
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-000000000C71",
            "Loyer exemple",
            "fixed_charge_id_a_uuid",
        ),
        ("an empty name", CHARGE, "", "fixed_charge_name_not_empty"),
        (
            "an identifier without hyphens",
            "00000000000040008000000000000c71",
            "Loyer exemple",
            "fixed_charge_id_a_uuid",
        ),
    ];
    for (what, id, name, constraint) in charges {
        let message = refused_with(insert_charge(&harness, id, name, name).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    insert_charge(&harness, CHARGE, "Loyer exemple", "loyer exemple")
        .await
        .expect("the charge");
    let amounts: [RefusedAmount; 7] = [
        (
            "an amount below zero",
            CHARGE,
            "2026-09-01",
            ["-1", "1"],
            "month",
            "fixed_charge_amount_amount_not_below_zero",
        ),
        (
            "an amount that is not digits",
            CHARGE,
            "2026-09-01",
            ["680.5", "1"],
            "month",
            "fixed_charge_amount_amount_not_below_zero",
        ),
        (
            "a denominator of zero",
            CHARGE,
            "2026-09-01",
            ["680", "0"],
            "month",
            "fixed_charge_amount_amount_denominator_above_zero",
        ),
        (
            "a day the calendar does not have",
            CHARGE,
            "2026-02-30",
            ["680", "1"],
            "month",
            "fixed_charge_amount_date_a_calendar_day",
        ),
        (
            "a date with a time",
            CHARGE,
            "2026-09-01 00:00",
            ["680", "1"],
            "month",
            "fixed_charge_amount_date_a_calendar_day",
        ),
        (
            "a period of a week",
            CHARGE,
            "2026-09-01",
            ["680", "1"],
            "week",
            "fixed_charge_amount_period_known",
        ),
        (
            "a charge in upper case",
            "00000000-0000-4000-8000-000000000C71",
            "2026-09-01",
            ["680", "1"],
            "month",
            "fixed_charge_amount_charge_id_a_uuid",
        ),
    ];
    for (what, charge, date, amount, period, constraint) in amounts {
        let inserted = insert_amount(&harness, FIRST_AMOUNT, charge, date, amount, period).await;
        let message = refused_with(inserted, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    insert_amount(
        &harness,
        FIRST_AMOUNT,
        CHARGE,
        "2026-09-01",
        ["0", "1"],
        "month",
    )
    .await
    .expect("an amount of zero");
}

/// AC3: the unique constraints refuse a second charge whose folded name another has and a second
/// amount of a charge on one day, and take that day for another charge; the foreign key refuses an
/// amount of a charge that is not kept, and the deletion of a charge that has an amount: the
/// amounts do not go with their charge by themselves.
#[tokio::test]
async fn ac3_the_tables_refuse_a_name_taken_a_second_amount_on_a_day_an_amount_of_no_charge_and_the_deletion_of_a_charge_with_an_amount()
 {
    let harness = sqlite().await;
    let other = "00000000-0000-4000-8000-000000000c72";
    insert_charge(&harness, CHARGE, "Loyer exemple", "loyer exemple")
        .await
        .expect("the charge");
    insert_charge(&harness, other, "Assurance exemple", "assurance exemple")
        .await
        .expect("another charge");
    insert_amount(
        &harness,
        FIRST_AMOUNT,
        CHARGE,
        "2026-09-01",
        ["680", "1"],
        "month",
    )
    .await
    .expect("the first amount");
    insert_amount(
        &harness,
        SECOND_AMOUNT,
        other,
        "2026-09-01",
        ["576", "1"],
        "year",
    )
    .await
    .expect("the same day for another charge");

    let name_taken = insert_charge(
        &harness,
        "00000000-0000-4000-8000-000000000c73",
        "LOYER EXEMPLE",
        "loyer exemple",
    )
    .await;
    let same_day = insert_amount(
        &harness,
        THIRD_AMOUNT,
        CHARGE,
        "2026-09-01",
        ["700", "1"],
        "month",
    )
    .await;
    let of_no_charge = insert_amount(
        &harness,
        THIRD_AMOUNT,
        "00000000-0000-4000-8000-000000000c79",
        "2026-09-01",
        ["700", "1"],
        "month",
    )
    .await;
    let deletion = sqlx::query("DELETE FROM fixed_charge WHERE id = ?")
        .bind(CHARGE)
        .execute(harness.database.pool())
        .await
        .map(|_| ());

    assert_eq!(
        refused_with(name_taken, "a name taken"),
        "UNIQUE constraint failed: fixed_charge.folded_name"
    );
    assert_eq!(
        refused_with(same_day, "a second amount on the day"),
        "UNIQUE constraint failed: fixed_charge_amount.charge_id, fixed_charge_amount.date"
    );
    assert_eq!(
        refused_with(of_no_charge, "an amount of no charge"),
        "FOREIGN KEY constraint failed"
    );
    assert_eq!(
        refused_with(deletion, "the deletion of a charge with an amount"),
        "FOREIGN KEY constraint failed"
    );
}

/// A charge kept without an amount, which the domain refuses, makes the list and the read for a
/// change fail naming the charge, never its name; an amount kept past the checks on a day the
/// calendar does not have fails them naming the amount, never its date.
#[tokio::test]
async fn a_charge_without_an_amount_or_an_amount_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    insert_charge(&harness, CHARGE, "Loyer exemple", "loyer exemple")
        .await
        .expect("a charge without an amount");
    assert_reads_fail(
        &harness,
        &format!("the fixed charge {CHARGE} is kept in a row the domain refuses"),
        "Loyer",
    )
    .await;

    let harness = sqlite().await;
    insert_charge(&harness, CHARGE, "Loyer exemple", "loyer exemple")
        .await
        .expect("the charge");
    insert_past_the_checks(
        &harness,
        "INSERT INTO fixed_charge_amount \
         (id, charge_id, date, amount_numerator, amount_denominator, period) \
         VALUES (?, ?, ?, '680', '1', 'month')",
        &[FIRST_AMOUNT, CHARGE, "2026-02-30"],
    )
    .await;
    assert_reads_fail(
        &harness,
        &format!(
            "the amount of a fixed charge {FIRST_AMOUNT} is kept in a row the domain refuses: its \
             date is no calendar day"
        ),
        "02-30",
    )
    .await;
}

async fn assert_reads_fail(harness: &Sqlite, said: &str, never: &str) {
    let for_a_change = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut comptoir_journal::Entries| {
                let read =
                    comptoir_profitability::FixedChargeRepository::find_fixed_charge_for_change(
                        stores,
                        charge_id(),
                    )
                    .await;
                Ok(comptoir_journal::Outcome::Undo(read.map(|_| ())))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let reads = [
        (
            "the list",
            harness.unit.list_fixed_charges().await.map(|_| ()),
        ),
        ("the read for a change", for_a_change),
    ];
    for (read, result) in reads {
        let Err(e) = result else {
            panic!("{read} gave a value");
        };
        let message = e.to_string();
        assert!(message.contains(said), "{read}: {message}");
        assert!(
            !message.contains(never),
            "{read} repeats a value: {message}"
        );
    }
}
