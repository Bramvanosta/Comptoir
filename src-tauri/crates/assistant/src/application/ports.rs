use std::future::Future;

use crate::domain::api_key::ApiKey;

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
