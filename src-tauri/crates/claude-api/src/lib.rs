//! A small client of Anthropic's Claude API over HTTP: whether the API accepts a key
//! (`GET /v1/models`, which reads nothing and costs nothing), and one message about an image,
//! answered in a JSON schema (structured outputs), with what it took in and gave out as Anthropic
//! bills it (`usage`), and its cost at the price of a model. A failure says what the person can do
//! about it, never the API's own message.

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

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
    /// The model declined to answer (`stop_reason` `refusal`).
    Declined,
    /// The answer was cut at its most tokens (`stop_reason` `max_tokens`): never half an answer.
    Cut,
}

/// One question about an image: the answer held to a JSON schema (structured outputs).
#[derive(Debug, Clone, Copy)]
pub struct ImageQuestion<'a> {
    /// The model, by its identifier.
    pub model: &'a str,
    /// The image, a JPEG.
    pub jpeg: &'a [u8],
    /// What the model is asked about the image.
    pub question: &'a str,
    /// The JSON schema of the answer, every object closed (`additionalProperties: false`).
    pub schema: &'a serde_json::Value,
    /// The most tokens of the answer, its thinking included.
    pub max_tokens: u32,
}

/// What a message took in and gave out, as its `usage` says: the tokens Anthropic bills. The image
/// of a message is counted in its input tokens. No request of this client asks for the prompt
/// cache, so its tokens are all of the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// The price of a model, in millionths of a dollar per million tokens, as Anthropic publishes it
/// in dollars per million tokens (`$4 / MTok` is `4_000_000`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Price {
    pub input_per_million_tokens: u64,
    pub output_per_million_tokens: u64,
}

/// How many tokens a price is given for.
const TOKENS_PRICED: u128 = 1_000_000;

impl Price {
    /// What a usage costs at this price, in millionths of a dollar, rounded half up: exact for a
    /// price in whole dollars per million tokens. Saturates at the largest number it holds.
    pub fn cost_of(&self, usage: Usage) -> u64 {
        let millionths = u128::from(usage.input_tokens) * u128::from(self.input_per_million_tokens)
            + u128::from(usage.output_tokens) * u128::from(self.output_per_million_tokens);
        u64::try_from((millionths + TOKENS_PRICED / 2) / TOKENS_PRICED).unwrap_or(u64::MAX)
    }
}

/// What a message answered: its answer, or why there is none, and what it took when the API
/// answered a message, which Anthropic bills also when its answer is a failure (declined, cut, or
/// no JSON). None when the API answered no message: an error, or the API not reached.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    pub usage: Option<Usage>,
    pub answer: Result<serde_json::Value, Failure>,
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

impl Client {
    /// Asks the model about an image: its answer, the JSON the schema holds it to, or why there
    /// is none, and what the message took.
    pub async fn ask_about_an_image(&self, key: &str, question: &ImageQuestion<'_>) -> Answered {
        let unanswered = |failure| Answered {
            usage: None,
            answer: Err(failure),
        };
        let body = serde_json::json!({
            "model": question.model,
            "max_tokens": question.max_tokens,
            "messages": [{
                "role": "user",
                "content": [
                    {
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": "image/jpeg",
                            "data": BASE64.encode(question.jpeg),
                        },
                    },
                    { "type": "text", "text": question.question },
                ],
            }],
            "output_config": {
                "format": { "type": "json_schema", "schema": question.schema },
            },
        });
        let Ok(response) = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header("x-api-key", key)
            .header("anthropic-version", API_VERSION)
            .json(&body)
            .send()
            .await
        else {
            return unanswered(Failure::Unreachable);
        };
        let status = response.status().as_u16();
        let Ok(text) = response.text().await else {
            return unanswered(Failure::Unreachable);
        };
        if !(200..300).contains(&status) {
            return unanswered(failure_of(status, &text));
        }
        Answered {
            usage: usage_of(&text),
            answer: answer_of(&text),
        }
    }
}

/// The JSON a message answered: the text of its answer read as JSON, once its stop reason says it
/// ended of itself.
pub fn answer_of(body: &str) -> Result<serde_json::Value, Failure> {
    let message: serde_json::Value = serde_json::from_str(body).map_err(|_| Failure::Unexpected)?;
    match message["stop_reason"].as_str() {
        Some("end_turn") => {}
        Some("refusal") => return Err(Failure::Declined),
        Some("max_tokens") => return Err(Failure::Cut),
        _ => return Err(Failure::Unexpected),
    }
    let text = message["content"]
        .as_array()
        .and_then(|blocks| {
            blocks
                .iter()
                .find(|block| block["type"] == "text")
                .and_then(|block| block["text"].as_str())
        })
        .ok_or(Failure::Unexpected)?;
    serde_json::from_str(text).map_err(|_| Failure::Unexpected)
}

/// What a message took, as its `usage` says; none when the body is no message with a usage.
pub fn usage_of(body: &str) -> Option<Usage> {
    let message: serde_json::Value = serde_json::from_str(body).ok()?;
    let usage = &message["usage"];
    Some(Usage {
        input_tokens: usage["input_tokens"].as_u64()?,
        output_tokens: usage["output_tokens"].as_u64()?,
    })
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
