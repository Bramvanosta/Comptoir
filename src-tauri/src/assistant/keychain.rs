//! `KeyStore` on the Keychain of macOS: a generic password of the service of the assistant, in the
//! login Keychain. Elsewhere, a store that keeps nothing and says why.

use comptoir_assistant::{ApiKey, KeyStore};

/// The account the key is kept under, within the service.
const ACCOUNT: &str = "anthropic";

/// The Keychain of the session, under one service.
pub struct Keychain {
    service: String,
}

impl Keychain {
    /// The Keychain under `service`, `keychain_service()` in the application.
    pub fn under(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use security_framework::passwords::{
        delete_generic_password, get_generic_password, set_generic_password,
    };

    /// `errSecItemNotFound`: the Keychain holds no such item.
    const ITEM_NOT_FOUND: i32 = -25300;

    pub fn read(service: &str, account: &str) -> Result<Option<Vec<u8>>, String> {
        match get_generic_password(service, account) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.code() == ITEM_NOT_FOUND => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn keep(service: &str, account: &str, bytes: &[u8]) -> Result<(), String> {
        set_generic_password(service, account, bytes).map_err(|error| error.to_string())
    }

    pub fn remove(service: &str, account: &str) -> Result<(), String> {
        match delete_generic_password(service, account) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == ITEM_NOT_FOUND => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod system {
    const NONE: &str = "this system has no Keychain";

    pub fn read(_: &str, _: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(None)
    }

    pub fn keep(_: &str, _: &str, _: &[u8]) -> Result<(), String> {
        Err(NONE.to_string())
    }

    pub fn remove(_: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Runs a call of the Keychain, which waits on the system, off the threads of the runtime.
async fn off_the_runtime<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|error| error.to_string())?
}

impl KeyStore for Keychain {
    type Error = String;

    async fn read_key(&self) -> Result<Option<ApiKey>, String> {
        let service = self.service.clone();
        let Some(bytes) = off_the_runtime(move || system::read(&service, ACCOUNT)).await? else {
            return Ok(None);
        };
        // A key the Keychain holds that is no key, written by hand, reads as none.
        Ok(String::from_utf8(bytes)
            .ok()
            .and_then(|text| ApiKey::parse(&text).ok()))
    }

    async fn keep_key(&self, key: &ApiKey) -> Result<(), String> {
        let (service, bytes) = (self.service.clone(), key.as_sent().as_bytes().to_vec());
        off_the_runtime(move || system::keep(&service, ACCOUNT, &bytes)).await
    }

    async fn remove_key(&self) -> Result<(), String> {
        let service = self.service.clone();
        off_the_runtime(move || system::remove(&service, ACCOUNT)).await
    }
}
