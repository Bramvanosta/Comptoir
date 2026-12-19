//! An invoice reviewed on the commands (CPT-29.14), on the example data loaded into a SQLite of the
//! test helper, at the set's today: EX-2041 dropped and read as its reading answers it, its reading
//! kept in the ledger with its cost; then read for its screen with every word, its first page
//! drawn by a double and its file opened by a double, its fields and lines changed, a line
//! created, its supplier created from the invoice, and the invoice discarded. No request reaches a
//! provider, no key is read and nothing is opened. Every label, number and figure is an example of
//! a fictional pastry shop.

use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::{
    PhotoPreparation, PhotoUnreadable, PreparedPhoto, ReadingTaken, keep_reading,
};
use comptoir_example_data::{example_data, invoice_files};
use comptoir_journal::{Actor, StationId};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    InvoiceFileOpening, InvoiceFirstPage, change_invoice_inner, correct_invoice_line_inner,
    create_article_for_invoice_line_inner, create_supplier_inner, discard_invoice_inner,
    leave_invoice_line_inner, link_invoice_line_inner, list_invoices_inner,
    open_invoice_file_inner, read_invoice_inner, read_invoice_preview_inner,
};
use comptoir_lib::contract::{
    ArticleOfAnInvoiceLine, ArticleType, ErrorDto, InvalidInput, InvoiceChangeGiven, InvoiceFilter,
    InvoiceLineCorrectionGiven, InvoiceLineLinkGiven, ShownInvoiceLine, ShownInvoiceLinePrice,
    ShownInvoiceLineState, ShownInvoiceRead, SupplierCreation, Tone, TypedQuantity, Unit,
};
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, InvoiceAsRead, InvoiceId, KeepInvoiceReadingPorts,
    KeepInvoiceReadingRequest, ReadingByAi, add_invoice_to_read, keep_invoice_reading,
};
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// What the reading of EX-2041 cost, in millionths of a dollar: an example.
const COST_OF_A_READING: u64 = 21_400;

/// A fictional picture the double draws every first page as.
const DRAWN: &[u8] = b"\x89PNG\r\n\x1a\npage-exemple";

/// The first page drawn by the test, the same picture for every PDF.
struct TestDrawing;

impl InvoiceFirstPage for TestDrawing {
    async fn first_page_of(&self, _pdf: &[u8]) -> Option<Vec<u8>> {
        Some(DRAWN.to_vec())
    }
}

/// The photos of the test, never made ready: EX-2041 is a PDF.
struct NoPhotoPreparation;

impl PhotoPreparation for NoPhotoPreparation {
    async fn prepare(&self, _bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        Err(PhotoUnreadable)
    }
}

/// The opening of the test: it keeps the name and the size of each file it is given.
#[derive(Default)]
struct TestOpening(Mutex<Vec<(String, usize)>>);

impl InvoiceFileOpening for TestOpening {
    async fn open_in_preview(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        self.0
            .lock()
            .expect("the files opened")
            .push((name.to_string(), bytes.len()));
        Ok(())
    }
}

/// The example data loaded on a database of its own, Purchasing of the person at the station on
/// it at the set's today, and the ledger of its readings.
struct Loaded {
    _database: TestDatabase,
    purchasing: Purchasing,
    ledger: SqliteReadingLedger,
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
        let ledger = SqliteReadingLedger::on(database.database());
        Self {
            _database: database,
            purchasing,
            ledger,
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
        let reading = keep_reading(&self.ledger, &SystemClock, &UuidV7Generator, taken)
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
            ports.station_time,
            id,
        )
        .await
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
    assert_eq!(mascarpone.subtitle, "Aucun article reconnu");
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
    assert_eq!(read.file.read_by_shown, "par Anthropic, \u{E0} ta demande");
    assert_eq!(
        read.file.sent_shown,
        "la facture, les noms de tes articles et de tes fournisseurs"
    );
    assert_eq!(read.file.cost_shown.as_deref(), Some("environ 0,02\u{A0}$"));
    assert!(
        read.file
            .read_shown
            .as_deref()
            .is_some_and(|shown| !shown.is_empty())
    );
}

#[tokio::test]
async fn cpt_29_14_ac1_the_preview_of_ex_2041_is_a_png_of_its_first_page_with_its_pages() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;

    let preview = read_invoice_preview_inner(ports.unit, &TestDrawing, &NoPhotoPreparation, id)
        .await
        .expect("the preview");

    assert_eq!(preview.media_type, "image/png");
    assert_eq!(BASE64.decode(&preview.base64).expect("base 64"), DRAWN);
    assert_eq!(preview.pages_shown, "1");

    let unknown = read_invoice_preview_inner(
        ports.unit,
        &TestDrawing,
        &NoPhotoPreparation,
        Uuid::now_v7(),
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
        *opening.0.lock().expect("the files opened"),
        vec![(file.name.to_string(), file.bytes.len())]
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
    };

    let used =
        create_article_for_invoice_line_inner(&ports, id, mascarpone, article("Beurre doux 82 %"))
            .await;
    let Err(ErrorDto::ArticleNameAlreadyUsed { message, .. }) = used else {
        panic!("a name used is refused: {used:?}");
    };
    assert!(message.ends_with('.') && message.starts_with(char::is_uppercase));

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
        ..
    }) = refused
    else {
        panic!("a rate of 250 is refused on the rate: {refused:?}");
    };
    assert_eq!(field, "vatRate");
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
async fn cpt_29_14_ac4_ex_2041_discarded_is_gone_from_the_list_with_its_file() {
    let loaded = Loaded::new().await;
    let id = loaded.ex_2041().await;
    let ports = loaded.purchasing.ports().await;

    discard_invoice_inner(&ports, id)
        .await
        .expect("the invoice discarded");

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

    let discarded = discard_invoice_inner(&ports, id).await;
    assert!(matches!(discarded, Err(ErrorDto::InvoiceRecorded { .. })));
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
