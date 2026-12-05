//! The contract suite of the settings of the work
//! (`comptoir_profitability::testing::contract::work_settings`), run on their store in memory,
//! written through the in-memory write unit of the journal. The same suite runs on SQLite from
//! CPT-12.7 (CPT-12.2 AC4).

use comptoir_journal::testing::at_once;
use comptoir_profitability::testing::contract::InMemorySettings;

comptoir_profitability::work_settings_contract!(InMemorySettings, #[test] with at_once);
