//! The adapters of the kernel's ports that need the machine: its clock, the time at the venue, read
//! in the time zone the database keeps for it, the time zone of its system, which the venue is
//! made in, and its randomness, given to the core at the composition root.

mod clock;
mod ids;
// The time of the tools that never ship: the journeys' shell, the loader of the example data, and
// `comptoir-mcp` in a development build alone (`COMPTOIR_MCP_DAY`), whatever its features; never
// in a release build of the product.
#[cfg(any(debug_assertions, feature = "journeys", feature = "example-data"))]
mod shell_time;
mod venue_time;

pub use clock::SystemClock;
pub use ids::UuidV7Generator;
#[cfg(any(debug_assertions, feature = "journeys", feature = "example-data"))]
pub use shell_time::{DayWithoutNoon, ShellTime};
pub use venue_time::{VenueTime, system_time_zone};
