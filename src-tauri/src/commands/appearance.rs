//! The appearance of the window, kept by the shell in the folder of the data: read by the pane of
//! the setting, and chosen there.

use std::path::Path;

use crate::appearance::AppearanceFile;
use crate::contract::{Appearance, AppearanceSetting, ErrorDto};

/// The appearance kept in the folder of the data, and whether the macOS the window runs on lets
/// it be chosen.
pub fn read_appearance_inner(
    folder: &Path,
    choosable: bool,
) -> Result<AppearanceSetting, ErrorDto> {
    Ok(AppearanceSetting {
        chosen: AppearanceFile::in_folder(folder).read(),
        choosable,
    })
}

/// Keeps the appearance chosen in the folder of the data, read at the next start.
pub fn choose_appearance_inner(folder: &Path, chosen: Appearance) -> Result<(), ErrorDto> {
    AppearanceFile::in_folder(folder)
        .keep(chosen)
        .map_err(ErrorDto::preference_not_kept)
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::{AppHandle, State};

    use crate::contract::{Appearance, AppearanceSetting, ErrorDto};
    use crate::export::folder_of_the_data;

    /// The appearance chosen, and whether it may be chosen on this Mac.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_appearance(
        database: State<'_, Database>,
    ) -> Result<AppearanceSetting, ErrorDto> {
        super::read_appearance_inner(
            folder_of_the_data(database.inner()),
            crate::desktop::appearance_is_choosable_here(),
        )
    }

    /// Applies the appearance chosen to the window at once, then keeps it for the next start. One
    /// that could not be kept still applies until the application quits.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_appearance(
        app: AppHandle,
        database: State<'_, Database>,
        appearance: Appearance,
    ) -> Result<(), ErrorDto> {
        crate::desktop::apply_appearance(&app, appearance);
        super::choose_appearance_inner(folder_of_the_data(database.inner()), appearance)
    }
}
