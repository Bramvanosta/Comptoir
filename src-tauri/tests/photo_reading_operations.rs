//! The reading of a photo held by the core (CPT-24.7), its ports played by their doubles: the
//! preparation keeps the bytes, and the reading of the sheet is held until the test releases it,
//! so that the test reads it while it runs. No request reaches a provider and no key is real. The
//! photo made ready and the words of a failure, as the screen of CPT-24.8 shows them.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use comptoir_assistant::testing::InMemoryKeyStore;
use comptoir_assistant::{PhotoPreparation, PhotoUnreadable, PreparedPhoto};
use comptoir_lib::commands::{
    PhotoReader, cancel_photo_reading_inner, forgotten_once_created, read_photo_reading_inner,
    read_reading_photo_inner, start_photo_reading_inner,
};
use comptoir_lib::contract::{ErrorDto, PhotoGiven, PhotoReading, ReadingFailureKind};
use comptoir_lib::photo_reading::failure_shown;
use comptoir_profitability::testing::an_appliance;
use comptoir_recipes::{
    ApplianceAsRead, LineAsRead, NamesKnown, PhotoShows, ReadAndProposed, ReadingFailure,
    RecipeSheetReading, SheetAsRead, StepAsRead, TimeAsRead,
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
            name: ReadAndProposed::as_written(written),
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
        name: ReadAndProposed::as_written("Cake citron pavot"),
        r#yield: Some("Pour 2 cakes".to_string()),
        category: None,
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
        sheet.name = ReadAndProposed::as_written(&format!("Fiche {number}"));
        Ok(sheet)
    }
}

/// A fictional photo, in base 64.
fn a_photo() -> PhotoGiven {
    PhotoGiven::Bytes {
        base64: "ZXhlbXBsZSBkZSBwaG90bw==".to_string(),
        name: Some("fiche-cake.heic".to_string()),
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
async fn cpt_24_9_the_draft_is_forgotten_once_its_recipe_is_created_and_kept_after_a_refusal() {
    let reader = reader();
    start(&reader, &a_key(), a_photo()).await.expect("started");
    until_asked(&reader, 1).await;
    reader.reading.release();
    once_ended(&reader).await;

    let refused = forgotten_once_created(&reader, Err::<(), _>("refused"));
    let held_after_the_refusal = read_photo_reading_inner(&reader);
    let created = forgotten_once_created(&reader, Ok::<_, &str>("created"));

    assert_eq!(refused, Err("refused"));
    assert!(matches!(
        held_after_the_refusal,
        PhotoReading::Drafted { .. }
    ));
    assert_eq!(created, Ok("created"));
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
        shown: failure_shown(ReadingFailure::KeyMissing),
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
            name: None,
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
            reason: ReadingFailureKind::PhotoUnreadable,
            shown: failure_shown(ReadingFailure::PhotoUnreadable),
        }
    );
    assert_eq!(read_reading_photo_inner(&reader), None);
}

#[tokio::test]
async fn cpt_24_8_the_photo_made_ready_is_shown_with_its_name_until_another_starts() {
    let reader = reader();
    let keys = a_key();

    start(&reader, &keys, a_photo()).await.expect("started");
    until_asked(&reader, 1).await;

    let photo = read_reading_photo_inner(&reader).expect("the photo made ready");
    assert_eq!(photo.name.as_deref(), Some("fiche-cake.heic"));
    assert_eq!(photo.jpeg, "ZXhlbXBsZSBkZSBwaG90bw==");
    cancel_photo_reading_inner(&reader);
    assert_eq!(read_reading_photo_inner(&reader), None);
    reader.reading.release();
}

#[tokio::test]
async fn cpt_24_8_a_photo_chosen_is_named_by_its_file() {
    let reader = reader();
    let folder = std::env::temp_dir().join(format!("comptoir-photo-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("fiche-tarte.jpg");
    std::fs::write(&file, b"exemple de photo").expect("a fictional photo");

    start(
        &reader,
        &a_key(),
        PhotoGiven::Path {
            path: file.to_string_lossy().into_owned(),
        },
    )
    .await
    .expect("started");
    until_asked(&reader, 1).await;

    let photo = read_reading_photo_inner(&reader).expect("the photo made ready");
    assert_eq!(photo.name.as_deref(), Some("fiche-tarte.jpg"));
    reader.reading.release();
    std::fs::remove_dir_all(&folder).expect("removed");
}

#[test]
fn cpt_24_8_ac3_each_failure_is_said_in_the_words_of_the_mockup() {
    let said = |failure| {
        let shown = failure_shown(failure);
        (shown.title, shown.hint)
    };

    assert_eq!(
        said(ReadingFailure::ProviderUnreachable),
        (
            "Pas de réseau.".to_string(),
            "La photo n'est pas partie. Rien n'a été lu ni créé.".to_string()
        )
    );
    assert_eq!(
        said(ReadingFailure::KeyRefused).0,
        "Clé refusée par Anthropic."
    );
    assert_eq!(
        said(ReadingFailure::NoCredit).0,
        "Le compte Anthropic n'a plus de crédit."
    );
    assert_eq!(
        said(ReadingFailure::NotARecipe).0,
        "Aucune recette sur cette photo."
    );
    assert_eq!(
        said(ReadingFailure::PhotoUnreadable).1,
        "JPEG, PNG, HEIC ou WebP, jusqu'à 30 Mo."
    );
}

/// A reading that keeps the names it was told and answers the brioche of CPT-11.11 at once: its
/// kneading on "batteur melangeur" for 5 minutes, its baking on "Four à sole" for 20 (examples).
#[derive(Default)]
struct BriocheReading {
    told: Mutex<Vec<NamesKnown>>,
}

impl RecipeSheetReading for BriocheReading {
    async fn read_sheet(
        &self,
        _jpeg: &[u8],
        names: &NamesKnown,
    ) -> Result<SheetAsRead, ReadingFailure> {
        self.told.lock().expect("the names").push(names.clone());
        let on = |text: &str, name: &str, minutes: i64| StepAsRead {
            text: ReadAndProposed::as_written(text),
            appliance: Some(ApplianceAsRead {
                name: name.to_string(),
                time: TimeAsRead {
                    written: format!("{minutes} min"),
                    minutes,
                },
            }),
            ..StepAsRead::default()
        };
        Ok(SheetAsRead {
            steps: vec![
                on("Pétrir 5 min.", "batteur melangeur", 5),
                on("Cuire 20 min.", "Four à sole", 20),
            ],
            ..the_cake_of_the_mockup()
        })
    }
}

/// What the reading of the brioche was told and the appliance of each step of its draft, its
/// name and its identifier, on the station given.
async fn the_brioche_read_on(station: &Station) -> (NamesKnown, Vec<(String, Option<String>)>) {
    let reader = PhotoReader::new(JourneysPreparation, BriocheReading::default());
    start_photo_reading_inner(&reader, &a_key(), &station.ports(), a_photo())
        .await
        .expect("started");
    let mut standing = read_photo_reading_inner(&reader);
    for _ in 0..200 {
        if standing != PhotoReading::Reading {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
        standing = read_photo_reading_inner(&reader);
    }
    let PhotoReading::Drafted { draft } = standing else {
        panic!("a draft: {standing:?}");
    };
    let told = reader.reading.told.lock().expect("the names").clone();
    let [names] = told.as_slice() else {
        panic!("one reading: {told:?}");
    };
    let appliances = draft
        .steps
        .iter()
        .filter_map(|step| step.appliance.as_ref())
        .map(|appliance| (appliance.name.clone(), appliance.appliance_id.clone()))
        .collect();
    (names.clone(), appliances)
}

#[tokio::test]
async fn cpt_11_11_ac1_the_reading_is_told_the_names_of_the_appliances_and_a_step_uses_the_one_it_names()
 {
    let mixer = uuid::Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0402);
    let station = Kept::default()
        .holding_appliance(an_appliance().named("Four ventilé").build())
        .holding_appliance(
            an_appliance()
                .with_id(mixer.into())
                .named("Batteur mélangeur")
                .build(),
        )
        .on("2026-12-06");

    let (names, appliances) = the_brioche_read_on(&station).await;

    assert_eq!(
        names.appliances,
        vec!["Batteur mélangeur".to_string(), "Four ventilé".to_string()]
    );
    assert_eq!(
        appliances,
        vec![
            ("Batteur mélangeur".to_string(), Some(mixer.to_string())),
            ("Four à sole".to_string(), None),
        ]
    );
}

#[tokio::test]
async fn cpt_11_11_ac4_a_venue_without_an_appliance_tells_none_and_every_name_read_stays_alone() {
    let (names, appliances) = the_brioche_read_on(&station()).await;

    assert!(names.appliances.is_empty());
    assert_eq!(
        appliances,
        vec![
            ("Batteur melangeur".to_string(), None),
            ("Four à sole".to_string(), None),
        ]
    );
}
