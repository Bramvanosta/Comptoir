//! The operations of the reading of the invoices and of their list (CPT-29.13): the files chosen
//! in the open panel or dropped on the window, each added to read; a reading asked again
//! ("Réessayer"); and the list of the invoices with its words. The readings themselves are held by
//! the core (`InvoiceReadings`), off the thread of the window, one at a time.

use std::fmt::Display;
use std::future::Future;
use std::path::PathBuf;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_kernel::{
    CalendarDay, StationTime, folded_for_a_search, shown_amount, shown_count, shown_day,
    shown_number,
};
use comptoir_purchasing::{
    AddInvoiceOutcome, ArticleReading, InvoiceFileKind, InvoiceFileReading, InvoiceListing,
    InvoiceReadingFailure, InvoiceState, KeepInvoiceReadingOutcome, LineMatched, ListedInvoice,
    OfferReading, ReadInvoicePorts, VenueVat, list_invoices, read_invoice,
};
use uuid::Uuid;

use super::assistant::month_of;
use crate::contract::{
    ErrorDto, InvoiceFileGiven, InvoiceFilter, RefusedFile, ShownInvoice, ShownInvoiceState,
    ShownInvoices, sentence_of,
};
use crate::invoice_reading::{FileRefused, InvoiceReadings};

/// The open panel of the system, on PDF and images, several at once: the files chosen, none when
/// it is cancelled.
pub trait InvoiceFilesPanel {
    fn chosen_files(&self) -> impl Future<Output = Option<Vec<PathBuf>>> + Send;
}

/// Opens the open panel on PDF and images: the paths of the files chosen, none when the panel is
/// cancelled or nothing is chosen.
pub async fn choose_invoice_files_inner(
    panel: &impl InvoiceFilesPanel,
) -> Result<Option<Vec<String>>, ErrorDto> {
    let chosen = panel.chosen_files().await.filter(|paths| !paths.is_empty());
    Ok(chosen.map(|paths| {
        paths
            .into_iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect()
    }))
}

/// The refusal of a file the core does not read as an invoice, by its name, with the sentence of
/// the core.
fn file_unreadable(name: String, message: &str) -> ErrorDto {
    ErrorDto::FileUnreadable {
        message: sentence_of(message),
        data: RefusedFile { name },
    }
}

/// A file given, as its name and its bytes: a path read off the thread of the window.
async fn named_bytes(file: InvoiceFileGiven) -> Result<(String, Vec<u8>), ErrorDto> {
    match file {
        InvoiceFileGiven::Path { path } => {
            let path = PathBuf::from(path);
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let read = tokio::task::spawn_blocking(move || std::fs::read(path))
                .await
                .ok()
                .and_then(Result::ok);
            match read {
                Some(bytes) => Ok((name, bytes)),
                None => Err(file_unreadable(
                    name,
                    "the file cannot be read as an invoice: it cannot be opened",
                )),
            }
        }
        InvoiceFileGiven::Bytes { base64, name } => {
            let bytes = BASE64
                .decode(base64.trim())
                .map_err(|_| ErrorDto::invalid_input("files", "a file is not in base 64"))?;
            Ok((name, bytes))
        }
    }
}

/// Adds each file given as an invoice to read, by its path or by its bytes, then reads them one at
/// a time off the thread of the window: their identifiers, at once. A file that is no PDF and no
/// image, empty, of more than 30 MB or that cannot be opened is refused `file_unreadable`, naming
/// it, and no file given is added; bytes not in base 64 are refused on `files`.
pub async fn read_invoice_files_inner<R>(
    readings: &InvoiceReadings<R>,
    files: Vec<InvoiceFileGiven>,
) -> Result<Vec<Uuid>, ErrorDto>
where
    R: InvoiceFileReading + 'static,
{
    let mut given = Vec::with_capacity(files.len());
    for file in files {
        given.push(named_bytes(file).await?);
    }
    match readings
        .add_and_read(given)
        .await
        .map_err(ErrorDto::database)?
    {
        Ok(added) => Ok(added.into_iter().map(Uuid::from).collect()),
        Err(FileRefused { name, refusal }) => match refusal.outcome {
            AddInvoiceOutcome::FileUnreadable => Err(file_unreadable(name, &refusal.message)),
        },
    }
}

/// Reads again an invoice to read, as "Réessayer" asks it: refused `unknown_invoice` and
/// `invoice_read_already` for one to review or recorded.
pub async fn retry_invoice_reading_inner<R>(
    readings: &InvoiceReadings<R>,
    invoice_id: Uuid,
) -> Result<(), ErrorDto>
where
    R: InvoiceFileReading + 'static,
{
    let retried = readings
        .retry(invoice_id.into())
        .await
        .map_err(ErrorDto::database)?;
    retried.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            KeepInvoiceReadingOutcome::InvoiceReadAlready => {
                ErrorDto::InvoiceReadAlready { message }
            }
            KeepInvoiceReadingOutcome::UnknownInvoice
            | KeepInvoiceReadingOutcome::ReadingWithoutAnAnswer => {
                ErrorDto::UnknownInvoice { message }
            }
        }
    })
}

/// What the row of an invoice to read says of the failure of its last reading, as the screen of
/// the photo of a recipe says it (`photo_reading::failure_shown`): what happened, then what the
/// person can do; and whether "Réessayer" can ask it again, for a reading that was not answered.
fn failure_said(failure: InvoiceReadingFailure) -> (&'static str, Option<&'static str>, bool) {
    match failure {
        InvoiceReadingFailure::ProviderUnreachable => ("Attend le réseau", None, true),
        InvoiceReadingFailure::KeyMissing => (
            "La lecture des factures n'est pas activée.",
            Some("Active-la avec ta clé Anthropic dans les Réglages, onglet Assistant."),
            true,
        ),
        InvoiceReadingFailure::KeyRefused => (
            "Clé refusée par Anthropic.",
            Some("Vérifie-la dans les Réglages, onglet Assistant."),
            true,
        ),
        InvoiceReadingFailure::NoCredit => (
            "Le compte Anthropic n'a plus de crédit.",
            Some("Ajoute du crédit sur ton compte, puis réessaie."),
            true,
        ),
        InvoiceReadingFailure::ProviderBusy => (
            "Anthropic est occupé pour l'instant.",
            Some("Réessaie dans un moment."),
            true,
        ),
        InvoiceReadingFailure::FileUnreadable => (
            "Rien n'a pu être lu dans ce fichier.",
            Some("Choisis un autre fichier, ou une photo plus nette."),
            false,
        ),
        InvoiceReadingFailure::NotAnInvoice => (
            "Aucune facture dans ce fichier.",
            Some("Choisis un autre fichier."),
            false,
        ),
    }
}

/// What the state of an invoice to review says: `À relire`, with its lines to link,
/// `À relire, 1 ligne à relier`.
fn to_review_said(lines_to_link: u64) -> String {
    if lines_to_link == 0 {
        "À relire".to_string()
    } else {
        format!(
            "À relire, {} à relier",
            shown_count(lines_to_link, "ligne", "lignes")
        )
    }
}

/// Whether an invoice holds the search folded, in its number, the name of its supplier or the
/// label of a line.
fn holds(invoice: &ListedInvoice, folded: &str) -> bool {
    let held = |text: &str| folded_for_a_search(text).contains(folded);
    invoice.number.as_deref().is_some_and(held)
        || invoice.supplier_name().is_some_and(held)
        || invoice.labels.iter().any(|label| held(label))
}

/// The row of an invoice, its lines to link counted for one to review, its amount the one the
/// venue counts.
fn shown_invoice(
    invoice: &ListedInvoice,
    lines_to_link: u64,
    subject_to_vat: bool,
) -> ShownInvoice {
    let (state, state_shown, hint_shown, can_retry) = match invoice.state {
        InvoiceState::ToRead { failure: None } => (
            ShownInvoiceState::ToRead,
            "Pas encore lue".to_string(),
            None,
            false,
        ),
        InvoiceState::ToRead {
            failure: Some(failure),
        } => {
            let (said, hint, can_retry) = failure_said(failure);
            let state = if failure == InvoiceReadingFailure::ProviderUnreachable {
                ShownInvoiceState::WaitingForTheNetwork
            } else {
                ShownInvoiceState::Failed
            };
            (state, said.to_string(), hint.map(str::to_string), can_retry)
        }
        InvoiceState::ToReview => (
            ShownInvoiceState::ToReview,
            to_review_said(lines_to_link),
            None,
            false,
        ),
        InvoiceState::Recorded { .. } => (
            ShownInvoiceState::Recorded,
            "Enregistrée".to_string(),
            None,
            false,
        ),
    };
    let is_read = !matches!(invoice.state, InvoiceState::ToRead { .. });
    let amount = if subject_to_vat {
        invoice.amount_excluding_vat.as_ref()
    } else {
        invoice.amount_including_vat.as_ref()
    };
    let line_count = u64::try_from(invoice.line_count).expect("far fewer lines than 2^64");
    ShownInvoice {
        id: invoice.id.into(),
        state,
        is_a_photo: invoice.file_kind != InvoiceFileKind::Pdf,
        title: invoice
            .number
            .clone()
            .unwrap_or_else(|| invoice.file_name.clone()),
        supplier_shown: invoice.supplier_name().map(str::to_string),
        date_shown: invoice.date.as_ref().map(shown_day),
        lines_shown: is_read.then(|| shown_number(line_count)),
        amount_shown: amount.map(shown_amount),
        state_shown,
        hint_shown,
        can_retry,
    }
}

/// The first letter of a text in capital.
fn with_a_capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_uppercase(), letters.as_str())
    })
}

/// The subtitle of the toolbar: the month of today at the venue, its invoices by their date, and
/// the invoices to review, `Novembre, 8 factures, 2 à relire`; without the last part when none is
/// to review, and `aucune facture` for a month without one.
fn subtitle_of(invoices: &[ListedInvoice], today: &CalendarDay) -> String {
    let of_the_month = invoices
        .iter()
        .filter(|invoice| {
            invoice
                .date
                .as_ref()
                .is_some_and(|day| day.year() == today.year() && day.month() == today.month())
        })
        .count();
    let to_review = invoices
        .iter()
        .filter(|invoice| invoice.state == InvoiceState::ToReview)
        .count();
    let month = with_a_capital(month_of(today));
    let of_the_month = u64::try_from(of_the_month).expect("far fewer invoices than 2^64");
    let counted = if of_the_month == 0 {
        "aucune facture".to_string()
    } else {
        shown_count(of_the_month, "facture", "factures")
    };
    if to_review == 0 {
        format!("{month}, {counted}")
    } else {
        let to_review = u64::try_from(to_review).expect("far fewer invoices than 2^64");
        format!("{month}, {counted}, {} à relire", shown_number(to_review))
    }
}

/// The invoices of the filter in the order of the list, each with its words, the subtitle of the
/// toolbar and the heading of the amounts. One read of the list, which reads no file, and one read
/// of each invoice to review, whose lines to link are read again as its screen reads them
/// (`read_invoice`).
pub async fn list_invoices_inner<L, V, E>(
    invoices: &L,
    venue: &V,
    station_time: &dyn StationTime,
    filter: InvoiceFilter,
) -> Result<ShownInvoices, ErrorDto>
where
    L: InvoiceListing<Error = E> + ArticleReading<Error = E> + OfferReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let listed = list_invoices(invoices).await.map_err(ErrorDto::database)?;
    let subject_to_vat = venue
        .venue_is_subject_to_vat()
        .await
        .map_err(ErrorDto::database)?;
    let subtitle = subtitle_of(&listed, &station_time.today());
    let folded = folded_for_a_search(&filter.search);
    let mut shown = Vec::new();
    for invoice in listed.iter().filter(|invoice| {
        let of_the_supplier = filter.supplier_id.is_none_or(|supplier_id| {
            invoice
                .supplier
                .as_ref()
                .is_some_and(|(id, _)| Uuid::from(*id) == supplier_id)
        });
        of_the_supplier && (folded.is_empty() || holds(invoice, &folded))
    }) {
        let mut lines_to_link = 0;
        if invoice.state == InvoiceState::ToReview {
            let ports = ReadInvoicePorts {
                invoices,
                venue,
                station_time,
            };
            if let Ok(read) = read_invoice(ports, invoice.id)
                .await
                .map_err(ErrorDto::database)?
            {
                let to_link = read
                    .lines
                    .iter()
                    .filter(|line| matches!(line.matched, LineMatched::ToLink(_)))
                    .count();
                lines_to_link = u64::try_from(to_link).expect("far fewer lines than 2^64");
            }
        }
        shown.push(shown_invoice(invoice, lines_to_link, subject_to_vat));
    }
    Ok(ShownInvoices {
        subtitle,
        amount_heading: if subject_to_vat {
            "Montant HT"
        } else {
            "Montant"
        }
        .to_string(),
        invoices: shown,
    })
}

/// The Tauri commands of the reading of the invoices and of their list, on the readings, the open
/// panel, Purchasing and the venue of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use std::path::PathBuf;

    use comptoir_sqlite::SqliteReadingLedger;
    use tauri::{AppHandle, Manager, State};
    use tauri_plugin_dialog::DialogExt;
    use uuid::Uuid;

    use super::InvoiceFilesPanel;
    use crate::assistant::{ClaudeInvoiceReading, Keychain, SipsPreparation};
    use crate::contract::{ErrorDto, InvoiceFileGiven, InvoiceFilter, ShownInvoices};
    use crate::invoice_reading::InvoiceReadings;
    use crate::purchasing::Purchasing;
    use crate::venue::VatOfTheVenue;

    /// The readings of the application: Anthropic's API with the key of the Keychain, a photo made
    /// ready by `sips`, each reading kept in the ledger of the database before the invoice names
    /// it.
    pub type DesktopInvoiceReadings =
        InvoiceReadings<ClaudeInvoiceReading<Keychain, SqliteReadingLedger, SipsPreparation>>;

    /// The kinds of file the open panel offers: a PDF, and the images `sips` makes a JPEG of.
    const INVOICE_EXTENSIONS: [&str; 7] = ["pdf", "jpg", "jpeg", "png", "heic", "heif", "webp"];

    /// The open panel of macOS, on the main window.
    struct DialogPanel(AppHandle);

    impl InvoiceFilesPanel for DialogPanel {
        async fn chosen_files(&self) -> Option<Vec<PathBuf>> {
            let app = self.0.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let mut dialog = app
                    .dialog()
                    .file()
                    .set_title("Lire une facture")
                    .add_filter("PDF et images", &INVOICE_EXTENSIONS);
                if let Some(window) = app.get_webview_window(crate::desktop::MAIN_WINDOW) {
                    dialog = dialog.set_parent(&window);
                }
                dialog.blocking_pick_files()
            })
            .await
            .ok()
            .flatten()
            .map(|paths| {
                paths
                    .into_iter()
                    .filter_map(|path| path.into_path().ok())
                    .collect()
            })
        }
    }

    /// Opens the open panel on PDF and images: `choose_invoice_files_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn choose_invoice_files(app: AppHandle) -> Result<Option<Vec<String>>, ErrorDto> {
        super::choose_invoice_files_inner(&DialogPanel(app)).await
    }

    /// Adds the files given and reads them: `read_invoice_files_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_invoice_files(
        readings: State<'_, DesktopInvoiceReadings>,
        files: Vec<InvoiceFileGiven>,
    ) -> Result<Vec<Uuid>, ErrorDto> {
        super::read_invoice_files_inner(readings.inner(), files).await
    }

    /// Reads an invoice to read again: `retry_invoice_reading_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn retry_invoice_reading(
        readings: State<'_, DesktopInvoiceReadings>,
        invoice_id: Uuid,
    ) -> Result<(), ErrorDto> {
        super::retry_invoice_reading_inner(readings.inner(), invoice_id).await
    }

    /// The list of the invoices: `list_invoices_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_invoices(
        purchasing: State<'_, Purchasing>,
        filter: InvoiceFilter,
    ) -> Result<ShownInvoices, ErrorDto> {
        let ports = purchasing.ports().await;
        super::list_invoices_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            filter,
        )
        .await
    }
}
