use std::sync::Mutex;

use crate::{NamesKnown, ReadingFailure, RecipeSheetReading, SheetAsRead};

/// A reading that answers as it is told, and keeps what it was given.
#[derive(Debug)]
pub struct ScriptedSheetReading {
    answer: Result<SheetAsRead, ReadingFailure>,
    given: Mutex<Vec<(Vec<u8>, NamesKnown)>>,
}

impl ScriptedSheetReading {
    pub fn answering(answer: Result<SheetAsRead, ReadingFailure>) -> Self {
        Self {
            answer,
            given: Mutex::new(Vec::new()),
        }
    }

    /// The photos and the names it was given, in order.
    pub fn given(&self) -> Vec<(Vec<u8>, NamesKnown)> {
        self.given.lock().expect("the reading of the test").clone()
    }
}

impl RecipeSheetReading for ScriptedSheetReading {
    async fn read_sheet(
        &self,
        jpeg: &[u8],
        names: &NamesKnown,
    ) -> Result<SheetAsRead, ReadingFailure> {
        self.given
            .lock()
            .expect("the reading of the test")
            .push((jpeg.to_vec(), names.clone()));
        self.answer.clone()
    }
}
