//! The contract suites of the ports of Profitability that a store answers, written once and run on
//! every adapter: the store in memory and that of the database. An adapter gives a harness: an
//! empty store, the unit that writes into it, composed with the clock, the identifiers and the
//! station of the case, a failure of its own, and the entries it kept, read back as it stores
//! them. Each case takes a harness of its own, so an adapter of a database gives each its own
//! database. The names of the cases are written once, in the macro of each suite
//! (`venue_contract!`, `fixed_charges_contract!`, `work_settings_contract!`,
//! `appliances_contract!`, `kwh_prices_contract!`, `channels_contract!`, `sales_contract!`), which an adapter's
//! test file calls with its harness and the form of its tests: a case added to a suite runs on
//! every adapter.

pub mod appliances;
pub mod channels;
pub mod fixed_charges;
pub mod kwh_prices;
pub mod sales;
pub mod venue;
pub mod work_settings;

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{ChangeRecorder, RecordedEntry, WriteUnit};

use crate::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryFixedCharges, InMemoryKwhPrices, InMemoryVenue,
    InMemoryWorkSettings,
};
use crate::{
    ApplianceReading, ApplianceRepository, ChannelReading, ChannelRepository, FixedChargeReading,
    FixedChargeRepository, KwhPriceReading, KwhPriceRepository, ProductToSell, SaleReading,
    SaleRepository, VenueReading, VenueRepository, WorkSettingReading, WorkSettingRepository,
};

/// What the contract needs of an adapter of the ports of the venue.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait VenueHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: VenueRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + VenueReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the venue in memory, written through the in-memory write unit of the journal.
pub struct InMemory {
    unit: InMemoryWriteUnit<InMemoryVenue>,
}

impl VenueHarness for InMemory {
    type Error = InMemoryFailure;
    type Stores = InMemoryVenue;
    type Unit = InMemoryWriteUnit<InMemoryVenue>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryVenue::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the fixed charges.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait FixedChargesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: FixedChargeRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + FixedChargeReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the fixed charges in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemoryCharges {
    unit: InMemoryWriteUnit<InMemoryFixedCharges>,
}

impl FixedChargesHarness for InMemoryCharges {
    type Error = InMemoryFailure;
    type Stores = InMemoryFixedCharges;
    type Unit = InMemoryWriteUnit<InMemoryFixedCharges>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryFixedCharges::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the settings of the work.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait WorkSettingsHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: WorkSettingRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + WorkSettingReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the settings of the work in memory, written through the in-memory write unit
/// of the journal.
pub struct InMemorySettings {
    unit: InMemoryWriteUnit<InMemoryWorkSettings>,
}

impl WorkSettingsHarness for InMemorySettings {
    type Error = InMemoryFailure;
    type Stores = InMemoryWorkSettings;
    type Unit = InMemoryWriteUnit<InMemoryWorkSettings>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryWorkSettings::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the appliances.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait AppliancesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ApplianceRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ApplianceReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the appliances in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemoryAppliancesHarness {
    unit: InMemoryWriteUnit<InMemoryAppliances>,
}

impl AppliancesHarness for InMemoryAppliancesHarness {
    type Error = InMemoryFailure;
    type Stores = InMemoryAppliances;
    type Unit = InMemoryWriteUnit<InMemoryAppliances>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryAppliances::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the price of the kWh.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait KwhPricesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: KwhPriceRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + KwhPriceReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the price of the kWh in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemoryKwhPricesHarness {
    unit: InMemoryWriteUnit<InMemoryKwhPrices>,
}

impl KwhPricesHarness for InMemoryKwhPricesHarness {
    type Error = InMemoryFailure;
    type Stores = InMemoryKwhPrices;
    type Unit = InMemoryWriteUnit<InMemoryKwhPrices>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryKwhPrices::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the channels.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait ChannelsHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: ChannelRepository<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ChannelReading<Error = Self::Error>;

    /// An empty store, and the unit that writes into it, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the channels in memory, written through the in-memory write unit of the
/// journal.
pub struct InMemoryChannelsHarness {
    unit: InMemoryWriteUnit<InMemoryChannels>,
}

impl ChannelsHarness for InMemoryChannelsHarness {
    type Error = InMemoryFailure;
    type Stores = InMemoryChannels;
    type Unit = InMemoryWriteUnit<InMemoryChannels>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryChannels::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// What the contract needs of an adapter of the ports of the sales: the channels they are on, and
/// the products they sell, which Recipes and Purchasing keep.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait SalesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit: the channels and their sales.
    type Stores: ChannelRepository<Error = Self::Error> + SaleRepository<Error = Self::Error>;
    /// The write unit, which also reads the channels and the sales outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + ChannelReading<Error = Self::Error>
        + SaleReading<Error = Self::Error>;

    /// Empty stores, and the unit that writes into them, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// From now on Recipes or Purchasing keeps the product, a recipe or an article: a database
    /// keeps its row, which the foreign key of a sale or of a packaging asks for.
    async fn keep_product(&self, product: &ProductToSell);
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

/// The harness of the sales in memory, beside the channels, written through the in-memory write
/// unit of the journal. Recipes and Purchasing keep nothing there: the stores in memory ask no
/// product of a sale.
pub struct InMemorySalesHarness {
    unit: InMemoryWriteUnit<InMemoryChannels>,
}

impl SalesHarness for InMemorySalesHarness {
    type Error = InMemoryFailure;
    type Stores = InMemoryChannels;
    type Unit = InMemoryWriteUnit<InMemoryChannels>;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self {
            unit: InMemoryWriteUnit::new(InMemoryChannels::default(), recorder),
        }
    }

    fn unit(&self) -> &Self::Unit {
        &self.unit
    }

    async fn keep_product(&self, _: &ProductToSell) {}

    fn a_failure(&self) -> InMemoryFailure {
        InMemoryFailure("an example of a failure after the writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The time of the entries of these cases.
pub const NOW: &str = "2026-12-02T00:00:00.123Z";

/// A recorder at the time of these cases, on the example station, its entries under identifiers
/// in order.
pub fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

/// The tests of the cases of a suite, for a harness, in one of two forms: `async` tests under an
/// attribute that runs them (`#[tokio::test] async`), or tests that run each case with a function
/// (`#[test] with at_once`). Called by the macro of each suite, which names its cases.
#[doc(hidden)]
#[macro_export]
macro_rules! __profitability_contract_tests {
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
