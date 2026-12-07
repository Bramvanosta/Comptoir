//! `comptoir-mcp`: the local MCP server of the application (`comptoir_lib::shells::mcp`), which
//! the assistant's client starts on the station and speaks to over its standard input and output.
//!
//! It opens the database of the application's data folder only at the schema it was built for
//! and stops with a message on its standard error, which says what to do, when it cannot; it
//! stops the same way when the application migrates the database under it.

use comptoir_lib::shells::mcp::{self, ComptoirMcp, Ended, Stop, WATCH, Watch, opening};
use std::process::ExitCode;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let stop = match run().await {
        Ok(()) => return ExitCode::SUCCESS,
        Err(stop) => stop,
    };
    eprintln!("comptoir-mcp: {stop}");
    // The standard input may still be read by a blocking thread the runtime would wait for.
    std::process::exit(1);
}

async fn run() -> Result<(), Stop> {
    let folder = opening::data_folder()?;
    let (database, station) = opening::open_current(&folder).await?;
    let server = server_on(database, station).await;
    match mcp::serve(server, rmcp::transport::stdio(), watch()).await {
        Ok(Ended::Closed) => Ok(()),
        Ok(Ended::Migrated) => Err(Stop::Migrated),
        Err(e) => Err(Stop::Session {
            reason: e.to_string(),
        }),
    }
}

/// The server on the time of the system, or, in a development build alone, on noon of the day
/// `COMPTOIR_MCP_DAY` names at the venue (`2026-11-30`, an example), its clock running on from
/// there, as the journeys' shell takes `--day`: for the tests that drive the binary on the example
/// data, whose figures are those of its day.
async fn server_on(
    database: comptoir_sqlite::Database,
    station: comptoir_journal::StationId,
) -> ComptoirMcp {
    #[cfg(debug_assertions)]
    if let Ok(day) = std::env::var("COMPTOIR_MCP_DAY") {
        let day = comptoir_kernel::CalendarDay::parse(&day)
            .unwrap_or_else(|refusal| panic!("COMPTOIR_MCP_DAY {day}: {}", refusal.message));
        let time = comptoir_lib::adapters::ShellTime::starting(
            Some(day),
            comptoir_lib::adapters::SystemClock,
            &database,
        )
        .await
        .unwrap_or_else(|without_noon| panic!("COMPTOIR_MCP_DAY: {without_noon}"));
        return ComptoirMcp::on_the_clock(database, station, time.clock);
    }
    ComptoirMcp::new(database, station)
}

/// The watch of the database: the shipped one, or, in a development build alone, one that reads
/// the schema every `COMPTOIR_MCP_SCHEMA_CHECK_MILLISECONDS`, for the tests that drive the binary.
fn watch() -> Watch {
    #[cfg(debug_assertions)]
    if let Some(every) = std::env::var("COMPTOIR_MCP_SCHEMA_CHECK_MILLISECONDS")
        .ok()
        .and_then(|every| every.parse::<u64>().ok())
        .filter(|every| *every > 0)
    {
        return Watch {
            every: std::time::Duration::from_millis(every),
            ..WATCH
        };
    }
    WATCH
}
