//! The contract suite of the forecast (`comptoir_forecast::testing::contract`), run on its store in
//! memory, written through the in-memory write unit of the journal, its sales with it (CPT-27.1
//! AC5, CPT-27.2 AC5). CPT-27.20 runs the same suite on SQLite.

use comptoir_forecast::testing::contract::InMemory;
use comptoir_journal::testing::at_once;

comptoir_forecast::forecast_contract!(InMemory, #[test] with at_once);
