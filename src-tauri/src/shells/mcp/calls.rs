//! The tool calls under way, so that the MCP server stops between two calls: once it is told to
//! stop, no call starts, and it ends when the last one under way has answered, a write and its
//! entries never cut apart.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::Notify;

/// The calls of one server, counted while they run.
#[derive(Clone, Default)]
pub struct Calls(Arc<Counted>);

#[derive(Default)]
struct Counted {
    stopping: AtomicBool,
    under_way: AtomicUsize,
    none_under_way: Notify,
}

/// A call under way, counted until it is dropped.
pub struct Call(Arc<Counted>);

impl Drop for Call {
    fn drop(&mut self) {
        if self.0.under_way.fetch_sub(1, Ordering::SeqCst) == 1 {
            self.0.none_under_way.notify_waiters();
        }
    }
}

impl Calls {
    /// A call that starts, or none when the server is stopping. It is counted before the server's
    /// state is read, so that a stop never misses it.
    pub fn begin(&self) -> Option<Call> {
        self.0.under_way.fetch_add(1, Ordering::SeqCst);
        let call = Call(Arc::clone(&self.0));
        (!self.0.stopping.load(Ordering::SeqCst)).then_some(call)
    }

    /// Refuses every call from now on, then waits until none is under way, or `at_most` has
    /// passed.
    pub async fn stop(&self, at_most: Duration) {
        self.0.stopping.store(true, Ordering::SeqCst);
        let _ = tokio::time::timeout(at_most, async {
            loop {
                let none_under_way = self.0.none_under_way.notified();
                tokio::pin!(none_under_way);
                none_under_way.as_mut().enable();
                if self.0.under_way.load(Ordering::SeqCst) == 0 {
                    return;
                }
                none_under_way.await;
            }
        })
        .await;
    }
}
