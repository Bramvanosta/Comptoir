use chrono::{DateTime, Utc};
use comptoir_kernel::Clock;

/// The clock of the machine, in UTC.
#[derive(Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
