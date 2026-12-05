//! The watch of the changes: a write committed by another connection is seen once, and nothing
//! else is.

use comptoir_sqlite::Database;
use tempfile::TempDir;

#[tokio::test]
async fn a_write_of_another_connection_is_seen_once_and_nothing_before_it() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path()).await.expect("the opening");
    let mut watch = database.watch_the_changes().await.expect("the watch");

    assert!(!watch.has_changed().await.expect("the first look"));

    sqlx::query("CREATE TABLE example_written (id INTEGER)")
        .execute(database.pool())
        .await
        .expect("a write of another connection");

    assert!(watch.has_changed().await.expect("the look after the write"));
    assert!(!watch.has_changed().await.expect("the look after that"));
    watch.close().await.expect("the closing");
    database.close().await;
}

#[tokio::test]
async fn a_write_of_another_database_opened_on_the_same_file_is_seen() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path()).await.expect("the opening");
    let mut watch = database.watch_the_changes().await.expect("the watch");
    let other = Database::open(folder.path())
        .await
        .expect("a second opening, as a server's");

    sqlx::query("CREATE TABLE example_written (id INTEGER)")
        .execute(other.pool())
        .await
        .expect("a write of the other process");

    assert!(watch.has_changed().await.expect("the look after the write"));
    watch.close().await.expect("the closing");
    other.close().await;
    database.close().await;
}
