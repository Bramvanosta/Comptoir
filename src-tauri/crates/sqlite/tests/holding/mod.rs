//! The entries the tests of two units on two connections read (`comptoir_sqlite::testing`).

use comptoir_journal::{ChangeAction, FieldChange};

use crate::support::Sqlite;

/// The entries kept of the object, each its action and its fields, in the order of their
/// recording.
pub async fn journaled(harness: &Sqlite, object_id: &str) -> Vec<(ChangeAction, Vec<FieldChange>)> {
    let recorded = harness.database.recorded().await;
    let of_the_object = recorded
        .into_iter()
        .filter(|r| r.entry.object_id() == object_id);
    of_the_object
        .map(|r| (r.entry.action(), r.entry.fields().to_vec()))
        .collect()
}

/// The objects whose entries were kept, in the order of their recording.
pub async fn recorded_objects(harness: &Sqlite) -> Vec<String> {
    let recorded = harness.database.recorded().await;
    recorded
        .into_iter()
        .map(|r| r.entry.object_id().to_string())
        .collect()
}
