//! The contract suites of the ports of Purchasing (the articles, the suppliers, the offers and the
//! purchase prices), written once and run on every adapter: the stores in memory and those of the
//! database. A case is the TypeScript case of the same name (the contract tests of the repositories
//! and of the journaled writes of Purchasing, removed in CPT-06.20), its writes inside a unit and
//! its reads outside any, as the use cases do. An adapter gives a harness: empty stores, the unit
//! that writes into them, composed with the clock, the identifiers and the station of the case,
//! what uses an article, a failure of its own, and the entries it kept, read back as it stores
//! them. Each case takes a harness of its own, so an adapter of a database gives each its own
//! database.
//!
//! The names of the cases are written once, in the macro of each suite (`articles_contract!`,
//! `suppliers_contract!`, `offers_contract!`, `purchase_prices_contract!`, `components_contract!`,
//! `invoices_contract!`, the last on a harness of its own, `invoices::InvoicesHarness`),
//! which an adapter's test file calls with its harness and the form of its
//! tests: a case added to a suite runs on every adapter.
//!
//! A case "at the same time" starts its units together with `join_all` and proves what they give
//! once all ended: one name kept, entries that chain. It does not prove that they overlapped: in
//! memory they run one after the other, and the overlap on SQLite is proven by the tests of the
//! SQLite crate that run two units on two connections, the second asking for the lock while the
//! first holds it.

pub mod articles;
pub mod components;
pub mod invoices;
pub mod offers;
pub mod purchase_prices;
pub mod suppliers;

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, ObjectChange, Outcome,
    RecordedEntry, WriteFailure, WriteUnit,
};
use comptoir_kernel::IdGenerator;
use comptoir_kernel::testing::FixedStationTime;
use serde_json::json;
use uuid::Uuid;

use crate::testing::{InMemoryArticleUses, InMemoryPurchasing};
use crate::{
    ArticleReading, ArticleRepository, ArticleUses, ArticlesByIdentifier, ArticlesKeptFromDeletion,
    OfferReading, OfferRepository, PurchasePriceReading, PurchasePriceRepository, SupplierReading,
    SupplierRepository, SupplierUses,
};

/// What the contract needs of an adapter of the ports of Purchasing.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait PurchasingHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ArticleRepository<Error = Self::Error>
        + ArticlesKeptFromDeletion<Error = Self::Error>
        + SupplierRepository<Error = Self::Error>
        + SupplierUses<Error = Self::Error>
        + OfferRepository<Error = Self::Error>
        + PurchasePriceRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ArticleReading<Error = Self::Error>
        + ArticlesByIdentifier<Error = Self::Error>
        + SupplierReading<Error = Self::Error>
        + OfferReading<Error = Self::Error>
        + PurchasePriceReading<Error = Self::Error>;
    /// What uses an article: its offers, as the app crate composes them, and nothing else in these
    /// cases.
    type Uses: ArticleUses<Self::Stores, Error = Self::Error>;

    /// Empty stores, and the unit that writes into them, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    fn uses(&self) -> &Self::Uses;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the stores of Purchasing in memory, written through the in-memory write unit of
/// the journal, with what uses an article in memory: the offers of the stores.
pub struct InMemory {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    uses: InMemoryArticleUses,
}

impl PurchasingHarness for InMemory {
    type Error = InMemoryFailure;
    type Stores = InMemoryPurchasing;
    type Unit = InMemoryWriteUnit<InMemoryPurchasing>;
    type Uses = InMemoryArticleUses;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryPurchasing::default(), recorder)
                .keeping_invoices_outside_the_journal(InMemoryPurchasing::without_invoices),
            uses: InMemoryArticleUses::default(),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn uses(&self) -> &Self::Uses {
        &self.uses
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The time of the entries of these cases.
pub const NOW: &str = "2026-03-02T08:30:00.123Z";

/// The identifier of an example object: `example_id(0x301)`.
pub fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// A recorder at the time of these cases, on the example station, its entries under the given
/// identifiers.
pub fn recorder(ids: impl IdGenerator + 'static) -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(ids),
        example_station(),
    )
}

/// The time at the station of these cases: today is 2 March 2026 at the example venue, one hour
/// ahead of UTC.
pub fn station_time() -> FixedStationTime {
    FixedStationTime::at(time(NOW), 1)
}

/// Who writes in these cases: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example entry a unit of a repository's case records, since a unit keeps no write without
/// one: those cases read what the repository kept, not the journal.
pub fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: "example-write".to_string(),
        object_id: "contract".to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the stores in a unit that commits it with the example entry, and gives what the
/// work gave, or the failure of the unit.
pub async fn tried_in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> Result<R, WriteFailure<H::Error>>
where
    H: PurchasingHarness,
{
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await
}

/// Runs a work of the stores in a unit that commits it with the example entry, and gives what the
/// work gave; panics when the unit fails, as the case cannot go on.
pub async fn in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R
where
    H: PurchasingHarness,
{
    let unit = tried_in_a_unit(harness, work).await;
    unit.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Runs a read of the stores in a unit that keeps nothing, as a use case reads inside its unit, and
/// gives what it read; panics when the unit fails, as the case cannot go on.
pub async fn read_in_a_unit<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R
where
    H: PurchasingHarness,
{
    let actor = an_actor();
    let unit = harness
        .unit()
        .run(&actor, async |stores: &mut H::Stores, _: &mut Entries| {
            Ok(Outcome::Undo(work(stores).await?))
        });
    unit.await.unwrap_or_else(|e| panic!("the read: {e}"))
}

/// The entries kept of the object, each its action and its fields, in the order of their
/// recording.
async fn journaled<H: PurchasingHarness>(
    harness: &H,
    object_id: impl ToString,
) -> Vec<(ChangeAction, Vec<FieldChange>)> {
    let object_id = object_id.to_string();
    let recorded = harness.recorded().await;
    let of_the_object = recorded
        .into_iter()
        .filter(|r| r.entry.object_id() == object_id);
    of_the_object
        .map(|r| (r.entry.action(), r.entry.fields().to_vec()))
        .collect()
}

/// The objects whose entries were kept, among those given, in the order of their recording.
async fn recorded_in_order<H: PurchasingHarness>(harness: &H, objects: &[String]) -> Vec<String> {
    let recorded = harness.recorded().await;
    let ids = recorded
        .into_iter()
        .map(|r| r.entry.object_id().to_string());
    ids.filter(|id| objects.contains(id)).collect()
}

/// Panics with what failed: the case cannot go on.
fn read<T, E: std::fmt::Display>(result: Result<T, E>, what: &str) -> T {
    result.unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// The tests of the cases of a suite, for a harness, in one of two forms: `async` tests under an
/// attribute that runs them (`#[tokio::test] async`), or tests that run each case with a function
/// (`#[test] with at_once`). Called by the macro of each suite, which names its cases.
#[doc(hidden)]
#[macro_export]
macro_rules! __purchasing_contract_tests {
    ($suite:ident; [$harness:ty, #[$attr:meta] async]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            async fn $case() {
                $crate::testing::contract::$suite::$case::<$harness>().await;
            }
        )*
    };
    ($suite:ident; [$harness:ty, #[$attr:meta] with $run:path]; $($case:ident),* $(,)?) => {
        $(
            #[$attr]
            fn $case() {
                $run($crate::testing::contract::$suite::$case::<$harness>());
            }
        )*
    };
}
