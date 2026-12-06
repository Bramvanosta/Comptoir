//! The operations of the reading of a photo of a recipe sheet (CPT-24.7): start it, read where it
//! stands, cancel it, then create the recipe of its draft. The reading itself is held by the core
//! (`PhotoReadings`), off the thread of the window.

use std::fmt::Display;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::{KeyStore, PhotoPreparation};
use comptoir_profitability::ApplianceReading;
use comptoir_purchasing::ArticleReading;
use comptoir_recipes::{CategoryReading, ReadingFailure, RecipeReading, RecipeSheetReading};

use super::recipe_draft::known_to_a_draft;
use crate::contract::{ErrorDto, PhotoGiven, PhotoReading, ReadingPhoto};
use crate::photo_reading::{NamedPhoto, PhotoReadings, PhotoToRead};
use crate::profitability::CostsPorts;

/// The reading of a photo as the application composes it: the reading held, the preparation of a
/// photo and the reading of a sheet, shared with the task each reading runs in.
pub struct PhotoReader<P, R> {
    pub readings: Arc<PhotoReadings>,
    pub preparation: Arc<P>,
    pub reading: Arc<R>,
}

impl<P, R> PhotoReader<P, R> {
    pub fn new(preparation: P, reading: R) -> Self {
        Self {
            readings: Arc::new(PhotoReadings::default()),
            preparation: Arc::new(preparation),
            reading: Arc::new(reading),
        }
    }
}

/// Starts the reading of the photo in the place of the one held, and answers where it stands.
/// Bytes that are not base 64 are refused on `photo`. With no key kept the reading is off: it
/// fails `key_missing` at once and nothing is sent. The articles, the recipes, the categories and
/// the appliances the draft is matched to are read here, before the reading runs off the thread of
/// the window.
pub async fn start_photo_reading_inner<K, P, R, A, S, I, V, E>(
    reader: &PhotoReader<P, R>,
    keys: &K,
    ports: &CostsPorts<'_, A, S, I, V>,
    photo: PhotoGiven,
) -> Result<PhotoReading, ErrorDto>
where
    K: KeyStore,
    P: PhotoPreparation + 'static,
    R: RecipeSheetReading + 'static,
    A: ArticleReading<Error = E>,
    S: RecipeReading<Error = E> + CategoryReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let photo =
        match photo {
            PhotoGiven::Path { path } => {
                let path = std::path::PathBuf::from(path);
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
                NamedPhoto {
                    photo: PhotoToRead::Path(path),
                    name,
                }
            }
            PhotoGiven::Bytes { base64, name } => NamedPhoto {
                photo: PhotoToRead::Bytes(BASE64.decode(base64.trim()).map_err(|_| {
                    ErrorDto::invalid_input("photo", "the photo is not in base 64")
                })?),
                name: name
                    .map(|name| name.trim().to_string())
                    .filter(|name| !name.is_empty()),
            },
        };
    let kept = keys.read_key().await.map_err(ErrorDto::keychain)?;
    if kept.is_none() {
        return Ok(reader.readings.fail_at_once(ReadingFailure::KeyMissing));
    }
    let known = known_to_a_draft(ports).await?;
    Ok(reader.readings.start(
        photo,
        Arc::clone(&reader.preparation),
        Arc::clone(&reader.reading),
        known,
    ))
}

/// Where the reading held stands: none, reading, failed with why, or its draft.
pub fn read_photo_reading_inner<P, R>(reader: &PhotoReader<P, R>) -> PhotoReading {
    reader.readings.standing()
}

/// The photo of the reading held once made ready, to show beside it; none before.
pub fn read_reading_photo_inner<P, R>(reader: &PhotoReader<P, R>) -> Option<ReadingPhoto> {
    reader.readings.photo()
}

/// Cancels the reading held: it stands at none.
pub fn cancel_photo_reading_inner<P, R>(reader: &PhotoReader<P, R>) -> PhotoReading {
    reader.readings.cancel()
}

/// The answer of the creation of a recipe from its draft, the reading held forgotten once the
/// recipe is created (CPT-24.9): the screen of the photo opened again starts from a new photo.
pub fn forgotten_once_created<P, R, T, E>(
    reader: &PhotoReader<P, R>,
    created: Result<T, E>,
) -> Result<T, E> {
    if created.is_ok() {
        reader.readings.cancel();
    }
    created
}

/// The Tauri commands of the reading of a photo, on the reader, the Keychain, Purchasing and
/// Recipes of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_journal::Source;
    use tauri::{AppHandle, Manager, State};
    use tauri_plugin_dialog::DialogExt;

    use crate::assistant::{ClaudeSheetReading, Keychain, SipsPreparation};
    use crate::commands::{DraftCreationPorts, create_recipe_from_draft_inner};
    use crate::contract::{
        DraftCreation, ErrorDto, PhotoGiven, PhotoReading, ReadingPhoto, RecipeCreatedFromDraft,
    };
    use crate::profitability::CostsPorts;
    use crate::purchasing::Purchasing;
    use crate::recipes::{IngredientsOfPurchasing, Recipes};

    /// The reader of the application: `sips`, then Anthropic's API with the key of the Keychain,
    /// each reading kept in the database.
    pub type DesktopPhotoReader = super::PhotoReader<
        SipsPreparation,
        ClaudeSheetReading<Keychain, comptoir_sqlite::SqliteReadingLedger>,
    >;

    /// The kinds of image the open panel offers: those `sips` makes a JPEG of.
    const IMAGE_EXTENSIONS: [&str; 6] = ["jpg", "jpeg", "png", "heic", "heif", "webp"];

    /// Opens the open panel of macOS on the images alone: the path of the file chosen, or none.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_recipe_photo(app: AppHandle) -> Result<Option<String>, ErrorDto> {
        let chosen = tauri::async_runtime::spawn_blocking(move || {
            let mut dialog = app
                .dialog()
                .file()
                .set_title("Choisir la photo d'une fiche")
                .add_filter("Images", &IMAGE_EXTENSIONS);
            if let Some(window) = app.get_webview_window(crate::desktop::MAIN_WINDOW) {
                dialog = dialog.set_parent(&window);
            }
            dialog.blocking_pick_file()
        })
        .await
        .ok()
        .flatten()
        .and_then(|path| path.into_path().ok());
        Ok(chosen.map(|path| path.to_string_lossy().into_owned()))
    }

    /// Starts the reading of a photo: `start_photo_reading_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn start_photo_reading(
        reader: State<'_, DesktopPhotoReader>,
        keychain: State<'_, Keychain>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        photo: PhotoGiven,
    ) -> Result<PhotoReading, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        super::start_photo_reading_inner(
            reader.inner(),
            keychain.inner(),
            &CostsPorts::of(&purchasing, &recipes),
            photo,
        )
        .await
    }

    /// Where the reading of a photo stands.
    #[tauri::command]
    #[specta::specta]
    pub fn read_photo_reading(
        reader: State<'_, DesktopPhotoReader>,
    ) -> Result<PhotoReading, ErrorDto> {
        Ok(super::read_photo_reading_inner(reader.inner()))
    }

    /// The photo of the reading held, made ready, to show beside it.
    #[tauri::command]
    #[specta::specta]
    pub fn read_reading_photo(
        reader: State<'_, DesktopPhotoReader>,
    ) -> Result<Option<ReadingPhoto>, ErrorDto> {
        Ok(super::read_reading_photo_inner(reader.inner()))
    }

    /// Cancels the reading of a photo.
    #[tauri::command]
    #[specta::specta]
    pub fn cancel_photo_reading(
        reader: State<'_, DesktopPhotoReader>,
    ) -> Result<PhotoReading, ErrorDto> {
        Ok(super::cancel_photo_reading_inner(reader.inner()))
    }

    /// Creates the recipe of a draft as the person kept it, in one unit from a photo.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_recipe_from_draft(
        recipes: State<'_, Recipes>,
        reader: State<'_, DesktopPhotoReader>,
        draft: DraftCreation,
    ) -> Result<RecipeCreatedFromDraft, ErrorDto> {
        let unit = recipes.unit_from(Source::Photo);
        let ports = DraftCreationPorts {
            unit: &unit,
            ingredients: &IngredientsOfPurchasing,
            ids: recipes.ids(),
            actor: recipes.actor(),
        };
        let created = create_recipe_from_draft_inner(&ports, draft).await;
        super::forgotten_once_created(reader.inner(), created)
    }
}
