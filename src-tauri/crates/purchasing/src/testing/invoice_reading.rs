use std::sync::Mutex;

use crate::{InvoiceFile, InvoiceFileRead, InvoiceFileReading, InvoiceNamesKnown};

/// A reading of the file of an invoice that answers as it is told, the same each time, and keeps
/// what it was given: the set's answer for EX-2041, a failure, and the reading by AI it took.
#[derive(Debug)]
pub struct ScriptedInvoiceReading {
    read: InvoiceFileRead,
    given: Mutex<Vec<(InvoiceFile, InvoiceNamesKnown)>>,
}

impl ScriptedInvoiceReading {
    pub fn answering(read: InvoiceFileRead) -> Self {
        Self {
            read,
            given: Mutex::new(Vec::new()),
        }
    }

    /// The files and the names it was given, in order.
    pub fn given(&self) -> Vec<(InvoiceFile, InvoiceNamesKnown)> {
        self.given.lock().expect("the reading of the test").clone()
    }
}

impl InvoiceFileReading for ScriptedInvoiceReading {
    async fn read_invoice_file(
        &self,
        file: &InvoiceFile,
        names: &InvoiceNamesKnown,
    ) -> InvoiceFileRead {
        self.given
            .lock()
            .expect("the reading of the test")
            .push((file.clone(), names.clone()));
        self.read.clone()
    }
}
