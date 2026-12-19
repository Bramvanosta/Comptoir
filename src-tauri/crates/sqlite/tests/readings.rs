//! The ledger of the readings by AI on SQLite (Recette rc.5 K): the contract of a ledger
//! (`comptoir_assistant::testing::contract`), each case on a database of its own, and the rows the
//! table refuses.

use comptoir_assistant::testing::contract;
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;

#[tokio::test]
async fn recette_rc5_k_the_ledger_on_sqlite_keeps_a_reading_whole() {
    let database = TestDatabase::new().await;
    contract::a_reading_kept_is_read_back_whole(SqliteReadingLedger::on(database.database())).await;
}

#[tokio::test]
async fn recette_rc5_k_the_ledger_on_sqlite_reads_the_readings_since_an_instant_in_their_order() {
    let database = TestDatabase::new().await;
    contract::the_readings_since_an_instant_are_those_at_it_and_after_in_their_order(
        SqliteReadingLedger::on(database.database()),
    )
    .await;
}

#[tokio::test]
async fn cpt_29_14_the_ledger_on_sqlite_finds_a_reading_by_its_identifier() {
    let database = TestDatabase::new().await;
    contract::a_reading_is_found_by_its_identifier(SqliteReadingLedger::on(database.database()))
        .await;
}

#[tokio::test]
async fn recette_rc5_k_the_table_refuses_a_reading_without_a_model_or_with_a_number_below_zero() {
    let database = TestDatabase::new().await;
    let id = "01930000-0000-7000-8000-000000000a01";
    for (model, tokens, cost) in [
        ("", 1, 1),
        ("modele-exemple", -1, 1),
        ("modele-exemple", 1, -1),
    ] {
        let inserted = sqlx::query(
            "INSERT INTO ai_reading (id, read_at, model, input_tokens, output_tokens, \
             cost_in_millionths_of_a_dollar) VALUES (?, '2026-12-05T13:12:00.000000000Z', ?, ?, \
             0, ?)",
        )
        .bind(id)
        .bind(model)
        .bind(tokens)
        .bind(cost)
        .execute(database.pool())
        .await;
        assert!(
            inserted.is_err(),
            "the row ({model:?}, {tokens}, {cost}) was kept"
        );
    }
}
