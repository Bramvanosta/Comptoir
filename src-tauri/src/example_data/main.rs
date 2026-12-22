//! `load-example-data`: loads the example data into the SQLite of a data folder
//! (`comptoir_lib::example_data`), for development and the journeys alone.
//!
//! load-example-data [--without-forecast] [--without-vat] <folder>
//!
//! `--without-forecast` leaves the forecast of the set out; `--without-vat` makes its venue not
//! subject to VAT, as the figures of the forecast's reference cases read it (CPT-27.20).
//!
//! The folder is named by its absolute path, never the application's own folder of data, created
//! when missing. What its database holds is read before it is opened and migrated as the
//! application opens it. Writes one line saying what it did; a refusal or a failure goes to the
//! standard error, with the status 1, a wrong call with the status 2. Run it on a folder no
//! application, MCP server or other loader has open.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use comptoir_example_data::example_data;
use comptoir_lib::example_data::{LoadOptions, Loaded, load_example_data_into};
use comptoir_lib::shells::mcp::opening::own_data_folder;
use comptoir_lib::startup::{Build, data_folder};

const USAGE: &str = "usage: load-example-data [--without-forecast] [--without-vat] <absolute path \
                     of a data folder>";

/// The options given, each once, and the folder named by the one other argument, by its absolute
/// path.
fn call_of(arguments: impl Iterator<Item = OsString>) -> Result<(PathBuf, LoadOptions), String> {
    let mut options = LoadOptions::default();
    let mut folders = Vec::new();
    for argument in arguments {
        match argument.to_str() {
            Some("--without-forecast") if options.forecast => options.forecast = false,
            Some("--without-vat") if options.subject_to_vat => options.subject_to_vat = false,
            Some(option) if option.starts_with("--") => {
                return Err(format!("{option} is no option, or is given twice"));
            }
            _ => folders.push(argument),
        }
    }
    let (Some(folder), None) = (folders.pop(), folders.pop()) else {
        return Err("name one data folder".to_string());
    };
    Ok((folder_of(folder)?, options))
}

/// The folder named, by its absolute path.
fn folder_of(folder: OsString) -> Result<PathBuf, String> {
    let folder = PathBuf::from(folder);
    if !folder.is_absolute() {
        return Err(format!(
            "{} is no absolute path, which would depend on where the loader runs",
            folder.display()
        ));
    }
    Ok(folder)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let (folder, options) = match call_of(std::env::args_os().skip(1)) {
        Ok(call) => call,
        Err(why) => {
            eprintln!("load-example-data: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match load(&folder, options).await {
        Ok(Loaded::Written) => {
            println!("The example data is loaded into {}.", folder.display());
            ExitCode::SUCCESS
        }
        Ok(Loaded::AlreadyThere) => {
            println!(
                "{} holds the example data already: nothing was added.",
                folder.display()
            );
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("load-example-data: {}: {why}", folder.display());
            ExitCode::FAILURE
        }
    }
}

/// Loads the set into `folder`, unless it is the folder a release of the application opens, found
/// as the application finds it.
async fn load(folder: &Path, options: LoadOptions) -> Result<Loaded, String> {
    let own = own_data_folder(std::env::var_os("HOME"), std::env::var_os("XDG_DATA_HOME"))
        .map_err(|e| e.to_string())?;
    let own = data_folder(Build::Release, None, &own).map_err(|e| e.to_string())?;
    load_example_data_into(folder, &own, &example_data(), options)
        .await
        .map_err(|e| e.to_string())
}
