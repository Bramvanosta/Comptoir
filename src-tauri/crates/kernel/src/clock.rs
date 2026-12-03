use chrono::{DateTime, Utc};

/// What gives the time. A use case is given one, so that a test fixes the time.
pub trait Clock: Send + Sync {
    /// The time now.
    fn now(&self) -> DateTime<Utc>;
}
