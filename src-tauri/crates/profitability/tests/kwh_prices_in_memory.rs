//! The contract suite of the price of the kWh
//! (`comptoir_profitability::testing::contract::kwh_prices`), run on its store in memory, written
//! through the in-memory write unit of the journal. The same suite runs on SQLite from CPT-11.8.

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemoryKwhPricesHarness;

comptoir_profitability::kwh_prices_contract!(InMemoryKwhPricesHarness, #[test] with at_once);
