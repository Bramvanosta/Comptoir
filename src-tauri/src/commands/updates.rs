//! The updates of the application as the windows show them: the pane Mises à jour of Réglages and
//! the window of the notes read where they stand, the card at the foot of the sidebar the update
//! ready; "Rechercher automatiquement" is kept by the shell in the folder of the data.

use std::path::Path;

use comptoir_kernel::{CalendarDay, TimeAtTheStation, shown_day_beside};

use crate::contract::{ErrorDto, ReadyUpdate, UpdateStatusShown, UpdatesShown};
use crate::updates::{AutomaticCheckFile, UpdateStatus, UpdatesInBackground, notes_of};

/// Where the updates stand, written, on `today` at the station; `automatic` as kept.
pub fn read_updates_inner(
    updates: &UpdatesInBackground,
    automatic: bool,
    today: CalendarDay,
) -> Result<UpdatesShown, ErrorDto> {
    Ok(UpdatesShown {
        running: updates.running().to_string(),
        automatic,
        checked: updates.checked().map(|at| checked_shown(at, today)),
        status: status_shown(updates.status()),
    })
}

/// The update downloaded, `None` while there is none.
pub fn read_update_ready_inner(
    updates: &UpdatesInBackground,
) -> Result<Option<ReadyUpdate>, ErrorDto> {
    Ok(updates.ready().map(|update| ReadyUpdate {
        version: update.version.to_string(),
    }))
}

/// Keeps "Rechercher automatiquement" in the folder of the data, read at the next start.
pub fn choose_automatic_update_check_inner(folder: &Path, automatic: bool) -> Result<(), ErrorDto> {
    AutomaticCheckFile::in_folder(folder)
        .keep(automatic)
        .map_err(ErrorDto::preference_not_kept)
}

/// Where the updates stand, as the windows say it.
pub fn status_shown(status: UpdateStatus) -> UpdateStatusShown {
    match status {
        UpdateStatus::NotChecked => UpdateStatusShown::NotChecked,
        UpdateStatus::Checking => UpdateStatusShown::Checking,
        UpdateStatus::UpToDate => UpdateStatusShown::UpToDate,
        UpdateStatus::Available(update) => UpdateStatusShown::Available {
            version: update.version.to_string(),
            notes: update.notes.as_deref().map(notes_of).unwrap_or_default(),
            ready: false,
        },
        UpdateStatus::Ready(update) => UpdateStatusShown::Available {
            version: update.version.to_string(),
            notes: update.notes.as_deref().map(notes_of).unwrap_or_default(),
            ready: true,
        },
        UpdateStatus::Failed(refusal) => UpdateStatusShown::Failed {
            reason: refusal.reason(),
        },
    }
}

/// When the feed was read, as a sentence ends with it: `aujourd'hui à 09:00`, `hier à 18:30`, `le
/// 3 déc. à 09:00`, the year written when it is not this one.
pub fn checked_shown(at: TimeAtTheStation, today: CalendarDay) -> String {
    let time = at.time.format("%H:%M");
    if at.day == today {
        format!("aujourd'hui à {time}")
    } else if at.day == today.previous() {
        format!("hier à {time}")
    } else {
        format!("le {} à {time}", shown_day_beside(&at.day, &today))
    }
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::{AppHandle, State};

    use crate::contract::{ErrorDto, ReadyUpdate, UpdatesShown};
    use crate::export::folder_of_the_data;
    use crate::updates::DesktopUpdates;

    /// Where the updates stand, for the pane Mises à jour and the window of the notes.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_updates(
        updates: State<'_, DesktopUpdates>,
    ) -> Result<UpdatesShown, ErrorDto> {
        updates.shown()
    }

    /// The update downloaded, for the card at the foot of the sidebar.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_update_ready(
        updates: State<'_, DesktopUpdates>,
    ) -> Result<Option<ReadyUpdate>, ErrorDto> {
        super::read_update_ready_inner(updates.in_background())
    }

    /// "Rechercher maintenant": reads the feed now and downloads an update it offers, then answers
    /// where the updates stand.
    #[tauri::command]
    #[specta::specta]
    pub async fn check_for_updates(
        updates: State<'_, DesktopUpdates>,
    ) -> Result<UpdatesShown, ErrorDto> {
        updates.check_now().await;
        updates.shown()
    }

    /// Keeps "Rechercher automatiquement", read at the next start.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_automatic_update_check(
        database: State<'_, Database>,
        automatic: bool,
    ) -> Result<(), ErrorDto> {
        super::choose_automatic_update_check_inner(folder_of_the_data(database.inner()), automatic)
    }

    /// "Redémarrer" and "Installer et redémarrer": installs the update now and starts the
    /// application again; a failure is said in the dialog of CPT-18.8.
    #[tauri::command]
    #[specta::specta]
    pub async fn restart_to_update(
        app: AppHandle,
        updates: State<'_, DesktopUpdates>,
    ) -> Result<(), ErrorDto> {
        updates.restart(&app).await;
        Ok(())
    }

    /// "Nouveautés": opens the window of the notes, or brings it to the front.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_update_notes(app: AppHandle) -> Result<(), ErrorDto> {
        crate::desktop::open_update_window(&app).map_err(ErrorDto::system_refused)
    }

    /// "Plus tard" and "OK": closes the window of the notes.
    #[tauri::command]
    #[specta::specta]
    pub async fn close_update_notes(app: AppHandle) -> Result<(), ErrorDto> {
        crate::desktop::close_update_window(&app).map_err(ErrorDto::system_refused)
    }
}
