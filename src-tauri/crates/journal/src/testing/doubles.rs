use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::{DateTime, TimeDelta, Utc};
use comptoir_kernel::{Clock, IdGenerator};
use uuid::Uuid;

/// A clock a test sets: it gives the time it was last set to.
pub struct FixedClock(Mutex<DateTime<Utc>>);

impl FixedClock {
    pub fn at(time: DateTime<Utc>) -> Self {
        Self(Mutex::new(time))
    }

    pub fn set(&self, time: DateTime<Utc>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = time;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A clock a second ahead at each reading, from the time it starts at.
pub struct AdvancingClock(Mutex<DateTime<Utc>>);

impl AdvancingClock {
    pub fn from(time: DateTime<Utc>) -> Self {
        Self(Mutex::new(time))
    }
}

impl Clock for AdvancingClock {
    fn now(&self) -> DateTime<Utc> {
        let mut time = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let now = *time;
        *time = now + TimeDelta::seconds(1);
        now
    }
}

/// Identifiers a test reads: 1, 2, 3 and so on, as UUIDs.
#[derive(Default)]
pub struct IdsInOrder(AtomicU64);

impl IdGenerator for IdsInOrder {
    fn new_id(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::Relaxed) + 1))
    }
}

/// The identifiers a test gives, in their order: it panics when asked for one more.
pub struct TheseIds(Mutex<VecDeque<Uuid>>);

impl TheseIds {
    pub fn new(ids: impl IntoIterator<Item = Uuid>) -> Self {
        Self(Mutex::new(ids.into_iter().collect()))
    }
}

impl IdGenerator for TheseIds {
    fn new_id(&self) -> Uuid {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front()
            .unwrap_or_else(|| panic!("the test gave no identifier more"))
    }
}

/// A broken generator that gives the same identifier every time.
pub struct SameIdEveryTime(pub Uuid);

impl IdGenerator for SameIdEveryTime {
    fn new_id(&self) -> Uuid {
        self.0
    }
}
