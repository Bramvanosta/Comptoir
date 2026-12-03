use comptoir_kernel::Refusal;

use super::ports::{KeyCheck, KeyCheckFailure, KeyStore};
use crate::domain::api_key::{ApiKey, ApiKeyOutcome};

/// The settings of the assistant as the screen shows them: the reading is on exactly while a key
/// is kept, said by its last four characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantSettings {
    /// The last four characters of the key kept; none when the reading is off.
    pub key_ending: Option<String>,
}

impl AssistantSettings {
    fn of(key: Option<&ApiKey>) -> Self {
        Self {
            key_ending: key.map(ApiKey::ending),
        }
    }

    /// Whether a photo may be read.
    pub fn is_on(&self) -> bool {
        self.key_ending.is_some()
    }
}

/// Why a key is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveKeyOutcome {
    /// The text typed is no key: nothing was asked of the provider.
    InvalidKey(ApiKeyOutcome),
    /// The provider refused the key.
    KeyRefused,
    /// The provider could not be reached.
    ProviderUnreachable,
}

/// The settings as the store holds them.
pub async fn read_assistant_settings<S: KeyStore>(
    store: &S,
) -> Result<AssistantSettings, S::Error> {
    Ok(AssistantSettings::of(store.read_key().await?.as_ref()))
}

/// Keeps the key typed once the provider accepts it, in the place of the one kept; a key refused
/// by its reading or by the provider leaves the store as it was.
pub async fn save_assistant_key<S: KeyStore, C: KeyCheck>(
    store: &S,
    check: &C,
    typed: &str,
) -> Result<Result<AssistantSettings, Refusal<SaveKeyOutcome>>, S::Error> {
    let key = match ApiKey::parse(typed) {
        Ok(key) => key,
        Err(refusal) => {
            return Ok(Err(Refusal {
                outcome: SaveKeyOutcome::InvalidKey(refusal.outcome),
                message: refusal.message,
            }));
        }
    };
    match check.check_key(&key).await {
        Ok(()) => {}
        Err(KeyCheckFailure::Refused) => {
            return Ok(Err(Refusal {
                outcome: SaveKeyOutcome::KeyRefused,
                message: "the provider refused the key".to_string(),
            }));
        }
        Err(KeyCheckFailure::Unreachable) => {
            return Ok(Err(Refusal {
                outcome: SaveKeyOutcome::ProviderUnreachable,
                message: "the provider could not be reached".to_string(),
            }));
        }
    }
    store.keep_key(&key).await?;
    Ok(Ok(AssistantSettings::of(Some(&key))))
}

/// Removes the key kept, which turns the reading off.
pub async fn remove_assistant_key<S: KeyStore>(store: &S) -> Result<AssistantSettings, S::Error> {
    store.remove_key().await?;
    Ok(AssistantSettings::of(None))
}
