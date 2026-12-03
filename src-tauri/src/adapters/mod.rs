//! The adapters of the kernel's ports that need the machine: its clock, the time zone of its system
//! and its randomness, given to the core at the composition root.

mod clock;
mod ids;
#[cfg(any(feature = "journeys", feature = "example-data"))]
mod shell_time;
mod station_time;

pub use clock::SystemClock;
pub use ids::UuidV7Generator;
#[cfg(any(feature = "journeys", feature = "example-data"))]
pub use shell_time::{DayWithoutNoon, ShellTime};
pub use station_time::SystemStationTime;
