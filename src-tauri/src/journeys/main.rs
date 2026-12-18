//! `comptoir-journeys`: the journeys' shell (`comptoir_lib::journeys`), for the journeys alone.
//!
//! comptoir-journeys --data <folder> --web <folder> [--day YYYY-MM-DD]
//!
//! Opens the SQLite of the data folder as the application does, creating it when missing and making
//! the venue in the time zone of the system when it has none, on its own clock (at noon of the day
//! given at the venue, as everything it writes), listens on the loopback alone
//! (127.0.0.1, on a free port), writes its address on its standard output, one
//! line, then serves the built interface of the web folder and the commands until its standard
//! input closes.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use comptoir_kernel::CalendarDay;
use comptoir_lib::adapters::system_time_zone;
use comptoir_lib::journeys::{self, Shell};
use comptoir_lib::startup::{self, OpenedData};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

const USAGE: &str = "usage: comptoir-journeys --data <folder> --web <folder> [--day YYYY-MM-DD]";

/// What the shell is started with.
struct Options {
    data: PathBuf,
    web: PathBuf,
    day: Option<CalendarDay>,
}

impl Options {
    fn read(mut arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let (mut data, mut web, mut day) = (None, None, None);
        while let Some(name) = arguments.next() {
            let value = arguments
                .next()
                .ok_or_else(|| format!("{name} has no value"))?;
            match name.as_str() {
                "--data" => data = Some(PathBuf::from(value)),
                "--web" => web = Some(PathBuf::from(value)),
                "--day" => {
                    day = Some(
                        CalendarDay::parse(&value)
                            .map_err(|refusal| format!("--day {value}: {}", refusal.message))?,
                    );
                }
                _ => return Err(format!("{name} is no option")),
            }
        }
        Ok(Self {
            data: data.ok_or("--data names no folder")?,
            web: web.ok_or("--web names no folder")?,
            day,
        })
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let options = match Options::read(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(why) => {
            eprintln!("comptoir-journeys: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(options).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("comptoir-journeys: {why}");
            ExitCode::FAILURE
        }
    }
}

async fn run(options: Options) -> Result<(), String> {
    let folder = &options.data;
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let OpenedData { database, station } =
        startup::opened_with_its_station(folder, &system_time_zone(), options.day)
            .await
            .map_err(|e| format!("{}: {e}", folder.display()))?;
    let shell = Arc::new(
        Shell::new(database, station, options.day)
            .await
            .map_err(|e| e.to_string())?,
    );
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(|e| format!("the loopback: {e}"))?;
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    println!("http://{address}");
    axum::serve(
        listener,
        journeys::router(Arc::clone(&shell), &options.web, address),
    )
    .with_graceful_shutdown(input_closed())
    .await
    .map_err(|e| e.to_string())?;
    if let Ok(shell) = Arc::try_unwrap(shell) {
        shell.database.close().await;
    }
    Ok(())
}

/// Resolves once the standard input is closed: the process that started the shell holds it, so
/// the shell never outlives it.
async fn input_closed() {
    let mut input = tokio::io::stdin();
    let mut read = [0_u8; 1024];
    while matches!(input.read(&mut read).await, Ok(count) if count > 0) {}
}
