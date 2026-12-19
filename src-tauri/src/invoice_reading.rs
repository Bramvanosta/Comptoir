//! The readings of the invoices held by the core (CPT-29.13). A reading takes about half a minute,
//! so the core reads the invoices to read off the thread of the window, one at a time, in the
//! order they were asked, while the screen reads the list again. An invoice already waiting is
//! not asked twice; one asked while its reading is under way waits for it to end, then is read
//! again only if it is still to read, so that one invoice is never sent twice at once
//! (`read_invoice_through` refuses `invoice_read_already` before anything is sent). An invoice
//! whose reading never reached the provider waits for the network: it is read again every minute
//! (`wait_for_the_network`), when the person asks it ("Réessayer"), and at the next start, as is
//! every invoice still to read, one cut by quitting among them (decisions.md, "The choices of the
//! tickets of M5", 17). What a reading keeps is written outside the change journal; the watch of
//! the database tells every window, `comptoir:data-changed`.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use comptoir_journal::{Actor, ChangeRecorder, StationId, WriteFailure};
use comptoir_kernel::{Clock, IdGenerator, Refusal, StationTime};
use comptoir_purchasing::{
    AddInvoiceOutcome, AddInvoicePorts, AddInvoiceRequest, InvoiceFile, InvoiceFileReading,
    InvoiceId, InvoiceListing, InvoiceReadingFailure, InvoiceState, KeepInvoiceReadingOutcome,
    ReadInvoiceFilePorts, ReadInvoiceFileRequest, add_invoice_to_read, read_invoice_through,
    unknown_invoice_message,
};
use comptoir_sqlite::{Database, SqliteWriteUnit};

use crate::purchasing::SqliteFailure;

/// How often the invoices waiting for the network are read again: a minute.
pub const NETWORK_WAIT_INTERVAL: Duration = Duration::from_secs(60);

/// A file refused as the file of an invoice, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRefused {
    pub name: String,
    pub refusal: Refusal<AddInvoiceOutcome>,
}

/// The invoices to read, in the order they were asked, and the one whose reading is under way.
#[derive(Debug, Default)]
struct Queue {
    waiting: VecDeque<InvoiceId>,
    under_way: Option<InvoiceId>,
    /// Whether the task that reads them runs.
    running: bool,
}

struct Held<R> {
    unit: SqliteWriteUnit,
    reading: R,
    ids: Arc<dyn IdGenerator>,
    station_time: Arc<dyn StationTime>,
    queue: Mutex<Queue>,
}

/// The readings of the invoices the core holds, on the database of the station, shared by the
/// commands that give files, ask a reading again and list the invoices, by the start and by the
/// minute of the network.
pub struct InvoiceReadings<R> {
    held: Arc<Held<R>>,
}

impl<R> Clone for InvoiceReadings<R> {
    fn clone(&self) -> Self {
        Self {
            held: Arc::clone(&self.held),
        }
    }
}

/// Whether an invoice to read that failed so is read again at a start: one never read, cut by
/// quitting, or whose reading was not answered (the key missing or refused, no credit, the
/// provider unreachable or busy), which costs nothing; never one the provider answered with no
/// invoice or nothing to make out, which would be billed again for the same answer.
pub fn is_read_again_at_start(failure: Option<InvoiceReadingFailure>) -> bool {
    !matches!(
        failure,
        Some(InvoiceReadingFailure::NotAnInvoice | InvoiceReadingFailure::FileUnreadable)
    )
}

impl<R: InvoiceFileReading + 'static> InvoiceReadings<R> {
    /// The readings on the database of `station`, through `reading`, each invoice's lines given
    /// identifiers by `ids`, a day read without its year of the year at the venue.
    pub fn on(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
        reading: R,
    ) -> Self {
        let recorder = ChangeRecorder::new(clock, Arc::clone(&ids), station);
        Self {
            held: Arc::new(Held {
                unit: SqliteWriteUnit::new(database.pool().clone(), recorder),
                reading,
                ids,
                station_time,
                queue: Mutex::new(Queue::default()),
            }),
        }
    }

    fn queue(&self) -> MutexGuard<'_, Queue> {
        // A poisoned lock holds a queue written whole: reading it is safe.
        self.held
            .queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The reading the invoices are read through.
    pub fn reading(&self) -> &R {
        &self.held.reading
    }

    /// Whether an invoice is waiting to be read or under way.
    pub fn is_reading(&self) -> bool {
        let queue = self.queue();
        queue.under_way.is_some() || !queue.waiting.is_empty()
    }

    /// Adds each file as an invoice to read, by the person at the station, then reads them in
    /// their order: their identifiers. A file the core refuses (`file_unreadable`) is refused
    /// before any is added, naming it, so that nothing is added.
    pub async fn add_and_read(
        &self,
        files: Vec<(String, Vec<u8>)>,
    ) -> Result<Result<Vec<InvoiceId>, FileRefused>, WriteFailure<SqliteFailure>> {
        for (name, bytes) in &files {
            if let Err(refusal) = InvoiceFile::of(name, bytes.clone()) {
                return Ok(Err(FileRefused {
                    name: name.clone(),
                    refusal: Refusal {
                        outcome: refusal.outcome.into(),
                        message: refusal.message,
                    },
                }));
            }
        }
        let mut added = Vec::with_capacity(files.len());
        for (file_name, bytes) in files {
            let ports = AddInvoicePorts {
                writes: &self.held.unit,
                ids: self.held.ids.as_ref(),
            };
            let request = AddInvoiceRequest {
                file_name,
                bytes,
                actor: Actor::Person,
            };
            let name = request.file_name.clone();
            match add_invoice_to_read(ports, request).await? {
                Ok(invoice) => added.push(invoice.id()),
                Err(refusal) => return Ok(Err(FileRefused { name, refusal })),
            }
        }
        self.ask(added.iter().copied());
        Ok(Ok(added))
    }

    /// Asks the invoices to be read, after those already asked: one waiting already is not asked
    /// again, one under way waits for its reading to end.
    pub fn ask(&self, invoices: impl IntoIterator<Item = InvoiceId>) {
        let mut queue = self.queue();
        for id in invoices {
            if !queue.waiting.contains(&id) {
                queue.waiting.push_back(id);
            }
        }
        if !queue.running && !queue.waiting.is_empty() {
            queue.running = true;
            let readings = self.clone();
            tokio::spawn(async move { readings.read_each().await });
        }
    }

    /// Reads the invoices asked one at a time, until none is left.
    async fn read_each(&self) {
        loop {
            let id = {
                let mut queue = self.queue();
                queue.under_way = queue.waiting.pop_front();
                match queue.under_way {
                    Some(id) => id,
                    None => {
                        queue.running = false;
                        return;
                    }
                }
            };
            self.read_one(id).await;
        }
    }

    /// Reads one invoice through the port, and keeps what it gave; an invoice no longer to read is
    /// refused before anything is sent. A failure is written to the log.
    async fn read_one(&self, invoice_id: InvoiceId) {
        let held = &self.held;
        let ports = ReadInvoiceFilePorts {
            stored: &held.unit,
            reading: &held.reading,
            writes: &held.unit,
            ids: held.ids.as_ref(),
            station_time: held.station_time.as_ref(),
        };
        let request = ReadInvoiceFileRequest {
            invoice_id,
            actor: Actor::Person,
        };
        match read_invoice_through(ports, request).await {
            Ok(Ok(_)) => {}
            Ok(Err(refusal)) => {
                if refusal.outcome != KeepInvoiceReadingOutcome::InvoiceReadAlready {
                    eprintln!("comptoir: an invoice was not read: {}", refusal.message);
                }
            }
            Err(failure) => eprintln!("comptoir: an invoice was not read: {failure}"),
        }
    }

    /// The invoices to read whose state passes `asked`.
    async fn to_read(
        &self,
        asked: impl Fn(Option<InvoiceReadingFailure>) -> bool,
    ) -> Result<Vec<InvoiceId>, SqliteFailure> {
        let listed = self.held.unit.list_invoices().await?;
        let mut to_read: Vec<_> = listed
            .into_iter()
            .filter(|invoice| match invoice.state {
                InvoiceState::ToRead { failure } => asked(failure),
                InvoiceState::ToReview | InvoiceState::Recorded { .. } => false,
            })
            .collect();
        // In the order the station made their identifiers, the first given first.
        to_read.sort_by_key(|invoice| invoice.id.to_string());
        Ok(to_read.into_iter().map(|invoice| invoice.id).collect())
    }

    /// At a start: reads again every invoice still to read (`is_read_again_at_start`).
    pub async fn read_again_at_start(&self) -> Result<(), SqliteFailure> {
        let to_read = self.to_read(is_read_again_at_start).await?;
        self.ask(to_read);
        Ok(())
    }

    /// Reads again every invoice waiting for the network.
    pub async fn read_again_those_waiting(&self) -> Result<(), SqliteFailure> {
        let waiting = self
            .to_read(|failure| failure == Some(InvoiceReadingFailure::ProviderUnreachable))
            .await?;
        self.ask(waiting);
        Ok(())
    }

    /// Reads an invoice to read again, as "Réessayer" asks it: refused `unknown_invoice` when no
    /// invoice has the identifier, `invoice_read_already` when it is no longer to read.
    pub async fn retry(
        &self,
        invoice_id: InvoiceId,
    ) -> Result<Result<(), Refusal<KeepInvoiceReadingOutcome>>, SqliteFailure> {
        let Some(invoice) = self.held.unit.find_invoice(invoice_id).await? else {
            return Ok(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::UnknownInvoice,
                message: unknown_invoice_message(invoice_id),
            }));
        };
        if !matches!(invoice.state(), InvoiceState::ToRead { .. }) {
            return Ok(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::InvoiceReadAlready,
                message: "the invoice is read already".to_string(),
            }));
        }
        self.ask([invoice_id]);
        Ok(Ok(()))
    }

    /// Reads again the invoices waiting for the network every `interval`, for as long as it runs.
    pub async fn wait_for_the_network(self, interval: Duration) {
        loop {
            tokio::time::sleep(interval).await;
            if let Err(error) = self.read_again_those_waiting().await {
                eprintln!("comptoir: the invoices waiting for the network were not read: {error}");
            }
        }
    }
}
