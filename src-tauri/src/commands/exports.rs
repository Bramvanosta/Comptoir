//! The export and the import started from a page: the read of the last export, and the commands
//! of the window that start what the items of the menu start, the dialogs staying the shell's.

use std::path::Path;

use comptoir_kernel::shown_day;

use crate::contract::{ErrorDto, LastExportShown};
use crate::export::read_last_export;

/// The last export written from this station, its day written, read from the folder of the data;
/// none before the first.
pub fn read_last_export_inner(folder: &Path) -> Result<Option<LastExportShown>, ErrorDto> {
    Ok(read_last_export(folder).map(|last| LastExportShown {
        day_shown: shown_day(&last.day),
        file_name: last
            .file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        file: last.file.to_string_lossy().into_owned(),
    }))
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::{AppHandle, State};

    use crate::contract::{ErrorDto, LastExportShown};
    use crate::export::folder_of_the_data;

    /// Starts the export as the item of the menu does: the save panel, the export, the dialog that
    /// says how it ended. Answers once started; the page reads the last export again afterwards.
    #[tauri::command]
    #[specta::specta]
    pub async fn start_export(app: AppHandle) -> Result<(), ErrorDto> {
        tauri::async_runtime::spawn(crate::desktop::export(app));
        Ok(())
    }

    /// Starts the import as the item of the menu does: the open panel, then the confirmation.
    #[tauri::command]
    #[specta::specta]
    pub async fn start_import(app: AppHandle) -> Result<(), ErrorDto> {
        tauri::async_runtime::spawn(crate::desktop::import(app));
        Ok(())
    }

    /// The last export written from this station; none before the first.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_last_export(
        database: State<'_, Database>,
    ) -> Result<Option<LastExportShown>, ErrorDto> {
        super::read_last_export_inner(folder_of_the_data(database.inner()))
    }
}
