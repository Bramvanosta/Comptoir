//! The printing of a document the core wrote (CPT-26.20), as the sheet "Imprimer" asks it
//! (`AL-imprimer-*`): the printers for its field "Imprimante", the default one first; "Imprimer",
//! the document sent to the printer chosen with its copies, without the system's print sheet
//! (decisions.md, "The choices of the tickets of AL", choice 35); "Enregistrer en PDF", the
//! document written where the save dialog says, under the name the core proposes, whole or not at
//! all. A document the core does not hold is refused `unknown_document`, a printer the system no
//! longer lists `unknown_printer`.

use uuid::Uuid;

use super::forecast_workbook::written;
use crate::contract::{DocumentSaved, ErrorDto, PrinterShown, RefusedField, sentence_of};
use crate::export::{ExportDialogs, ExportSaid, SavedFile};
use crate::printing::{
    COPIES, PrintJob, PrintRefused, Printers, WrittenDocument, WrittenDocuments,
};

/// A document saved, "Enregistrer en PDF".
pub const A_DOCUMENT: SavedFile = SavedFile {
    dialog_title: "Enregistrer en PDF",
    kind: "Document PDF",
    extension: "pdf",
    done_title: "Le PDF est enregistr\u{E9}.",
    failed_title: "L'enregistrement du PDF a \u{E9}chou\u{E9}.",
};

/// The message of a document the core does not hold.
pub const UNKNOWN_DOCUMENT_MESSAGE: &str = "no document written by the core has this identifier";

/// The message of copies outside `COPIES`.
pub const COPIES_MESSAGE: &str = "de 1 \u{E0} 99 copies";

/// The message of the print the system did not send, the interface's own: what the system said
/// goes to the log.
pub const PRINT_FAILED_MESSAGE: &str =
    "L'impression n'est pas partie. V\u{E9}rifie l'imprimante et r\u{E9}essaie.";

/// The message of a printer the system no longer lists, which it names.
pub fn unknown_printer_message(printer: &str) -> String {
    format!(
        "L'imprimante \u{AB}\u{A0}{printer}\u{A0}\u{BB} n'est plus disponible\u{A0}: choisis-en une autre."
    )
}

/// The printers of the system for the field "Imprimante": the default one first, the others in the
/// system's order.
pub async fn list_printers_inner(printers: &impl Printers) -> Result<Vec<PrinterShown>, ErrorDto> {
    let mut listed = printers
        .printers()
        .await
        .map_err(ErrorDto::system_refused)?;
    // A stable sort: the default one first, the others as the system lists them.
    listed.sort_by_key(|printer| !printer.is_default);
    Ok(listed
        .into_iter()
        .map(|printer| PrinterShown {
            name: printer.name,
            is_default: printer.is_default,
        })
        .collect())
}

/// "Imprimer": the document sent to the printer chosen with its copies. Refused `unknown_document`
/// when the core does not hold it, `invalid_input` on `copies` outside 1 to 99, `unknown_printer`
/// when the system no longer lists the printer, and `print_failed` when the system did not send it.
pub async fn print_document_inner(
    documents: &WrittenDocuments,
    printers: &impl Printers,
    document: Uuid,
    printer: &str,
    copies: u32,
) -> Result<(), ErrorDto> {
    let document = held(documents, document)?;
    if !COPIES.contains(&copies) {
        return Err(ErrorDto::invalid_input("copies", COPIES_MESSAGE));
    }
    let listed = printers
        .printers()
        .await
        .map_err(ErrorDto::system_refused)?;
    if !listed.iter().any(|one| one.name == printer) {
        return Err(unknown_printer(printer));
    }
    let job = PrintJob {
        printer,
        name: &document.file_name,
        pdf: &document.pdf,
        copies,
    };
    printers.print(job).await.map_err(|refused| match refused {
        PrintRefused::UnknownPrinter => unknown_printer(printer),
        PrintRefused::Failed(why) => {
            eprintln!("comptoir: the print on {printer} was not sent: {why}");
            ErrorDto::PrintFailed {
                message: PRINT_FAILED_MESSAGE.to_string(),
            }
        }
    })
}

/// "Enregistrer en PDF": the save dialog proposes the document's name, then the file is written
/// there whole, or nothing is left, and a dialog says how it ended. Cancelled, nothing is written
/// nor said. Refused `unknown_document` when the core does not hold it.
pub async fn save_document_inner(
    documents: &WrittenDocuments,
    dialogs: &impl ExportDialogs,
    document: Uuid,
) -> Result<DocumentSaved, ErrorDto> {
    let document = held(documents, document)?;
    let Some(destination) = dialogs
        .ask_destination(&A_DOCUMENT, &document.file_name)
        .await
    else {
        return Ok(DocumentSaved::Cancelled);
    };
    let (said, saved) = match written(&destination, &document.pdf, "Le PDF") {
        Ok(()) => (
            ExportSaid::Done {
                destination: destination.clone(),
            },
            DocumentSaved::Written {
                file: destination.to_string_lossy().into_owned(),
            },
        ),
        Err(reason) => (
            ExportSaid::Failed {
                reason: reason.clone(),
            },
            DocumentSaved::Failed { reason },
        ),
    };
    dialogs.say(&A_DOCUMENT, &said);
    Ok(saved)
}

fn held(
    documents: &WrittenDocuments,
    document: Uuid,
) -> Result<std::sync::Arc<WrittenDocument>, ErrorDto> {
    documents
        .held(document)
        .ok_or_else(|| ErrorDto::UnknownDocument {
            message: sentence_of(UNKNOWN_DOCUMENT_MESSAGE),
        })
}

fn unknown_printer(printer: &str) -> ErrorDto {
    ErrorDto::UnknownPrinter {
        message: unknown_printer_message(printer),
        data: RefusedField {
            field: "printer".to_string(),
        },
    }
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::{AppHandle, State};
    use uuid::Uuid;

    use crate::contract::{DocumentSaved, ErrorDto, PrinterShown};
    use crate::desktop::NativeExportDialogs;
    use crate::printing::{SystemPrinters, WrittenDocuments};

    /// The printers of the system, the default one first.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_printers(app: AppHandle) -> Result<Vec<PrinterShown>, ErrorDto> {
        super::list_printers_inner(&SystemPrinters(app)).await
    }

    /// The document sent to the printer chosen with its copies, without the system's print sheet.
    #[tauri::command]
    #[specta::specta]
    pub async fn print_document(
        app: AppHandle,
        documents: State<'_, WrittenDocuments>,
        document: Uuid,
        printer: String,
        copies: u32,
    ) -> Result<(), ErrorDto> {
        super::print_document_inner(
            documents.inner(),
            &SystemPrinters(app),
            document,
            &printer,
            copies,
        )
        .await
    }

    /// The document written where the save dialog says; answers once the dialog that says it is
    /// done is shown, or the save dialog cancelled.
    #[tauri::command]
    #[specta::specta]
    pub async fn save_document(
        app: AppHandle,
        documents: State<'_, WrittenDocuments>,
        document: Uuid,
    ) -> Result<DocumentSaved, ErrorDto> {
        super::save_document_inner(documents.inner(), &NativeExportDialogs(app), document).await
    }
}
