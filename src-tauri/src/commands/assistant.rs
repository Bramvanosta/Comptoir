//! The operations of the assistant's settings: read them, save a key and remove it. The key is
//! kept by the Keychain and checked by the provider, never by the database.

use comptoir_assistant::{self as assistant, ApiKeyOutcome, KeyCheck, KeyStore, SaveKeyOutcome};
use comptoir_kernel::Refusal;

use crate::contract::{AssistantSettings, ErrorDto, TypedRefusal, sentence_of};

/// The settings on the wire.
fn settings_of(settings: &assistant::AssistantSettings) -> AssistantSettings {
    AssistantSettings {
        on: settings.is_on(),
        key_ending: settings.key_ending.clone(),
    }
}

/// The settings as the store holds them.
pub async fn read_assistant_settings_inner<S: KeyStore>(
    store: &S,
) -> Result<AssistantSettings, ErrorDto> {
    let settings = assistant::read_assistant_settings(store)
        .await
        .map_err(ErrorDto::keychain)?;
    Ok(settings_of(&settings))
}

/// Keeps the key typed once the provider accepts it: refused on its field `key` when it is no
/// key, `key_refused` or `provider_unreachable` when the provider does not accept it.
pub async fn save_assistant_key_inner<S: KeyStore, C: KeyCheck>(
    store: &S,
    check: &C,
    key: String,
) -> Result<AssistantSettings, ErrorDto> {
    match assistant::save_assistant_key(store, check, &key)
        .await
        .map_err(ErrorDto::keychain)?
    {
        Ok(settings) => Ok(settings_of(&settings)),
        Err(Refusal { outcome, message }) => Err(match outcome {
            SaveKeyOutcome::InvalidKey(why) => {
                let reason = match why {
                    ApiKeyOutcome::Empty => TypedRefusal::Empty,
                    ApiKeyOutcome::TooLong => TypedRefusal::TooLong,
                    ApiKeyOutcome::NotOneWord => TypedRefusal::NotOneWord,
                };
                ErrorDto::refused_as_typed("key", reason, &message)
            }
            SaveKeyOutcome::KeyRefused => ErrorDto::KeyRefused {
                message: sentence_of(&message),
            },
            SaveKeyOutcome::ProviderUnreachable => ErrorDto::ProviderUnreachable {
                message: sentence_of(&message),
            },
        }),
    }
}

/// Removes the key kept, which turns the reading off.
pub async fn remove_assistant_key_inner<S: KeyStore>(
    store: &S,
) -> Result<AssistantSettings, ErrorDto> {
    let settings = assistant::remove_assistant_key(store)
        .await
        .map_err(ErrorDto::keychain)?;
    Ok(settings_of(&settings))
}

/// The settings of the assistant: `read_assistant_settings_inner` on the Keychain.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn read_assistant_settings(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
) -> Result<AssistantSettings, ErrorDto> {
    read_assistant_settings_inner(keychain.inner()).await
}

/// Saves the key typed: `save_assistant_key_inner` on the Keychain and Anthropic's API.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn save_assistant_key(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
    check: tauri::State<'_, crate::assistant::ClaudeKeyCheck>,
    key: String,
) -> Result<AssistantSettings, ErrorDto> {
    save_assistant_key_inner(keychain.inner(), check.inner(), key).await
}

/// Removes the key: `remove_assistant_key_inner` on the Keychain.
#[cfg(feature = "desktop")]
#[tauri::command]
#[specta::specta]
pub async fn remove_assistant_key(
    keychain: tauri::State<'_, crate::assistant::Keychain>,
) -> Result<AssistantSettings, ErrorDto> {
    remove_assistant_key_inner(keychain.inner()).await
}
