//! The adapters of the kernel's ports that need the machine: its clock, the time at the venue, read
//! in the time zone the database keeps for it, the time zone of its system, which the venue is
//! made in, and its randomness, given to the core at the composition root.

mod clock;
mod ids;
#[cfg(any(feature = "journeys", feature = "example-data"))]
mod shell_time;
mod venue_time;

pub use clock::SystemClock;
pub use ids::UuidV7Generator;
#[cfg(any(feature = "journeys", feature = "example-data"))]
pub use shell_time::{DayWithoutNoon, ShellTime};
pub use venue_time::{VenueTime, system_time_zone};
