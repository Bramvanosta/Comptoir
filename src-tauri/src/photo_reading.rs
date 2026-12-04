//! The reading of a photo held by the core (CPT-24.7): about half a minute, so it runs off the
//! thread of the window while the person works elsewhere, and the screen asks where it stands. One
//! reading at a time: a new one replaces it, and the end of one replaced or cancelled is dropped.

use std::sync::{Arc, Mutex, MutexGuard};

use comptoir_assistant::{PhotoPreparation, prepare_photo};
use comptoir_recipes::{ReadingFailure, RecipeSheetReading, read_recipe_sheet};
use tokio::task::AbortHandle;

use crate::commands::{KnownToADraft, draft_shown};
use crate::contract::{PhotoReading, RecipeDraft};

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
            },
            Standing::Drafted(draft) => PhotoReading::Drafted {
                draft: draft.clone(),
            },
        }
    }

    /// A reading begun in the place of the one held, which is stopped: its number.
    fn begin(&self, standing: Standing) -> u64 {
        let mut held = self.held();
        if let Some(task) = held.task.take() {
            task.abort();
        }
        held.number += 1;
        held.standing = standing;
        held.number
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
        let number = self.begin(Standing::Reading);
        self.end(number, Standing::Failed(failure));
        self.standing()
    }

    /// Cancels the reading held: it stands at none, and the answer of the provider, when it
    /// comes, is dropped.
    pub fn cancel(&self) -> PhotoReading {
        self.begin(Standing::None);
        self.standing()
    }

    /// Starts the reading of the photo in the place of the one held, off the thread of the window:
    /// the photo made ready, the sheet read, then its draft matched to what is known. Answers where
    /// it stands once started.
    pub fn start<P, R>(
        self: &Arc<Self>,
        photo: PhotoToRead,
        preparation: Arc<P>,
        reading: Arc<R>,
        known: KnownToADraft,
    ) -> PhotoReading
    where
        P: PhotoPreparation + 'static,
        R: RecipeSheetReading + 'static,
    {
        let number = self.begin(Standing::Reading);
        let readings = Arc::clone(self);
        let task = tokio::spawn(async move {
            let standing =
                match drafted(photo, preparation.as_ref(), reading.as_ref(), &known).await {
                    Ok(draft) => Standing::Drafted(Box::new(draft)),
                    Err(failure) => Standing::Failed(failure),
                };
            readings.end(number, standing);
        });
        self.hold_task(number, task.abort_handle());
        self.standing()
    }
}

/// The draft of the photo, or why it was not read.
async fn drafted<P, R>(
    photo: PhotoToRead,
    preparation: &P,
    reading: &R,
    known: &KnownToADraft,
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
    let sheet = read_recipe_sheet(reading, prepared.jpeg(), &known.names()).await?;
    Ok(draft_shown(&sheet, known))
}
