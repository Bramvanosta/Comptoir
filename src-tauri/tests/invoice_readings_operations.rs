//! The reading of the invoices on the commands (CPT-29.13), on the example data loaded into a
//! SQLite of the test helper, at the set's today: the files given by their bytes, read one at a
//! time off the thread of the window, waiting for the network, read again at a start, never sent
//! twice at once, and the list of the invoices with its words. The reading of a file is played by
//! a double that answers EX-2041 of the set, held until the test releases it when it asks so, and
//! keeps each message answered in the ledger of the database before the invoice names it, as the
//! adapter of Anthropic's API does. No request reaches a provider and no key is read. Every
//! number, name and figure is an example of a fictional pastry shop.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::DateTime;
use comptoir_assistant::{ReadingLedger, ReadingTaken, keep_reading};
use comptoir_example_data::{example_data, invoice_files, supplier_id};
use comptoir_journal::StationId;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    ChosenInvoiceFiles, InvoiceFilesPanel, choose_invoice_files_inner, list_invoices_inner,
    read_invoice_files_inner, read_invoice_inner, retry_invoice_reading_inner,
};
use comptoir_lib::contract::{
    ErrorDto, InvoiceFileGiven, InvoiceFilter, RefusedFile, ShownInvoice, ShownInvoiceRead,
    ShownInvoiceState, ShownInvoices,
};
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::import::{ImportDialogs, import_from_the_menu};
use comptoir_lib::invoice_reading::{InvoiceReadings, NETWORK_WAIT_INTERVAL};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::{VatOfTheVenue, VenueMakingPorts};
use comptoir_purchasing::{
    Invoice, InvoiceFile, InvoiceFileRead, InvoiceFileReading, InvoiceListing, InvoiceNamesKnown,
    InvoiceReadingFailure, ReadingByAi,
};
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;
use tokio::sync::Semaphore;
use uuid::Uuid;

/// What a fictional file holds for the double to read no invoice in it.
const NOT_AN_INVOICE: &[u8] = b"pas-une-facture";

/// What each message answered costs, in millionths of a dollar: an example.
const COST_OF_A_READING: u64 = 21_400;

/// The reading of a file as the test plays it: EX-2041 of the set, or no invoice for a file that
/// holds `NOT_AN_INVOICE`, each message answered kept in the ledger first; the provider
/// unreachable while the network is off, nothing kept; held until the test releases it while
/// `held`. It counts the messages it was asked, and the most that were out at once.
struct TestReading {
    ledger: SqliteReadingLedger,
    network: AtomicBool,
    held: AtomicBool,
    released: Semaphore,
    asked: AtomicUsize,
    out: AtomicUsize,
    most_out: AtomicUsize,
}

impl TestReading {
    fn release(&self, count: usize) {
        self.released.add_permits(count);
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    fn most_out(&self) -> usize {
        self.most_out.load(Ordering::SeqCst)
    }

    fn network(&self, on: bool) {
        self.network.store(on, Ordering::SeqCst);
    }

    /// Keeps a message answered in the ledger, as the adapter does, and gives it to the invoice.
    async fn kept(&self) -> Option<ReadingByAi> {
        let taken = ReadingTaken {
            model: "modele-exemple",
            input_tokens: 1_000,
            output_tokens: 200,
            cost: COST_OF_A_READING,
        };
        let reading = keep_reading(&self.ledger, &SystemClock, &UuidV7Generator, taken)
            .await
            .expect("the reading kept in the ledger");
        Some(ReadingByAi {
            id: reading.id,
            cost: reading.cost,
        })
    }
}

impl InvoiceFileReading for TestReading {
    async fn read_invoice_file(
        &self,
        file: &InvoiceFile,
        _names: &InvoiceNamesKnown,
    ) -> InvoiceFileRead {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let out = self.out.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_out.fetch_max(out, Ordering::SeqCst);
        let reachable = self.network.load(Ordering::SeqCst);
        if self.held.load(Ordering::SeqCst) {
            let permit = self.released.acquire().await.expect("the reading released");
            permit.forget();
        }
        let read = if !reachable {
            InvoiceFileRead {
                answer: Err(InvoiceReadingFailure::ProviderUnreachable),
                reading: None,
            }
        } else if file
            .bytes()
            .windows(NOT_AN_INVOICE.len())
            .any(|part| part == NOT_AN_INVOICE)
        {
            InvoiceFileRead {
                answer: Err(InvoiceReadingFailure::NotAnInvoice),
                reading: self.kept().await,
            }
        } else {
            InvoiceFileRead {
                answer: Ok(the_invoice_to_read_as_read(&example_data())),
                reading: self.kept().await,
            }
        };
        self.out.fetch_sub(1, Ordering::SeqCst);
        read
    }
}

/// The example data loaded on a database of its own, Purchasing of the person at the station on
/// it at the set's today, and the readings of its invoices.
struct Loaded {
    database: TestDatabase,
    station: StationId,
    purchasing: Purchasing,
    readings: InvoiceReadings<TestReading>,
    chosen: ChosenInvoiceFiles,
}

impl Loaded {
    async fn new() -> Self {
        let database = TestDatabase::new().await;
        let station: StationId = database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let set = example_data();
        load_example_data(database.database(), station, &set)
            .await
            .expect("the example data");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database.database())
            .await
            .expect("a noon");
        let purchasing = Purchasing::of_the_person_at_the_station(
            database.database(),
            station,
            clock,
            Arc::new(UuidV7Generator),
            station_time,
        );
        let readings = Self::readings_on(&database, station, false).await;
        Self {
            database,
            station,
            purchasing,
            readings,
            chosen: ChosenInvoiceFiles::default(),
        }
    }

    /// The readings of the station as the application composes them at a start, through a
    /// reading of the test, held or not.
    async fn readings_on(
        database: &TestDatabase,
        station: StationId,
        held: bool,
    ) -> InvoiceReadings<TestReading> {
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(example_data().today), SystemClock, database.database())
            .await
            .expect("a noon");
        let reading = TestReading {
            ledger: SqliteReadingLedger::on(database.database()),
            network: AtomicBool::new(true),
            held: AtomicBool::new(held),
            released: Semaphore::new(0),
            asked: AtomicUsize::new(0),
            out: AtomicUsize::new(0),
            most_out: AtomicUsize::new(0),
        };
        InvoiceReadings::on(
            database.database(),
            station,
            clock,
            Arc::new(UuidV7Generator),
            station_time,
            reading,
        )
    }

    fn hold(&self) {
        self.readings.reading().held.store(true, Ordering::SeqCst);
    }

    async fn list(&self, filter: InvoiceFilter) -> ShownInvoices {
        let ports = self.purchasing.ports().await;
        list_invoices_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            filter,
        )
        .await
        .expect("the list")
    }

    async fn every_invoice(&self) -> ShownInvoices {
        self.list(InvoiceFilter {
            supplier_id: None,
            search: String::new(),
        })
        .await
    }

    async fn row(&self, id: Uuid) -> ShownInvoice {
        let list = self.every_invoice().await;
        list.invoices
            .into_iter()
            .find(|invoice| invoice.id == id)
            .expect("the row of the invoice")
    }

    /// The screen of an invoice, as `read_invoice` answers it.
    async fn read(&self, id: Uuid) -> ShownInvoiceRead {
        let ports = self.purchasing.ports().await;
        read_invoice_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            &SqliteReadingLedger::on(self.database.database()),
            ports.station_time,
            id,
        )
        .await
        .expect("the invoice read")
    }

    async fn invoice(&self, id: Uuid) -> Invoice {
        let ports = self.purchasing.ports().await;
        ports
            .unit
            .find_invoice(id.into())
            .await
            .expect("the invoice")
            .expect("an invoice kept")
    }

    async fn readings_in_the_ledger(&self) -> usize {
        let ledger = SqliteReadingLedger::on(self.database.database());
        let since = DateTime::from_timestamp(0, 0).expect("the epoch");
        ledger
            .readings_since(since)
            .await
            .expect("the ledger")
            .len()
    }

    /// The files chosen in the open panel.
    async fn choose(&self, paths: Vec<std::path::PathBuf>) {
        choose_invoice_files_inner(&Panel(Some(paths)), &self.chosen)
            .await
            .expect("the files chosen");
    }

    async fn give(&self, files: Vec<InvoiceFileGiven>) -> Result<Vec<Uuid>, ErrorDto> {
        read_invoice_files_inner(&self.readings, &self.chosen, files).await
    }
}

/// The PDF of EX-2041 as the window gives a file dropped: its bytes in base 64 and its name.
fn the_pdf_of_ex_2041() -> InvoiceFileGiven {
    let name = example_data().invoice_to_read.file_name;
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == name)
        .expect("the file of EX-2041");
    InvoiceFileGiven::Bytes {
        base64: BASE64.encode(file.bytes),
        name: name.to_string(),
    }
}

/// A fictional photo from the iPhone, a JPEG by its first bytes, holding `marks`.
fn a_photo(name: &str, marks: &[u8]) -> InvoiceFileGiven {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
    bytes.extend_from_slice(b"photo exemple d'une facture ");
    bytes.extend_from_slice(marks);
    InvoiceFileGiven::Bytes {
        base64: BASE64.encode(bytes),
        name: name.to_string(),
    }
}

/// Waits, as a screen asks every few milliseconds, until no invoice is read.
async fn once_read(readings: &InvoiceReadings<TestReading>) {
    for _ in 0..400 {
        if !readings.is_reading() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the readings never ended")
}

/// Waits until the reading was asked `count` messages.
async fn until_asked(readings: &InvoiceReadings<TestReading>, count: usize) {
    for _ in 0..400 {
        if readings.reading().asked() >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the reading was never asked {count} messages")
}

/// What a row says, as the screen shows it: its title, its supplier, its date, its lines, its
/// amount and its state.
fn said(row: &ShownInvoice) -> [Option<&str>; 6] {
    [
        Some(row.title.as_str()),
        row.supplier_shown.as_deref(),
        row.date_shown.as_deref(),
        row.lines_shown.as_deref(),
        row.amount_shown.as_deref(),
        Some(row.state_shown.as_str()),
    ]
}

#[tokio::test]
async fn ac1_the_pdf_and_a_photo_say_under_way_then_ex_2041_to_review_with_its_line_to_link() {
    let loaded = Loaded::new().await;
    loaded.hold();
    let mut watch = loaded
        .database
        .database()
        .watch_the_changes()
        .await
        .expect("the watch");

    let given = loaded
        .give(vec![the_pdf_of_ex_2041(), a_photo("IMG_0412.HEIC", b"")])
        .await
        .expect("the files given");
    let at_once = loaded.every_invoice().await;

    assert_eq!(given.len(), 2);
    let first: Vec<_> = at_once.invoices[..2]
        .iter()
        .map(|row| (row.id, row.state, row.state_shown.as_str(), row.is_a_photo))
        .collect();
    let mut expected = vec![
        (
            given[0],
            ShownInvoiceState::ToRead,
            "Lecture en cours",
            false,
        ),
        (
            given[1],
            ShownInvoiceState::ToRead,
            "Lecture en cours",
            true,
        ),
    ];
    let mut first_sorted = first.clone();
    first_sorted.sort_by_key(|row| row.0);
    expected.sort_by_key(|row| row.0);
    assert_eq!(first_sorted, expected);
    let titles: HashMap<Uuid, String> = at_once
        .invoices
        .iter()
        .map(|row| (row.id, row.title.clone()))
        .collect();
    assert_eq!(titles[&given[0]], "EX-2041.pdf");
    // As the mockup draws a photo not read yet, by the day it came (G-29.13-1, closed).
    assert_eq!(titles[&given[1]], "Photo du 30 nov.");
    let dates: Vec<_> = at_once.invoices[..2]
        .iter()
        .map(|row| row.date_shown.as_deref())
        .collect();
    assert_eq!(dates, [Some("30 nov. 2026"), Some("30 nov. 2026")]);
    // Its screen, opened while its reading is out, says so too (Recette 0.3.0-rc.1, CPT-12).
    for id in &given {
        assert_eq!(loaded.read(*id).await.subtitle, "Lecture en cours");
    }

    loaded.readings.reading().release(2);
    once_read(&loaded.readings).await;
    let read = loaded.every_invoice().await;

    for id in &given {
        let row = loaded.row(*id).await;
        assert_eq!(
            said(&row),
            [
                Some("EX-2041"),
                Some("Laiterie exemple"),
                Some("28 nov. 2026"),
                Some("4"),
                Some("126,10\u{A0}€"),
                Some("À relire, 1 ligne à relier"),
            ]
        );
        assert_eq!(row.state, ShownInvoiceState::ToReview);
        assert_eq!(row.hint_shown, None);
        let invoice = loaded.invoice(*id).await;
        assert_eq!(invoice.cost(), COST_OF_A_READING, "its reading kept first");
    }
    assert_eq!(read.subtitle, "Novembre, 8 factures, 2 à relire");
    assert_eq!(read.amount_heading, "Montant HT");
    assert!(
        watch.has_changed().await.expect("the look"),
        "comptoir:data-changed is sent once the database changed"
    );
    assert_eq!(loaded.readings.reading().asked(), 2);
    assert_eq!(loaded.readings.reading().most_out(), 1, "one at a time");
    assert_eq!(loaded.readings_in_the_ledger().await, 2);
}

#[tokio::test]
async fn ac2_a_file_read_without_the_network_waits_then_is_read_when_a_minute_passes() {
    let loaded = Loaded::new().await;
    loaded.readings.reading().network(false);

    let given = loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    once_read(&loaded.readings).await;
    let waiting = loaded.row(given[0]).await;

    assert_eq!(waiting.state, ShownInvoiceState::WaitingForTheNetwork);
    assert_eq!(waiting.state_shown, "Attend le réseau");
    assert!(waiting.can_retry);
    assert_eq!(waiting.title, "EX-2041.pdf");
    assert_eq!(loaded.readings_in_the_ledger().await, 0, "nothing billed");
    assert_eq!(NETWORK_WAIT_INTERVAL, Duration::from_secs(60));

    loaded.readings.reading().network(true);
    let minute = tokio::spawn(
        loaded
            .readings
            .clone()
            .wait_for_the_network(Duration::from_millis(20)),
    );
    until_asked(&loaded.readings, 2).await;
    once_read(&loaded.readings).await;
    minute.abort();

    let read = loaded.row(given[0]).await;
    assert_eq!(read.state, ShownInvoiceState::ToReview);
    assert_eq!(read.state_shown, "À relire, 1 ligne à relier");
}

#[tokio::test]
async fn ac2_a_file_waiting_for_the_network_is_read_when_reessayer_asks_it() {
    let loaded = Loaded::new().await;
    loaded.readings.reading().network(false);
    let given = loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    once_read(&loaded.readings).await;
    loaded.readings.reading().network(true);

    retry_invoice_reading_inner(&loaded.readings, given[0])
        .await
        .expect("read again");
    once_read(&loaded.readings).await;

    assert_eq!(
        loaded.row(given[0]).await.state,
        ShownInvoiceState::ToReview
    );
    let again = retry_invoice_reading_inner(&loaded.readings, given[0]).await;
    let unknown = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01);
    let none = retry_invoice_reading_inner(&loaded.readings, unknown).await;
    assert_eq!(
        again,
        Err(ErrorDto::InvoiceReadAlready {
            message: "The invoice is read already.".to_string()
        })
    );
    assert_eq!(
        none,
        Err(ErrorDto::UnknownInvoice {
            message: format!("No invoice has the identifier {unknown}.")
        })
    );
}

#[tokio::test]
async fn ac2_a_reading_cut_by_quitting_is_read_again_at_the_next_start_and_no_invoice_shown_none() {
    let loaded = Loaded::new().await;
    loaded
        .give(vec![a_photo("photo-exemple.jpg", NOT_AN_INVOICE)])
        .await
        .expect("a photo given");
    once_read(&loaded.readings).await;
    loaded.hold();
    let cut = loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    until_asked(&loaded.readings, 2).await;
    // The application quits while the reading is out: its answer never comes.

    let next_start = Loaded::readings_on(&loaded.database, loaded.station, false).await;
    next_start
        .read_again_at_start()
        .await
        .expect("read again at the start");
    once_read(&next_start).await;

    assert_eq!(loaded.row(cut[0]).await.state, ShownInvoiceState::ToReview);
    assert_eq!(
        next_start.reading().asked(),
        1,
        "the file that shows no invoice is not sent again"
    );
}

#[tokio::test]
async fn ac2_a_file_that_shows_no_invoice_says_so_and_nothing_is_matched() {
    let loaded = Loaded::new().await;

    let given = loaded
        .give(vec![a_photo("photo-exemple.jpg", NOT_AN_INVOICE)])
        .await
        .expect("a photo given");
    once_read(&loaded.readings).await;
    let row = loaded.row(given[0]).await;

    assert_eq!(row.state, ShownInvoiceState::Failed);
    assert_eq!(row.state_shown, "Aucune facture dans ce fichier.");
    assert_eq!(row.hint_shown.as_deref(), Some("Choisis un autre fichier."));
    assert!(!row.can_retry);
    assert_eq!(
        said(&row)[1..5],
        [None, Some("30 nov. 2026"), None, None],
        "nothing read, nothing matched: the day it came"
    );
    assert_eq!(row.title, "Photo du 30 nov.");
    let invoice = loaded.invoice(given[0]).await;
    assert!(invoice.lines().is_empty());
    assert_eq!(invoice.supplier_id(), None);
    assert_eq!(
        invoice.cost(),
        COST_OF_A_READING,
        "the message was answered"
    );
}

#[tokio::test]
async fn ac2b_an_invoice_asked_again_while_its_reading_is_out_is_not_sent_twice() {
    let loaded = Loaded::new().await;
    loaded.hold();
    let given = loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    until_asked(&loaded.readings, 1).await;

    retry_invoice_reading_inner(&loaded.readings, given[0])
        .await
        .expect("asked again");
    loaded
        .readings
        .read_again_those_waiting()
        .await
        .expect("the minute of the network");
    loaded
        .readings
        .read_again_at_start()
        .await
        .expect("a start");
    tokio::time::sleep(Duration::from_millis(50)).await;

    assert_eq!(loaded.readings.reading().asked(), 1, "nothing more sent");
    loaded.readings.reading().release(3);
    once_read(&loaded.readings).await;
    assert_eq!(
        loaded.readings.reading().asked(),
        1,
        "read already, it is not read again"
    );
    assert_eq!(loaded.invoice(given[0]).await.readings().len(), 1);
    assert_eq!(loaded.readings_in_the_ledger().await, 1);
}

#[tokio::test]
async fn ac2b_an_invoice_still_to_read_once_its_reading_ends_is_read_again_after_it() {
    let loaded = Loaded::new().await;
    loaded.hold();
    loaded.readings.reading().network(false);
    let given = loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    until_asked(&loaded.readings, 1).await;

    retry_invoice_reading_inner(&loaded.readings, given[0])
        .await
        .expect("asked again");
    loaded.readings.reading().network(true);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(loaded.readings.reading().asked(), 1, "nothing more sent");
    loaded.readings.reading().release(2);
    once_read(&loaded.readings).await;

    assert_eq!(loaded.readings.reading().asked(), 2);
    assert_eq!(loaded.readings.reading().most_out(), 1);
    assert_eq!(
        loaded.row(given[0]).await.state,
        ShownInvoiceState::ToReview
    );
    assert_eq!(loaded.invoice(given[0]).await.readings().len(), 1);
    assert_eq!(loaded.readings_in_the_ledger().await, 1);
}

#[tokio::test]
async fn ac3_the_list_of_the_example_data_says_ex_2033_recorded_and_filters_by_supplier_and_search()
{
    let loaded = Loaded::new().await;

    let every = loaded.every_invoice().await;
    let of_primeur = loaded
        .list(InvoiceFilter {
            supplier_id: Some(supplier_id::PRIMEUR),
            search: String::new(),
        })
        .await;
    let delivery = loaded
        .list(InvoiceFilter {
            supplier_id: None,
            search: "livraison".to_string(),
        })
        .await;

    assert_eq!(every.invoices.len(), 10);
    assert_eq!(every.subtitle, "Novembre, 6 factures");
    let ex_2033 = every
        .invoices
        .iter()
        .find(|row| row.title == "EX-2033")
        .expect("EX-2033");
    assert_eq!(
        said(ex_2033),
        [
            Some("EX-2033"),
            Some("Laiterie exemple"),
            Some("17 nov. 2026"),
            Some("3"),
            Some("122,50\u{A0}€"),
            Some("Enregistrée"),
        ]
    );
    assert_eq!(ex_2033.state, ShownInvoiceState::Recorded);
    let titles = |list: &ShownInvoices| -> Vec<String> {
        list.invoices.iter().map(|row| row.title.clone()).collect()
    };
    assert_eq!(titles(&of_primeur), ["PR-0898"]);
    assert_eq!(titles(&delivery), ["EX-2033"]);
}

/// An open panel that answers as it is told.
struct Panel(Option<Vec<std::path::PathBuf>>);

impl InvoiceFilesPanel for Panel {
    async fn chosen_files(&self) -> Option<Vec<std::path::PathBuf>> {
        self.0.clone()
    }
}

#[tokio::test]
async fn ac4_bytes_that_are_no_pdf_and_no_image_are_refused_and_nothing_is_added() {
    let loaded = Loaded::new().await;
    let text = InvoiceFileGiven::Bytes {
        base64: BASE64.encode(b"un texte exemple, ni PDF ni image"),
        name: "notes-exemple.txt".to_string(),
    };

    let refused = loaded.give(vec![the_pdf_of_ex_2041(), text]).await;

    assert_eq!(
        refused,
        Err(ErrorDto::FileUnreadable {
            message:
                "Ce fichier ne peut pas être lu comme une facture\u{202f}: ce n'est ni un PDF \
                      ni une photo en JPEG, PNG, HEIC ou WebP."
                    .to_string(),
            data: RefusedFile {
                name: "notes-exemple.txt".to_string(),
            },
        })
    );
    assert_eq!(loaded.every_invoice().await.invoices.len(), 10);
    assert_eq!(loaded.readings.reading().asked(), 0);
}

#[tokio::test]
async fn ac4_the_open_panel_cancelled_answers_none_and_files_chosen_their_paths() {
    let files = ChosenInvoiceFiles::default();
    let cancelled = choose_invoice_files_inner(&Panel(None), &files).await;
    let nothing = choose_invoice_files_inner(&Panel(Some(Vec::new())), &files).await;
    let chosen = choose_invoice_files_inner(
        &Panel(Some(vec![
            "/Exemple/EX-2041.pdf".into(),
            "/Exemple/IMG_0412.HEIC".into(),
        ])),
        &files,
    )
    .await;

    assert_eq!(cancelled, Ok(None));
    assert_eq!(nothing, Ok(None));
    assert_eq!(
        chosen,
        Ok(Some(vec![
            "/Exemple/EX-2041.pdf".to_string(),
            "/Exemple/IMG_0412.HEIC".to_string(),
        ]))
    );
}

#[tokio::test]
async fn ac4_a_file_given_by_its_path_is_read_and_one_that_cannot_be_opened_is_refused() {
    let loaded = Loaded::new().await;
    let folder = tempfile::TempDir::new().expect("a folder");
    let path = folder.path().join("EX-2041.pdf");
    let name = example_data().invoice_to_read.file_name;
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == name)
        .expect("the file of EX-2041");
    std::fs::write(&path, file.bytes).expect("the file written");
    let missing = folder.path().join("absente-exemple.pdf");
    loaded.choose(vec![path.clone(), missing.clone()]).await;

    let refused = loaded
        .give(vec![InvoiceFileGiven::Path {
            path: missing.to_string_lossy().into_owned(),
        }])
        .await;
    let given = loaded
        .give(vec![InvoiceFileGiven::Path {
            path: path.to_string_lossy().into_owned(),
        }])
        .await
        .expect("the file given");
    once_read(&loaded.readings).await;

    assert_eq!(
        refused,
        Err(ErrorDto::FileUnreadable {
            message: "Ce fichier ne peut pas être lu comme une facture\u{202f}: il ne s'ouvre pas."
                .to_string(),
            data: RefusedFile {
                name: "absente-exemple.pdf".to_string(),
            },
        })
    );
    let row = loaded.row(given[0]).await;
    assert_eq!(row.state, ShownInvoiceState::ToReview);
}

#[tokio::test]
async fn ac2b_an_invoice_whose_reading_out_shows_no_invoice_is_sent_once_whatever_asks_it_again() {
    let loaded = Loaded::new().await;
    loaded.hold();
    let given = loaded
        .give(vec![a_photo("photo-exemple.jpg", NOT_AN_INVOICE)])
        .await
        .expect("a photo given");
    until_asked(&loaded.readings, 1).await;

    loaded
        .readings
        .read_again_those_waiting()
        .await
        .expect("the minute of the network");
    let retried = retry_invoice_reading_inner(&loaded.readings, given[0]).await;
    loaded.readings.reading().release(2);
    once_read(&loaded.readings).await;
    let after = retry_invoice_reading_inner(&loaded.readings, given[0]).await;
    loaded
        .readings
        .read_again_those_waiting()
        .await
        .expect("the minute of the network");
    loaded
        .readings
        .read_again_at_start()
        .await
        .expect("a start");
    once_read(&loaded.readings).await;

    assert_eq!(retried, Ok(()), "asked while its reading is out");
    assert_eq!(
        loaded.readings.reading().asked(),
        1,
        "one message, billed once"
    );
    assert_eq!(loaded.invoice(given[0]).await.readings().len(), 1);
    assert_eq!(loaded.readings_in_the_ledger().await, 1);
    assert_eq!(
        after,
        Err(ErrorDto::InvoiceReadAlready {
            message: "The invoice is read already: its file shows no invoice to read, choose \
                      another file."
                .to_string()
        })
    );
}

#[tokio::test]
async fn ac4_bytes_or_a_file_of_more_than_30_mb_are_refused_before_they_are_read() {
    let loaded = Loaded::new().await;
    let folder = tempfile::TempDir::new().expect("a folder");
    // A file of 30 MiB and a byte, which the test may not read: only its size can refuse it.
    let large = folder.path().join("scan-exemple.pdf");
    let file = std::fs::File::create(&large).expect("the file");
    file.set_len(30 * 1024 * 1024 + 1).expect("its size");
    drop(file);
    std::fs::set_permissions(&large, std::os::unix::fs::PermissionsExt::from_mode(0o000))
        .expect("the file unreadable");
    loaded.choose(vec![large.clone()]).await;
    // Characters that are no base 64, one more than 30 MiB of base 64 holds: refused by their
    // length before they are decoded.
    let too_long = InvoiceFileGiven::Bytes {
        base64: "!".repeat((30 * 1024 * 1024usize).div_ceil(3) * 4 + 1),
        name: "photo-exemple.jpg".to_string(),
    };

    let by_its_path = loaded
        .give(vec![InvoiceFileGiven::Path {
            path: large.to_string_lossy().into_owned(),
        }])
        .await;
    let by_its_bytes = loaded.give(vec![too_long]).await;

    let too_large = |name: &str| {
        Err(ErrorDto::FileUnreadable {
            message:
                "Ce fichier ne peut pas être lu comme une facture\u{202f}: il dépasse 30\u{a0}Mo."
                    .to_string(),
            data: RefusedFile {
                name: name.to_string(),
            },
        })
    };
    assert_eq!(by_its_path, too_large("scan-exemple.pdf"));
    assert_eq!(by_its_bytes, too_large("photo-exemple.jpg"));
    assert_eq!(loaded.every_invoice().await.invoices.len(), 10);
}

#[tokio::test]
async fn ac4_a_path_the_open_panel_did_not_give_is_refused_and_one_it_gave_is_read_once() {
    let loaded = Loaded::new().await;
    let folder = tempfile::TempDir::new().expect("a folder");
    let path = folder.path().join("EX-2041.pdf");
    let name = example_data().invoice_to_read.file_name;
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == name)
        .expect("the file of EX-2041");
    std::fs::write(&path, file.bytes).expect("the file written");
    let by_its_path = || {
        vec![InvoiceFileGiven::Path {
            path: path.to_string_lossy().into_owned(),
        }]
    };
    let not_chosen = || {
        Err(ErrorDto::invalid_input(
            "files",
            "a path is read only once chosen in the open panel",
        ))
    };

    let before = loaded.give(by_its_path()).await;
    loaded.choose(vec![path.clone()]).await;
    let chosen = loaded.give(by_its_path()).await;
    let again = loaded.give(by_its_path()).await;
    once_read(&loaded.readings).await;

    assert_eq!(before, not_chosen());
    assert_eq!(chosen.map(|ids| ids.len()), Ok(1));
    assert_eq!(again, not_chosen(), "a path chosen is given once");
    assert_eq!(loaded.every_invoice().await.invoices.len(), 11);
}

#[tokio::test]
async fn ac4_files_given_together_are_added_all_or_none_when_the_second_of_three_fails() {
    let loaded = Loaded::new().await;
    // The table refuses the second file: the unit adds none of the three.
    sqlx::query(
        "CREATE TRIGGER the_second_file_refused BEFORE INSERT ON invoice \
         WHEN NEW.file_name = 'photo-2.jpg' BEGIN SELECT RAISE(ABORT, 'refused'); END",
    )
    .execute(loaded.database.pool())
    .await
    .expect("the trigger");

    let given = loaded
        .give(vec![
            a_photo("photo-1.jpg", b""),
            a_photo("photo-2.jpg", b""),
            a_photo("photo-3.jpg", b""),
        ])
        .await;
    tokio::time::sleep(Duration::from_millis(50)).await;

    assert!(matches!(given, Err(ErrorDto::Database { .. })), "{given:?}");
    assert_eq!(loaded.every_invoice().await.invoices.len(), 10);
    assert_eq!(loaded.readings.reading().asked(), 0);
}

/// The dialogs of an import as a person answers them: the file given, the replacing confirmed.
struct Confirming(PathBuf);

impl ImportDialogs for Confirming {
    async fn ask_file(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    async fn confirm_replacing(&self, _: &str) -> bool {
        true
    }

    fn say_refused(&self, reason: &str) {
        panic!("the file was refused: {reason}");
    }

    fn reload(&self) {}
}

/// CPT-29.10: the invoices to read are read in one statement on the invoices to read alone, in the
/// order their files came, whatever the invoices read and recorded: the ten of the set are never
/// read again, a photo waiting for the network and one that shows no invoice are, each with why
/// its reading failed.
#[tokio::test]
async fn the_invoices_to_read_are_those_not_read_yet_alone_in_the_order_they_came() {
    let loaded = Loaded::new().await;
    loaded
        .give(vec![a_photo("photo-exemple.jpg", NOT_AN_INVOICE)])
        .await
        .expect("a photo given");
    once_read(&loaded.readings).await;
    loaded.readings.reading().network(false);
    loaded
        .give(vec![the_pdf_of_ex_2041()])
        .await
        .expect("the file given");
    once_read(&loaded.readings).await;
    let ports = loaded.purchasing.ports().await;

    let to_read = ports.unit.invoices_to_read().await.expect("the invoices");

    let failures: Vec<Option<InvoiceReadingFailure>> =
        to_read.iter().map(|(_, failure)| *failure).collect();
    assert_eq!(
        failures,
        [
            Some(InvoiceReadingFailure::NotAnInvoice),
            Some(InvoiceReadingFailure::ProviderUnreachable),
        ]
    );
    assert!(to_read[0].0.to_string() < to_read[1].0.to_string());
}

/// CPT-29.10: an export holding a photo waiting for the network, imported onto a station whose
/// readings run, is read at once, not at the next start: the readings asked of the data replaced
/// are forgotten, and the photo is read once.
#[tokio::test]
async fn an_invoice_to_read_of_the_data_imported_is_read_at_once_after_the_import() {
    let exported = Loaded::new().await;
    exported.readings.reading().network(false);
    let waiting = exported
        .give(vec![a_photo("photo-exemple.jpg", b"")])
        .await
        .expect("a photo given");
    once_read(&exported.readings).await;
    let elsewhere = tempfile::TempDir::new().expect("a folder");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .database
        .database()
        .export(&file, &SystemClock, "1.2.3-exemple")
        .await
        .expect("the export");
    let station = Loaded::new().await;
    let zone = TimeZone::parse("Europe/Paris").expect("an example zone");
    let venue = VenueMakingPorts {
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7Generator),
        time_zone: &zone,
    };
    let ports = station.purchasing.ports().await;

    let imported = import_from_the_menu(
        station.database.database(),
        &Confirming(file),
        ports.station_time,
        venue,
    )
    .await;
    station
        .readings
        .read_again_after_an_import()
        .await
        .expect("read again after the import");
    once_read(&station.readings).await;

    assert!(imported);
    assert_eq!(station.readings.reading().asked(), 1);
    let read = station.row(waiting[0]).await;
    assert_eq!(read.state, ShownInvoiceState::ToReview, "{read:?}");
}

/// CPT-29.16, from the review of CPT-29.10: an import lands while invoice A of the data replaced
/// is under way, asked again besides, and invoice B waits behind it. A, out already, is sent once
/// and never again; B is never sent; the photo waiting for the network in the data imported is
/// read once, after A, never two at once. The message of A was answered and billed: its row of the
/// ledger is kept in the data imported, on no invoice, as any answer whose invoice is gone.
#[tokio::test]
async fn an_import_landing_while_a_reading_is_out_sends_the_replaced_invoices_once_at_most() {
    let exported = Loaded::new().await;
    exported.readings.reading().network(false);
    let waiting = exported
        .give(vec![a_photo("photo-exemple.jpg", b"")])
        .await
        .expect("a photo given");
    once_read(&exported.readings).await;
    let elsewhere = tempfile::TempDir::new().expect("a folder");
    let file = elsewhere.path().join("Comptoir 2026-11-30.comptoir");
    exported
        .database
        .database()
        .export(&file, &SystemClock, "1.2.3-exemple")
        .await
        .expect("the export");
    let station = Loaded::new().await;
    station.hold();
    let replaced = station
        .give(vec![
            a_photo("photo-a-exemple.jpg", b"a"),
            a_photo("photo-b-exemple.jpg", b"b"),
        ])
        .await
        .expect("two photos given");
    until_asked(&station.readings, 1).await;
    retry_invoice_reading_inner(&station.readings, replaced[0])
        .await
        .expect("A asked again while it is out");
    let zone = TimeZone::parse("Europe/Paris").expect("an example zone");
    let venue = VenueMakingPorts {
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7Generator),
        time_zone: &zone,
    };
    let ports = station.purchasing.ports().await;

    let imported = import_from_the_menu(
        station.database.database(),
        &Confirming(file),
        ports.station_time,
        venue,
    )
    .await;
    station
        .readings
        .read_again_after_an_import()
        .await
        .expect("read again after the import");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        station.readings.reading().asked(),
        1,
        "nothing sent while A is out"
    );
    station.readings.reading().release(4);
    once_read(&station.readings).await;

    assert!(imported);
    assert_eq!(
        station.readings.reading().asked(),
        2,
        "A once, B never, the photo imported once"
    );
    assert_eq!(station.readings.reading().most_out(), 1);
    let read = station.row(waiting[0]).await;
    assert_eq!(read.state, ShownInvoiceState::ToReview, "{read:?}");
    assert_eq!(station.invoice(waiting[0]).await.readings().len(), 1);
    let listed = station.every_invoice().await.invoices;
    assert_eq!(
        listed.len(),
        11,
        "the ten of the set and the photo imported"
    );
    assert!(
        listed.iter().all(|invoice| !replaced.contains(&invoice.id)),
        "A and B left with the data replaced"
    );
    assert_eq!(
        station.readings_in_the_ledger().await,
        2,
        "the answer of A, billed, kept on no invoice, and the photo's"
    );
}
