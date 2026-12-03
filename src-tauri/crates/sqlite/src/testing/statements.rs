//! The statements sqlx asks, counted. sqlx says each statement it asks as an event of `tracing`
//! (target `sqlx::query`), on the thread of the connection's worker, so they are counted by a
//! subscriber of the whole process: a test that counts is alone in its binary, so that no other
//! test's statements are counted. The `PRAGMA`s a connection of the pool runs as it opens are not
//! counted: the pool may open one at any time, in the background or for the read measured, and
//! they are no statement of the read. For tests only (feature `test-support`).

use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

/// The statements sqlx asked since the counting began.
static ASKED: AtomicUsize = AtomicUsize::new(0);

static COUNTING: Once = Once::new();

/// Counts the statements sqlx says it asked, but those that open a connection, and nothing else.
struct CountingStatements;

/// Whether an event of sqlx tells the `PRAGMA`s that open a connection, from its summary.
#[derive(Default)]
struct OpensAConnection(bool);

impl Visit for OpensAConnection {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "summary" {
            self.0 = value.starts_with("PRAGMA");
        }
    }

    // sqlx gives the summary as text; its other fields are not read.
    fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
}

impl Subscriber for CountingStatements {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target() == "sqlx::query"
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut opens = OpensAConnection::default();
        event.record(&mut opens);
        if !opens.0 {
            ASKED.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// What a read answered, and the statements it asked, counted from the first call of this binary.
pub async fn counted<R>(read: impl AsyncFnOnce() -> R) -> (R, usize) {
    COUNTING.call_once(|| {
        tracing::subscriber::set_global_default(CountingStatements)
            .expect("the only subscriber of this binary");
    });
    let before = ASKED.load(Ordering::SeqCst);
    let answer = read().await;
    (answer, ASKED.load(Ordering::SeqCst) - before)
}
