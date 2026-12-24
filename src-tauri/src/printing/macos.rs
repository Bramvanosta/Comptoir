//! The printers of macOS: the names `NSPrinter` lists, the default one `NSPrintInfo`'s, and a PDF
//! printed by PDFKit's print operation (`printOperationForPrintInfo:scalingMode:autoRotate:`, from
//! macOS 10.7) on the `NSPrintInfo` of the printer chosen, its copies set, run without its print
//! panel nor its progress panel, so no system print sheet opens. AppKit prints on the main thread:
//! each call is run there and its answer sent back. `PDFDocument` is PDFKit's, which Quartz holds
//! on every macOS the application runs on, High Sierra included: Quartz is linked and the class
//! reached by its name.

use std::future::Future;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{NSPrintCopies, NSPrintInfo, NSPrintOperation, NSPrinter};
use objc2_foundation::{NSData, NSInteger, NSNumber, NSString};
use tauri::AppHandle;

use super::{PrintJob, PrintRefused, Printer, Printers};

// Quartz, which holds PDFKit and its `PDFDocument` from macOS 10.4.
#[link(name = "Quartz", kind = "framework")]
unsafe extern "C" {}

/// `kPDFPrintPageScaleNone`: the page printed at its size, as Typst placed it.
const PAGE_AT_ITS_SIZE: NSInteger = 0;

/// The printers of the system, reached on the main thread of the application.
pub(crate) struct SystemPrinters(pub(crate) AppHandle);

impl Printers for SystemPrinters {
    fn printers(&self) -> impl Future<Output = Result<Vec<Printer>, String>> + Send {
        let app = self.0.clone();
        async move { on_the_main_thread(&app, |_| listed()).await }
    }

    fn print(&self, job: PrintJob<'_>) -> impl Future<Output = Result<(), PrintRefused>> + Send {
        let app = self.0.clone();
        let printer = job.printer.to_string();
        let pdf = job.pdf.to_vec();
        let copies = job.copies;
        async move {
            on_the_main_thread(&app, move |main| printed(main, &printer, &pdf, copies))
                .await
                .unwrap_or_else(|why| Err(PrintRefused::Failed(why)))
        }
    }
}

/// Runs `work` on the main thread and answers what it answered.
async fn on_the_main_thread<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(MainThreadMarker) -> T + Send + 'static,
) -> Result<T, String> {
    let (answer, answered) = tokio::sync::oneshot::channel();
    app.run_on_main_thread(move || {
        // Tauri runs the closure on the main thread: the marker is always there.
        if let Some(main) = MainThreadMarker::new() {
            let _ = answer.send(work(main));
        }
    })
    .map_err(|e| format!("the main thread was not reached: {e}"))?;
    answered
        .await
        .map_err(|_| "the main thread did not answer".to_string())
}

/// The printers the system lists, in its order, the default one marked.
fn listed() -> Vec<Printer> {
    let default = NSPrintInfo::defaultPrinter().map(|printer| printer.name().to_string());
    NSPrinter::printerNames()
        .to_vec()
        .into_iter()
        .map(|name| {
            let name = name.to_string();
            Printer {
                is_default: default.as_deref() == Some(name.as_str()),
                name,
            }
        })
        .collect()
}

/// The PDF sent to the printer of that name with its copies, the page at its size, without a
/// margin added, a page in landscape turned to the paper; on the main thread, which the marker
/// proves.
fn printed(
    _main: MainThreadMarker,
    printer: &str,
    pdf: &[u8],
    copies: u32,
) -> Result<(), PrintRefused> {
    let Some(printer) = NSPrinter::printerWithName(&NSString::from_str(printer)) else {
        return Err(PrintRefused::UnknownPrinter);
    };
    let failed = |why: &str| PrintRefused::Failed(why.to_string());
    let class = AnyClass::get(c"PDFDocument").ok_or_else(|| failed("PDFKit is not loaded"))?;
    let data = NSData::with_bytes(pdf);
    // SAFETY: `alloc` and `initWithData:` are PDFDocument's, given an `NSData` that lives through
    // the call; the document is nil when PDFKit cannot read the bytes.
    let document: Option<Retained<AnyObject>> = unsafe {
        let allocated: Allocated<AnyObject> = msg_send![class, alloc];
        msg_send![allocated, initWithData: &*data]
    };
    let document = document.ok_or_else(|| failed("PDFKit did not read the PDF"))?;
    let info = NSPrintInfo::new();
    info.setPrinter(&printer);
    for margin in [
        NSPrintInfo::setTopMargin,
        NSPrintInfo::setBottomMargin,
        NSPrintInfo::setLeftMargin,
        NSPrintInfo::setRightMargin,
    ] {
        margin(&info, 0.0);
    }
    let count = NSNumber::new_u32(copies);
    let count: &AnyObject = &count;
    // SAFETY: the key is AppKit's own, and its value an `NSNumber`, as `NSPrintCopies` asks.
    unsafe { info.dictionary().insert(NSPrintCopies, count) };
    // SAFETY: the method is PDFDocument's from macOS 10.7, given a print info set up above, the
    // scaling mode `kPDFPrintPageScaleNone` and a BOOL; it runs on the main thread.
    let operation: Option<Retained<NSPrintOperation>> = unsafe {
        msg_send![
            &*document,
            printOperationForPrintInfo: &*info,
            scalingMode: PAGE_AT_ITS_SIZE,
            autoRotate: true
        ]
    };
    let operation = operation.ok_or_else(|| failed("PDFKit made no print operation"))?;
    operation.setShowsPrintPanel(false);
    operation.setShowsProgressPanel(false);
    if operation.runOperation() {
        Ok(())
    } else {
        Err(failed("the print operation did not run"))
    }
}
