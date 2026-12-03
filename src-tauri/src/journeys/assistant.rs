//! The assistant of the journeys' shell: its key kept in memory and checked without the provider,
//! so that no journey touches the Keychain of the machine or Anthropic's API.

use std::convert::Infallible;
use std::sync::Mutex;

use comptoir_assistant::{ApiKey, KeyCheck, KeyCheckFailure, KeyStore};

/// What a fictional key holds for the check of the journeys to refuse it.
pub const REFUSED_KEY_MARK: &str = "refusee";

/// The key of the shell, in memory, none at its start.
#[derive(Default)]
pub struct JourneysKeyStore(Mutex<Option<ApiKey>>);

impl JourneysKeyStore {
    fn held(&self) -> std::sync::MutexGuard<'_, Option<ApiKey>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl KeyStore for JourneysKeyStore {
    type Error = Infallible;

    async fn read_key(&self) -> Result<Option<ApiKey>, Infallible> {
        Ok(self.held().clone())
    }

    async fn keep_key(&self, key: &ApiKey) -> Result<(), Infallible> {
        *self.held() = Some(key.clone());
        Ok(())
    }

    async fn remove_key(&self) -> Result<(), Infallible> {
        *self.held() = None;
        Ok(())
    }
}

/// Accepts every key but one that holds `REFUSED_KEY_MARK`.
pub struct JourneysKeyCheck;

impl KeyCheck for JourneysKeyCheck {
    async fn check_key(&self, key: &ApiKey) -> Result<(), KeyCheckFailure> {
        if key.as_sent().contains(REFUSED_KEY_MARK) {
            Err(KeyCheckFailure::Refused)
        } else {
            Ok(())
        }
    }
}
