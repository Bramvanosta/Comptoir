//! The readings of the invoices held by the core (CPT-29.13). A reading takes about half a minute,
//! so the core reads the invoices to read off the thread of the window, one at a time, in the
//! order they were asked, while the screen reads the list again. An invoice already waiting is
//! not queued twice, nor one under way: one asked while its reading is out is read again once it
//! ends, only if it is still to be read (`is_read_again_at_start`), so that one invoice is never
//! sent twice at once nor sent again for an answer already billed. Every reading asks the same
//! before anything is sent, whoever asked it: the start, the minute, "Réessayer", a second ask. An
//! invoice whose reading never reached the provider waits for the network: it is read again every
//! minute (`wait_for_the_network`), when the person asks it, and at the next start, as is every
//! invoice still to read, one cut by quitting among them (decisions.md, "The choices of the
//! tickets of M5", 17), and at once after an import replaced the data (CPT-29.10). What a reading keeps is written outside the change journal; the watch of
//! the database tells every window, `comptoir:data-changed`.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use comptoir_journal::{Actor, ChangeRecorder, StationId, WriteFailure};
use comptoir_kernel::{Clock, IdGenerator, Refusal, StationTime};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoicesRequest, FileRefused, InvoiceFileReading, InvoiceId,
    InvoiceListing, InvoiceReadingFailure, InvoiceState, KeepInvoiceReadingOutcome,
    ReadInvoiceFilePorts, ReadInvoiceFileRequest, add_invoices_to_read, read_invoice_through,
    unknown_invoice_message,
};
use comptoir_sqlite::{Database, SqliteWriteUnit};

use crate::purchasing::SqliteFailure;

/// How often the invoices waiting for the network are read again: a minute.
pub const NETWORK_WAIT_INTERVAL: Duration = Duration::from_secs(60);

/// The invoices to read, in the order they were asked, and the one whose reading is under way.
#[derive(Debug, Default)]
struct Queue {
    waiting: VecDeque<InvoiceId>,
    under_way: Option<InvoiceId>,
    /// Whether the invoice under way was asked again while its reading was out.
    asked_again: bool,
    /// Whether the task that reads them runs.
    running: bool,
}

struct Held<R> {
    unit: SqliteWriteUnit,
    reading: R,
    clock: Arc<dyn Clock>,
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
        let recorder = ChangeRecorder::new(Arc::clone(&clock), Arc::clone(&ids), station);
        Self {
            held: Arc::new(Held {
                unit: SqliteWriteUnit::new(database.pool().clone(), recorder),
                reading,
                clock,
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

    /// Adds each file as an invoice to read, by the person at the station, all in one unit, then
    /// reads them in their order: their identifiers. A file the core refuses (`file_unreadable`) is
    /// refused before any is added, naming it, and a unit that fails adds none.
    pub async fn add_and_read(
        &self,
        files: Vec<(String, Vec<u8>)>,
    ) -> Result<Result<Vec<InvoiceId>, FileRefused>, WriteFailure<SqliteFailure>> {
        let ports = AddInvoicePorts {
            writes: &self.held.unit,
            ids: self.held.ids.as_ref(),
            clock: self.held.clock.as_ref(),
        };
        let request = AddInvoicesRequest {
            files,
            actor: Actor::Person,
        };
        let added = match add_invoices_to_read(ports, request).await? {
            Ok(invoices) => invoices
                .iter()
                .map(|invoice| invoice.id())
                .collect::<Vec<_>>(),
            Err(refused) => return Ok(Err(refused)),
        };
        self.ask(added.iter().copied());
        Ok(Ok(added))
    }

    /// Asks the invoices to be read, after those already asked: one waiting already is not asked
    /// again, one under way is read again once its reading ends, if it is still to be read.
    pub fn ask(&self, invoices: impl IntoIterator<Item = InvoiceId>) {
        let mut queue = self.queue();
        for id in invoices {
            if queue.under_way == Some(id) {
                queue.asked_again = true;
            } else if !queue.waiting.contains(&id) {
                queue.waiting.push_back(id);
            }
        }
        if !queue.running && !queue.waiting.is_empty() {
            queue.running = true;
            let readings = self.clone();
            tokio::spawn(async move { readings.read_each().await });
        }
    }

    /// Reads the invoices asked one at a time, until none is left; one asked again while it was
    /// read is asked once more after it.
    async fn read_each(&self) {
        loop {
            let id = {
                let mut queue = self.queue();
                if let Some(read) = queue.under_way.take()
                    && std::mem::take(&mut queue.asked_again)
                    && !queue.waiting.contains(&read)
                {
                    queue.waiting.push_back(read);
                }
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

    /// Whether an invoice is to be read now: to read, and never failed for an answer already
    /// billed (`is_read_again_at_start`).
    async fn is_to_be_read(&self, invoice_id: InvoiceId) -> Result<bool, SqliteFailure> {
        let found = self.held.unit.find_invoice(invoice_id).await?;
        Ok(found.is_some_and(|invoice| match invoice.state() {
            InvoiceState::ToRead { failure } => is_read_again_at_start(*failure),
            InvoiceState::ToReview | InvoiceState::Recorded { .. } => false,
        }))
    }

    /// Reads one invoice through the port, and keeps what it gave; an invoice no longer to be read
    /// is passed before anything is sent. A failure is written to the log.
    async fn read_one(&self, invoice_id: InvoiceId) {
        match self.is_to_be_read(invoice_id).await {
            Ok(true) => {}
            Ok(false) => return,
            Err(failure) => {
                eprintln!("comptoir: an invoice was not read: {failure}");
                return;
            }
        }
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

    /// The invoices to read whose failure passes `asked`, in the order the station made their
    /// identifiers, the first given first: one read of the invoices to read alone, never of those
    /// read or recorded (`SqliteWriteUnit::invoices_to_read`), so that the minute reads as little
    /// whatever the invoices the station keeps.
    async fn to_read(
        &self,
        asked: impl Fn(Option<InvoiceReadingFailure>) -> bool,
    ) -> Result<Vec<InvoiceId>, SqliteFailure> {
        let to_read = self.held.unit.invoices_to_read().await?;
        Ok(to_read
            .into_iter()
            .filter(|(_, failure)| asked(*failure))
            .map(|(id, _)| id)
            .collect())
    }

    /// At a start: reads again every invoice still to read (`is_read_again_at_start`).
    pub async fn read_again_at_start(&self) -> Result<(), SqliteFailure> {
        let to_read = self.to_read(is_read_again_at_start).await?;
        self.ask(to_read);
        Ok(())
    }

    /// After an import replaced the data of the station: the invoices asked of the data replaced
    /// are no longer asked, and every invoice still to read of the data imported is read at once,
    /// as at a start (CPT-29.10). One under way ends; its invoice, gone with the data replaced, is
    /// not read again.
    pub async fn read_again_after_an_import(&self) -> Result<(), SqliteFailure> {
        {
            let mut queue = self.queue();
            queue.waiting.clear();
            queue.asked_again = false;
        }
        self.read_again_at_start().await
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
    /// invoice has the identifier, `invoice_read_already` when it is no longer to read or when its
    /// reading was answered and billed, its file showing no invoice or nothing to make out
    /// (`is_read_again_at_start`).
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
        let message = match invoice.state() {
            InvoiceState::ToRead { failure } if is_read_again_at_start(*failure) => None,
            InvoiceState::ToRead { .. } => Some(
                "the invoice is read already: its file shows no invoice to read, choose another \
                 file",
            ),
            InvoiceState::ToReview | InvoiceState::Recorded { .. } => {
                Some("the invoice is read already")
            }
        };
        if let Some(message) = message {
            return Ok(Err(Refusal {
                outcome: KeepInvoiceReadingOutcome::InvoiceReadAlready,
                message: message.to_string(),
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
