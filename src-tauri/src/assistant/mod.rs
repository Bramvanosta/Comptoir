//! The assistant composed: its key kept in the Keychain of macOS and checked by Anthropic's API,
//! the adapters of the ports of `comptoir-assistant`.

mod key_check;
mod keychain;

pub use key_check::ClaudeKeyCheck;
pub use keychain::Keychain;

/// The service the key is kept under in the Keychain: the bundle identifier and `assistant`.
pub fn keychain_service() -> String {
    format!("{}.assistant", crate::IDENTIFIER)
}
