//! An invoice reviewed on the commands (CPT-29.14), on the example data loaded into a SQLite of the
//! test helper, at the set's today: EX-2041 dropped and read as its reading answers it, its reading
//! kept in the ledger with its cost; then read for its screen with every word, its first page
//! drawn by a double and its file opened by a double, its fields and lines changed, a line
//! created, its supplier created from the invoice, and the invoice discarded. No request reaches a
//! provider, no key is read and nothing is opened. Every label, number and figure is an example of
//! a fictional pastry shop. An invoice recorded (CPT-29.17): what a line's price changes, against
//! the third case of the third part of `reference-cases.md`, the recording and its refusals, the
//! source of a price and what the list of the articles says of it.

use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::{
    PhotoPreparation, PhotoUnreadable, PreparedPhoto, ReadingTaken, keep_reading,
};
use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_journal::{Actor, StationId};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{StationTime, TimeZone};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    DrawnPage, InvoiceFileOpening, InvoicePages, add_purchase_price_inner, change_invoice_inner,
    correct_invoice_line_inner, create_article_for_invoice_line_inner, create_supplier_inner,
    discard_invoice_inner, leave_invoice_line_inner, link_invoice_line_inner, list_changes_inner,
    list_invoices_inner, list_shown_articles_inner, list_shown_offers_of_article_inner,
    list_shown_purchase_prices_of_offer_inner, open_invoice_file_inner, read_invoice_inner,
    read_invoice_line_change_inner, read_invoice_line_first_offer_inner,
    read_invoice_preview_inner, read_last_price_change_of_article_inner, record_invoice_inner,
    undo_write_inner,
};
use comptoir_lib::contract::{
    ArticleFilter, ArticleOfAnInvoiceLine, ArticleType, CountedParts, ErrorDto, FirstOfferGiven,
    FirstOfferPriced, InvalidInput, InvoiceChangeGiven, InvoiceFilter, InvoiceLineCorrectionGiven,
    InvoiceLineLinkGiven, JournalQuery, JournalSource, ProposalInterpreted, ProposedKind,
    ProposedVariantShown, PurchasePriceAddition, RecipeChanged, RefusedField, ShownCheaperOffer,
    ShownInvoiceLine, ShownInvoiceLineChange, ShownInvoiceLinePrice, ShownInvoiceLineState,
    ShownInvoiceRead, ShownInvoiceRecording, ShownInvoiceState, SupplierCreation, Tone, Toned,
    TypedQuantity, UndoReason, Unit, VariantOfALinkGiven, WriteUndone,
};
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VatOfTheVenue, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, InvoiceAsRead, InvoiceId, KeepInvoiceReadingPorts,
    KeepInvoiceReadingRequest, ReadingByAi, VenueVat, add_invoice_to_read, keep_invoice_reading,
};
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// What the reading of EX-2041 cost, in millionths of a dollar: an example.
const COST_OF_A_READING: u64 = 21_400;

/// When EX-2041 was read, a quarter past nine in UTC on the set's today: 10:15 at the venue.
const READ_AT: &str = "2026-11-30T09:15:00Z";

/// The time the screens are read at, at noon on the set's today, the venue one hour ahead of UTC.
const NOON: &str = "2026-11-30T11:00:00Z";

/// A venue not subject to VAT, whose amount is the amount including VAT.
struct NotSubjectToVat;

impl VenueVat for NotSubjectToVat {
    type Error = sqlx::Error;

    async fn venue_is_subject_to_vat(&self) -> Result<bool, sqlx::Error> {
        Ok(false)
    }
}

/// A fictional picture the double draws every page as.
const DRAWN: &[u8] = b"\x89PNG\r\n\x1a\npage-exemple";

/// The page drawn by the test, the same picture for every PDF, of two pages as the double counts
/// them: the page asked, the second for any after it.
struct TestDrawing;

impl InvoicePages for TestDrawing {
    async fn page_of(&self, _pdf: &[u8], page: usize) -> Option<DrawnPage> {
        Some(DrawnPage {
            png: DRAWN.to_vec(),
            page: page.min(2),
            pages: Some(2),
        })
    }
}

/// The photos of the test, never made ready: EX-2041 is a PDF.
struct NoPhotoPreparation;

impl PhotoPreparation for NoPhotoPreparation {
    async fn prepare(&self, _bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        Err(PhotoUnreadable)
    }
}

/// The opening of the test: it keeps the invoice, the name and the size of each file it is given,
/// and each invoice whose copy it is asked to remove.
#[derive(Default)]
struct TestOpening {
    opened: Mutex<Vec<(Uuid, String, usize)>>,
    forgotten: Mutex<Vec<Uuid>>,
}

impl InvoiceFileOpening for TestOpening {
    async fn open_in_preview(
        &self,
        invoice_id: Uuid,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), String> {
        self.opened.lock().expect("the files opened").push((
            invoice_id,
            name.to_string(),
            bytes.len(),
        ));
        Ok(())
    }

    async fn forget(&self, invoice_id: Uuid) {
        self.forgotten
            .lock()
            .expect("the copies removed")
            .push(invoice_id);
    }
}

/// The example data loaded on a database of its own, the venue made by the core in Paris, Purchasing,
/// Recipes and the venue of the person at the station on it at the set's today, and the ledger of
/// its readings.
struct Loaded {
    database: TestDatabase,
    station: StationId,
    station_time: Arc<dyn StationTime>,
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
    ledger: SqliteReadingLedger,
    /// The time the screens are read at.
    at_noon: FixedStationTime,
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
        let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
        venue_made_when_none(
            database.database(),
            station,
            MADE_AT_THE_OPENING,
            VenueMakingPorts {
                clock: Arc::new(SystemClock),
                ids: Arc::new(UuidV7Generator),
                time_zone: &paris,
            },
        )
        .await
        .expect("the venue made");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database.database())
            .await
            .expect("a noon");
        let purchasing = Purchasing::of_the_person_at_the_station(
            database.database(),
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            database.database(),
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
        );
        let venue = VenueSettings::of_the_person_at_the_station(
            database.database(),
            station,
            clock,
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let ledger = SqliteReadingLedger::on(database.database());
        Self {
            database,
            station,
            station_time,
            purchasing,
            recipes,
            venue,
            ledger,
            at_noon: FixedStationTime::at(time(NOON), 1),
        }
    }

    /// EX-2041 dropped and read as `answer`, its reading kept in the ledger with its cost.
    async fn read_as(&self, answer: InvoiceAsRead) -> Uuid {
        let set = example_data();
        let ports = self.purchasing.ports().await;
        let file = invoice_files()
            .into_iter()
            .find(|file| file.name == set.invoice_to_read.file_name)
            .expect("the file of EX-2041");
        let add = AddInvoicePorts {
            writes: ports.unit,
            ids: ports.ids,
            clock: &SystemClock,
        };
        let request = AddInvoiceRequest {
            file_name: file.name.to_string(),
            bytes: file.bytes,
            actor: Actor::Person,
        };
        let added = add_invoice_to_read(add, request)
            .await
            .expect("the unit")
            .expect("the invoice dropped");
        let taken = ReadingTaken {
            model: "modele-exemple",
            input_tokens: 1_000,
            output_tokens: 200,
            cost: COST_OF_A_READING,
        };
        let read_at = FixedClock::at(time(READ_AT));
        let reading = keep_reading(&self.ledger, &read_at, &UuidV7Generator, taken)
            .await
            .expect("the reading kept in the ledger");
        let keep = KeepInvoiceReadingPorts {
            writes: ports.unit,
            ids: ports.ids,
            station_time: ports.station_time,
        };
        let request = KeepInvoiceReadingRequest {
            invoice_id: added.id(),
            answer: Ok(answer),
            reading: Some(ReadingByAi {
                id: reading.id,
                cost: reading.cost,
            }),
            actor: Actor::Person,
        };
        let read = keep_invoice_reading(keep, request)
            .await
            .expect("the unit")
            .expect("the reading kept");
        Uuid::from(read.id())
    }

    /// EX-2041 read as its reading answers it.
    async fn ex_2041(&self) -> Uuid {
        self.read_as(the_invoice_to_read_as_read(&example_data()))
            .await
    }

    async fn read(&self, id: Uuid) -> Result<ShownInvoiceRead, ErrorDto> {
        let ports = self.purchasing.ports().await;
        read_invoice_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            &self.ledger,
            &self.at_noon,
            id,
        )
        .await
    }

    /// What the price of a line changes, with every part counted.
    async fn line_change(
        &self,
        id: Uuid,
        line_id: Uuid,
    ) -> Result<Option<ShownInvoiceLineChange>, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let vat = VatOfTheVenue(purchasing.unit);
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_invoice_line_change_inner(&ports, &vat, id, line_id, CountedParts::ALL).await
    }

    /// The invoice read for its screen at a venue not subject to VAT.
    async fn read_without_vat(&self, id: Uuid) -> ShownInvoiceRead {
        let ports = self.purchasing.ports().await;
        read_invoice_inner(
            ports.unit,
            &NotSubjectToVat,
            &self.ledger,
            &self.at_noon,
            id,
        )
        .await
        .expect("the invoice read")
    }

    /// The price typed by hand for an offer on a day, as `9,40`.
    async fn price_typed(&self, offer_id: Uuid, date: &str, amount: &str) {
        let ports = self.purchasing.ports().await;
        let addition = PurchasePriceAddition {
            date: date.to_string(),
            amount: amount.to_string(),
        };
        add_purchase_price_inner(&ports, offer_id, addition)
            .await
            .expect("the price typed");
    }

    /// The journal of the database, as the screens read it.
    fn journal(&self) -> Journal {
        Journal::on(
            self.database.database(),
            self.station,
            Arc::clone(&self.station_time),
        )
    }

    /// EX-2041 recorded as the person records it.
    async fn record(&self, id: Uuid) -> Result<ShownInvoiceRecording, ErrorDto> {
        let ports = self.purchasing.ports().await;
        record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id).await
    }

    /// EX-2041 with its mascarpone marked to create its article, Mascarpone 40 % in pots of 500 g.
    async fn ex_2041_with_its_mascarpone_created(&self) -> Uuid {
        let id = self.ex_2041().await;
        let mascarpone = line(&self.read(id).await.expect("read"), MASCARPONE).id;
        let ports = self.purchasing.ports().await;
        let article = ArticleOfAnInvoiceLine {
            name: "Mascarpone 40 %".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            pack_size: TypedQuantity {
                value: "500".to_string(),
                unit: Unit::Gram,
            },
            pack_name: None,
            note: None,
            variant: None,
            brand: None,
            range: None,
            label: None,
        };
        create_article_for_invoice_line_inner(&ports, id, mascarpone, article)
            .await
            .expect("the line marked to create its article");
        id
    }

    /// Undoes the write, as the person asks it from the journal or the banner.
    async fn undo(&self, write: Uuid) -> Result<WriteUndone, ErrorDto> {
        let journal = self.journal();
        let journal = journal.ports().await.expect("the journal");
        let ports = self.purchasing.ports().await;
        undo_write_inner(&journal, ports.unit, ports.actor, write).await
    }

    /// The prices of an offer as the inspector of an article shows them, as JSON.
    async fn prices_of(&self, offer: Uuid) -> serde_json::Value {
        let journal = self.journal();
        let journal = journal.ports().await.expect("the journal");
        let ports = self.purchasing.ports().await;
        let shown = list_shown_purchase_prices_of_offer_inner(&ports, &journal, offer)
            .await
            .expect("the prices");
        serde_json::to_value(shown).expect("JSON")
    }

    /// The articles as the list of Articles shows them, as JSON.
    async fn articles(&self) -> serde_json::Value {
        let ports = self.purchasing.ports().await;
        let filter = ArticleFilter {
            search: String::new(),
            article_type: None,
            without: None,
        };
        let shown = list_shown_articles_inner(&ports, filter)
            .await
            .expect("the articles");
        serde_json::to_value(shown).expect("JSON")
    }

    /// Undoes the last write of the journal, as the person asks it.
    async fn undo_the_last_write(&self) -> Result<(), ErrorDto> {
        let journal = Journal::on(
            self.database.database(),
            self.station,
            Arc::clone(&self.station_time),
        );
        let journal = journal.ports().await.expect("the journal");
        let query = JournalQuery {
            actor: None,
            after: None,
            search: None,
        };
        let page = list_changes_inner(&journal, query)
            .await
            .expect("the changes");
        let write = page.changes[0].write.parse().expect("a UUID");
        let ports = self.purchasing.ports().await;
        undo_write_inner(&journal, ports.unit, ports.actor, write)
            .await
            .map(|_| ())
    }
}

/// The line whose label is `label`.
fn line<'a>(read: &'a ShownInvoiceRead, label: &str) -> &'a ShownInvoiceLine {
    read.lines
        .iter()
        .find(|line| line.label == label)
        .unwrap_or_else(|| panic!("the line {label}"))
}

const BUTTER: &str = "BEURRE DX 82% PLQ 1KG";
const MILK: &str = "LAIT ENTIER 1L";
const MASCARPONE: &str = "MASCARPONE 500G";
const DELIVERY: &str = "PARTICIPATION LIVRAISON";

fn change(before: &str, after: &str, tone: Tone) -> ShownInvoiceLinePrice {
    ShownInvoiceLinePrice::Change {
        before: before.to_string(),
        after: after.to_string(),
        tone,
    }
}

fn rate(shown: &str, tone: Tone) -> ShownInvoiceLinePrice {
    ShownInvoiceLinePrice::Rate {
        shown: shown.to_string(),
        tone,
    }
}

#[tokio::test]
async fn cpt_29_14_ac1_ex_2041_read_is_said_with_its_lines_its_total_its_button_and_its_file() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;

    let read = loaded.read(id).await.expect("the invoice read");

    assert_eq!(read.title, "Facture EX-2041");
    assert_eq!(
        read.subtitle,
        "Laiterie exemple, 28 nov. 2026, 1 ligne \u{E0} relier"
    );
    assert_eq!(
        read.fields.supplier_shown.as_deref(),
        Some("Laiterie exemple")
    );
    assert_eq!(read.fields.number, "EX-2041");
    assert_eq!(read.fields.amount_heading, "Montant HT");
    assert_eq!(read.fields.amount_shown, "126,10\u{A0}\u{20AC}");
    assert!(read.fields.can_change);
    assert_eq!(read.lines_meta, "4, dont 1 hausse");

    let butter = line(&read, BUTTER);
    assert_eq!(butter.state, ShownInvoiceLineState::Linked);
    assert_eq!(butter.title, "Beurre doux 82 %");
    assert_eq!(
        butter.subtitle,
        "\u{AB}\u{202F}BEURRE DX 82% PLQ 1KG\u{202F}\u{BB}, plaque de 1 kg"
    );
    assert_eq!(butter.quantity_shown, "10 plaques");
    assert_eq!(
        butter.price,
        change("9,40\u{A0}\u{20AC}", "9,60\u{A0}\u{20AC}", Tone::Bad)
    );
    assert!(!butter.flagged);
    assert_eq!(
        (butter.quantity.as_str(), butter.unit_price.as_str()),
        ("10", "9,60")
    );

    let milk = line(&read, MILK);
    assert_eq!(
        milk.price,
        rate("inchang\u{E9}, 1,00\u{A0}\u{20AC}", Tone::Plain)
    );

    let mascarpone = line(&read, MASCARPONE);
    assert_eq!(mascarpone.state, ShownInvoiceLineState::ToLink);
    assert_eq!(
        mascarpone.title,
        "\u{AB}\u{202F}MASCARPONE 500G\u{202F}\u{BB}"
    );
    assert_eq!(mascarpone.subtitle, "Nouvel article\u{202F}: Mascarpone");
    assert_eq!(mascarpone.quantity_shown, "4 \u{D7} 3,40\u{A0}\u{20AC}");
    assert_eq!(mascarpone.price, ShownInvoiceLinePrice::ToLink);
    assert!(mascarpone.flagged);

    let delivery = line(&read, DELIVERY);
    assert_eq!(delivery.state, ShownInvoiceLineState::Left);
    assert_eq!(delivery.title, "Participation livraison");
    assert_eq!(delivery.subtitle, "Pas un article");
    assert_eq!(delivery.price, rate("laiss\u{E9}e", Tone::Plain));

    assert_eq!(read.total.heading, "Total des lignes");
    assert_eq!(read.total.shown.as_deref(), Some("126,10\u{A0}\u{20AC}"));
    assert_eq!(
        read.total.checked.shown,
        "\u{E9}gal au montant de la facture"
    );
    assert_eq!(read.total.checked.tone, Tone::Good);
    assert_eq!(read.record_shown, "Enregistrer 1 prix");
    assert!(!read.can_record);
    assert_eq!(
        read.record_help.as_deref(),
        Some("1 ligne \u{E0} relier avant d'enregistrer.")
    );

    assert_eq!(read.file.name, example_data().invoice_to_read.file_name);
    assert!(!read.file.is_a_photo);
    assert_eq!(
        read.file.read_shown.as_deref(),
        Some("Analys\u{E9}e par l'IA aujourd'hui \u{E0} 10:15")
    );
}

#[tokio::test]
async fn cpt_29_14_ac1_the_preview_of_ex_2041_is_a_png_of_its_first_page_with_its_pages_counted() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;

    let preview = read_invoice_preview_inner(ports.unit, &TestDrawing, &NoPhotoPreparation, id, 1)
        .await
        .expect("the preview");
    let second = read_invoice_preview_inner(ports.unit, &TestDrawing, &NoPhotoPreparation, id, 2)
        .await
        .expect("the second page");

    assert_eq!(preview.media_type, "image/png");
    assert_eq!(BASE64.decode(&preview.base64).expect("base 64"), DRAWN);
    // The page drawn and the pages the drawing counted.
    assert_eq!((preview.page, preview.pages), (1, 2));
    assert_eq!(preview.pages_shown, "2 pages");
    assert_eq!((second.page, second.pages), (2, 2));

    let unknown = read_invoice_preview_inner(
        ports.unit,
        &TestDrawing,
        &NoPhotoPreparation,
        Uuid::now_v7(),
        1,
    )
    .await;
    assert!(matches!(unknown, Err(ErrorDto::UnknownInvoice { .. })));
}

#[tokio::test]
async fn cpt_29_14_ac1_the_file_of_ex_2041_is_opened_in_apercu_as_it_was_given() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;
    let opening = TestOpening::default();

    open_invoice_file_inner(ports.unit, &opening, id)
        .await
        .expect("the file opened");

    let set = example_data();
    let file = invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041");
    assert_eq!(
        *opening.opened.lock().expect("the files opened"),
        vec![(id, file.name.to_string(), file.bytes.len())]
    );
}

#[tokio::test]
async fn cpt_29_14_ac2_the_mascarpone_created_is_said_with_its_first_price_and_a_name_used_is_refused()
 {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    let article = |name: &str| ArticleOfAnInvoiceLine {
        name: name.to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        pack_size: TypedQuantity {
            value: "500".to_string(),
            unit: Unit::Gram,
        },
        pack_name: None,
        note: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
    };

    let used =
        create_article_for_invoice_line_inner(&ports, id, mascarpone, article("Beurre doux 82 %"))
            .await;
    let Err(ErrorDto::ArticleNameAlreadyUsed { message, data }) = used else {
        panic!("a name used is refused: {used:?}");
    };
    // The sentence the core wrote, which "Nom" shows, and the article that has the name.
    assert_eq!(
        message,
        "The name is already used by the article \"Beurre doux 82 %\"."
    );
    // Without the article: the name may be the one another line of the invoice creates.
    assert_eq!(data.article, None);

    create_article_for_invoice_line_inner(&ports, id, mascarpone, article("Mascarpone 40 %"))
        .await
        .expect("the line marked to create its article");
    let read = loaded.read(id).await.expect("read");
    let created = line(&read, MASCARPONE);

    assert_eq!(created.state, ShownInvoiceLineState::ToCreate);
    assert_eq!(created.title, "Mascarpone 40 %");
    assert_eq!(
        created.subtitle,
        "\u{AB}\u{202F}MASCARPONE 500G\u{202F}\u{BB}, pot de 500 g"
    );
    assert_eq!(created.quantity_shown, "4 pots");
    assert_eq!(
        created.price,
        ShownInvoiceLinePrice::Tagged {
            tag: "cr\u{E9}\u{E9}".to_string(),
            shown: "6,80\u{A0}\u{20AC} / kg".to_string(),
        }
    );
    assert_eq!(read.record_shown, "Enregistrer 2 prix");
    assert!(read.can_record);
    assert_eq!(read.record_help, None);
}

#[tokio::test]
async fn cpt_29_14_ac3_the_butter_without_its_price_says_it_and_its_price_corrected_rises_again() {
    let loaded = Loaded::new().await;
    let mut answer = the_invoice_to_read_as_read(&example_data());
    answer
        .lines
        .iter_mut()
        .find(|line| line.label == BUTTER)
        .expect("the butter")
        .unit_price = None;
    let id = loaded.read_as(answer).await;
    let read = loaded.read(id).await.expect("read");
    let butter = line(&read, BUTTER);

    assert_eq!(butter.price, rate("prix manquant", Tone::Bad));
    assert!(butter.flagged);
    assert_eq!(butter.unit_price, "");

    let ports = loaded.purchasing.ports().await;
    let correction =
        |unit_price: Option<&str>, vat_rate: Option<&str>| InvoiceLineCorrectionGiven {
            quantity: None,
            unit_price: unit_price.map(str::to_string),
            vat_rate: vat_rate.map(str::to_string),
        };
    correct_invoice_line_inner(&ports, id, butter.id, correction(Some("9,60"), None))
        .await
        .expect("the price corrected");
    let read = loaded.read(id).await.expect("read");
    assert_eq!(
        line(&read, BUTTER).price,
        change("9,40\u{A0}\u{20AC}", "9,60\u{A0}\u{20AC}", Tone::Bad)
    );

    let refused =
        correct_invoice_line_inner(&ports, id, butter.id, correction(None, Some("250"))).await;
    let Err(ErrorDto::InvalidInput {
        data: InvalidInput { field, .. },
        message,
    }) = refused
    else {
        panic!("a rate of 250 is refused on the rate: {refused:?}");
    };
    assert_eq!(field, "vatRate");
    assert_eq!(
        message,
        "A VAT rate is 0 % or more and below 100 %, such as 5,5."
    );
}

#[tokio::test]
async fn cpt_29_14_ac4_a_supplier_created_from_the_invoice_leaves_every_line_to_link() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;
    let creation = SupplierCreation {
        name: "Cr\u{E8}merie exemple".to_string(),
        note: None,
    };
    let supplier = create_supplier_inner(&ports, creation)
        .await
        .expect("the supplier created");
    let supplier_id: Uuid = supplier.id.parse().expect("an identifier");

    let given = InvoiceChangeGiven {
        supplier_id: Some(supplier_id),
        number: None,
        date: None,
        amount: None,
    };
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, given)
        .await
        .expect("the supplier chosen");
    let read = loaded.read(id).await.expect("read");

    assert_eq!(read.fields.supplier_id, Some(supplier_id));
    assert_eq!(
        read.fields.supplier_shown.as_deref(),
        Some("Cr\u{E8}merie exemple")
    );
    assert!(
        read.lines
            .iter()
            .all(|line| line.state == ShownInvoiceLineState::ToLink),
        "{:?}",
        read.lines
    );
    assert!(read.subtitle.starts_with("Cr\u{E8}merie exemple, "));
}

#[tokio::test]
async fn cpt_29_14_ac4_ex_2041_discarded_is_gone_from_the_list_with_its_file_and_its_copy() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;
    let opening = TestOpening::default();

    discard_invoice_inner(&ports, &opening, id)
        .await
        .expect("the invoice discarded");

    assert_eq!(*opening.forgotten.lock().expect("the copies removed"), [id]);

    let filter = InvoiceFilter {
        supplier_id: None,
        search: String::new(),
    };
    let listed = list_invoices_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        ports.station_time,
        filter,
    )
    .await
    .expect("the list");
    assert!(listed.invoices.iter().all(|invoice| invoice.id != id));
    let opened = open_invoice_file_inner(ports.unit, &TestOpening::default(), id).await;
    assert!(matches!(opened, Err(ErrorDto::UnknownInvoice { .. })));
    assert!(matches!(
        loaded.read(id).await,
        Err(ErrorDto::UnknownInvoice { .. })
    ));
}

#[tokio::test]
async fn cpt_29_14_each_change_of_a_line_is_answered_on_its_field() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let read = loaded.read(id).await.expect("read");
    let (mascarpone, delivery) = (line(&read, MASCARPONE).id, line(&read, DELIVERY).id);
    let ports = loaded.purchasing.ports().await;

    let link = InvoiceLineLinkGiven::Offer {
        offer_id: comptoir_example_data::offer_id::BEURRE_GROSSISTE,
    };
    let other = link_invoice_line_inner(&ports, id, mascarpone, link).await;
    let Err(ErrorDto::OfferOfAnotherSupplier { data, .. }) = other else {
        panic!("an offer of another supplier is refused: {other:?}");
    };
    assert_eq!(data.field, "offerId");

    // An article dosed in grams created with a pot of half a litre, which it has no weight for.
    let in_litres = ArticleOfAnInvoiceLine {
        name: "Mascarpone 40 %".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        pack_size: TypedQuantity {
            value: "0,5".to_string(),
            unit: Unit::Litre,
        },
        pack_name: None,
        note: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
    };
    let not_converting =
        create_article_for_invoice_line_inner(&ports, id, mascarpone, in_litres).await;
    let Err(ErrorDto::PackDoesNotConvert { data, message }) = not_converting else {
        panic!("a pack that does not convert is refused: {not_converting:?}");
    };
    assert_eq!(
        serde_json::to_value(&data).expect("JSON"),
        serde_json::json!({
            "field": "packSize",
            "offerId": null,
            "from": "volume",
            "to": "mass",
        })
    );
    assert_eq!(
        message,
        "The pack of the line does not convert to the unit of the article: from volume to mass."
    );

    let unknown = leave_invoice_line_inner(&ports, id, Uuid::now_v7()).await;
    assert!(matches!(unknown, Err(ErrorDto::UnknownInvoiceLine { .. })));

    leave_invoice_line_inner(&ports, id, mascarpone)
        .await
        .expect("the mascarpone left");
    let read = loaded.read(id).await.expect("read");
    assert_eq!(line(&read, MASCARPONE).state, ShownInvoiceLineState::Left);
    assert!(read.can_record);
    let _ = delivery;

    let date = InvoiceChangeGiven {
        supplier_id: None,
        number: None,
        date: Some("pas une date".to_string()),
        amount: None,
    };
    let refused = change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, date).await;
    let Err(ErrorDto::InvalidInput {
        data: InvalidInput { field, .. },
        ..
    }) = refused
    else {
        panic!("a date that is none is refused on the date: {refused:?}");
    };
    assert_eq!(field, "date");

    let amount = InvoiceChangeGiven {
        supplier_id: None,
        number: Some("EX-2042".to_string()),
        date: None,
        amount: Some("130,00 \u{20AC}".to_string()),
    };
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, amount)
        .await
        .expect("the number and the amount changed");
    let read = loaded.read(id).await.expect("read");
    assert_eq!(read.title, "Facture EX-2042");
    assert_eq!(read.fields.amount_shown, "130,00\u{A0}\u{20AC}");
    assert_eq!(read.total.checked.tone, Tone::Bad);
    assert_eq!(
        read.total.checked.shown,
        "3,90\u{A0}\u{20AC} de moins que le montant de la facture"
    );
}

#[tokio::test]
async fn cpt_29_14_a_recorded_invoice_is_neither_changed_nor_discarded() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let read = loaded.read(id).await.expect("read");
    let mascarpone = line(&read, MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    leave_invoice_line_inner(&ports, id, mascarpone)
        .await
        .expect("the mascarpone left");
    let record = comptoir_purchasing::RecordInvoicePorts {
        writes: ports.unit,
        venue: &VatOfTheVenue(ports.unit),
        ids: ports.ids,
        station_time: ports.station_time,
    };
    let request = comptoir_purchasing::RecordInvoiceRequest {
        invoice_id: InvoiceId::from(id),
        actor: Actor::Person,
    };
    comptoir_purchasing::record_invoice(record, request)
        .await
        .expect("the unit")
        .expect("the invoice recorded");

    let opening = TestOpening::default();
    let discarded = discard_invoice_inner(&ports, &opening, id).await;
    assert!(matches!(discarded, Err(ErrorDto::InvoiceRecorded { .. })));
    assert!(opening.forgotten.lock().expect("the copies").is_empty());
    let left = leave_invoice_line_inner(&ports, id, mascarpone).await;
    assert!(matches!(left, Err(ErrorDto::InvoiceRecorded { .. })));
    let read = loaded.read(id).await.expect("read");
    assert!(!read.fields.can_change);
    assert!(!read.can_record);
    assert!(
        read.subtitle.contains("enregistr\u{E9}e "),
        "{}",
        read.subtitle
    );
}

#[tokio::test]
async fn cpt_29_14_a_line_of_an_invoice_without_a_supplier_is_refused_supplier_missing() {
    let loaded = Loaded::new().await;
    let answer = InvoiceAsRead {
        supplier_written: Some("FROMAGERIE EXEMPLE".to_string()),
        supplier_proposed: None,
        ..the_invoice_to_read_as_read(&example_data())
    };
    let id = loaded.read_as(answer).await;
    let read = loaded.read(id).await.expect("read");
    let mascarpone = line(&read, MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;

    let link = InvoiceLineLinkGiven::Article {
        article_id: comptoir_example_data::article_id::BEURRE,
        pack_size: None,
        variant: None,
    };
    let refused = link_invoice_line_inner(&ports, id, mascarpone, link).await;

    let Err(ErrorDto::SupplierMissing { data, message }) = refused else {
        panic!("a line is linked once the supplier is chosen: {refused:?}");
    };
    assert_eq!(
        data,
        RefusedField {
            field: "supplierId".to_string()
        }
    );
    assert_eq!(
        message,
        "The invoice has no supplier: choose it before its lines are linked."
    );
}

#[tokio::test]
async fn cpt_29_14_at_a_venue_not_subject_to_vat_the_lines_with_their_vat_are_the_amount() {
    let loaded = Loaded::new().await;
    let answer = InvoiceAsRead {
        amount_excluding_vat: None,
        ..the_invoice_to_read_as_read(&example_data())
    };
    let id = loaded.read_as(answer).await;

    let read = loaded.read_without_vat(id).await;

    assert_eq!(read.fields.amount_heading, "Montant");
    assert_eq!(read.fields.amount_shown, "133,04\u{A0}\u{20AC}");
    assert_eq!(read.total.shown.as_deref(), Some("133,04\u{A0}\u{20AC}"));
    assert_eq!(
        read.total.checked.shown,
        "\u{E9}gal au montant de la facture"
    );
    assert_eq!(read.total.checked.tone, Tone::Good);

    let ports = loaded.purchasing.ports().await;
    let amount = InvoiceChangeGiven {
        supplier_id: None,
        number: None,
        date: None,
        amount: Some("135,00".to_string()),
    };
    change_invoice_inner(&ports, &NotSubjectToVat, id, amount)
        .await
        .expect("the amount changed");
    let read = loaded.read_without_vat(id).await;
    assert_eq!(read.fields.amount_shown, "135,00\u{A0}\u{20AC}");
    assert_eq!(read.total.checked.tone, Tone::Bad);
    assert_eq!(
        read.total.checked.shown,
        "1,96\u{A0}\u{20AC} de moins que le montant de la facture"
    );
}

#[tokio::test]
async fn cpt_29_14_lines_whose_prices_the_day_has_already_record_the_invoice_alone() {
    let loaded = Loaded::new().await;
    let mut answer = the_invoice_to_read_as_read(&example_data());
    let butter = answer
        .lines
        .iter_mut()
        .find(|line| line.label == BUTTER)
        .expect("the butter");
    // 9,40 €, the price of the plaque since 12 November 2026.
    butter.unit_price = Some("9,40".to_string());
    butter.amount = Some("94,00".to_string());
    let id = loaded.read_as(answer).await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    leave_invoice_line_inner(&ports, id, mascarpone)
        .await
        .expect("the mascarpone left");

    let read = loaded.read(id).await.expect("read");

    assert_eq!(read.record_shown, "Enregistrer la facture");
    assert_eq!(line(&read, BUTTER).said, None);
    assert!(read.can_record);
}

#[tokio::test]
async fn cpt_29_14_a_price_of_the_day_typed_by_hand_is_corrected_and_counted() {
    let loaded = Loaded::new().await;
    loaded
        .price_typed(
            comptoir_example_data::offer_id::LAIT_ENTIER,
            "2026-11-28",
            "1,10",
        )
        .await;
    let id = loaded.ex_2041().await;

    let read = loaded.read(id).await.expect("read");

    let milk = line(&read, MILK);
    assert_eq!(
        milk.said.as_deref(),
        Some("Corrige le prix du 28 nov. 2026 saisi \u{E0} la main, 1,10\u{A0}\u{20AC}.")
    );
    assert!(!milk.flagged);
    // The butter added, the milk corrected.
    assert_eq!(read.record_shown, "Enregistrer 2 prix");
}

#[tokio::test]
async fn cpt_29_14_a_price_of_the_day_another_invoice_gave_refuses_the_line_and_is_not_counted() {
    let loaded = Loaded::new().await;
    // Dated 12 November 2026, the day EX-2026 gave the plaque its price of 9,40 €.
    let answer = InvoiceAsRead {
        date: Some("12/11/2026".to_string()),
        ..the_invoice_to_read_as_read(&example_data())
    };
    let id = loaded.read_as(answer).await;

    let read = loaded.read(id).await.expect("read");

    let butter = line(&read, BUTTER);
    assert_eq!(
        butter.said.as_deref(),
        Some("Le prix du 12 nov. 2026 vient d\u{E9}j\u{E0} de la facture EX-2026.")
    );
    assert!(butter.flagged);
    // The milk alone: its price of 1,00 € is from 17 November 2026, after the invoice's day.
    assert_eq!(read.record_shown, "Enregistrer 1 prix");
}

#[tokio::test]
async fn cpt_29_14_the_creation_of_the_supplier_undone_leaves_the_invoice_its_supplier_to_choose() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;
    let creation = SupplierCreation {
        name: "Cr\u{E8}merie exemple".to_string(),
        note: None,
    };
    let supplier = create_supplier_inner(&ports, creation)
        .await
        .expect("the supplier created");
    let given = InvoiceChangeGiven {
        supplier_id: Some(supplier.id.parse().expect("an identifier")),
        number: None,
        date: None,
        amount: None,
    };
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, given)
        .await
        .expect("the supplier chosen");

    // The choice of the invoice is outside the journal: its last write is the creation.
    loaded
        .undo_the_last_write()
        .await
        .expect("the creation undone");
    let read = loaded.read(id).await.expect("read");

    assert_eq!(read.fields.supplier_id, None);
    assert_eq!(read.fields.supplier_shown, None);
    assert!(
        read.subtitle.starts_with("Fournisseur \u{E0} choisir"),
        "{}",
        read.subtitle
    );
    assert!(
        read.lines
            .iter()
            .filter(|line| line.state == ShownInvoiceLineState::ToLink)
            .all(|line| line.subtitle == "Fournisseur \u{E0} choisir"),
        "{:?}",
        read.lines
    );
}

/// CPT-29.17 AC1: the butter's line of EX-2041 changes its price as the third case of the third
/// part of `reference-cases.md` holds it: 9,40 € from 12 November 2026 to 9,60 € from 28 November
/// 2026, seven recipes dearer, the tart from 3,74 € to 3,75 € per piece, the four margins under their
/// target lower, and Grossiste exemple's carton cheaper.
#[tokio::test]
async fn cpt_29_17_ac1_the_butters_line_says_what_its_price_changes_as_the_reference_case() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let butter = line(&loaded.read(id).await.expect("read"), BUTTER).id;

    let change = loaded
        .line_change(id, butter)
        .await
        .expect("the change read")
        .expect("the butter changes its price");

    assert_eq!(change.price_shown, "9,60\u{A0}\u{20AC}");
    assert_eq!(change.per.as_deref(), Some("/ kg"));
    assert_eq!(change.from_shown, "\u{E0} partir du 28 nov. 2026");
    assert_eq!(change.before_shown, "9,40\u{A0}\u{20AC}");
    assert_eq!(change.before_since, "depuis le 12 nov. 2026");
    assert_eq!(change.change_heading, "Hausse");
    assert_eq!(
        change.change,
        Toned {
            shown: "2,1\u{A0}%".to_string(),
            tone: Tone::Bad,
        }
    );
    assert_eq!(change.recipes_shown, "7 recettes");
    let tart = change
        .recipes
        .iter()
        .find(|recipe| recipe.name == "Tartelette citron meringu\u{E9}e")
        .expect("the tart");
    assert_eq!(
        tart,
        &RecipeChanged {
            recipe_id: comptoir_example_data::recipe_id::TARTELETTE.to_string(),
            name: "Tartelette citron meringu\u{E9}e".to_string(),
            detail: "par pi\u{E8}ce".to_string(),
            before: "3,74\u{A0}\u{20AC}".to_string(),
            after: "3,75\u{A0}\u{20AC}".to_string(),
        }
    );
    assert_eq!(
        change.margins_said,
        [
            "Tartelette citron meringu\u{E9}e passe de 22,8\u{A0}% \u{E0} 22,7\u{A0}% sur Commande, sous l'objectif de 35\u{A0}%.",
            "Tartelette citron meringu\u{E9}e passe de 11,9\u{A0}% \u{E0} 11,8\u{A0}% sur March\u{E9}, sous l'objectif de 35\u{A0}%.",
            "Paris-brest individuel passe de 31,2\u{A0}% \u{E0} 31,0\u{A0}% sur Salon de th\u{E9}, sous l'objectif de 40\u{A0}%.",
            "Paris-brest individuel passe de 30,6\u{A0}% \u{E0} 30,4\u{A0}% sur Commande, sous l'objectif de 35\u{A0}%.",
        ]
    );
    assert_eq!(
        change.cheaper,
        [ShownCheaperOffer {
            offer_id: comptoir_example_data::offer_id::BEURRE_GROSSISTE,
            supplier_name: "Grossiste exemple".to_string(),
            said: "8,90\u{A0}\u{20AC} / kg, carton de 10 kg".to_string(),
        }]
    );
}

/// CPT-29.17: the milk at the price it has already, the mascarpone to link and the delivery left
/// change no price; a line of no invoice is refused.
#[tokio::test]
async fn cpt_29_17_a_line_that_changes_no_price_says_none_and_an_unknown_line_is_refused() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let read = loaded.read(id).await.expect("read");

    for label in [MILK, MASCARPONE, DELIVERY] {
        let change = loaded.line_change(id, line(&read, label).id).await;
        assert_eq!(change, Ok(None), "{label}");
    }
    let unknown = loaded.line_change(id, Uuid::from_u128(7)).await;
    assert!(
        matches!(unknown, Err(ErrorDto::UnknownInvoiceLine { .. })),
        "{unknown:?}"
    );
}

/// The identifier of the article of that name in the list of Articles as JSON.
fn articles_named(articles: &serde_json::Value, name: &str) -> String {
    articles["articles"]
        .as_array()
        .expect("the articles")
        .iter()
        .find(|article| article["name"] == name)
        .and_then(|article| article["id"].as_str())
        .unwrap_or_else(|| panic!("the article {name}: {articles}"))
        .to_string()
}

/// The price of a day among the prices of an offer as JSON, by its day written.
fn price_of_the_day<'a>(prices: &'a serde_json::Value, day: &str) -> &'a serde_json::Value {
    prices["prices"]
        .as_array()
        .expect("the prices")
        .iter()
        .find(|price| price["day"] == day)
        .unwrap_or_else(|| panic!("the price of {day}: {prices}"))
}

/// CPT-29.17 AC2: EX-2041 recorded with its mascarpone created says its two prices on the banner,
/// opens Articles on the butter; the butter's price of 28 November 2026 answers EX-2041 of
/// Laiterie exemple, recorded by this station; the price of 12 November 2026 answers EX-2026; the
/// list of the articles says the butter's invoice.
#[tokio::test]
async fn cpt_29_17_ac2_the_recording_says_its_prices_and_each_price_its_invoice() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;

    let recorded = loaded.record(id).await.expect("EX-2041 recorded");

    assert_eq!(
        recorded.said,
        "2 prix enregistr\u{E9}s depuis la facture EX-2041"
    );
    assert_eq!(
        recorded.article_id.as_deref(),
        Some(
            comptoir_example_data::article_id::BEURRE
                .to_string()
                .as_str()
        )
    );
    let mascarpone = articles_named(&loaded.articles().await, "Mascarpone 40 %");
    assert_eq!(recorded.created_article_ids, vec![mascarpone]);
    let journal = loaded.journal();
    let journal = journal.ports().await.expect("the journal");
    let query = JournalQuery {
        actor: None,
        after: None,
        search: None,
    };
    let page = list_changes_inner(&journal, query)
        .await
        .expect("the changes");
    assert_eq!(page.changes[0].write, recorded.write);
    assert_eq!(page.changes[0].source, Some(JournalSource::Invoice));
    let read = loaded.read(id).await.expect("read");
    assert_eq!(read.state, ShownInvoiceState::Recorded);

    let prices = loaded
        .prices_of(comptoir_example_data::offer_id::BEURRE_LAITERIE)
        .await;
    let source = &price_of_the_day(&prices, "28 nov. 2026")["source"];
    assert_eq!(source["invoiceId"], id.to_string());
    assert_eq!(source["title"], "Facture EX-2041");
    assert_eq!(source["detail"], "Laiterie exemple, 28 nov. 2026");
    assert_eq!(source["recordedBy"], "Ce poste");
    let when = source["recordedWhen"].as_str().expect("its time");
    assert!(when.starts_with("aujourd'hui \u{E0} "), "{when}");
    let before = &price_of_the_day(&prices, "12 nov. 2026")["source"];
    assert_eq!(before["title"], "Facture EX-2026");
    assert_eq!(before["detail"], "Laiterie exemple, 12 nov. 2026");
    let articles = loaded.articles().await;
    let butter = articles["articles"]
        .as_array()
        .expect("the articles")
        .iter()
        .find(|article| article["name"] == "Beurre doux 82 %")
        .expect("the butter");
    assert_eq!(butter["unitPrice"]["shown"], "9,60\u{A0}\u{20AC} / kg");
    assert_eq!(
        butter["unitPrice"]["sinceShown"],
        "depuis le 28 nov., facture EX-2041"
    );
}

/// CPT-29.17 AC3: the recording undone puts EX-2041 back to review, its prices and its article
/// gone; its undo undone, Rétablir, records it again while it is as the undo left it.
#[tokio::test]
async fn cpt_29_17_ac3_the_recording_undone_goes_back_to_review_and_retablir_records_it_again() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;
    let recorded = loaded.record(id).await.expect("EX-2041 recorded");
    let write: Uuid = recorded.write.parse().expect("a UUID");

    let undone = loaded.undo(write).await.expect("the recording undone");

    let read = loaded.read(id).await.expect("read");
    assert_eq!(read.state, ShownInvoiceState::ToReview);
    assert_eq!(
        line(&read, MASCARPONE).state,
        ShownInvoiceLineState::ToCreate
    );
    let prices = loaded
        .prices_of(comptoir_example_data::offer_id::BEURRE_LAITERIE)
        .await;
    assert!(
        prices["prices"]
            .as_array()
            .expect("the prices")
            .iter()
            .all(|price| price["day"] != "28 nov. 2026"),
        "{prices}"
    );
    let articles = loaded.articles().await;
    assert!(
        articles["articles"]
            .as_array()
            .expect("the articles")
            .iter()
            .all(|article| article["name"] != "Mascarpone 40 %"),
        "the mascarpone created is gone"
    );

    let again: Uuid = undone.write.parse().expect("a UUID");
    loaded.undo(again).await.expect("the recording again");
    let read = loaded.read(id).await.expect("read");
    assert_eq!(read.state, ShownInvoiceState::Recorded);
    let prices = loaded
        .prices_of(comptoir_example_data::offer_id::BEURRE_LAITERIE)
        .await;
    assert_eq!(
        price_of_the_day(&prices, "28 nov. 2026")["source"]["title"],
        "Facture EX-2041"
    );
}

/// CPT-29.17 AC3: EX-2041 corrected, then discarded, after the undo of its recording: Rétablir
/// answers `changed_since`, the invoice as it is now not the one the undo left.
#[tokio::test]
async fn cpt_29_17_ac3_retablir_after_a_correction_or_a_discarding_answers_changed_since() {
    for discarded in [false, true] {
        let loaded = Loaded::new().await;
        let id = loaded.ex_2041_with_its_mascarpone_created().await;
        let recorded = loaded.record(id).await.expect("EX-2041 recorded");
        let undone = loaded
            .undo(recorded.write.parse().expect("a UUID"))
            .await
            .expect("the recording undone");
        let ports = loaded.purchasing.ports().await;
        if discarded {
            discard_invoice_inner(&ports, &TestOpening::default(), id)
                .await
                .expect("EX-2041 discarded");
        } else {
            let given = InvoiceChangeGiven {
                supplier_id: None,
                number: Some("EX-2042".to_string()),
                date: None,
                amount: None,
            };
            change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, given)
                .await
                .expect("EX-2041 corrected");
        }

        let again = loaded.undo(undone.write.parse().expect("a UUID")).await;

        let Err(ErrorDto::WriteNotUndone { data, .. }) = &again else {
            panic!("Rétablir is refused: {again:?}");
        };
        assert_eq!(
            data.reason,
            UndoReason::ChangedSince,
            "discarded: {discarded}"
        );
    }
}

/// CPT-29.17 AC4: with its mascarpone still to link, EX-2041 is refused `lines_to_link` with the
/// core's sentence on that line, and nothing is written.
#[tokio::test]
async fn cpt_29_17_ac4_a_line_to_link_refuses_the_recording_on_its_line() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let journal = loaded.journal();
    let journal = journal.ports().await.expect("the journal");
    let query = || JournalQuery {
        actor: None,
        after: None,
        search: None,
    };
    let before = list_changes_inner(&journal, query())
        .await
        .expect("the changes");

    let refused = loaded.record(id).await;

    let Err(ErrorDto::LinesToLink { message, data }) = refused else {
        panic!("a line to link refuses: {refused:?}");
    };
    assert_eq!(
        message,
        "1 line(s) of the invoice are still to link: link each, create its article or leave it \
         before the recording."
    );
    assert_eq!(data.line_ids, [mascarpone]);
    let after = list_changes_inner(&journal, query())
        .await
        .expect("the changes");
    assert_eq!(after, before, "nothing written");
    assert_eq!(
        loaded.read(id).await.expect("read").state,
        ShownInvoiceState::ToReview
    );
}

/// CPT-29.17 AC4: EX-2041 dated 2 October 2026, its butter at 9,20 €: the price of that day came
/// from EX-2012 at 9,10 €, refused `date_priced_by_an_invoice` on the butter's line, naming it.
#[tokio::test]
async fn cpt_29_17_ac4_a_day_another_invoice_priced_refuses_the_recording_on_its_line() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;
    let butter = line(&loaded.read(id).await.expect("read"), BUTTER).id;
    let ports = loaded.purchasing.ports().await;
    let dated = InvoiceChangeGiven {
        supplier_id: None,
        number: None,
        date: Some("2026-10-02".to_string()),
        amount: None,
    };
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, dated)
        .await
        .expect("dated 2 October 2026");
    let priced = InvoiceLineCorrectionGiven {
        quantity: None,
        unit_price: Some("9,20".to_string()),
        vat_rate: None,
    };
    correct_invoice_line_inner(&ports, id, butter, priced)
        .await
        .expect("the butter at 9,20 \u{20AC}");

    let refused = loaded.record(id).await;

    let Err(ErrorDto::DatePricedByAnInvoice { message, data }) = refused else {
        panic!("the day priced by EX-2012 refuses: {refused:?}");
    };
    assert!(message.contains("EX-2012"), "{message}");
    assert_eq!(data.line_id, butter);
    assert_eq!(data.invoice_id, comptoir_example_data::invoice_id(2));
    assert_eq!(
        loaded.read(id).await.expect("read").state,
        ShownInvoiceState::ToReview
    );
}

/// CPT-29.17: what a line changes is answered only for a line whose recording writes a price, as
/// "Enregistrer N prix" counts it: the butter's line refused `date_priced_by_an_invoice` (EX-2041
/// dated 2 October 2026, its butter at 9,20 €, a price EX-2012 gave that day) and the butter's
/// line once EX-2041 is recorded each answer none, where before both it says its rise.
#[tokio::test]
async fn cpt_29_17_a_line_whose_recording_writes_no_price_says_no_change() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;
    let butter = line(&loaded.read(id).await.expect("read"), BUTTER).id;
    let rise = loaded.line_change(id, butter).await.expect("the change");
    assert!(rise.is_some(), "the butter rises before its recording");

    loaded.record(id).await.expect("EX-2041 recorded");

    let once_recorded = loaded.line_change(id, butter).await.expect("the change");
    assert_eq!(once_recorded, None, "a line of an invoice recorded");

    let other = Loaded::new().await;
    let id = other.ex_2041_with_its_mascarpone_created().await;
    let butter = line(&other.read(id).await.expect("read"), BUTTER).id;
    let ports = other.purchasing.ports().await;
    let dated = InvoiceChangeGiven {
        supplier_id: None,
        number: None,
        date: Some("2026-10-02".to_string()),
        amount: None,
    };
    change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, dated)
        .await
        .expect("dated 2 October 2026");
    let priced = InvoiceLineCorrectionGiven {
        quantity: None,
        unit_price: Some("9,20".to_string()),
        vat_rate: None,
    };
    correct_invoice_line_inner(&ports, id, butter, priced)
        .await
        .expect("the butter at 9,20 \u{20AC}");
    assert!(matches!(
        other.record(id).await,
        Err(ErrorDto::DatePricedByAnInvoice { .. })
    ));

    let refused = other.line_change(id, butter).await.expect("the change");
    assert_eq!(refused, None, "a line the recording refuses");
}

/// CPT-29.17 AC3: Rétablir compares the invoice as it is now with the after-value of the undo, not
/// the writes since: EX-2041 renumbered EX-2042 then EX-2041 again after the undo is as the undo
/// left it, and Rétablir records it again.
#[tokio::test]
async fn cpt_29_17_ac3_retablir_compares_the_invoice_as_it_is_now_with_the_after_value_of_the_undo()
{
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;
    let recorded = loaded.record(id).await.expect("EX-2041 recorded");
    let undone = loaded
        .undo(recorded.write.parse().expect("a UUID"))
        .await
        .expect("the recording undone");
    let ports = loaded.purchasing.ports().await;
    for number in ["EX-2042", "EX-2041"] {
        let given = InvoiceChangeGiven {
            supplier_id: None,
            number: Some(number.to_string()),
            date: None,
            amount: None,
        };
        change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, given)
            .await
            .expect("EX-2041 renumbered");
    }

    loaded
        .undo(undone.write.parse().expect("a UUID"))
        .await
        .expect("Rétablir records EX-2041 again");

    assert_eq!(
        loaded.read(id).await.expect("read").state,
        ShownInvoiceState::Recorded
    );
}

/// The article a line of EX-2041 creates, an ingredient in grams in pots of 500 g.
async fn create_for_the_line(loaded: &Loaded, id: Uuid, label: &str, name: &str) {
    let line_id = line(&loaded.read(id).await.expect("read"), label).id;
    let ports = loaded.purchasing.ports().await;
    let article = ArticleOfAnInvoiceLine {
        name: name.to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        pack_size: TypedQuantity {
            value: "500".to_string(),
            unit: Unit::Gram,
        },
        pack_name: None,
        note: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
    };
    create_article_for_invoice_line_inner(&ports, id, line_id, article)
        .await
        .expect("the line marked to create its article");
}

/// CPT-29.8: EX-2041 recorded with its mascarpone left creates no article, which the recording
/// says by none.
#[tokio::test]
async fn cpt_29_8_a_recording_that_creates_no_article_answers_none() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    leave_invoice_line_inner(&ports, id, mascarpone)
        .await
        .expect("the mascarpone left");

    let recorded = loaded.record(id).await.expect("EX-2041 recorded");

    assert!(
        recorded.created_article_ids.is_empty(),
        "{:?}",
        recorded.created_article_ids
    );
}

/// CPT-29.8: EX-2041 read with a second unknown line after the mascarpone, both created, answers
/// the two articles in the order of the lines.
#[tokio::test]
async fn cpt_29_8_a_recording_that_creates_two_articles_answers_them_in_the_order_of_the_lines() {
    let loaded = Loaded::new().await;
    let mut answer = the_invoice_to_read_as_read(&example_data());
    let place = answer
        .lines
        .iter()
        .position(|line| line.label == MASCARPONE)
        .expect("the mascarpone");
    let mut ricotta = answer.lines[place].clone();
    ricotta.label = "RICOTTA 500G".to_string();
    answer.lines.insert(place + 1, ricotta);
    let id = loaded.read_as(answer).await;
    // Created in the other order, so that the answer follows the lines, not the creations.
    create_for_the_line(&loaded, id, "RICOTTA 500G", "Ricotta exemple").await;
    create_for_the_line(&loaded, id, MASCARPONE, "Mascarpone 40 %").await;

    let recorded = loaded.record(id).await.expect("EX-2041 recorded");

    let articles = loaded.articles().await;
    assert_eq!(
        recorded.created_article_ids,
        vec![
            articles_named(&articles, "Mascarpone 40 %"),
            articles_named(&articles, "Ricotta exemple"),
        ]
    );
}

/// CPT-29.8: what Articles reads before and once EX-2041 is recorded with its mascarpone created,
/// the butter's plaque priced 9,60 € by EX-2041 and 9,40 € by EX-2026, recorded by the example
/// data. The answers the stage shows (`apps/web/src/testing/prices-recorded-of-the-example.ts`
/// and the sources of `offer-comparison-of-the-example.ts`): the articles, the butter's offers,
/// the prices of its plaque and their last change, written to the file
/// `COMPTOIR_DUMP_THE_PRICES_RECORDED` names when it is set, to draw those files again.
#[tokio::test]
async fn cpt_29_8_articles_before_and_once_ex_2041_is_recorded() {
    async fn read_by_articles(loaded: &Loaded) -> serde_json::Value {
        let butter = comptoir_example_data::article_id::BEURRE;
        let purchasing = loaded.purchasing.ports().await;
        let offers = list_shown_offers_of_article_inner(&purchasing, butter)
            .await
            .expect("the offers");
        let recipes = loaded.recipes.ports();
        let venue = loaded.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let change = read_last_price_change_of_article_inner(&ports, butter, CountedParts::ALL)
            .await
            .expect("the last change");
        serde_json::json!({
            "articles": loaded.articles().await,
            "offers": offers,
            "prices": loaded.prices_of(comptoir_example_data::offer_id::BEURRE_LAITERIE).await,
            "change": change,
        })
    }
    let loaded = Loaded::new().await;
    let before = read_by_articles(&loaded).await;
    let id = loaded.ex_2041_with_its_mascarpone_created().await;
    let recorded = loaded.record(id).await.expect("EX-2041 recorded");
    let after = read_by_articles(&loaded).await;

    let butter_since =
        |read: &serde_json::Value| read["offers"]["offers"][0]["unitPrice"]["sinceShown"].clone();
    assert_eq!(butter_since(&before), "depuis le 12 nov., facture EX-2026");
    assert_eq!(butter_since(&after), "depuis le 28 nov., facture EX-2041");
    let before_source = &price_of_the_day(&before["prices"], "12 nov. 2026")["source"];
    assert_eq!(before_source["recordedBy"], "Donn\u{E9}es d'exemple");
    let after_source = &price_of_the_day(&after["prices"], "28 nov. 2026")["source"];
    assert_eq!(after_source["recordedBy"], "Ce poste");
    assert_eq!(
        recorded.created_article_ids,
        vec![articles_named(&after["articles"], "Mascarpone 40 %")]
    );

    if let Ok(path) = std::env::var("COMPTOIR_DUMP_THE_PRICES_RECORDED") {
        let dumped = serde_json::to_string_pretty(&serde_json::json!({
            "before": before,
            "recorded": recorded,
            "after": after,
            "invoice": id,
        }))
        .expect("JSON");
        std::fs::write(path, dumped).expect("written");
    }
}

// CPT-2 of the acceptance of 0.3.0-rc.1: "Ou le créer" starts from what the reading proposes.

#[tokio::test]
async fn cpt_2_the_mascarpone_to_link_shows_what_its_reading_proposes_each_value_interpreted() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;

    let read = loaded.read(id).await.expect("the invoice read");

    let proposal = line(&read, MASCARPONE)
        .proposal
        .clone()
        .expect("what the reading proposes");
    assert_eq!(proposal.kind, Some(ProposedKind::Article));
    assert_eq!(proposal.name.as_deref(), Some("Mascarpone"));
    assert_eq!(proposal.article_type, Some(ArticleType::Ingredient));
    assert_eq!(proposal.unit, Some(Unit::Gram));
    assert_eq!(
        proposal.pack_size,
        Some(TypedQuantity {
            value: "500".to_string(),
            unit: Unit::Gram,
        })
    );
    assert_eq!(proposal.pack_name.as_deref(), Some("pot"));
    assert_eq!(proposal.note, None);
    assert_eq!(
        proposal.interpreted,
        ProposalInterpreted {
            name: true,
            article_type: true,
            unit: true,
            pack_size: true,
            pack_name: true,
            note: false,
            variant: false,
            brand: false,
            range: false,
            label: false,
        }
    );
    assert!(proposal.existing_article.is_none() && proposal.created_by_line.is_none());
    assert!(
        line(&read, BUTTER).proposal.is_none(),
        "a line linked proposes nothing"
    );
}

#[tokio::test]
async fn cpt_2_a_line_the_reading_takes_for_a_charge_says_so_and_proposes_no_article() {
    let loaded = Loaded::new().await;
    let mut answer = the_invoice_to_read_as_read(&example_data());
    let proposal = answer.lines[2].proposal.as_mut().expect("its proposal");
    proposal.kind = Some("charge".to_string());
    let id = loaded.read_as(answer).await;

    let read = loaded.read(id).await.expect("the invoice read");

    let mascarpone = line(&read, MASCARPONE);
    assert_eq!(mascarpone.subtitle, "Ressemble \u{E0} des frais");
    let proposal = mascarpone.proposal.clone().expect("its proposal");
    assert_eq!(proposal.kind, Some(ProposedKind::Charge));
    assert!(proposal.name.is_none() && proposal.pack_size.is_none());
}

#[tokio::test]
async fn recette_0_3_0_rc_2_cpt_27_without_a_supplier_the_article_of_the_name_proposed_comes_first_its_offer_added_once_the_supplier_is_chosen()
 {
    let loaded = Loaded::new().await;
    let set = example_data();
    let named = set.articles[0].name;
    let mut answer = InvoiceAsRead {
        supplier_written: Some("CREMERIE INCONNUE EXEMPLE".to_string()),
        supplier_proposed: None,
        ..the_invoice_to_read_as_read(&set)
    };
    let proposal = answer.lines[2].proposal.as_mut().expect("its proposal");
    proposal.name = Some(named.to_lowercase());
    let id = loaded.read_as(answer).await;

    let read = loaded.read(id).await.expect("the invoice read");

    assert_eq!(read.fields.supplier_id, None);
    let proposal = line(&read, MASCARPONE)
        .proposal
        .clone()
        .expect("the form of the line");
    let existing = proposal.existing_article.expect("the article of its name");
    assert_eq!(existing.name, named);
    assert!(
        existing
            .said
            .starts_with("Une offre de plus, une fois le fournisseur choisi"),
        "{}",
        existing.said
    );
    assert_eq!(proposal.name, None, "the form proposes no duplicate");
}

#[tokio::test]
async fn recette_0_3_0_rc_2_cpt_28_the_core_says_the_supplier_written_to_create_while_none_is_chosen_nor_has_that_name()
 {
    let loaded = Loaded::new().await;
    let set = example_data();
    let unknown = loaded
        .read_as(InvoiceAsRead {
            supplier_written: Some("CREMERIE INCONNUE EXEMPLE".to_string()),
            supplier_proposed: None,
            ..the_invoice_to_read_as_read(&set)
        })
        .await;
    let chosen = loaded.read_as(the_invoice_to_read_as_read(&set)).await;

    let unknown = loaded.read(unknown).await.expect("the invoice read");
    let chosen = loaded.read(chosen).await.expect("the invoice read");

    assert_eq!(
        unknown.fields.supplier_to_create.as_deref(),
        Some("CREMERIE INCONNUE EXEMPLE")
    );
    assert!(chosen.fields.supplier_id.is_some());
    assert_eq!(chosen.fields.supplier_to_create, None);
}

#[tokio::test]
async fn cpt_2_a_line_read_before_proposes_nothing_interpreted() {
    let loaded = Loaded::new().await;
    let mut answer = the_invoice_to_read_as_read(&example_data());
    for line in &mut answer.lines {
        line.proposal = None;
    }
    let id = loaded.read_as(answer).await;

    let read = loaded.read(id).await.expect("the invoice read");

    let proposal = line(&read, MASCARPONE)
        .proposal
        .clone()
        .expect("the form of the line");
    assert_eq!(proposal.kind, None);
    assert!(proposal.name.is_none() && proposal.article_type.is_none());
    assert_eq!(
        proposal.interpreted,
        ProposalInterpreted {
            name: false,
            article_type: false,
            unit: false,
            pack_size: false,
            pack_name: false,
            note: false,
            variant: false,
            brand: false,
            range: false,
            label: false,
        }
    );
}

#[tokio::test]
async fn cpt_2_the_first_offer_of_the_mascarpone_in_a_pot_of_500_g_is_said_6_80_euros_per_kilogram()
{
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    let offer = |size: &str| FirstOfferGiven {
        unit: Unit::Gram,
        pack_size: TypedQuantity {
            value: size.to_string(),
            unit: Unit::Gram,
        },
        pack_name: Some("pot".to_string()),
    };

    let priced = read_invoice_line_first_offer_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        id,
        mascarpone,
        offer("500"),
    )
    .await
    .expect("the first offer");
    let typed_none = read_invoice_line_first_offer_inner(
        ports.unit,
        &VatOfTheVenue(ports.unit),
        id,
        mascarpone,
        offer(""),
    )
    .await
    .expect("nothing typed");

    assert_eq!(priced.pack_shown.as_deref(), Some("pot de 500 g"));
    assert_eq!(
        priced.price_shown.as_deref(),
        Some("6,80\u{A0}\u{20AC} / kg")
    );
    assert_eq!(
        typed_none,
        FirstOfferPriced {
            pack_shown: None,
            price_shown: None,
        }
    );
}

// CPT-20 of the acceptance of 0.3.0-rc.2: what the list and the card say of what the reading
// proposes.

/// EX-2041 read with its mascarpone taken for the dark chocolate of the station, which has no
/// variant and an offer of Chocolatier exemple, in a variant of 70 %, its brand read.
async fn ex_2041_with_a_chocolate_in_70(loaded: &Loaded) -> Uuid {
    let mut answer = the_invoice_to_read_as_read(&example_data());
    let line = &mut answer.lines[2];
    let proposal = line.proposal.get_or_insert_with(Default::default);
    proposal.kind = Some("article".to_string());
    proposal.name = Some("Chocolat noir 64 %".to_string());
    proposal.variant = Some("70 %".to_string());
    proposal.variant_of_its_offers = Some("64 %".to_string());
    proposal.brand = Some("Marque exemple".to_string());
    proposal.reference = Some("CN-70".to_string());
    loaded.read_as(answer).await
}

#[tokio::test]
async fn cpt_20_the_line_says_the_variants_to_create_and_the_card_its_first_variants_and_details() {
    let loaded = Loaded::new().await;
    let id = ex_2041_with_a_chocolate_in_70(&loaded).await;

    let read = loaded.read(id).await.expect("the invoice read");

    let shown = line(&read, MASCARPONE);
    assert_eq!(
        shown.subtitle,
        "Chocolat noir 64 %\u{202F}: des variantes \u{E0} cr\u{E9}er"
    );
    assert!(shown.proposed && !shown.subtitle_warns);
    let proposal = shown.proposal.clone().expect("the proposal");
    let found = proposal
        .existing_article
        .expect("the chocolate of the station");
    assert!(found.is_sure);
    assert_eq!(found.subtitle, "Dans tes articles, sans variante, 1 offre");
    assert_eq!(
        found.details,
        ["Marque exemple", "Note\u{202F}: r\u{E9}f. CN-70"]
    );
    let ProposedVariantShown::FirstVariants {
        of_the_line,
        of_its_offers,
        offers_said,
        ..
    } = found.variant
    else {
        panic!("first variants: {:?}", found.variant);
    };
    assert_eq!(
        (of_the_line.as_str(), of_its_offers.as_str()),
        ("70 %", "64 %")
    );
    assert_eq!(
        offers_said,
        "Cette offre va dans 70 %. Ton offre va dans\u{202F}:"
    );
    assert_eq!(
        proposal.name, None,
        "the article is found: no name to create"
    );
    assert_eq!(proposal.variant.as_deref(), Some("70 %"));
    assert_eq!(proposal.brand.as_deref(), Some("Marque exemple"));
}

#[tokio::test]
async fn cpt_20_the_line_linked_to_its_first_variants_is_titled_with_its_variant_and_tagged_so() {
    let loaded = Loaded::new().await;
    let id = ex_2041_with_a_chocolate_in_70(&loaded).await;
    let mascarpone = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;

    link_invoice_line_inner(
        &ports,
        id,
        mascarpone,
        InvoiceLineLinkGiven::Article {
            article_id: comptoir_example_data::article_id::CHOCOLAT,
            pack_size: Some(TypedQuantity {
                value: "500".to_string(),
                unit: Unit::Gram,
            }),
            variant: Some(VariantOfALinkGiven::FirstVariants {
                of_its_offers: "64 %".to_string(),
                of_the_line: "70 %".to_string(),
            }),
        },
    )
    .await
    .expect("linked");

    let read = loaded.read(id).await.expect("the invoice read");
    let shown = line(&read, MASCARPONE);
    assert_eq!(shown.title, "Chocolat noir 64 %, 70 %");
    assert!(
        matches!(&shown.price, ShownInvoiceLinePrice::Tagged { tag, .. } if tag == "variantes cr\u{E9}\u{E9}es"),
        "{:?}",
        shown.price
    );
}

// CPT-41 of the acceptance of 0.3.0-rc.3: the help of "Variante" names every other line that adds
// a variant of the same new article, before and after the line, in the order of the invoice.

/// The label of the box of the `at`-th size, in the example's boxes of different sizes.
fn box_label(at: usize) -> String {
    format!("BOITE KRAFT EX {}CM", 10 + at)
}

/// EX-2041 read with `count` boxes of different sizes after its butter, lines 2 onwards, each
/// proposing Boîte kraft exemple in its own size, an article the station does not have.
async fn ex_2041_with_boxes(loaded: &Loaded, count: usize) -> Uuid {
    let mut answer = the_invoice_to_read_as_read(&example_data());
    let model = answer.lines[2].clone();
    for at in 0..count {
        let mut a_box = model.clone();
        a_box.label = box_label(at);
        a_box.article_proposed = None;
        let proposal = a_box.proposal.get_or_insert_with(Default::default);
        proposal.kind = Some("article".to_string());
        proposal.name = Some("Bo\u{EE}te kraft exemple".to_string());
        proposal.variant = Some(format!("{} cm", 10 + at));
        answer.lines.insert(1 + at, a_box);
    }
    loaded.read_as(answer).await
}

/// What the form of the box of the `at`-th size says under its variant.
fn variant_said_of(read: &ShownInvoiceRead, at: usize) -> Option<String> {
    line(read, &box_label(at))
        .proposal
        .clone()
        .expect("the proposal")
        .variant_said
}

#[tokio::test]
async fn cpt_41_each_box_of_lines_2_to_6_names_the_other_lines_before_and_after_it() {
    let loaded = Loaded::new().await;
    let id = ex_2041_with_boxes(&loaded, 5).await;

    let read = loaded.read(id).await.expect("the invoice read");

    assert_eq!(
        variant_said_of(&read, 2).as_deref(),
        Some("Les lignes 2, 3, 5 et 6 ajoutent les autres variantes."),
        "line 4"
    );
    assert_eq!(
        variant_said_of(&read, 0).as_deref(),
        Some("Les lignes 3 \u{E0} 6 ajoutent les autres variantes."),
        "line 2"
    );
    assert_eq!(
        variant_said_of(&read, 4).as_deref(),
        Some("Les lignes 2 \u{E0} 5 ajoutent les autres variantes."),
        "line 6"
    );
}

#[tokio::test]
async fn cpt_41_runs_of_three_lines_or_more_on_each_side_are_said_from_one_to_the_other() {
    let loaded = Loaded::new().await;
    let id = ex_2041_with_boxes(&loaded, 7).await;

    let read = loaded.read(id).await.expect("the invoice read");

    assert_eq!(
        variant_said_of(&read, 3).as_deref(),
        Some("Les lignes 2 \u{E0} 4 et 6 \u{E0} 8 ajoutent les autres variantes."),
        "line 5"
    );
}

#[tokio::test]
async fn cpt_41_one_other_line_is_said_in_the_singular_from_either_line() {
    let loaded = Loaded::new().await;
    let id = ex_2041_with_boxes(&loaded, 2).await;

    let read = loaded.read(id).await.expect("the invoice read");

    assert_eq!(
        variant_said_of(&read, 0).as_deref(),
        Some("La ligne 3 ajoute l'autre variante."),
        "line 2"
    );
    assert_eq!(
        variant_said_of(&read, 1).as_deref(),
        Some("La ligne 2 ajoute l'autre variante."),
        "line 3"
    );
}

/// CPT-6 (decided by Bram on 2026-12-23): EX-2041 to review, its mascarpone linked to "Mascarpone
/// exemple", an ingredient dosed in grams that has no offer yet, to gain its pot of 500 g. The
/// sheet that doses the mascarpone in pieces names EX-2041 with its supplier and its day: without
/// the weight of a piece its line says it lacks it, with 125 g it is counted in pieces. Dosed in
/// pieces without a weight, the recording of EX-2041 is refused on that line, the pack lacking
/// the conversion from the mass to the piece, and nothing is recorded.
#[tokio::test]
async fn cpt_6_an_invoice_to_review_holding_an_article_is_named_by_the_sheet_of_its_dose_and_checked_again_at_its_recording()
 {
    use comptoir_lib::commands::{
        change_article_dose_inner, create_article_inner, preview_article_dose_inner,
    };
    use comptoir_lib::contract::ShownArticleDose;
    use comptoir_lib::purchasing::WhatFollowsADoseInTheContexts;
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let mascarpone_line = line(&loaded.read(id).await.expect("read"), MASCARPONE).id;
    let ports = loaded.purchasing.ports().await;
    let creation = serde_json::json!({
        "name": "Mascarpone exemple",
        "type": "ingredient",
        "unit": "gram",
    });
    let created = create_article_inner(&ports, serde_json::from_value(creation).expect("JSON"))
        .await
        .expect("the article");
    let mascarpone: Uuid = created.id.parse().expect("a UUID");
    let link = InvoiceLineLinkGiven::Article {
        article_id: mascarpone,
        pack_size: Some(TypedQuantity {
            value: "500".to_string(),
            unit: Unit::Gram,
        }),
        variant: None,
    };
    link_invoice_line_inner(&ports, id, mascarpone_line, link)
        .await
        .expect("the line linked");
    let previewed = async |dose: serde_json::Value| -> ShownArticleDose {
        let (purchasing, recipes) = (loaded.purchasing.ports().await, loaded.recipes.ports());
        let venue = loaded.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let typed = serde_json::from_value(dose).expect("a dose");
        preview_article_dose_inner(&purchasing, &costs, mascarpone, typed, CountedParts::ALL)
            .await
            .expect("the preview")
    };

    let without_a_weight = previewed(serde_json::json!({ "unit": "piece" })).await;
    let with_a_weight = previewed(serde_json::json!({
        "unit": "piece",
        "pieceWeight": { "value": "125", "unit": "gram" },
    }))
    .await;
    let in_pieces = serde_json::from_value(serde_json::json!({ "unit": "piece" })).expect("a dose");
    change_article_dose_inner(
        &ports,
        &WhatFollowsADoseInTheContexts,
        mascarpone,
        in_pieces,
    )
    .await
    .expect("dosed in pieces");
    let recorded = loaded.record(id).await;

    let [invoice] = without_a_weight.invoices.as_slice() else {
        panic!("one invoice: {:?}", without_a_weight.invoices);
    };
    assert_eq!(invoice.invoice_id, id.to_string());
    assert_eq!(invoice.title, "Facture EX-2041");
    assert_eq!(
        invoice.detail,
        "Laiterie exemple, 28 nov. 2026. Il lui faut le poids d'une pi\u{E8}ce."
    );
    assert!(invoice.warns);
    assert_eq!(
        without_a_weight.invoices_said.as_deref(),
        Some(
            "Elle reste \u{E0} relire\u{202F}: sa ligne est v\u{E9}rifi\u{E9}e de nouveau \u{E0} l'enregistrement."
        )
    );
    let [invoice] = with_a_weight.invoices.as_slice() else {
        panic!("one invoice: {:?}", with_a_weight.invoices);
    };
    assert_eq!(
        invoice.detail,
        "Laiterie exemple, 28 nov. 2026. Sa ligne se compte en pi\u{E8}ces."
    );
    assert!(!invoice.warns);
    let Err(ErrorDto::PackDoesNotConvert { data, .. }) = recorded else {
        panic!("refused on the mascarpone: {recorded:?}");
    };
    assert_eq!(data.line_id, Some(mascarpone_line.to_string()));
    assert_eq!(data.field, "articleId");
    assert_eq!((data.from.as_str(), data.to.as_str()), ("mass", "piece"));
    let read = loaded.read(id).await.expect("read");
    assert_eq!(read.state, ShownInvoiceState::ToReview);
}
