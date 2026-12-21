//! The assistant of the journeys' shell: its key kept in memory and checked without the provider,
//! a photo read as a fictional sheet and a file read as a fictional invoice without the provider,
//! a first page drawn as a white page and a file opened as if in Aperçu, so that no journey touches
//! the Keychain of the machine, Anthropic's API or the applications of the machine.

use std::convert::Infallible;
use std::sync::Mutex;

use comptoir_assistant::{
    ApiKey, KeyCheck, KeyCheckFailure, KeyStore, PhotoPreparation, PhotoUnreadable, PreparedPhoto,
};
use comptoir_purchasing::{
    InvoiceAsRead, InvoiceFile, InvoiceFileRead, InvoiceFileReading, InvoiceLineAsRead,
    InvoiceLineProposalAsRead, InvoiceNamesKnown, InvoiceReadingFailure,
};
use comptoir_recipes::{
    ApplianceAsRead, LineAsRead, NamesKnown, PhotoShows, ReadAndProposed, ReadingFailure,
    RecipeSheetReading, SheetAsRead, StepAsRead, TimeAsRead,
};

use crate::commands::{DrawnPage, InvoiceFileOpening, InvoicePages};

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

/// A white page of one pixel, a PNG: the first page of every PDF in the journeys.
const WHITE_PAGE: [u8; 67] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x00, 0x00, 0x00, 0x00, 0x3a, 0x7e, 0x9b,
    0x55, 0x00, 0x00, 0x00, 0x0a, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0x0f, 0x00, 0x01,
    0x01, 0x01, 0x00, 0xb1, 0x38, 0xf6, 0x14, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae,
    0x42, 0x60, 0x82,
];

/// A page of a PDF drawn without `sips`: a white page of one, its first, whatever the PDF and the
/// page asked.
pub struct JourneysPages;

impl InvoicePages for JourneysPages {
    async fn page_of(&self, _pdf: &[u8], _page: usize) -> Option<DrawnPage> {
        Some(DrawnPage {
            png: WHITE_PAGE.to_vec(),
            page: 1,
            pages: Some(1),
        })
    }
}

/// Aperçu in the journeys, which open nothing on the machine: the file is as if opened.
pub struct JourneysOpening;

impl InvoiceFileOpening for JourneysOpening {
    async fn open_in_preview(
        &self,
        _invoice_id: uuid::Uuid,
        _name: &str,
        _bytes: &[u8],
    ) -> Result<(), String> {
        Ok(())
    }

    async fn forget(&self, _invoice_id: uuid::Uuid) {}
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

/// The sheet of the mockup as a reading reads it: eight lines, two of them to review, the names
/// proposed with their capital, and four steps, written short on the sheet and proposed as
/// sentences, their times sorted (examples, fictional).
pub fn the_cake_of_the_mockup() -> SheetAsRead {
    let line =
        |written: &str, quantity: &str, unit: &str, name: (&str, &str), note: Option<&str>| {
            let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
            LineAsRead {
                written: written.to_string(),
                quantity: given(quantity),
                unit: given(unit),
                name: ReadAndProposed {
                    written: given(name.0),
                    proposed: given(name.1),
                },
                note: note.map(str::to_string),
                is_legible: true,
            }
        };
    let time = |written: &str, minutes: i64| TimeAsRead {
        written: written.to_string(),
        minutes,
    };
    let mut illegible = line("1 pinc… s…", "", "", ("", ""), None);
    illegible.is_legible = false;
    SheetAsRead {
        shows: PhotoShows::ARecipe,
        name: ReadAndProposed::proposing("Cake citron pavot (2 cakes)", "Cake citron pavot"),
        r#yield: Some("Pour 2 cakes".to_string()),
        category: Some("Biscuits".to_string()),
        lines: vec![
            line("250 g farine", "250", "g", ("farine", "Farine T55"), None),
            line("200 g sucre", "200", "g", ("sucre", "Sucre semoule"), None),
            line(
                "150 g beurre fondu",
                "150",
                "g",
                ("beurre", "Beurre doux"),
                Some("fondu"),
            ),
            line("4 oeufs", "4", "", ("oeufs", "Oeufs entiers"), None),
            line(
                "zestes 2 citrons",
                "2",
                "",
                ("citrons", "Citron jaune"),
                Some("zestes"),
            ),
            line("20 g pavot", "20", "g", ("pavot", "Graines de pavot"), None),
            line(
                "1 sachet levure",
                "1",
                "sachet",
                ("levure", "Levure chimique"),
                None,
            ),
            illegible,
        ],
        steps: vec![
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "blanchir oeufs + sucre, zestes 10 min",
                    "Blanchir les oeufs et le sucre, ajouter les zestes.",
                ),
                working: Some(time("10 min", 10)),
                ..StepAsRead::default()
            },
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "farine, levure, pavot puis beurre 10 min",
                    "Ajouter la farine, la levure et le pavot, puis le beurre fondu.",
                ),
                working: Some(time("10 min", 10)),
                ..StepAsRead::default()
            },
            StepAsRead {
                text: ReadAndProposed::proposing(
                    "cuire 45 min à 165, four ventilé",
                    "Cuire à 165 °C.",
                ),
                appliance: Some(ApplianceAsRead {
                    name: "Four ventilé".to_string(),
                    time: time("45 min", 45),
                }),
                ..StepAsRead::default()
            },
            StepAsRead {
                text: ReadAndProposed::as_written(
                    "Imbiber de sirop de citron à la sortie du four.",
                ),
                ..StepAsRead::default()
            },
        ],
    }
}

/// What a fictional file holds for the reading of the journeys to read no invoice in it.
pub const NOT_AN_INVOICE_MARK: &[u8] = b"pas-une-facture";

/// What a fictional file holds for the reading of the journeys to find no network.
pub const NO_NETWORK_MARK: &[u8] = b"pas-de-reseau";

/// Whether the bytes hold the mark.
fn holds_the_mark(bytes: &[u8], mark: &[u8]) -> bool {
    bytes.windows(mark.len()).any(|part| part == mark)
}

/// Reads every file as EX-2041 of the example set, without the provider and without a reading by
/// AI kept, but a file that holds `NOT_AN_INVOICE_MARK`, read as no invoice, and one that holds
/// `NO_NETWORK_MARK`, which never reaches the provider.
pub struct JourneysInvoiceReading;

impl InvoiceFileReading for JourneysInvoiceReading {
    async fn read_invoice_file(
        &self,
        file: &InvoiceFile,
        _names: &InvoiceNamesKnown,
    ) -> InvoiceFileRead {
        tokio::time::sleep(READING_TIME).await;
        let answer = if holds_the_mark(file.bytes(), NO_NETWORK_MARK) {
            Err(InvoiceReadingFailure::ProviderUnreachable)
        } else if holds_the_mark(file.bytes(), NOT_AN_INVOICE_MARK) {
            Err(InvoiceReadingFailure::NotAnInvoice)
        } else {
            Ok(the_invoice_ex_2041())
        };
        InvoiceFileRead {
            answer,
            reading: None,
        }
    }
}

/// EX-2041 of Laiterie exemple as a reading answers it, as the example set writes it: each figure
/// as printed, the supplier, the butter and the milk proposed by their names (examples,
/// fictional). The shell holds no example data: `tests/journeys_shell.rs` holds this
/// answer to the set's.
pub fn the_invoice_ex_2041() -> InvoiceAsRead {
    let line = |label: &str,
                quantity: &str,
                pack: Option<&str>,
                prices: (&str, &str),
                article: Option<&str>| {
        InvoiceLineAsRead {
            label: label.to_string(),
            quantity: Some(quantity.to_string()),
            pack_name: pack.map(str::to_string),
            unit_price: Some(prices.0.to_string()),
            amount: Some(prices.1.to_string()),
            vat_rate: Some("5,5".to_string()),
            article_proposed: article.map(str::to_string),
            proposal: None,
        }
    };
    // What the reading proposes to create of a line: an ingredient named, dosed and packed as
    // printed, or a charge.
    let proposing = |line: InvoiceLineAsRead, proposal: [&str; 6]| {
        let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
        let [kind, name, dosed_in, size, unit, container] = proposal;
        InvoiceLineAsRead {
            proposal: Some(InvoiceLineProposalAsRead {
                kind: given(kind),
                name: given(name),
                article_type: (kind == "article").then(|| "ingredient".to_string()),
                dosed_in: given(dosed_in),
                pack_size: given(size),
                pack_unit: given(unit),
                pack_name: given(container),
                ..InvoiceLineProposalAsRead::default()
            }),
            ..line
        }
    };
    InvoiceAsRead {
        is_an_invoice: true,
        supplier_written: Some("LAITERIE EXEMPLE".to_string()),
        supplier_proposed: Some("Laiterie exemple".to_string()),
        number: Some("EX-2041".to_string()),
        date: Some("28/11/2026".to_string()),
        amount_excluding_vat: Some("126,10".to_string()),
        vat: Some("6,94".to_string()),
        amount_including_vat: Some("133,04".to_string()),
        lines: vec![
            proposing(
                line(
                    "BEURRE DX 82% PLQ 1KG",
                    "10",
                    Some("plaque"),
                    ("9,60", "96,00"),
                    Some("Beurre doux 82 %"),
                ),
                ["article", "Beurre doux 82 %", "gram", "1", "kg", "plaque"],
            ),
            proposing(
                line(
                    "LAIT ENTIER 1L",
                    "12",
                    Some("brique"),
                    ("1,00", "12,00"),
                    Some("Lait entier"),
                ),
                ["article", "Lait entier", "litre", "1", "l", "brique"],
            ),
            proposing(
                line("MASCARPONE 500G", "4", Some("pot"), ("3,40", "13,60"), None),
                ["article", "Mascarpone", "gram", "500", "g", "pot"],
            ),
            proposing(
                line("PARTICIPATION LIVRAISON", "1", None, ("4,50", "4,50"), None),
                ["charge", "", "", "", "", ""],
            ),
        ],
    }
}
