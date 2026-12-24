//! A PDF the core wrote, printed on the printer chosen or saved (CPT-26.20). The core writes each
//! PDF a person prints (the poster, the labels, the sheet, the dossier of a recipe) and holds it as
//! a document, which the sheet "Imprimer" names by its identifier: "Imprimer" sends its bytes to
//! the printer chosen with its copies, without the system's print sheet, and "Enregistrer en PDF"
//! writes them where the save dialog says (decisions.md, "The choices of the tickets of AL",
//! choice 35). A document the core no longer holds is refused, so nothing the interface sends is
//! ever printed or written but what the core wrote.
//!
//! The printers are a port, `Printers`: the system's (`SystemPrinters`, AppKit and PDFKit, from
//! macOS 10.7), the journeys' shell's, which writes each print into a folder, and the fake of the
//! tests (`testing::FakePrinters`), so that no test reaches a real printer.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use comptoir_kernel::IdGenerator;
use uuid::Uuid;

#[cfg(all(feature = "desktop", target_os = "macos"))]
mod macos;
#[cfg(all(feature = "desktop", target_os = "macos"))]
pub(crate) use macos::SystemPrinters;

/// The printers of a system other than macOS, where the desktop shell is only built and checked:
/// none listed, nothing printed.
#[cfg(all(feature = "desktop", not(target_os = "macos")))]
pub(crate) struct SystemPrinters(#[allow(dead_code)] pub(crate) tauri::AppHandle);

#[cfg(all(feature = "desktop", not(target_os = "macos")))]
impl Printers for SystemPrinters {
    async fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(Vec::new())
    }

    async fn print(&self, _job: PrintJob<'_>) -> Result<(), PrintRefused> {
        Err(PrintRefused::UnknownPrinter)
    }
}

/// A printer the system lists: its name, as the system names it, and whether it is the default
/// one, which the sheet "Imprimer" chooses when it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printer {
    pub name: String,
    pub is_default: bool,
}

/// The fewest and the most copies of one print: the stepper of the sheet "Imprimer" counts from 1,
/// and a print of more than 99 copies is taken for a slip of the keyboard.
pub const COPIES: std::ops::RangeInclusive<u32> = 1..=99;

/// What a printer is asked to print: the bytes of a PDF, its name, which the system's queue and the
/// journeys' shell show, the printer by its name, and the copies, within `COPIES`.
#[derive(Debug, Clone, Copy)]
pub struct PrintJob<'a> {
    pub printer: &'a str,
    pub name: &'a str,
    pub pdf: &'a [u8],
    pub copies: u32,
}

/// Why a print was not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrintRefused {
    /// The system no longer lists the printer.
    UnknownPrinter,
    /// The system did not send the print, for this reason, which goes to the log.
    Failed(String),
}

/// The printers of the system, and a PDF printed on one of them without the system's print sheet.
pub trait Printers: Sync {
    /// The printers the system lists, in its order, the default one marked; an error says why the
    /// system could not list them.
    fn printers(&self) -> impl Future<Output = Result<Vec<Printer>, String>> + Send;

    /// Sends the print to the printer it names, with its copies.
    fn print(&self, job: PrintJob<'_>) -> impl Future<Output = Result<(), PrintRefused>> + Send;
}

/// A document the core wrote: the bytes of its PDF and the name of its file, which the save dialog
/// proposes ("Allergènes, Tartelette citron meringuée.pdf", an example).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenDocument {
    pub file_name: String,
    pub pdf: Vec<u8>,
}

/// How many documents the core holds at once: those of the sheets a person may have open, the
/// latest kept, the oldest let go first.
pub const DOCUMENTS_HELD: usize = 8;

/// The documents the core wrote and holds until they are printed or saved, each by an identifier
/// the core made; the latest `DOCUMENTS_HELD`, in memory alone, none kept after the application
/// quits.
pub struct WrittenDocuments {
    ids: Arc<dyn IdGenerator>,
    held: Mutex<VecDeque<(Uuid, Arc<WrittenDocument>)>>,
}

impl WrittenDocuments {
    /// None held yet, their identifiers made by `ids`.
    pub fn new(ids: Arc<dyn IdGenerator>) -> Self {
        Self {
            ids,
            held: Mutex::new(VecDeque::with_capacity(DOCUMENTS_HELD)),
        }
    }

    /// Holds a document the core wrote and answers its identifier; past `DOCUMENTS_HELD`, the
    /// oldest is let go.
    pub fn hold(&self, document: WrittenDocument) -> Uuid {
        let id = self.ids.new_id();
        let mut held = self.locked();
        if held.len() == DOCUMENTS_HELD {
            held.pop_front();
        }
        held.push_back((id, Arc::new(document)));
        id
    }

    /// The document of the identifier, while the core holds it.
    pub fn held(&self, id: Uuid) -> Option<Arc<WrittenDocument>> {
        self.locked()
            .iter()
            .find(|(held, _)| *held == id)
            .map(|(_, document)| Arc::clone(document))
    }

    fn locked(&self) -> MutexGuard<'_, VecDeque<(Uuid, Arc<WrittenDocument>)>> {
        // A list of documents is whole after any push or pop: one left by a panic is still read.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The fake printers of the tests: the printers they list, and each print they receive, kept so a
/// test reads its bytes and its copies. No print leaves the process.
#[cfg(any(test, feature = "test-support"))]
pub mod testing {
    use std::sync::{Mutex, PoisonError};

    use super::{PrintJob, PrintRefused, Printer, Printers};

    /// A print the fake received.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Printed {
        pub printer: String,
        pub name: String,
        pub pdf: Vec<u8>,
        pub copies: u32,
    }

    /// Printers listed as given, in that order; a print on one they do not list is refused as the
    /// system refuses it.
    #[derive(Debug, Default)]
    pub struct FakePrinters {
        listed: Vec<Printer>,
        printed: Mutex<Vec<Printed>>,
    }

    impl FakePrinters {
        /// The printers named, the one at `default` the default one.
        pub fn listing(names: &[&str], default: Option<usize>) -> Self {
            Self {
                listed: names
                    .iter()
                    .enumerate()
                    .map(|(at, name)| Printer {
                        name: (*name).to_string(),
                        is_default: Some(at) == default,
                    })
                    .collect(),
                printed: Mutex::default(),
            }
        }

        /// Every print received, in the order received.
        pub fn printed(&self) -> Vec<Printed> {
            self.printed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }
    }

    impl Printers for FakePrinters {
        async fn printers(&self) -> Result<Vec<Printer>, String> {
            Ok(self.listed.clone())
        }

        async fn print(&self, job: PrintJob<'_>) -> Result<(), PrintRefused> {
            if !self
                .listed
                .iter()
                .any(|printer| printer.name == job.printer)
            {
                return Err(PrintRefused::UnknownPrinter);
            }
            self.printed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(Printed {
                    printer: job.printer.to_string(),
                    name: job.name.to_string(),
                    pdf: job.pdf.to_vec(),
                    copies: job.copies,
                });
            Ok(())
        }
    }
}
