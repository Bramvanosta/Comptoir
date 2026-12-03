//! `load-example-data`: loads the example data into the SQLite of a data folder
//! (`comptoir_lib::example_data`), for development and the journeys alone.
//!
//! load-example-data <folder>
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
use comptoir_lib::example_data::{Loaded, load_example_data_into};
use comptoir_lib::shells::mcp::opening::own_data_folder;
use comptoir_lib::startup::{Build, data_folder};

const USAGE: &str = "usage: load-example-data <absolute path of a data folder>";

/// The folder named by the one argument, by its absolute path.
fn folder_of(mut arguments: impl Iterator<Item = OsString>) -> Result<PathBuf, String> {
    let (Some(folder), None) = (arguments.next(), arguments.next()) else {
        return Err("name one data folder".to_string());
    };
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
    let folder = match folder_of(std::env::args_os().skip(1)) {
        Ok(folder) => folder,
        Err(why) => {
            eprintln!("load-example-data: {why}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match load(&folder).await {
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
async fn load(folder: &Path) -> Result<Loaded, String> {
    let own = own_data_folder(std::env::var_os("HOME"), std::env::var_os("XDG_DATA_HOME"))
        .map_err(|e| e.to_string())?;
    let own = data_folder(Build::Release, None, &own).map_err(|e| e.to_string())?;
    load_example_data_into(folder, &own, &example_data())
        .await
        .map_err(|e| e.to_string())
}
