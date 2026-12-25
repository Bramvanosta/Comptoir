//! The app crate: the operations and the shells around them, and the composition root
//! where the adapters meet the ports. The kernel, the contexts and the adapters are crates of
//! their own, re-exported here under their short names.

pub mod adapters;
pub mod appearance;
pub mod assistant;
pub mod assistant_names;
pub mod commands;
pub mod contract;
pub mod export;
pub mod forecast;
pub mod import;
pub mod invoice_reading;
pub mod journal;
pub mod journal_to_read;
pub mod labelling;
pub mod menu;
pub mod old_prices;
pub mod photo_reading;
pub mod printing;
pub mod profitability;
pub mod purchasing;
pub mod recipes;
pub mod sales;
pub mod shells;
pub mod station_preferences;
pub mod undo;
pub mod updates;
pub mod venue;

pub use comptoir_kernel as kernel;

/// The name of the application, `productName` of `tauri.conf.json`, the one place it is written:
/// `build.rs` reads it there. A text that names the application takes it from here.
pub const PRODUCT_NAME: &str = env!("COMPTOIR_PRODUCT_NAME");

/// The bundle identifier, `identifier` of `tauri.conf.json`, read there by `build.rs`: it names the
/// folder of the application's data, which the MCP server finds without Tauri.
pub const IDENTIFIER: &str = env!("COMPTOIR_IDENTIFIER");

#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "example-data")]
pub mod example_data;
#[cfg(feature = "journeys")]
pub mod journeys;
pub mod startup;

#[cfg(feature = "desktop")]
pub use desktop::run;
