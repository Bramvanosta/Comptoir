//! The reading of a photo held by the core (CPT-24.7), its ports played by their doubles: the
//! preparation keeps the bytes, and the reading of the sheet is held until the test releases it,
//! so that the test reads it while it runs. No request reaches a provider and no key is real.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use comptoir_assistant::testing::InMemoryKeyStore;
use comptoir_assistant::{PhotoPreparation, PhotoUnreadable, PreparedPhoto};
use comptoir_lib::commands::{
    PhotoReader, cancel_photo_reading_inner, read_photo_reading_inner, start_photo_reading_inner,
};
use comptoir_lib::contract::{ErrorDto, PhotoGiven, PhotoReading, ReadingFailureKind};
use comptoir_recipes::{
    LineAsRead, NamesKnown, PhotoShows, ReadingFailure, RecipeSheetReading, SheetAsRead,
};
use costs_support::{Kept, Station};
use tokio::sync::Semaphore;

/// A preparation that keeps the bytes as they are.
struct JourneysPreparation;

impl PhotoPreparation for JourneysPreparation {
    async fn prepare(&self, bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        Ok(PreparedPhoto::of_jpeg(bytes.to_vec()))
    }
}

/// A sheet of eight lines, two of them to review: a unit the core does not count in and a line
/// read as illegible (examples, fictional).
fn the_cake_of_the_mockup() -> SheetAsRead {
    let line =
        |written: &str, quantity: Option<&str>, unit: Option<&str>, legible: bool| LineAsRead {
            written: written.to_string(),
            quantity: quantity.map(str::to_string),
            unit: unit.map(str::to_string),
            name: Some(written.to_string()),
            note: None,
            is_legible: legible,
        };
    let mut lines: Vec<LineAsRead> = ["farine", "sucre", "beurre", "pavot", "lait", "miel"]
        .into_iter()
        .map(|name| line(name, Some("100"), Some("g"), true))
        .collect();
    lines.push(line("levure", Some("1"), Some("sachet"), true));
    lines.push(line("1 pinc… s…", None, None, false));
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: Some("Cake citron pavot".to_string()),
        r#yield: Some("Pour 2 cakes".to_string()),
        lines,
        steps: Vec::new(),
    }
}

/// A reading of the sheet held until the test releases it, counting the photos it was asked: the
/// sheet of the mockup, named after the number of the photo (`Fiche 1`).
struct HeldReading {
    released: Semaphore,
    asked: AtomicUsize,
}

impl Default for HeldReading {
    fn default() -> Self {
        Self {
            released: Semaphore::new(0),
            asked: AtomicUsize::new(0),
        }
    }
}

impl HeldReading {
    fn release(&self) {
        self.released.add_permits(1);
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl RecipeSheetReading for HeldReading {
    async fn read_sheet(
        &self,
        _jpeg: &[u8],
        _names: &NamesKnown,
    ) -> Result<SheetAsRead, ReadingFailure> {
        let number = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        let permit = self.released.acquire().await.expect("the reading released");
        permit.forget();
        let mut sheet = the_cake_of_the_mockup();
        sheet.name = Some(format!("Fiche {number}"));
        Ok(sheet)
    }
}

/// A fictional photo, in base 64.
fn a_photo() -> PhotoGiven {
    PhotoGiven::Bytes {
        base64: "ZXhlbXBsZSBkZSBwaG90bw==".to_string(),
    }
}

fn a_key() -> InMemoryKeyStore {
    InMemoryKeyStore::holding("sk-ant-exemple-0000")
}

fn station() -> Station {
    Kept::default().on("2026-12-03")
}

fn reader() -> PhotoReader<JourneysPreparation, HeldReading> {
    PhotoReader::new(JourneysPreparation, HeldReading::default())
}

async fn start(
    reader: &PhotoReader<JourneysPreparation, HeldReading>,
    keys: &InMemoryKeyStore,
    photo: PhotoGiven,
) -> Result<PhotoReading, ErrorDto> {
    let station = station();
    start_photo_reading_inner(reader, keys, &station.ports(), photo).await
}

/// Where the reading stands once it no longer reads, asked as a screen asks, every few
/// milliseconds.
async fn once_ended(reader: &PhotoReader<JourneysPreparation, HeldReading>) -> PhotoReading {
    for _ in 0..200 {
        let standing = read_photo_reading_inner(reader);
        if standing != PhotoReading::Reading {
            return standing;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the reading never ended")
}

/// Lets the task of the reading run until it waits on its release.
async fn until_asked(reader: &PhotoReader<JourneysPreparation, HeldReading>, count: usize) {
    for _ in 0..200 {
        if reader.reading.asked() >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the reading was never asked");
}

#[tokio::test]
async fn ac1_a_photo_started_reads_then_answers_its_draft_until_another_starts() {
    let reader = reader();
    let keys = a_key();

    let started = start(&reader, &keys, a_photo()).await.expect("started");
    until_asked(&reader, 1).await;

    assert_eq!(started, PhotoReading::Reading);
    assert_eq!(read_photo_reading_inner(&reader), PhotoReading::Reading);
    reader.reading.release();
    let PhotoReading::Drafted { draft } = once_ended(&reader).await else {
        panic!("a draft");
    };
    assert_eq!(draft.name, "Fiche 1");
    assert_eq!(draft.lines.len(), 8);
    assert_eq!(
        draft.lines_to_review_shown.as_deref(),
        Some("2 lignes à revoir")
    );
    assert!(matches!(
        read_photo_reading_inner(&reader),
        PhotoReading::Drafted { .. }
    ));

    start(&reader, &keys, a_photo())
        .await
        .expect("another started");
    assert_eq!(read_photo_reading_inner(&reader), PhotoReading::Reading);
}

#[tokio::test]
async fn ac2_a_reading_cancelled_answers_none_and_its_answer_is_dropped() {
    let reader = reader();
    let keys = a_key();
    start(&reader, &keys, a_photo()).await.expect("started");
    until_asked(&reader, 1).await;

    let cancelled = cancel_photo_reading_inner(&reader);
    reader.reading.release();
    tokio::time::sleep(Duration::from_millis(50)).await;

    assert_eq!(cancelled, PhotoReading::None);
    assert_eq!(read_photo_reading_inner(&reader), PhotoReading::None);
}

#[tokio::test]
async fn a_reading_replaced_drops_the_answer_of_the_first() {
    let reader = reader();
    let keys = a_key();
    start(&reader, &keys, a_photo()).await.expect("the first");
    until_asked(&reader, 1).await;
    start(&reader, &keys, a_photo()).await.expect("the second");
    until_asked(&reader, 2).await;

    reader.reading.release();
    reader.reading.release();

    let PhotoReading::Drafted { draft } = once_ended(&reader).await else {
        panic!("a draft");
    };
    assert_eq!(draft.name, "Fiche 2");
}

#[tokio::test]
async fn ac3_with_no_key_the_reading_fails_key_missing_and_nothing_is_sent() {
    let reader = reader();

    let started = start(&reader, &InMemoryKeyStore::default(), a_photo())
        .await
        .expect("an answer");

    let missing = PhotoReading::Failed {
        reason: ReadingFailureKind::KeyMissing,
    };
    assert_eq!(started, missing);
    assert_eq!(read_photo_reading_inner(&reader), missing);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(reader.reading.asked(), 0);
}

#[tokio::test]
async fn ac3_bytes_that_are_not_base_64_are_refused_on_the_photo() {
    let reader = reader();

    let refused = start(
        &reader,
        &a_key(),
        PhotoGiven::Bytes {
            base64: "pas du base 64 !".to_string(),
        },
    )
    .await
    .expect_err("a refusal");

    let refused = serde_json::to_value(refused).expect("JSON");
    assert_eq!(refused["kind"], "invalid_input");
    assert_eq!(refused["data"]["field"], "photo");
    assert_eq!(reader.reading.asked(), 0);
}

#[tokio::test]
async fn a_path_that_holds_no_file_fails_photo_unreadable() {
    let reader = reader();
    let missing = std::env::temp_dir().join("comptoir-aucune-photo-exemple.jpg");

    start(
        &reader,
        &a_key(),
        PhotoGiven::Path {
            path: missing.to_string_lossy().into_owned(),
        },
    )
    .await
    .expect("started");

    assert_eq!(
        once_ended(&reader).await,
        PhotoReading::Failed {
            reason: ReadingFailureKind::PhotoUnreadable
        }
    );
}
