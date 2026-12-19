use std::future::Future;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::api_key::ApiKey;
use crate::domain::reading::AiReading;

/// Where the key is kept on the station: the Keychain of macOS, or memory in the tests. Never the
/// database, so that no export holds it.
pub trait KeyStore: Send + Sync {
    type Error: std::fmt::Display + Send;

    /// The key kept, or none.
    fn read_key(&self) -> impl Future<Output = Result<Option<ApiKey>, Self::Error>> + Send;

    /// Keeps the key in the place of the one kept, if any.
    fn keep_key(&self, key: &ApiKey) -> impl Future<Output = Result<(), Self::Error>> + Send;

    /// Removes the key kept; nothing to do when none is.
    fn remove_key(&self) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

/// Why the provider did not accept a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCheckFailure {
    /// The provider refused it.
    Refused,
    /// The provider could not be reached, or answered something else than yes or no.
    Unreachable,
}

/// Asks the provider whether it accepts a key, with a request that reads nothing and costs
/// nothing.
pub trait KeyCheck: Send + Sync {
    fn check_key(&self, key: &ApiKey) -> impl Future<Output = Result<(), KeyCheckFailure>> + Send;
}

/// Where the readings by AI are kept: the database of the station, carried by its exports, or
/// memory in the tests.
pub trait ReadingLedger: Send + Sync {
    type Error: std::fmt::Display + Send;

    /// Keeps a reading.
    fn keep_reading(
        &self,
        reading: &AiReading,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;

    /// The readings kept whose moment is `since` or later, in the order of their moments.
    fn readings_since(
        &self,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<Vec<AiReading>, Self::Error>> + Send;

    /// The reading of the identifier, none when no reading has it: when an invoice was last read
    /// (CPT-29.14).
    fn find_reading(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<AiReading>, Self::Error>> + Send;
}

/// A ledger shared, as one ledger.
impl<L: ReadingLedger> ReadingLedger for std::sync::Arc<L> {
    type Error = L::Error;

    fn keep_reading(
        &self,
        reading: &AiReading,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        self.as_ref().keep_reading(reading)
    }

    fn readings_since(
        &self,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<Vec<AiReading>, Self::Error>> + Send {
        self.as_ref().readings_since(since)
    }

    fn find_reading(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<AiReading>, Self::Error>> + Send {
        self.as_ref().find_reading(id)
    }
}
