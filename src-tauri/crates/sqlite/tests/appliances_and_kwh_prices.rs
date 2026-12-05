//! The appliances and the price of the kWh of Profitability on SQLite (CPT-11.8 AC1): the contract
//! suites of the appliances (`comptoir_profitability::testing::contract::appliances`) and of the
//! price of the kWh (`comptoir_profitability::testing::contract::kwh_prices`), each case on a
//! database of its own, then what holds on SQLite alone: how an appliance and a dated price are
//! kept; the rows the tables refuse; a row the domain refuses, whose read fails. Examples of a
//! fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_profitability::{
    ApplianceReading, ApplianceRepository, ApplianceWithIdsPorts, CreateApplianceRequest,
    KwhPriceReading, SetKwhPriceRequest, WorkSettingWithIdsPorts, create_appliance, set_kwh_price,
};
use comptoir_sqlite::SqliteStores;
use support::{
    ProfitabilityOnSqlite as Sqlite, insert_past_the_checks, profitability_on_sqlite as sqlite,
    refused_with,
};

mod appliances_contract {
    use super::support::ProfitabilityOnSqlite;

    comptoir_profitability::appliances_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

mod kwh_prices_contract {
    use super::support::ProfitabilityOnSqlite;

    comptoir_profitability::kwh_prices_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

const AN_APPLIANCE: &str = "00000000-0000-4000-8000-000000000f71";
const ANOTHER_APPLIANCE: &str = "00000000-0000-4000-8000-000000000f72";
const A_PRICE: &str = "00000000-0000-4000-8000-000000000e71";
const ANOTHER_PRICE: &str = "00000000-0000-4000-8000-000000000e72";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// An appliance and a price of the kWh are kept each value in its column: the name as written and
/// folded, the power and the utilisation as the two whole numbers of an exact ratio, the date as
/// the text of a calendar day and the amount with every decimal a bill gives.
#[tokio::test]
async fn keeps_the_folded_name_the_power_the_utilisation_the_date_and_the_amount_each_in_its_column()
 {
    let harness = sqlite().await;
    let ids = TheseIds::new([uuid(AN_APPLIANCE)]);
    let ports = ApplianceWithIdsPorts {
        writes: &*harness.unit,
        ids: &ids,
    };
    let request = CreateApplianceRequest {
        name: "Plaque à induction".to_string(),
        power: Ratio::of(7, 2),
        utilisation: Some(Ratio::of(125, 2)),
        actor: Actor::Person,
    };
    create_appliance(ports, request)
        .await
        .expect("the unit")
        .expect("the appliance");
    let ids = TheseIds::new([uuid(A_PRICE)]);
    let ports = WorkSettingWithIdsPorts {
        writes: &*harness.unit,
        ids: &ids,
    };
    let request = SetKwhPriceRequest {
        date: day("2026-08-01"),
        amount: Amount::of_euros(Ratio::of(2516, 10000)),
        actor: Actor::Person,
    };
    set_kwh_price(ports, request)
        .await
        .expect("the unit")
        .expect("the price");

    let appliance: (String, String, String, String, String, String) = sqlx::query_as(
        "SELECT name, folded_name, power_numerator, power_denominator, utilisation_numerator, \
         utilisation_denominator FROM appliance WHERE id = ?",
    )
    .bind(AN_APPLIANCE)
    .fetch_one(harness.database.pool())
    .await
    .expect("the appliance");
    let price: (String, String, String, String) = sqlx::query_as(
        "SELECT date, typeof(date), amount_numerator, amount_denominator FROM kwh_price \
         WHERE id = ?",
    )
    .bind(A_PRICE)
    .fetch_one(harness.database.pool())
    .await
    .expect("the price");

    let kept = |text: &str| text.to_string();
    assert_eq!(
        appliance,
        (
            kept("Plaque à induction"),
            kept("plaque a induction"),
            kept("7"),
            kept("2"),
            kept("125"),
            kept("2")
        )
    );
    assert_eq!(
        price,
        (kept("2026-08-01"), kept("text"), kept("629"), kept("2500"))
    );
}

async fn insert_appliance(
    harness: &Sqlite,
    id: &str,
    names: [&str; 2],
    power: [&str; 2],
    utilisation: [&str; 2],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
         utilisation_numerator, utilisation_denominator) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(names[0])
    .bind(names[1])
    .bind(power[0])
    .bind(power[1])
    .bind(utilisation[0])
    .bind(utilisation[1])
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

async fn insert_price(
    harness: &Sqlite,
    id: &str,
    date: &str,
    amount: [&str; 2],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO kwh_price (id, date, amount_numerator, amount_denominator) \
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

/// An appliance written past the application: what it is, its identifier, its name and folded
/// name, its power, its utilisation, and the constraint that refuses it.
type RefusedAppliance<'a> = (
    &'a str,
    &'a str,
    [&'a str; 2],
    [&'a str; 2],
    [&'a str; 2],
    &'a str,
);

const FOUR: [&str; 2] = ["Four exemple", "four exemple"];

/// What the domain refuses, written past the application: the tables refuse it too, naming their
/// constraint; and a name taken whatever its accents and case, and a second price on a day.
#[tokio::test]
async fn the_tables_refuse_what_the_domain_refuses_a_name_taken_and_a_second_price_on_a_day() {
    let harness = sqlite().await;
    let appliances: [RefusedAppliance; 6] = [
        (
            "a power of zero",
            AN_APPLIANCE,
            FOUR,
            ["0", "1"],
            ["60", "1"],
            "appliance_power_above_zero",
        ),
        (
            "a power below zero",
            AN_APPLIANCE,
            FOUR,
            ["-6", "1"],
            ["60", "1"],
            "appliance_power_above_zero",
        ),
        (
            "a utilisation of zero",
            AN_APPLIANCE,
            FOUR,
            ["6", "1"],
            ["0", "1"],
            "appliance_utilisation_above_zero",
        ),
        (
            "a denominator of zero",
            AN_APPLIANCE,
            FOUR,
            ["6", "0"],
            ["60", "1"],
            "appliance_power_denominator_above_zero",
        ),
        (
            "an empty name",
            AN_APPLIANCE,
            ["", ""],
            ["6", "1"],
            ["60", "1"],
            "appliance_name_not_empty",
        ),
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-000000000F71",
            FOUR,
            ["6", "1"],
            ["60", "1"],
            "appliance_id_a_uuid",
        ),
    ];
    for (what, id, names, power, utilisation, constraint) in appliances {
        let inserted = insert_appliance(&harness, id, names, power, utilisation).await;
        assert_eq!(
            refused_with(inserted, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    let prices: [(&str, &str, [&str; 2], &str); 3] = [
        (
            "a price of zero",
            "2026-08-01",
            ["0", "1"],
            "kwh_price_amount_above_zero",
        ),
        (
            "a denominator of zero",
            "2026-08-01",
            ["1", "0"],
            "kwh_price_amount_denominator_above_zero",
        ),
        (
            "a day the calendar does not have",
            "2026-02-31",
            ["1", "4"],
            "kwh_price_date_a_calendar_day",
        ),
    ];
    for (what, date, amount, constraint) in prices {
        let inserted = insert_price(&harness, A_PRICE, date, amount).await;
        assert_eq!(
            refused_with(inserted, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }

    insert_appliance(&harness, AN_APPLIANCE, FOUR, ["6", "1"], ["60", "1"])
        .await
        .expect("the appliance");
    insert_price(&harness, A_PRICE, "2026-08-01", ["1", "4"])
        .await
        .expect("the price");
    let name_taken = insert_appliance(
        &harness,
        ANOTHER_APPLIANCE,
        ["FOUR exemple", "four exemple"],
        ["3", "1"],
        ["100", "1"],
    )
    .await;
    let second_price = insert_price(&harness, ANOTHER_PRICE, "2026-08-01", ["27", "100"]).await;
    assert_eq!(
        refused_with(name_taken, "a name taken"),
        "UNIQUE constraint failed: appliance.folded_name"
    );
    assert_eq!(
        refused_with(second_price, "a second price on the day"),
        "UNIQUE constraint failed: kwh_price.date"
    );
}

/// An appliance used above 100 %, which the table takes and the domain refuses, makes every read
/// of the appliances fail naming it, never its values; a price on a day the calendar does not
/// have, kept past the checks, makes the read of the history fail the same.
#[tokio::test]
async fn a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    insert_appliance(&harness, AN_APPLIANCE, FOUR, ["6", "1"], ["101", "1"])
        .await
        .expect("a row the table takes");
    let for_a_change = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let read = stores
                    .find_appliance_for_change(uuid(AN_APPLIANCE).into())
                    .await;
                Ok(Outcome::Undo(read.map(|_| ())))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let reads = [
        ("the list", harness.unit.list_appliances().await.map(|_| ())),
        ("the read for a change", for_a_change),
    ];
    for (read, result) in reads {
        let message = result.expect_err(read).to_string();
        assert!(
            message.contains(&format!(
                "the appliance {AN_APPLIANCE} is kept in a row the domain refuses"
            )),
            "{read}: {message}"
        );
        assert!(
            !message.contains("101") && !message.contains("Four exemple"),
            "{read} repeats its values: {message}"
        );
    }

    insert_past_the_checks(
        &harness,
        "INSERT INTO kwh_price (id, date, amount_numerator, amount_denominator) \
         VALUES (?, ?, '1', '4')",
        &[A_PRICE, "2026-02-31"],
    )
    .await;
    let message = harness
        .unit
        .kwh_price_history()
        .await
        .expect_err("a corrupted row")
        .to_string();
    assert!(
        message.contains(&format!(
            "the price of the kWh {A_PRICE} is kept in a row the domain refuses: its date is no \
             calendar day"
        )),
        "{message}"
    );
    assert!(!message.contains("02-31"), "{message}");
}
