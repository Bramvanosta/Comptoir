//! When a price grows old, kept by the shell in the folder of the data: read by the screens that
//! say a price old and by the pane of the setting, and set there.

use std::path::Path;

use crate::contract::{ErrorDto, OldPriceSetting};
use crate::old_prices::{OldPriceFile, days_of};

/// The number of days kept in the folder of the data.
pub fn read_old_price_setting_inner(folder: &Path) -> Result<OldPriceSetting, ErrorDto> {
    Ok(OldPriceSetting {
        days: OldPriceFile::in_folder(folder).read(),
    })
}

/// Keeps the number of days typed, a whole number from 1 to 3650, in the folder of the data;
/// another text is refused on the field `days`.
pub fn set_old_price_after_inner(folder: &Path, days: &str) -> Result<OldPriceSetting, ErrorDto> {
    let Some(days) = days_of(days) else {
        return Err(ErrorDto::invalid_input(
            "days",
            "the number of days is a whole number from 1 to 3650",
        ));
    };
    OldPriceFile::in_folder(folder)
        .keep(days)
        .map_err(ErrorDto::preference_not_kept)?;
    Ok(OldPriceSetting { days })
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;

    use crate::contract::{ErrorDto, OldPriceSetting};
    use crate::export::folder_of_the_data;

    /// The number of days after which a price is old.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_old_price_setting(
        database: State<'_, Database>,
    ) -> Result<OldPriceSetting, ErrorDto> {
        super::read_old_price_setting_inner(folder_of_the_data(database.inner()))
    }

    /// Keeps the number of days typed after which a price is old.
    #[tauri::command]
    #[specta::specta]
    pub async fn set_old_price_after(
        database: State<'_, Database>,
        days: String,
    ) -> Result<OldPriceSetting, ErrorDto> {
        super::set_old_price_after_inner(folder_of_the_data(database.inner()), &days)
    }
}
