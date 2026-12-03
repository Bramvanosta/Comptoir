//! The reading of a photo held by the core (CPT-24.7): about half a minute, so it runs off the
//! thread of the window while the person works elsewhere, and the screen asks where it stands. One
//! reading at a time: a new one replaces it, and the end of one replaced or cancelled is dropped.

use std::sync::{Arc, Mutex, MutexGuard};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::{PhotoPreparation, prepare_photo};
use comptoir_recipes::{ReadingFailure, RecipeSheetReading, read_recipe_sheet};
use tokio::task::AbortHandle;

use crate::commands::{KnownToADraft, draft_shown};
use crate::contract::{FailureShown, PhotoReading, ReadingPhoto, RecipeDraft};

/// What the screen says of a failure, in the words of the mockup (ia1.html, view 3 bis): what
/// happened, then what the person can do. Nothing is created whatever the failure.
pub fn failure_shown(failure: ReadingFailure) -> FailureShown {
    let (title, hint) = match failure {
        ReadingFailure::KeyMissing => (
            "La lecture d'une photo n'est pas activée.",
            "Active-la avec ta clé Anthropic dans les Réglages, onglet Assistant.",
        ),
        ReadingFailure::KeyRefused => (
            "Clé refusée par Anthropic.",
            "Vérifie-la dans les Réglages, onglet Assistant.",
        ),
        ReadingFailure::NoCredit => (
            "Le compte Anthropic n'a plus de crédit.",
            "Ajoute du crédit sur ton compte, puis réessaie.",
        ),
        ReadingFailure::ProviderUnreachable => (
            "Pas de réseau.",
            "La photo n'est pas partie. Rien n'a été lu ni créé.",
        ),
        ReadingFailure::ProviderBusy => (
            "Anthropic est occupé pour l'instant.",
            "Rien n'a été lu ni créé. Réessaie dans un moment.",
        ),
        ReadingFailure::PhotoUnreadable => (
            "Photo trop lourde ou d'un format inconnu.",
            "JPEG, PNG, HEIC ou WebP, jusqu'à 30 Mo.",
        ),
        ReadingFailure::NotARecipe => (
            "Aucune recette sur cette photo.",
            "Essaie une photo plus nette, la fiche à plat et bien éclairée.",
        ),
    };
    FailureShown {
        title: title.to_string(),
        hint: hint.to_string(),
    }
}

/// Where the reading held stands, as the core keeps it.
#[derive(Debug, Clone)]
enum Standing {
    None,
    Reading,
    Failed(ReadingFailure),
    Drafted(Box<RecipeDraft>),
}

#[derive(Debug)]
struct Held {
    /// The number of the reading held, above that of every reading before it.
    number: u64,
    standing: Standing,
    task: Option<AbortHandle>,
    /// The name of the file of the photo held, none for a photo pasted.
    name: Option<String>,
    /// The photo held once made ready, the JPEG the reading is sent.
    photo: Option<Arc<[u8]>>,
}

/// The reading the core holds, shared by the commands that start it, read it and cancel it.
#[derive(Debug)]
pub struct PhotoReadings {
    held: Mutex<Held>,
}

impl Default for PhotoReadings {
    fn default() -> Self {
        Self {
            held: Mutex::new(Held {
                number: 0,
                standing: Standing::None,
                task: None,
                name: None,
                photo: None,
            }),
        }
    }
}

/// The photo to read: its bytes, or the path of its file, read off the thread of the window.
#[derive(Debug, Clone)]
pub enum PhotoToRead {
    Bytes(Vec<u8>),
    Path(std::path::PathBuf),
}

/// A photo to read and the name of its file, none for a photo pasted.
#[derive(Debug, Clone)]
pub struct NamedPhoto {
    pub photo: PhotoToRead,
    pub name: Option<String>,
}

impl PhotoReadings {
    fn held(&self) -> MutexGuard<'_, Held> {
        // A poisoned lock holds a standing written whole: reading it is safe.
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Where the reading held stands.
    pub fn standing(&self) -> PhotoReading {
        match &self.held().standing {
            Standing::None => PhotoReading::None,
            Standing::Reading => PhotoReading::Reading,
            Standing::Failed(failure) => PhotoReading::Failed {
                reason: (*failure).into(),
                shown: failure_shown(*failure),
            },
            Standing::Drafted(draft) => PhotoReading::Drafted {
                draft: draft.clone(),
            },
        }
    }

    /// The photo of the reading held once made ready, with the name of its file; none before, or
    /// when no reading is held.
    pub fn photo(&self) -> Option<ReadingPhoto> {
        let held = self.held();
        held.photo.as_ref().map(|jpeg| ReadingPhoto {
            name: held.name.clone(),
            jpeg: BASE64.encode(jpeg),
        })
    }

    /// A reading begun in the place of the one held, which is stopped, its photo forgotten: its
    /// number.
    fn begin(&self, standing: Standing, name: Option<String>) -> u64 {
        let mut held = self.held();
        if let Some(task) = held.task.take() {
            task.abort();
        }
        held.number += 1;
        held.standing = standing;
        held.name = name;
        held.photo = None;
        held.number
    }

    /// The photo of the reading `number` made ready, kept only while it is the one held.
    fn made_ready(&self, number: u64, jpeg: &[u8]) {
        let mut held = self.held();
        if held.number == number {
            held.photo = Some(Arc::from(jpeg));
        }
    }

    /// The end of the reading `number`, kept only while it is the one held.
    fn end(&self, number: u64, standing: Standing) {
        let mut held = self.held();
        if held.number == number {
            held.standing = standing;
            held.task = None;
        }
    }

    fn hold_task(&self, number: u64, task: AbortHandle) {
        let mut held = self.held();
        if held.number == number && matches!(held.standing, Standing::Reading) {
            held.task = Some(task);
        }
    }

    /// The reading held failed at once, before anything is sent, such as with no key kept.
    pub fn fail_at_once(&self, failure: ReadingFailure) -> PhotoReading {
        let number = self.begin(Standing::Reading, None);
        self.end(number, Standing::Failed(failure));
        self.standing()
    }

    /// Cancels the reading held: it stands at none, and the answer of the provider, when it
    /// comes, is dropped.
    pub fn cancel(&self) -> PhotoReading {
        self.begin(Standing::None, None);
        self.standing()
    }

    /// Starts the reading of the photo in the place of the one held, off the thread of the window:
    /// the photo made ready, the sheet read, then its draft matched to what is known. Answers where
    /// it stands once started.
    pub fn start<P, R>(
        self: &Arc<Self>,
        photo: NamedPhoto,
        preparation: Arc<P>,
        reading: Arc<R>,
        known: KnownToADraft,
    ) -> PhotoReading
    where
        P: PhotoPreparation + 'static,
        R: RecipeSheetReading + 'static,
    {
        let number = self.begin(Standing::Reading, photo.name);
        let readings = Arc::clone(self);
        let task = tokio::spawn(async move {
            let ready = |jpeg: &[u8]| readings.made_ready(number, jpeg);
            let standing = match drafted(
                photo.photo,
                preparation.as_ref(),
                reading.as_ref(),
                &known,
                ready,
            )
            .await
            {
                Ok(draft) => Standing::Drafted(Box::new(draft)),
                Err(failure) => Standing::Failed(failure),
            };
            readings.end(number, standing);
        });
        self.hold_task(number, task.abort_handle());
        self.standing()
    }
}

/// The draft of the photo, or why it was not read; `ready` is given the photo once made ready.
async fn drafted<P, R>(
    photo: PhotoToRead,
    preparation: &P,
    reading: &R,
    known: &KnownToADraft,
    ready: impl FnOnce(&[u8]),
) -> Result<RecipeDraft, ReadingFailure>
where
    P: PhotoPreparation,
    R: RecipeSheetReading,
{
    let bytes = match photo {
        PhotoToRead::Bytes(bytes) => bytes,
        PhotoToRead::Path(path) => tokio::task::spawn_blocking(move || std::fs::read(path))
            .await
            .ok()
            .and_then(Result::ok)
            .ok_or(ReadingFailure::PhotoUnreadable)?,
    };
    let prepared = prepare_photo(preparation, &bytes)
        .await
        .map_err(|_| ReadingFailure::PhotoUnreadable)?;
    ready(prepared.jpeg());
    let sheet = read_recipe_sheet(reading, prepared.jpeg(), &known.names()).await?;
    Ok(draft_shown(&sheet, known))
}
