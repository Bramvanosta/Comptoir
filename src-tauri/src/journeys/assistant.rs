//! The assistant of the journeys' shell: its key kept in memory and checked without the provider,
//! and a photo read as a fictional sheet without the provider, so that no journey touches the
//! Keychain of the machine or Anthropic's API.

use std::convert::Infallible;
use std::sync::Mutex;

use comptoir_assistant::{
    ApiKey, KeyCheck, KeyCheckFailure, KeyStore, PhotoPreparation, PhotoUnreadable, PreparedPhoto,
};
use comptoir_recipes::{
    LineAsRead, NamesKnown, PhotoShows, ReadingFailure, RecipeSheetReading, SheetAsRead, StepAsRead,
};

/// What a fictional key holds for the check of the journeys to refuse it.
pub const REFUSED_KEY_MARK: &str = "refusee";

/// The key of the shell, in memory, none at its start.
#[derive(Default)]
pub struct JourneysKeyStore(Mutex<Option<ApiKey>>);

impl JourneysKeyStore {
    fn held(&self) -> std::sync::MutexGuard<'_, Option<ApiKey>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl KeyStore for JourneysKeyStore {
    type Error = Infallible;

    async fn read_key(&self) -> Result<Option<ApiKey>, Infallible> {
        Ok(self.held().clone())
    }

    async fn keep_key(&self, key: &ApiKey) -> Result<(), Infallible> {
        *self.held() = Some(key.clone());
        Ok(())
    }

    async fn remove_key(&self) -> Result<(), Infallible> {
        *self.held() = None;
        Ok(())
    }
}

/// Accepts every key but one that holds `REFUSED_KEY_MARK`.
pub struct JourneysKeyCheck;

impl KeyCheck for JourneysKeyCheck {
    async fn check_key(&self, key: &ApiKey) -> Result<(), KeyCheckFailure> {
        if key.as_sent().contains(REFUSED_KEY_MARK) {
            Err(KeyCheckFailure::Refused)
        } else {
            Ok(())
        }
    }
}

/// A photo made ready without `sips`: its bytes kept as they are.
pub struct JourneysPreparation;

impl PhotoPreparation for JourneysPreparation {
    async fn prepare(&self, bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        Ok(PreparedPhoto::of_jpeg(bytes.to_vec()))
    }
}

/// What a fictional photo holds for the reading of the journeys to read no recipe in it.
pub const NOT_A_RECIPE_MARK: &[u8] = b"pas-une-recette";

/// How long the reading of the journeys takes, long enough for a screen to show it reading.
const READING_TIME: std::time::Duration = std::time::Duration::from_millis(400);

/// Reads every photo as the fictional sheet of the mockup, a lemon and poppy seed cake, without
/// the provider, but a photo that holds `NOT_A_RECIPE_MARK`, read as no recipe.
pub struct JourneysSheetReading;

impl RecipeSheetReading for JourneysSheetReading {
    async fn read_sheet(
        &self,
        jpeg: &[u8],
        _names: &NamesKnown,
    ) -> Result<SheetAsRead, ReadingFailure> {
        tokio::time::sleep(READING_TIME).await;
        if jpeg
            .windows(NOT_A_RECIPE_MARK.len())
            .any(|part| part == NOT_A_RECIPE_MARK)
        {
            return Err(ReadingFailure::NotARecipe);
        }
        Ok(the_cake_of_the_mockup())
    }
}

/// The sheet of the mockup as a reading writes it: eight lines, two of them to review, and four
/// steps (examples, fictional).
pub fn the_cake_of_the_mockup() -> SheetAsRead {
    let line = |written: &str, quantity: &str, unit: &str, name: &str, note: Option<&str>| {
        let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
        LineAsRead {
            written: written.to_string(),
            quantity: given(quantity),
            unit: given(unit),
            name: given(name),
            note: note.map(str::to_string),
            is_legible: true,
        }
    };
    let step = |text: &str, times: &[&str]| StepAsRead {
        text: text.to_string(),
        times: times.iter().map(ToString::to_string).collect(),
    };
    let mut illegible = line("1 pinc… s…", "", "", "", None);
    illegible.is_legible = false;
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: Some("Cake citron pavot".to_string()),
        r#yield: Some("Pour 2 cakes".to_string()),
        lines: vec![
            line("250 g farine", "250", "g", "farine", None),
            line("200 g sucre", "200", "g", "sucre", None),
            line("150 g beurre fondu", "150", "g", "beurre", Some("fondu")),
            line("4 oeufs", "4", "", "oeufs", None),
            line("zestes 2 citrons", "2", "", "citron jaune", Some("zestes")),
            line("20 g pavot", "20", "g", "graines de pavot", None),
            line("1 sachet levure", "1", "sachet", "levure chimique", None),
            illegible,
        ],
        steps: vec![
            step(
                "Blanchir les oeufs et le sucre, ajouter les zestes.",
                &["10 min"],
            ),
            step(
                "Ajouter la farine, la levure et le pavot, puis le beurre fondu.",
                &["10 min"],
            ),
            step("Cuire à 165 °C.", &["45 min four ventilé"]),
            step("Imbiber de sirop de citron à la sortie du four.", &[]),
        ],
    }
}
