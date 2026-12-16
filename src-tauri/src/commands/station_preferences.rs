//! The preferences of the station that the costs and the margins read, kept by the shell in the
//! folder of the data (`crate::station_preferences`): the parts of a cost the figures count beside
//! the material, and the channel last chosen, read as none when the core no longer lists it, after
//! an import. The channel is chosen by the main window, the parts counted in Réglages, each answer
//! saying them as they are kept; Présentation says the channel.

use std::fmt::Display;
use std::path::Path;

use comptoir_profitability::{ChannelId, read_channels, unknown_channel_message};
use uuid::Uuid;

use super::channels::unknown_channel;
use crate::contract::{CountedParts, ErrorDto, StationPreferences};
use crate::menu::{ChannelOffered, Presentation};
use crate::station_preferences::StationPreferencesFiles;
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The preferences as the screens read them, and Présentation as the menu bar says them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferencesRead {
    pub preferences: StationPreferences,
    pub presentation: Presentation,
}

/// The preferences kept in the folder of the data, the channel chosen dropped when the core no
/// longer lists it, with the channels Présentation offers.
pub async fn station_preferences_read<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<PreferencesRead, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let files = StationPreferencesFiles::in_folder(folder);
    let channels = read_channels(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    let kept = files.channel().map(ChannelId::from);
    let chosen = kept
        .filter(|kept| channels.iter().any(|channel| channel.id() == *kept))
        .map(|chosen| chosen.to_string());
    Ok(PreferencesRead {
        preferences: StationPreferences {
            counted_parts: files.counted_parts(),
            channel_id: chosen.clone(),
        },
        presentation: Presentation {
            channels: channels
                .iter()
                .map(|channel| ChannelOffered {
                    id: channel.id().to_string(),
                    name: channel.name().value().to_string(),
                })
                .collect(),
            chosen,
        },
    })
}

/// The preferences of the station as the screens read them.
pub async fn read_station_preferences_inner<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
) -> Result<StationPreferences, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(station_preferences_read(folder, ports).await?.preferences)
}

/// Keeps the parts the figures count, then reads the preferences as they are kept. Nothing is
/// journaled: the preference changes no object of the venue.
pub async fn choose_counted_parts_read<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
    counted_parts: CountedParts,
) -> Result<PreferencesRead, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    StationPreferencesFiles::in_folder(folder)
        .keep_counted_parts(counted_parts)
        .map_err(ErrorDto::preference_not_kept)?;
    station_preferences_read(folder, ports).await
}

/// Keeps the parts the figures count, and answers the preferences as they are kept.
pub async fn choose_counted_parts_inner<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
    counted_parts: CountedParts,
) -> Result<StationPreferences, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(choose_counted_parts_read(folder, ports, counted_parts)
        .await?
        .preferences)
}

/// Keeps the channel chosen, one the core lists, then reads the preferences as they are kept; a
/// channel none has is refused as unknown on `channelId`, and nothing is kept. Nothing is
/// journaled.
pub async fn choose_channel_read<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
) -> Result<PreferencesRead, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let channels = read_channels(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    let id = ChannelId::from(channel_id);
    if !channels.iter().any(|channel| channel.id() == id) {
        return Err(unknown_channel("channelId", &unknown_channel_message(id)));
    }
    StationPreferencesFiles::in_folder(folder)
        .keep_channel(channel_id)
        .map_err(ErrorDto::preference_not_kept)?;
    station_preferences_read(folder, ports).await
}

/// Keeps the channel chosen, and answers the preferences as they are kept.
pub async fn choose_channel_inner<U, L, E>(
    folder: &Path,
    ports: &VenueSettingsPorts<'_, U, L>,
    channel_id: Uuid,
) -> Result<StationPreferences, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    Ok(choose_channel_read(folder, ports, channel_id)
        .await?
        .preferences)
}

/// The Tauri commands of the preferences of the station: each reads or keeps them in the folder of
/// the data of the application, on the channels of its venue settings, and says them in Présentation.
/// A menu Tauri could not change is only logged: the screen has nothing to say of it.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::{AppHandle, State};
    use uuid::Uuid;

    use super::PreferencesRead;
    use crate::contract::{CountedParts, ErrorDto, StationPreferences};
    use crate::export::folder_of_the_data;
    use crate::venue::VenueSettings;

    fn said_in_the_menu(app: &AppHandle, read: PreferencesRead) -> StationPreferences {
        if let Err(error) = crate::desktop::show_presentation(app, &read.presentation) {
            eprintln!("comptoir: Présentation was not changed: {error}");
        }
        read.preferences
    }

    /// The parts of a cost the figures count, and the channel last chosen.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_station_preferences(
        app: AppHandle,
        database: State<'_, Database>,
        venue: State<'_, VenueSettings>,
    ) -> Result<StationPreferences, ErrorDto> {
        let folder = folder_of_the_data(database.inner());
        let read = super::station_preferences_read(folder, &venue.ports().await).await?;
        Ok(said_in_the_menu(&app, read))
    }

    /// Keeps the parts of a cost the figures count, chosen in Réglages, and tells the main window.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_counted_parts(
        app: AppHandle,
        database: State<'_, Database>,
        venue: State<'_, VenueSettings>,
        counted_parts: CountedParts,
    ) -> Result<StationPreferences, ErrorDto> {
        let folder = folder_of_the_data(database.inner());
        let read =
            super::choose_counted_parts_read(folder, &venue.ports().await, counted_parts).await?;
        crate::desktop::tell_the_preferences_changed(&app);
        Ok(said_in_the_menu(&app, read))
    }

    /// Keeps the channel chosen.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_channel(
        app: AppHandle,
        database: State<'_, Database>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
    ) -> Result<StationPreferences, ErrorDto> {
        let folder = folder_of_the_data(database.inner());
        let read = super::choose_channel_read(folder, &venue.ports().await, channel_id).await?;
        Ok(said_in_the_menu(&app, read))
    }
}
