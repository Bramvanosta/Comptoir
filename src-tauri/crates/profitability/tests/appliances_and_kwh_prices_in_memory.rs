//! The contract suites of the appliances (`comptoir_profitability::testing::contract::appliances`)
//! and of the price of the kWh (`comptoir_profitability::testing::contract::kwh_prices`), run on
//! their stores in memory, written through the in-memory write unit of the journal (CPT-11.8 AC1).
//! The same suites run on SQLite, `comptoir-sqlite`'s `tests/appliances_and_kwh_prices.rs`.

use comptoir_journal::testing::at_once;

mod appliances_contract {
    use super::at_once;
    use comptoir_profitability::testing::contract::InMemoryAppliancesHarness;

    comptoir_profitability::appliances_contract!(InMemoryAppliancesHarness, #[test] with at_once);
}

mod kwh_prices_contract {
    use super::at_once;
    use comptoir_profitability::testing::contract::InMemoryKwhPricesHarness;

    comptoir_profitability::kwh_prices_contract!(InMemoryKwhPricesHarness, #[test] with at_once);
}
