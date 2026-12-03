//! A small client of Anthropic's Claude API over HTTP: whether the API accepts a key
//! (`GET /v1/models`, which reads nothing and costs nothing), and later a message answered in a
//! JSON schema. A failure says what the person can do about it, never the API's own message.

use std::time::Duration;

/// The address of the API.
pub const ANTHROPIC_API: &str = "https://api.anthropic.com";

/// The version of the API the requests are written for.
pub const API_VERSION: &str = "2026-10-21";

/// Why the API did not answer what was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The key was refused (401, 403).
    KeyRefused,
    /// The account has no credit left (402, or a 400 that names the credit balance).
    NoCredit,
    /// The API is busy: too many requests, or overloaded (429, 500, 529).
    Busy,
    /// The API could not be reached, or did not answer in time.
    Unreachable,
    /// The API answered something this client does not expect: another status, or a body it
    /// cannot read.
    Unexpected,
}

/// A client of the API at an address: `ANTHROPIC_API`, or a local server in the tests.
#[derive(Debug, Clone)]
pub struct Client {
    base: String,
    http: reqwest::Client,
}

impl Client {
    /// A client of the API at `base`, without a trailing slash.
    pub fn new(base: &str) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(180))
            .build()
            .expect("a client of the TLS of the system");
        Self {
            base: base.trim_end_matches('/').to_string(),
            http,
        }
    }

    /// Whether the API accepts the key: one page of one model listed.
    pub async fn check_key(&self, key: &str) -> Result<(), Failure> {
        let response = self
            .http
            .get(format!("{}/v1/models?limit=1", self.base))
            .header("x-api-key", key)
            .header("anthropic-version", API_VERSION)
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|_| Failure::Unreachable)?;
        let status = response.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(());
        }
        let body = response.text().await.unwrap_or_default();
        Err(failure_of(status, &body))
    }
}

/// The failure an answer of the API is, from its status and its body.
pub fn failure_of(status: u16, body: &str) -> Failure {
    match status {
        401 | 403 => Failure::KeyRefused,
        402 => Failure::NoCredit,
        400 if body.to_lowercase().contains("credit balance") => Failure::NoCredit,
        429 | 500 | 502 | 503 | 529 => Failure::Busy,
        _ => Failure::Unexpected,
    }
}
