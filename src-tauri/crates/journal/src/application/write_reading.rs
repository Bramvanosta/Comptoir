use std::future::Future;

use uuid::Uuid;

use crate::domain::write::{JournalWrite, WriteId};

/// What the journal answers of a write, outside any unit: implemented by the adapters of the
/// reading of the journal.
pub trait WriteReading {
    type Error;

    /// The write the entry of this identifier belongs to, its entries in the order of their
    /// recording (`JournalWrite::of_the_entry`); none when the journal holds no such entry.
    fn write_of_the_entry(
        &self,
        entry: Uuid,
    ) -> impl Future<Output = Result<Option<JournalWrite>, Self::Error>>;

    /// The writes of these identifiers, each with its entries in the order of their recording, in
    /// the order of their first entry, in one read whatever their number; a write written before
    /// writes were kept, which holds no identifier, is not among them.
    fn writes_of_the_ids(
        &self,
        writes: &[WriteId],
    ) -> impl Future<Output = Result<Vec<JournalWrite>, Self::Error>>;
}
