//! The database the contract tests take from the helper: their own, migrated, gone after them.

use comptoir_sqlite::MIGRATIONS;
use comptoir_sqlite::test_database::TestDatabase;

#[tokio::test]
async fn ac5_two_tests_at_the_same_time_each_see_their_own_migrated_database_and_leave_nothing() {
    let (first, second) = tokio::join!(TestDatabase::new(), TestDatabase::new());
    let folders = [first.folder().to_path_buf(), second.folder().to_path_buf()];
    assert_ne!(folders[0], folders[1]);

    let known: Vec<i64> = MIGRATIONS.iter().map(|m| m.version).collect();
    for database in [&first, &second] {
        let applied: Vec<i64> =
            sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
                .fetch_all(database.pool())
                .await
                .expect("the migrations applied");
        assert_eq!(applied, known);
    }

    // An example table, written in the first database only.
    sqlx::query("CREATE TABLE example_note (text TEXT NOT NULL)")
        .execute(first.pool())
        .await
        .expect("the example table");
    let in_second: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'example_note'",
    )
    .fetch_one(second.pool())
    .await
    .expect("the tables of the second database");
    assert_eq!(in_second, 0);

    drop(first);
    drop(second);
    for folder in folders {
        assert!(!folder.exists(), "{} is left behind", folder.display());
    }
}
