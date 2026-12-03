//! For tests only (feature `test-support`): two units on two connections, the first holding the
//! lock of writing once its work ended until the second has signalled just before it begins.
//! Where PostgreSQL's cases waited for a lock, the order of two writes on SQLite, each order in a
//! test of its own, in this crate as in the app crate, which composes the contexts.

pub mod statements;

use std::sync::Mutex;
use std::time::Duration;

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use tokio::sync::oneshot;

use crate::{SqliteStores, SqliteWriteUnit};

/// How long the first of two units holds the lock of writing once the second has asked for it.
pub const HELD: Duration = Duration::from_millis(300);

/// The write unit of a first unit that, once its work ended, says so and holds the lock of writing
/// until a second unit, from another connection, has signalled just before it begins, and `HELD`
/// more: then it ends as its work said.
pub struct HoldingTheLock<'a> {
    unit: &'a SqliteWriteUnit,
    has_worked: Mutex<Option<oneshot::Sender<()>>>,
    second_begins: Mutex<Option<oneshot::Receiver<()>>>,
}

impl WriteUnit for HoldingTheLock<'_> {
    type Stores = SqliteStores;
    type Error = sqlx::Error;

    async fn run<R, W>(&self, actor: &Actor, work: W) -> Result<R, WriteFailure<sqlx::Error>>
    where
        W: AsyncFnOnce(&mut SqliteStores, &mut Entries) -> Result<Outcome<R>, sqlx::Error>,
    {
        let has_worked = self.has_worked.lock().expect("the signal").take();
        let second_begins = self.second_begins.lock().expect("the signal").take();
        self.unit
            .run(
                actor,
                async |stores: &mut SqliteStores, entries: &mut Entries| {
                    let outcome = work(stores, entries).await;
                    if let (Some(has_worked), Some(second_begins)) = (has_worked, second_begins) {
                        let _ = has_worked.send(());
                        let _ = second_begins.await;
                        tokio::time::sleep(HELD).await;
                    }
                    outcome
                },
            )
            .await
    }
}

/// Runs a first write through a unit of `unit` that holds the lock once its work ended, then a
/// second from another connection, begun once the first has worked, and gives how both ended: the
/// second waits for the lock, and reads what the first kept.
pub async fn one_after_the_other<A, B>(
    unit: &SqliteWriteUnit,
    first: impl AsyncFnOnce(&HoldingTheLock<'_>) -> A,
    second: impl AsyncFnOnce() -> B,
) -> (A, B) {
    let (has_worked, first_has_worked) = oneshot::channel();
    let (begins, second_begins) = oneshot::channel();
    let holding = HoldingTheLock {
        unit,
        has_worked: Mutex::new(Some(has_worked)),
        second_begins: Mutex::new(Some(second_begins)),
    };
    let after_the_first = async {
        first_has_worked.await.expect("the first unit has worked");
        let _ = begins.send(());
        second().await
    };
    tokio::join!(first(&holding), after_the_first)
}
