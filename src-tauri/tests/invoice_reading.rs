//! The reading of the file of an invoice on Anthropic's API (CPT-29.2 AC1, AC3 and AC4), through
//! the use case on the stores of Purchasing in memory holding the example data, the API played by
//! a local server: the key of the store, the request sent with the PDF of EX-2041 as a document,
//! the names of the station and no amount of it, the answer read into an invoice to review, a
//! photo made ready and sent as an image, a PDF past the limits refused before anything is sent,
//! and each failure, each message the API answered kept as a reading by AI of the invoice with its
//! cost. A fictional key, the fictional files of the example data and of the tests.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_assistant::AiReading;
use comptoir_assistant::testing::contract::instant;
use comptoir_assistant::testing::{InMemoryKeyStore, InMemoryReadingLedger};
use comptoir_example_data::{ExampleInvoiceAsRead, example_data, invoice_files};
use comptoir_journal::Actor;
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Quantity, Ratio, Unit, shown_amount_value};
use comptoir_lib::assistant::{
    ClaudeInvoiceReading, READING_MODEL, ReadingsKept, invoice_of, question_of_an_invoice,
    schema_of_an_invoice,
};
use comptoir_purchasing::testing::InMemoryPurchasing;
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, ArticleType, Invoice, InvoiceId, InvoiceListing,
    InvoiceNamesKnown, InvoiceReadingFailure, InvoiceState, ProposedKind, ReadInvoiceFilePorts,
    ReadInvoiceFileRequest, ReadingByAi, add_invoice_to_read, read_invoice_through,
};
use costs_support::the_example_set;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use uuid::Uuid;

const KEY: &str = "sk-ant-exemple-0000-fictive-a1b2";

/// The set's today, 30 November 2026, and the moment of the readings.
const DAY: &str = "2026-11-30";
const NOW: &str = "2026-11-30T12:00:00Z";

/// The identifier of the reading kept, an example.
const READING_ID: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0c01);

/// A local server that answers one request with a status and a body, and gives the request back.
async fn played(status: u16, body: String) -> (String, oneshot::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    let (sent, request) = oneshot::channel();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("a connection");
        let mut read = Vec::new();
        let mut buffer = [0u8; 65536];
        loop {
            let count = socket.read(&mut buffer).await.expect("a read");
            read.extend_from_slice(&buffer[..count]);
            let text = String::from_utf8_lossy(&read).to_string();
            let Some(end) = text.find("\r\n\r\n") else {
                continue;
            };
            let length = text[..end]
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if count == 0 || read.len() >= end + 4 + length {
                break;
            }
        }
        let answer = format!(
            "HTTP/1.1 {status} Played\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        socket
            .write_all(answer.as_bytes())
            .await
            .expect("an answer");
        let _ = sent.send(String::from_utf8_lossy(&read).to_string());
    });
    (base, request)
}

/// An address where nothing listens.
async fn nowhere() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let base = format!("http://{}", listener.local_addr().expect("an address"));
    drop(listener);
    base
}

/// A message of the API whose answer is the JSON given, which took 4210 tokens in and 655 out.
fn message(answer: &serde_json::Value) -> String {
    json!({
        "type": "message",
        "role": "assistant",
        "content": [{ "type": "text", "text": answer.to_string() }],
        "stop_reason": "end_turn",
        "usage": { "input_tokens": 4210, "output_tokens": 655 },
    })
    .to_string()
}

/// What the model answers of EX-2041, as the set writes its reading.
fn the_answer_for_ex_2041() -> serde_json::Value {
    let ExampleInvoiceAsRead {
        supplier_written,
        supplier_proposed,
        number,
        date,
        amount_excluding_vat,
        vat,
        amount_including_vat,
        lines,
        ..
    } = example_data().invoice_to_read.as_read;
    let lines: Vec<serde_json::Value> = lines
        .iter()
        .map(|line| {
            json!({
                "label": line.label,
                "quantity": line.quantity,
                "pack": line.pack_name.unwrap_or(""),
                "unitPrice": line.unit_price,
                "amount": line.amount,
                "vatRate": line.vat_rate,
                "article": line.article_proposed.unwrap_or(""),
                "proposal": {
                    "kind": line.proposal.kind,
                    "name": line.proposal.name,
                    "type": line.proposal.article_type,
                    "dosedIn": line.proposal.dosed_in,
                    "packCount": line.proposal.pack_count,
                    "packSize": line.proposal.pack_size,
                    "packUnit": line.proposal.pack_unit,
                    "packName": line.proposal.pack_name,
                    "reference": line.proposal.reference,
                },
            })
        })
        .collect();
    json!({
        "shows": "prices",
        "supplier": { "written": supplier_written, "proposed": supplier_proposed.unwrap_or("") },
        "number": number,
        "date": date,
        "amountExcludingVat": amount_excluding_vat,
        "vat": vat,
        "amountIncludingVat": amount_including_vat,
        "lines": lines,
    })
}

/// The bytes of the file of EX-2041, the PDF of the example data.
fn the_pdf_of_ex_2041() -> Vec<u8> {
    let name = example_data().invoice_to_read.file_name;
    invoice_files()
        .into_iter()
        .find(|file| file.name == name)
        .expect("the file of EX-2041")
        .bytes
}

/// Where `sips` is not, a preparation that makes any photo the same small JPEG.
#[cfg(not(target_os = "macos"))]
mod elsewhere {
    use comptoir_assistant::{PhotoPreparation, PhotoUnreadable, PreparedPhoto};

    pub struct AsAJpeg;

    pub const PREPARED: &[u8] = b"\xff\xd8\xff exemple prepare";

    impl PhotoPreparation for AsAJpeg {
        async fn prepare(&self, _bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
            Ok(PreparedPhoto::of_jpeg(PREPARED.to_vec()))
        }
    }
}

/// The preparation of the application on macOS, `sips`; elsewhere one that makes any photo the
/// same JPEG.
#[cfg(target_os = "macos")]
type Preparation = comptoir_lib::assistant::SipsPreparation;
#[cfg(not(target_os = "macos"))]
type Preparation = elsewhere::AsAJpeg;

#[cfg(target_os = "macos")]
fn preparation() -> Preparation {
    comptoir_lib::assistant::SipsPreparation
}
#[cfg(not(target_os = "macos"))]
fn preparation() -> Preparation {
    elsewhere::AsAJpeg
}

type Reading = ClaudeInvoiceReading<InMemoryKeyStore, Arc<InMemoryReadingLedger>, Preparation>;

/// The stores of Purchasing in memory holding the example data, its suppliers, its articles, its
/// offers and their prices, the reading on the API at a base, and the readings it keeps.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: IdsInOrder,
    station_time: FixedStationTime,
    ledger: Arc<InMemoryReadingLedger>,
}

impl Given {
    fn the_example_data() -> Self {
        let station = the_example_set().on(DAY);
        Self {
            unit: station
                .purchasing
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            ids: IdsInOrder::default(),
            station_time: station.station_time,
            ledger: Arc::default(),
        }
    }

    fn reading_on(&self, base: &str, keys: InMemoryKeyStore) -> Reading {
        ClaudeInvoiceReading::on(
            base,
            keys,
            preparation(),
            ReadingsKept {
                ledger: Arc::clone(&self.ledger),
                clock: Arc::new(FixedClock::at(instant(NOW))),
                ids: Arc::new(TheseIds::new([READING_ID])),
            },
        )
    }

    async fn added(&self, name: &str, bytes: Vec<u8>) -> Invoice {
        let ports = AddInvoicePorts {
            writes: &self.unit,
            ids: &self.ids,
            clock: &FixedClock::at(instant(NOW)),
        };
        let request = AddInvoiceRequest {
            file_name: name.to_string(),
            bytes,
            actor: Actor::Person,
        };
        add_invoice_to_read(ports, request)
            .await
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    async fn ex_2041_added(&self) -> Invoice {
        self.added("EX-2041.pdf", the_pdf_of_ex_2041()).await
    }

    async fn read_through(&self, reading: &Reading, id: InvoiceId) -> Invoice {
        let ports = ReadInvoiceFilePorts {
            stored: &self.unit,
            reading,
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        let request = ReadInvoiceFileRequest {
            invoice_id: id,
            actor: Actor::Person,
        };
        read_invoice_through(ports, request)
            .await
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    async fn found(&self, id: InvoiceId) -> Invoice {
        self.unit
            .find_invoice(id)
            .await
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .expect("the invoice")
    }
}

/// The reading kept of the message of the tests: at $4 and $20 per million tokens, 4210 tokens in
/// and 655 out cost 16 840 and 13 100 millionths of a dollar.
fn the_reading_kept() -> AiReading {
    AiReading {
        id: READING_ID,
        at: instant(NOW),
        model: READING_MODEL.to_string(),
        input_tokens: 4210,
        output_tokens: 655,
        cost: 29_940,
    }
}

const THE_READING: ReadingByAi = ReadingByAi {
    id: READING_ID,
    cost: 29_940,
};

fn body_of(request: &str) -> serde_json::Value {
    serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
        .expect("a JSON body")
}

/// Each name of a kind of the set, in no order.
fn sorted(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().collect();
    names.sort_unstable();
    names
}

#[tokio::test]
async fn ac1_the_pdf_of_ex_2041_is_sent_as_a_document_with_the_names_and_the_answer_is_to_review() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added().await;
    let (base, request) = played(200, message(&the_answer_for_ex_2041())).await;
    let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

    let read = given.read_through(&reading, added.id()).await;

    assert_eq!(read, given.found(added.id()).await);
    assert_eq!(read.state(), &InvoiceState::ToReview);
    assert_eq!(read.supplier_written(), Some("LAITERIE EXEMPLE"));
    assert_eq!(read.supplier_proposed(), Some("Laiterie exemple"));
    assert_eq!(read.number(), Some("EX-2041"));
    assert_eq!(read.lines().len(), 4);
    // CPT-2 of the acceptance of 0.3.0-rc.1: each line keeps what the reading proposes of it, in
    // the same call, read value by value by the core.
    let proposals: Vec<_> = read
        .lines()
        .iter()
        .map(|line| line.proposal().cloned())
        .collect();
    let butter = proposals[0]
        .as_ref()
        .expect("the butter proposes an article");
    assert_eq!(butter.kind, ProposedKind::Article);
    assert_eq!(
        butter.name.as_ref().map(|name| name.value()),
        Some("Beurre doux 82 %")
    );
    assert_eq!(butter.article_type, Some(ArticleType::Ingredient));
    assert_eq!(butter.unit, Some(Unit::Gram));
    assert_eq!(
        butter.pack_size,
        Some(Quantity::of(Ratio::of(1, 1), Unit::Kilogram))
    );
    assert_eq!(butter.pack_name.as_deref(), Some("plaque"));
    let delivery = proposals[3]
        .as_ref()
        .expect("the delivery proposes a charge");
    assert_eq!(delivery.kind, ProposedKind::Charge);
    assert!(delivery.name.is_none() && delivery.pack_size.is_none());
    assert_eq!(read.readings(), [THE_READING]);
    assert_eq!(given.ledger.kept(), [the_reading_kept()]);

    let request = request.await.expect("one request");
    assert!(request.starts_with("POST /v1/messages "), "{request}");
    assert!(request.contains(&format!("x-api-key: {KEY}\r\n")));
    let body = body_of(&request);
    assert_eq!(body["model"], READING_MODEL);
    assert_eq!(
        body["output_config"]["format"]["schema"],
        schema_of_an_invoice()
    );
    let content = body["messages"][0]["content"]
        .as_array()
        .expect("its content");
    assert_eq!(content.len(), 2, "the PDF and the question alone");
    assert_eq!(content[0]["type"], "document");
    assert_eq!(content[0]["source"]["media_type"], "application/pdf");
    let sent = BASE64
        .decode(content[0]["source"]["data"].as_str().expect("its data"))
        .expect("base 64");
    assert_eq!(sent, the_pdf_of_ex_2041(), "the PDF byte for byte");
    let set = example_data();
    let names = InvoiceNamesKnown {
        suppliers: set.suppliers.iter().map(|s| s.name.to_string()).collect(),
        articles: set.articles.iter().map(|a| a.name.to_string()).collect(),
        ..InvoiceNamesKnown::default()
    };
    assert_eq!((names.suppliers.len(), names.articles.len()), (6, 17));
    let question = content[1]["text"].as_str().expect("the question");
    let listed = |label: &str| {
        let line = question
            .lines()
            .find_map(|line| line.strip_prefix(label))
            .unwrap_or_else(|| panic!("{label} in the question"));
        sorted(line.split(" | ").map(str::to_string))
    };
    assert_eq!(listed("Known suppliers: "), sorted(names.suppliers.clone()));
    assert_eq!(listed("Known articles: "), sorted(names.articles.clone()));
    let mut asked = body.clone();
    asked["messages"][0]["content"][0]["source"]["data"] = json!("");
    let asked = asked.to_string();
    for price in &set.purchase_prices {
        let amount = shown_amount_value(&price.amount);
        assert!(
            !asked.contains(&amount) && !asked.contains(&amount.replace(',', ".")),
            "no amount of the station: {amount}"
        );
    }
}

#[test]
fn ac1_the_question_lists_the_names_alone() {
    let names = InvoiceNamesKnown {
        suppliers: vec!["Laiterie exemple".to_string()],
        articles: vec!["Beurre doux".to_string(), "Lait entier".to_string()],
        ..InvoiceNamesKnown::default()
    };

    let question = question_of_an_invoice(&names);

    assert!(question.contains("Known suppliers: Laiterie exemple\n"));
    assert!(question.contains("Known articles: Beurre doux | Lait entier\n"));
}

#[test]
fn recette_0_3_0_rc_2_cpt_20_the_reading_asks_the_product_alone_its_variant_and_the_details_of_its_offer()
 {
    let question = question_of_an_invoice(&InvoiceNamesKnown::default());
    let required = &schema_of_an_invoice()["properties"]["lines"]["items"]["properties"]["proposal"]
        ["required"];

    for part in ["variant", "brand", "range", "label", "details", "reference"] {
        assert!(
            required
                .as_array()
                .is_some_and(|parts| parts.contains(&json!(part))),
            "{part} in the schema"
        );
        assert!(
            question.contains(&format!(" {part}: ")),
            "{part} in the question"
        );
    }
    assert!(question.contains("without its form, its brand, its range, its label, its size"));
    assert!(question.contains("that known name as it is. variant:"));
    assert!(question.contains("Never in the variant: its colour nor its material"));
    // The page of the product is never asked: the reading leaves it empty.
    assert!(!question.contains("link") && !question.contains("page of the product"));
}

#[test]
fn recette_0_3_0_rc_3_cpt_40_the_article_is_the_base_product_its_form_the_variant_a_grain_size_the_note()
 {
    let question = question_of_an_invoice(&InvoiceNamesKnown::default());

    // The article is the base product: its form is not in its name.
    assert!(question.contains("name: the base product alone"));
    assert!(question.contains("broken pieces of a biscuit are named by the biscuit"));
    // The variant is the form, or else what differs, such as the dimensions of a box.
    assert!(question.contains("a form, such as broken pieces, powder or whole"));
    assert!(question.contains("or the dimensions of a box when that is what differs"));
    // Written cleanly, never in capitals as printed.
    assert!(question.contains("written in French in sentence case as a recipe writes it"));
    assert!(question.contains("a word printed in capitals or cut short written out in full"));
    // A finer detail goes to the note of the offer, with the reference.
    assert!(question.contains("the grain size of broken pieces, nor a reference"));
    assert!(question.contains(
        "the size of a bag or the grain size of broken pieces, in French and in lower case"
    ));
}

#[test]
fn recette_0_3_0_rc_2_cpt_20_an_answer_gives_the_variant_and_the_details_of_the_offer_read_alone() {
    let mut answer = the_answer_for_ex_2041();
    let proposal = &mut answer["lines"][0]["proposal"];
    proposal["name"] = json!("Boîte gâteau carrée");
    proposal["variant"] = json!("18 x 8 cm");
    proposal["brand"] = json!("Marque exemple");
    proposal["range"] = json!("Gamme exemple");
    proposal["label"] = json!("bio");
    proposal["details"] = json!("blanche");
    proposal["reference"] = json!("BX-1808");

    let read = invoice_of(answer).expect("an invoice");

    let line = &read.lines[0];
    let proposal = line.proposal.as_ref().expect("its proposal");
    assert_eq!(proposal.variant.as_deref(), Some("18 x 8 cm"));
    assert_eq!(proposal.brand.as_deref(), Some("Marque exemple"));
    assert_eq!(proposal.range.as_deref(), Some("Gamme exemple"));
    assert_eq!(proposal.label.as_deref(), Some("bio"));
    assert_eq!(proposal.details.as_deref(), Some("blanche"));
    // An answer from before the variant reads as before, its new parts empty.
    let before = invoice_of(the_answer_for_ex_2041()).expect("an invoice");
    let proposal = before.lines[0].proposal.as_ref().expect("its proposal");
    assert_eq!(
        (proposal.variant.as_deref(), proposal.brand.as_deref()),
        (None, None)
    );
}

#[test]
fn recette_cpt_3_any_document_that_gives_prices_is_read_and_only_one_without_a_price_is_refused() {
    let question = question_of_an_invoice(&InvoiceNamesKnown::default());

    for kind in [
        "an invoice",
        "a proforma",
        "a quote",
        "an order confirmation",
        "a delivery note with its prices",
        "a price list",
        "any other document",
    ] {
        assert!(
            question.contains(kind),
            "{kind} in the question: {question}"
        );
    }
    assert!(question.contains("never whether it is an invoice"));
    assert!(question.contains("\"no_prices\" when it can be made out but gives no price"));
    assert_eq!(
        schema_of_an_invoice()["properties"]["shows"]["enum"],
        json!(["prices", "no_prices", "nothing"])
    );
}

#[test]
fn ac1_the_question_gives_no_figure_nor_pack_of_the_example_set() {
    let question = question_of_an_invoice(&InvoiceNamesKnown::default());
    // A date, an amount, a price, a quantity or a rate of any invoice of the set holds a digit:
    // none is in the question, which describes the forms in words.
    assert!(
        !question.chars().any(|c| c.is_ascii_digit()),
        "no digit in the question: {question}"
    );
    let set = example_data();
    let as_read = &set.invoice_to_read.as_read;
    let mut figures: Vec<String> = [
        as_read.date,
        as_read.amount_excluding_vat,
        as_read.vat,
        as_read.amount_including_vat,
    ]
    .map(str::to_string)
    .to_vec();
    for line in &as_read.lines {
        figures.extend(
            [line.quantity, line.unit_price, line.amount, line.vat_rate].map(str::to_string),
        );
    }
    for invoice in &set.invoices {
        figures.push(shown_amount_value(&invoice.amount_excluding_vat));
        figures.push(shown_amount_value(&invoice.amount_including_vat));
        for vat in &invoice.vat {
            figures.push(shown_amount_value(&vat.amount));
        }
        for line in &invoice.lines {
            figures.push(shown_amount_value(&line.unit_price));
            figures.push(shown_amount_value(&line.amount));
        }
    }
    figures.extend(
        set.purchase_prices
            .iter()
            .map(|price| shown_amount_value(&price.amount)),
    );
    let packs = set
        .offers
        .iter()
        .map(|offer| offer.pack_name)
        .chain(as_read.lines.iter().filter_map(|line| line.pack_name));
    for figure in figures.iter().map(String::as_str).chain(packs) {
        assert!(
            !question.contains(&format!("\"{figure}\"")),
            "{figure} of the example set given as an example"
        );
    }
}

#[tokio::test]
async fn ac1_an_answer_that_does_not_fit_the_schema_is_a_failure_never_half_an_invoice() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added().await;
    let mut answer = the_answer_for_ex_2041();
    answer["lines"][0] = json!({ "label": "BEURRE" });
    let (base, _request) = played(200, message(&answer)).await;
    let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

    let read = given.read_through(&reading, added.id()).await;

    assert_eq!(
        read.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::FileUnreadable)
        }
    );
    assert!(read.lines().is_empty() && read.number().is_none());
    assert_eq!(read.readings(), [THE_READING], "the message was billed");
}

#[tokio::test]
async fn ac3_a_photo_in_heic_is_made_ready_and_sent_as_an_image() {
    let given = Given::the_example_data();
    let heic = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/photos/landscape-2000x1200.heic"),
    )
    .expect("the fixture");
    let added = given.added("facture.heic", heic).await;
    let (base, request) = played(200, message(&the_answer_for_ex_2041())).await;
    let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

    let read = given.read_through(&reading, added.id()).await;

    assert_eq!(read.state(), &InvoiceState::ToReview);
    let body = body_of(&request.await.expect("one request"));
    let image = &body["messages"][0]["content"][0];
    assert_eq!(image["type"], "image");
    assert_eq!(image["source"]["media_type"], "image/jpeg");
    let sent = BASE64
        .decode(image["source"]["data"].as_str().expect("its data"))
        .expect("base 64");
    assert!(sent.starts_with(&[0xFF, 0xD8, 0xFF]), "a JPEG");
    #[cfg(target_os = "macos")]
    {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("sent.jpg");
        std::fs::write(&path, &sent).expect("written");
        let output = std::process::Command::new("sips")
            .args(["-g", "pixelWidth", "-g", "pixelHeight"])
            .arg(&path)
            .output()
            .expect("sips runs");
        let text = String::from_utf8_lossy(&output.stdout).to_string();
        assert!(text.contains("pixelWidth: 1568"), "{text}");
        assert!(text.contains("pixelHeight: 940"), "{text}");
    }
    #[cfg(not(target_os = "macos"))]
    assert_eq!(sent, elsewhere::PREPARED);
}

/// A PDF of 601 blank pages, past the 600 of Anthropic's page on PDF support.
fn a_pdf_of_601_pages() -> Vec<u8> {
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    let pages = 601;
    let kids: Vec<String> = (0..pages).map(|page| format!("{} 0 R", page + 3)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {pages} /MediaBox [0 0 595 842] >>",
            kids.join(" ")
        ),
    ];
    objects.extend((0..pages).map(|_| "<< /Type /Page /Parent 2 0 R >>".to_string()));
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let xref = pdf.len();
    pdf.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for offset in offsets {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    pdf.into_bytes()
}

#[tokio::test]
async fn ac3_a_pdf_past_the_limits_of_anthropic_is_file_unreadable_and_nothing_is_sent() {
    let given = Given::the_example_data();
    let added = given.added("longue.pdf", a_pdf_of_601_pages()).await;
    let (base, mut request) = played(200, message(&the_answer_for_ex_2041())).await;
    let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

    let read = given.read_through(&reading, added.id()).await;

    assert_eq!(
        read.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::FileUnreadable)
        }
    );
    assert!(read.readings().is_empty());
    assert!(given.ledger.kept().is_empty());
    assert!(request.try_recv().is_err(), "nothing sent");
}

#[tokio::test]
async fn ac4_the_failures_of_the_api_are_said_and_each_message_answered_is_kept_with_its_cost() {
    for (status, body, failure) in [
        (
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#.to_string(),
            InvoiceReadingFailure::KeyRefused,
        ),
        (
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API."}}"#.to_string(),
            InvoiceReadingFailure::NoCredit,
        ),
        (
            529,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#.to_string(),
            InvoiceReadingFailure::ProviderBusy,
        ),
        (
            200,
            message(&json!({
                "shows": "no_prices",
                "supplier": { "written": "", "proposed": "" },
                "number": "", "date": "", "amountExcludingVat": "", "vat": "",
                "amountIncludingVat": "", "lines": [],
            })),
            InvoiceReadingFailure::NotAnInvoice,
        ),
    ] {
        let given = Given::the_example_data();
        let added = given.ex_2041_added().await;
        let (base, _request) = played(status, body).await;
        let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

        let read = given.read_through(&reading, added.id()).await;

        assert_eq!(
            read.state(),
            &InvoiceState::ToRead {
                failure: Some(failure)
            },
            "{status}"
        );
        if failure == InvoiceReadingFailure::NotAnInvoice {
            assert_eq!(read.readings(), [THE_READING], "a message answered");
            assert_eq!(given.ledger.kept(), [the_reading_kept()]);
        } else {
            assert!(read.readings().is_empty(), "an error is no message: {status}");
            assert!(given.ledger.kept().is_empty(), "{status}");
        }
    }
}

#[tokio::test]
async fn ac4_no_connection_is_provider_unreachable_and_keeps_no_reading_however_often_read() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added().await;
    let base = nowhere().await;
    let reading = given.reading_on(&base, InMemoryKeyStore::holding(KEY));

    for _ in 0..3 {
        let read = given.read_through(&reading, added.id()).await;

        assert_eq!(
            read.state(),
            &InvoiceState::ToRead {
                failure: Some(InvoiceReadingFailure::ProviderUnreachable)
            }
        );
        assert!(read.readings().is_empty());
    }
    assert!(given.ledger.kept().is_empty(), "the cost is unchanged");
}

#[tokio::test]
async fn ac4_no_key_kept_is_key_missing_and_nothing_is_sent() {
    let given = Given::the_example_data();
    let added = given.ex_2041_added().await;
    let (base, mut request) = played(200, message(&the_answer_for_ex_2041())).await;
    let reading = given.reading_on(&base, InMemoryKeyStore::default());

    let read = given.read_through(&reading, added.id()).await;

    assert_eq!(
        read.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::KeyMissing)
        }
    );
    assert!(read.readings().is_empty());
    assert!(given.ledger.kept().is_empty());
    assert!(request.try_recv().is_err(), "nothing sent");
}
