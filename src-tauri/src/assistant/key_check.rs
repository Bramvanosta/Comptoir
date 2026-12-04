//! `KeyCheck` on Anthropic's API, through the client `claude-api`.

use claude_api::{Client, Failure};
use comptoir_assistant::{ApiKey, KeyCheck, KeyCheckFailure};

/// Asks Anthropic's API whether it accepts a key: the list of its models, which costs nothing.
pub struct ClaudeKeyCheck {
    client: Client,
}

impl ClaudeKeyCheck {
    /// The check on the API at `base`: `claude_api::ANTHROPIC_API`, or a local server in a test.
    pub fn on(base: &str) -> Self {
        Self {
            client: Client::new(base),
        }
    }
}

impl KeyCheck for ClaudeKeyCheck {
    async fn check_key(&self, key: &ApiKey) -> Result<(), KeyCheckFailure> {
        match self.client.check_key(key.as_sent()).await {
            Ok(()) => Ok(()),
            Err(Failure::KeyRefused) => Err(KeyCheckFailure::Refused),
            Err(failure) => {
                eprintln!("comptoir: the check of the key failed: {failure:?}");
                Err(KeyCheckFailure::Unreachable)
            }
        }
    }
}
