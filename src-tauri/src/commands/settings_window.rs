//! What the window Réglages reads from the shell and asks of it beyond the core: the folder of the
//! data, written and shown in the Finder, the Desktop Extension of the local MCP server opened in
//! Claude, the entry another assistant is given to start that server, put on the pasteboard, and
//! the window itself, opened from the main one.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::contract::ErrorDto;

/// The name of the local MCP server's binary, beside the application's own in its bundle.
pub const MCP_SERVER_BINARY: &str = "comptoir-mcp";

/// The Desktop Extension of the local MCP server, in the Resources of the bundle
/// (scripts/pack-mcpb.mjs, src-tauri/tauri.bundle.conf.json).
pub const CLAUDE_EXTENSION: &str = "comptoir.mcpb";

/// The bundle identifier of Claude for Mac, which claims the `.mcpb` files.
const CLAUDE_DESKTOP: &str = "com.anthropic.claudefordesktop";

/// The name the entry gives the server among those of the assistant's configuration.
const SERVER_NAME: &str = "comptoir";

/// The folder of the data written for a person, the home folder written `~`
/// (`~/Library/Application Support/com.exemple.comptoir`).
pub fn read_data_folder_inner(folder: &Path, home: Option<&Path>) -> Result<String, ErrorDto> {
    let under_home = home.and_then(|home| folder.strip_prefix(home).ok());
    Ok(match under_home {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.to_string_lossy()),
        None => folder.to_string_lossy().into_owned(),
    })
}

/// The entry to paste into an assistant's configuration, under `mcpServers`: the server named
/// `comptoir`, started by the binary at `server`, written as JSON.
pub fn read_assistant_entry_inner(server: &Path) -> Result<String, ErrorDto> {
    let command =
        serde_json::to_string(&server.to_string_lossy()).map_err(ErrorDto::system_refused)?;
    Ok(format!(
        "{name}: {{\n  \"command\": {command}\n}}",
        name = serde_json::Value::from(SERVER_NAME)
    ))
}

/// The local MCP server beside the binary that runs: in the bundle of the application, beside its
/// main binary.
pub fn mcp_server_beside_this_binary() -> Result<std::path::PathBuf, ErrorDto> {
    Ok(std::env::current_exe()
        .map_err(ErrorDto::system_refused)?
        .with_file_name(MCP_SERVER_BINARY))
}

/// Hands the Desktop Extension at `extension` to `open`, which gives it to Claude: Claude then
/// shows its own screen to install it. A bundle without the extension (a build that did not pack
/// it) is refused before anything opens.
pub fn install_in_claude_inner(
    extension: &Path,
    open: impl FnOnce(&Path) -> Result<(), ErrorDto>,
) -> Result<(), ErrorDto> {
    if !extension.is_file() {
        return Err(ErrorDto::system_refused(format!(
            "no Desktop Extension at {}",
            extension.display()
        )));
    }
    open(extension)
}

/// Opens a file in Claude for Mac, as a double-click on it does: `open -b`, without a plugin. It
/// fails when Claude is not installed.
pub fn open_in_claude(file: &Path) -> Result<(), ErrorDto> {
    let status = Command::new("/usr/bin/open")
        .arg("-b")
        .arg(CLAUDE_DESKTOP)
        .arg(file)
        .status()
        .map_err(ErrorDto::system_refused)?;
    if status.success() {
        Ok(())
    } else {
        Err(ErrorDto::system_refused(format!(
            "open -b {CLAUDE_DESKTOP} ended with {status}"
        )))
    }
}

/// Shows a folder in the Finder, selected in its parent, as "Afficher dans le Finder" does
/// everywhere on macOS: `open -R`, without a plugin.
pub fn show_in_the_finder(folder: &Path) -> Result<(), ErrorDto> {
    let status = Command::new("/usr/bin/open")
        .arg("-R")
        .arg(folder)
        .status()
        .map_err(ErrorDto::system_refused)?;
    if status.success() {
        Ok(())
    } else {
        Err(ErrorDto::system_refused(format!(
            "open -R ended with {status}"
        )))
    }
}

/// Puts a text on the general pasteboard of macOS: `pbcopy`, without a plugin.
pub fn put_on_the_pasteboard(text: &str) -> Result<(), ErrorDto> {
    let mut copying = Command::new("/usr/bin/pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(ErrorDto::system_refused)?;
    if let Some(mut input) = copying.stdin.take() {
        input
            .write_all(text.as_bytes())
            .map_err(ErrorDto::system_refused)?;
    }
    let status = copying.wait().map_err(ErrorDto::system_refused)?;
    if status.success() {
        Ok(())
    } else {
        Err(ErrorDto::system_refused(format!(
            "pbcopy ended with {status}"
        )))
    }
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::{AppHandle, Manager, State};

    use crate::contract::ErrorDto;
    use crate::export::folder_of_the_data;

    /// The folder of the data, the home folder written `~`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_data_folder(
        app: AppHandle,
        database: State<'_, Database>,
    ) -> Result<String, ErrorDto> {
        let home = app.path().home_dir().ok();
        super::read_data_folder_inner(folder_of_the_data(database.inner()), home.as_deref())
    }

    /// Shows the folder of the data in the Finder.
    #[tauri::command]
    #[specta::specta]
    pub async fn show_data_folder(database: State<'_, Database>) -> Result<(), ErrorDto> {
        super::show_in_the_finder(folder_of_the_data(database.inner()))
    }

    /// The entry to paste into an assistant's configuration, the server beside this application.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_assistant_entry() -> Result<String, ErrorDto> {
        super::read_assistant_entry_inner(&super::mcp_server_beside_this_binary()?)
    }

    /// Puts the entry of `read_assistant_entry` on the pasteboard: the shell copies the text it
    /// writes itself, never one the page gives.
    #[tauri::command]
    #[specta::specta]
    pub async fn copy_assistant_entry() -> Result<(), ErrorDto> {
        let entry = super::read_assistant_entry_inner(&super::mcp_server_beside_this_binary()?)?;
        super::put_on_the_pasteboard(&entry)
    }

    /// Opens the Desktop Extension of the Resources of the bundle in Claude, which shows its screen
    /// to install the local MCP server.
    #[tauri::command]
    #[specta::specta]
    pub async fn install_in_claude(app: AppHandle) -> Result<(), ErrorDto> {
        let extension = app
            .path()
            .resolve(
                super::CLAUDE_EXTENSION,
                tauri::path::BaseDirectory::Resource,
            )
            .map_err(ErrorDto::system_refused)?;
        super::install_in_claude_inner(&extension, super::open_in_claude)
    }

    /// Opens the window Réglages, or brings it to the front when it is open; on `pane` when one is
    /// given, else on Général or the pane it shows.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_settings(
        app: AppHandle,
        pane: Option<crate::contract::SettingsPane>,
    ) -> Result<(), ErrorDto> {
        crate::desktop::open_settings_window(&app, pane).map_err(ErrorDto::system_refused)
    }
}
