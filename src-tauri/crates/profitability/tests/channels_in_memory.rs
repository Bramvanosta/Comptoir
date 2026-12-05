//! The contract suites of the channels (`comptoir_profitability::testing::contract::channels`) and
//! of the sales on them, with their VAT rate of their own and their packaging
//! (`comptoir_profitability::testing::contract::sales`), run on their store in memory, written
//! through the in-memory write unit of the journal (CPT-13.1, CPT-13.7). CPT-13.7 runs the same
//! suites on SQLite.

mod channels_contract {
    use comptoir_journal::testing::at_once;
    use comptoir_profitability::testing::contract::InMemoryChannelsHarness;

    comptoir_profitability::channels_contract!(InMemoryChannelsHarness, #[test] with at_once);
}

mod sales_contract {
    use comptoir_journal::testing::at_once;
    use comptoir_profitability::testing::contract::InMemorySalesHarness;

    comptoir_profitability::sales_contract!(InMemorySalesHarness, #[test] with at_once);
}
