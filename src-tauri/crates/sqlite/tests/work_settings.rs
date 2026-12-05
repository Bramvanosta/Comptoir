//! The settings of the work of Profitability on SQLite, the target hourly rate and the production
//! hours (CPT-12.7 AC1 and AC2): the contract suite of the settings
//! (`comptoir_profitability::testing::contract::work_settings`), each case on a database of its
//! own, then what holds on SQLite alone: two units on two connections that set a value on one day;
//! how a dated value is kept; the rows the tables refuse; a row the domain refuses, whose read
//! fails. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the holding")]
mod holding;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_profitability::{
    SetProductionHoursRequest, SetTargetHourlyRateRequest, WorkSetting, WorkSettingField,
    WorkSettingOutcome, WorkSettingReading, WorkSettingRepository, WorkSettingWithIdsPorts,
    date_already_has_a_value_message, set_production_hours, set_target_hourly_rate,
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

    comptoir_profitability::work_settings_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

const A_RATE: &str = "00000000-0000-4000-8000-000000000d71";
const ANOTHER_RATE: &str = "00000000-0000-4000-8000-000000000d72";
const SOME_HOURS: &str = "00000000-0000-4000-8000-000000000b71";
const OTHER_HOURS: &str = "00000000-0000-4000-8000-000000000b72";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// Sets a rate of `cents` an hour from 1 November 2026 under the identifier `id`, through its use
/// case.
async fn set_rate_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
    id: &str,
    cents: i64,
) -> Result<(), (WorkSettingOutcome, String)> {
    let ids = TheseIds::new([uuid(id)]);
    let ports = WorkSettingWithIdsPorts { writes, ids: &ids };
    let request = SetTargetHourlyRateRequest {
        date: day("2026-11-01"),
        amount: Amount::of_cents(cents),
        actor: Actor::Person,
    };
    let set = set_target_hourly_rate(ports, request).await;
    let set = set.unwrap_or_else(|e| panic!("the rate: {e}"));
    set.map(|_| ())
        .map_err(|refusal| (refusal.outcome, refusal.message))
}

/// Sets `hours` a week over 46 weeks from 1 November 2026 under the identifier `id`, through
/// their use case.
async fn set_hours_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
    id: &str,
    hours: i32,
) -> Result<(), (WorkSettingOutcome, String)> {
    let ids = TheseIds::new([uuid(id)]);
    let ports = WorkSettingWithIdsPorts { writes, ids: &ids };
    let request = SetProductionHoursRequest {
        date: day("2026-11-01"),
        hours_per_week: Ratio::of(hours, 1),
        weeks_per_year: 46,
        actor: Actor::Person,
    };
    let set = set_production_hours(ports, request).await;
    let set = set.unwrap_or_else(|e| panic!("the hours: {e}"));
    set.map(|_| ())
        .map_err(|refusal| (refusal.outcome, refusal.message))
}

fn refused_on_the_day(setting: WorkSetting) -> Result<(), (WorkSettingOutcome, String)> {
    let date = day("2026-11-01");
    Err((
        WorkSettingOutcome::DateAlreadyHasAValue { date },
        date_already_has_a_value_message(setting, &date),
    ))
}

/// AC2: two units on two connections set the rate from 1 November: the first is written, the
/// second waits for the lock, reads the history the first kept, and is refused on the date naming
/// the day, as a value; no constraint fails in front of it, and the journal holds the first alone.
#[tokio::test]
async fn ac2_two_rates_set_on_one_day_from_two_connections_keep_the_first_and_refuse_the_second_naming_the_day()
 {
    let harness = sqlite().await;

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| set_rate_through(holding, A_RATE, 2000).await,
        async || set_rate_through(&*harness.unit, ANOTHER_RATE, 2200).await,
    )
    .await;

    assert_eq!(first, Ok(()));
    assert_eq!(second, refused_on_the_day(WorkSetting::TargetHourlyRate));
    let message = second.expect_err("a refusal").1;
    assert!(message.contains("2026-11-01"), "{message}");
    assert_eq!(
        WorkSettingOutcome::DateAlreadyHasAValue {
            date: day("2026-11-01")
        }
        .field(),
        Some(WorkSettingField::Date)
    );
    let history = harness.unit.target_hourly_rate_history().await;
    let history = history.unwrap_or_else(|e| panic!("the history: {e}"));
    let kept: Vec<_> = history
        .values()
        .iter()
        .map(|rate| (rate.id().to_string(), rate.value().amount().clone()))
        .collect();
    assert_eq!(kept, [(A_RATE.to_string(), Amount::of_cents(2000))]);
    assert_eq!(journaled(&harness, A_RATE).await.len(), 1);
    assert_eq!(journaled(&harness, ANOTHER_RATE).await, []);
}

/// AC2: the same for the production hours set from 1 November on two connections.
#[tokio::test]
async fn ac2_production_hours_set_on_one_day_from_two_connections_keep_the_first_and_refuse_the_second()
 {
    let harness = sqlite().await;

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| set_hours_through(holding, SOME_HOURS, 30).await,
        async || set_hours_through(&*harness.unit, OTHER_HOURS, 35).await,
    )
    .await;

    assert_eq!(
        (first, second),
        (Ok(()), refused_on_the_day(WorkSetting::ProductionHours))
    );
    let history = harness.unit.production_hours_history().await;
    let history = history.unwrap_or_else(|e| panic!("the history: {e}"));
    let kept: Vec<_> = history
        .values()
        .iter()
        .map(|hours| {
            (
                hours.id().to_string(),
                hours.value().hours_per_week().clone(),
            )
        })
        .collect();
    assert_eq!(kept, [(SOME_HOURS.to_string(), Ratio::of(30, 1))]);
    assert_eq!(journaled(&harness, OTHER_HOURS).await, []);
}

/// A rate is kept with its date as the text of a calendar day and its amount as its two whole
/// numbers; production hours with their hours per week as two whole numbers, exact, and their
/// weeks as a whole number.
#[tokio::test]
async fn keeps_the_date_the_rate_and_the_hours_as_whole_numbers_each_in_its_column() {
    let harness = sqlite().await;
    set_rate_through(&*harness.unit, A_RATE, 1850)
        .await
        .expect("the rate");
    let ids = TheseIds::new([uuid(SOME_HOURS)]);
    let ports = WorkSettingWithIdsPorts {
        writes: &*harness.unit,
        ids: &ids,
    };
    let request = SetProductionHoursRequest {
        date: day("2026-09-01"),
        hours_per_week: Ratio::of(75, 2),
        weeks_per_year: 47,
        actor: Actor::Person,
    };
    set_production_hours(ports, request)
        .await
        .expect("the unit")
        .expect("the hours");

    let rate: (String, String, String, String) = sqlx::query_as(
        "SELECT date, typeof(date), amount_numerator, amount_denominator \
         FROM target_hourly_rate WHERE id = ?",
    )
    .bind(A_RATE)
    .fetch_one(harness.database.pool())
    .await
    .expect("the rate");
    let hours: (String, String, String, i64, String) = sqlx::query_as(
        "SELECT date, hours_per_week_numerator, hours_per_week_denominator, weeks_per_year, \
         typeof(weeks_per_year) FROM production_hours WHERE id = ?",
    )
    .bind(SOME_HOURS)
    .fetch_one(harness.database.pool())
    .await
    .expect("the hours");

    let kept = |text: &str| text.to_string();
    assert_eq!(
        rate,
        (kept("2026-11-01"), kept("text"), kept("37"), kept("2"))
    );
    assert_eq!(
        hours,
        (
            kept("2026-09-01"),
            kept("75"),
            kept("2"),
            47,
            kept("integer")
        )
    );
}

async fn insert_rate(
    harness: &Sqlite,
    id: &str,
    date: &str,
    amount: [&str; 2],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO target_hourly_rate (id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(date)
    .bind(amount[0])
    .bind(amount[1])
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

async fn insert_hours(
    harness: &Sqlite,
    id: &str,
    date: &str,
    hours: [&str; 2],
    weeks: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO production_hours \
         (id, date, hours_per_week_numerator, hours_per_week_denominator, weeks_per_year) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(date)
    .bind(hours[0])
    .bind(hours[1])
    .bind(weeks)
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// Production hours written past the application: what they are, their identifier, their date,
/// their hours per week, their weeks, and the constraint that refuses them.
type RefusedHours<'a> = (&'a str, &'a str, &'a str, [&'a str; 2], i64, &'a str);

/// What the domain refuses, written past the application: the tables refuse it too, naming their
/// constraint; and a second value of a setting on one day.
#[tokio::test]
async fn the_tables_refuse_what_the_domain_refuses_and_a_second_value_on_a_day() {
    let harness = sqlite().await;
    let rates: [(&str, &str, &str, [&str; 2], &str); 5] = [
        (
            "a rate of zero",
            A_RATE,
            "2026-11-01",
            ["0", "1"],
            "target_hourly_rate_amount_above_zero",
        ),
        (
            "a rate below zero",
            A_RATE,
            "2026-11-01",
            ["-20", "1"],
            "target_hourly_rate_amount_above_zero",
        ),
        (
            "a denominator of zero",
            A_RATE,
            "2026-11-01",
            ["20", "0"],
            "target_hourly_rate_amount_denominator_above_zero",
        ),
        (
            "a day the calendar does not have",
            A_RATE,
            "2026-11-31",
            ["20", "1"],
            "target_hourly_rate_date_a_calendar_day",
        ),
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-000000000D71",
            "2026-11-01",
            ["20", "1"],
            "target_hourly_rate_id_a_uuid",
        ),
    ];
    for (what, id, date, amount, constraint) in rates {
        let message = refused_with(insert_rate(&harness, id, date, amount).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    let hours: [RefusedHours; 6] = [
        (
            "no hours",
            SOME_HOURS,
            "2026-11-01",
            ["0", "1"],
            46,
            "production_hours_hours_per_week_above_zero",
        ),
        (
            "hours below zero",
            SOME_HOURS,
            "2026-11-01",
            ["-30", "1"],
            46,
            "production_hours_hours_per_week_above_zero",
        ),
        (
            "a denominator of zero",
            SOME_HOURS,
            "2026-11-01",
            ["30", "0"],
            46,
            "production_hours_hours_per_week_denominator_above_zero",
        ),
        (
            "no week worked",
            SOME_HOURS,
            "2026-11-01",
            ["30", "1"],
            0,
            "production_hours_weeks_per_year_from_1_to_52",
        ),
        (
            "53 weeks",
            SOME_HOURS,
            "2026-11-01",
            ["30", "1"],
            53,
            "production_hours_weeks_per_year_from_1_to_52",
        ),
        (
            "a date without its zeros",
            SOME_HOURS,
            "2026-11-1",
            ["30", "1"],
            46,
            "production_hours_date_a_calendar_day",
        ),
    ];
    for (what, id, date, hours, weeks, constraint) in hours {
        let message = refused_with(insert_hours(&harness, id, date, hours, weeks).await, what);
        assert_eq!(
            message,
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }

    insert_rate(&harness, A_RATE, "2026-11-01", ["20", "1"])
        .await
        .expect("the rate");
    insert_hours(&harness, SOME_HOURS, "2026-11-01", ["168", "1"], 52)
        .await
        .expect("a whole week over 52 weeks");
    let second_rate = insert_rate(&harness, ANOTHER_RATE, "2026-11-01", ["22", "1"]).await;
    let second_hours = insert_hours(&harness, OTHER_HOURS, "2026-11-01", ["35", "1"], 46).await;
    assert_eq!(
        refused_with(second_rate, "a second rate on the day"),
        "UNIQUE constraint failed: target_hourly_rate.date"
    );
    assert_eq!(
        refused_with(second_hours, "second hours on the day"),
        "UNIQUE constraint failed: production_hours.date"
    );
}

/// Production hours above the hours of a week, which the table takes and the domain refuses, make
/// every read of their history fail naming them, never their hours; a rate on a day the calendar
/// does not have, kept past the checks, the same.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_the_read_of_its_history_fail() {
    let harness = sqlite().await;
    insert_hours(&harness, SOME_HOURS, "2026-11-01", ["169", "1"], 46)
        .await
        .expect("a row the table takes");
    let for_a_change = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let read = stores.find_production_hours_history_for_change().await;
                Ok(Outcome::Undo(read.map(|_| ())))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let reads = [
        (
            "the history",
            harness.unit.production_hours_history().await.map(|_| ()),
        ),
        ("the read for a change", for_a_change),
    ];
    for (read, result) in reads {
        let message = result.expect_err(read).to_string();
        assert!(
            message.contains(&format!(
                "the production hours {SOME_HOURS} is kept in a row the domain refuses"
            )),
            "{read}: {message}"
        );
        assert!(
            !message.contains("169"),
            "{read} repeats the hours: {message}"
        );
    }

    insert_past_the_checks(
        &harness,
        "INSERT INTO target_hourly_rate (id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, '20', '1')",
        &[A_RATE, "2026-11-31"],
    )
    .await;
    let message = harness
        .unit
        .target_hourly_rate_history()
        .await
        .expect_err("a corrupted row")
        .to_string();
    assert!(
        message.contains(&format!(
            "the target hourly rate {A_RATE} is kept in a row the domain refuses: its date is no \
             calendar day"
        )),
        "{message}"
    );
    assert!(!message.contains("11-31"), "{message}");
}
