//! A small client of Anthropic's Claude API over HTTP: whether the API accepts a key
//! (`GET /v1/models`, which reads nothing and costs nothing), and one message about an image or a
//! PDF, answered in a JSON schema (structured outputs), with what it took in and gave out as
//! Anthropic bills it (`usage`), and its cost at the price of a model. A PDF past the limits of
//! Anthropic's page on PDF support is refused before anything is sent. A failure says what the
//! person can do about it, never the API's own message.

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
    /// What was asked is past the limits of the API, a PDF of too many pages, one that needs a
    /// password to open, or one that cannot be read as a PDF, or a request of too many bytes:
    /// refused before anything is sent.
    OutOfLimits,
}

/// The most pages of the PDFs of one request when the model's context window is of a million
/// tokens, and when it is smaller: "Maximum pages per request", "600 (100 when the request's
/// context window is under 1M tokens)", in the table "Check PDF requirements" of Anthropic's page
/// PDF support (https://platform.claude.com/docs/en/build-with-claude/pdf-support), read on
/// 2026-12-18.
pub const MOST_PDF_PAGES: usize = 600;
pub const MOST_PDF_PAGES_UNDER_A_MILLION_TOKENS: usize = 100;

/// The most bytes of a request, its PDF or image in base 64 included: "Maximum request size",
/// "128 MB on the first-party Claude API", in the same table, read on 2026-12-18; counted here in
/// millions of bytes, the smaller reading of a megabyte.
pub const MOST_REQUEST_BYTES: usize = 128_000_000;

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

/// One question about a PDF, sent as a `document` block: the answer held to a JSON schema
/// (structured outputs).
#[derive(Debug, Clone, Copy)]
pub struct DocumentQuestion<'a> {
    /// The model, by its identifier.
    pub model: &'a str,
    /// The PDF, byte for byte.
    pub pdf: &'a [u8],
    /// The most pages the model takes: `MOST_PDF_PAGES` for a context window of a million tokens,
    /// `MOST_PDF_PAGES_UNDER_A_MILLION_TOKENS` otherwise.
    pub most_pages: usize,
    /// What the model is asked about the PDF.
    pub question: &'a str,
    /// The JSON schema of the answer, every object closed (`additionalProperties: false`).
    pub schema: &'a serde_json::Value,
    /// The most tokens of the answer, its thinking included.
    pub max_tokens: u32,
}

/// A PDF as it is sent: its pages, and the copy decrypted when it was locked by an owner password
/// alone, none when it is sent as it was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfAsSent {
    pub pages: usize,
    pub decrypted: Option<Vec<u8>>,
}

/// The PDF as Anthropic takes it, "Standard PDF (no passwords/encryption)" of its page: one read
/// whole, of one page at least and `most_pages` at most. A PDF locked by an owner password alone,
/// which opens without a password and whose restrictions (printing, copying, changing) only say
/// what a reader may do, is opened and written again decrypted, a standard PDF, its restrictions
/// dropped; one that needs a user password to open is refused. `OutOfLimits` otherwise. Reading a
/// PDF takes time: an async caller runs it off its executor (`Client::ask_about_a_pdf`).
pub fn pdf_as_sent(pdf: &[u8], most_pages: usize) -> Result<PdfAsSent, Failure> {
    let mut document = lopdf::Document::load_mem(pdf).map_err(|_| Failure::OutOfLimits)?;
    // A PDF the empty user password opens is decrypted as it is read, its `/Encrypt` taken out of
    // the trailer; one that needs a password keeps it.
    if document.is_encrypted() {
        return Err(Failure::OutOfLimits);
    }
    let pages = document.page_iter().take(most_pages + 1).count();
    if pages == 0 || pages > most_pages {
        return Err(Failure::OutOfLimits);
    }
    let decrypted = if document.was_encrypted() {
        let mut bytes = Vec::new();
        document
            .save_to(&mut bytes)
            .map_err(|_| Failure::OutOfLimits)?;
        Some(bytes)
    } else {
        None
    };
    Ok(PdfAsSent { pages, decrypted })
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
        let image = serde_json::json!({
            "type": "image",
            "source": {
                "type": "base64",
                "media_type": "image/jpeg",
                "data": BASE64.encode(question.jpeg),
            },
        });
        self.ask(
            key,
            Asked {
                model: question.model,
                about: image,
                question: question.question,
                schema: question.schema,
                max_tokens: question.max_tokens,
            },
        )
        .await
    }

    /// Asks the model about a PDF, sent as a `document` block before the question, as Anthropic's
    /// page on PDF support advises ("Place PDFs before text in your requests"): its answer, or why
    /// there is none, and what the message took. The PDF is read on a thread of the runtime's
    /// blocking pool (`pdf_as_sent`), never on its executor, which a call outside a Tokio runtime
    /// lacks. A PDF past the limits of that page is refused `OutOfLimits` before anything is sent;
    /// one locked by an owner password alone is sent as its copy decrypted.
    pub async fn ask_about_a_pdf(&self, key: &str, question: &DocumentQuestion<'_>) -> Answered {
        let given = question.pdf.to_vec();
        let most_pages = question.most_pages;
        let read = tokio::task::spawn_blocking(move || {
            pdf_as_sent(&given, most_pages).map(|sent| sent.decrypted.unwrap_or(given))
        })
        .await;
        let pdf = match read {
            Ok(Ok(pdf)) => pdf,
            Ok(Err(failure)) => return unanswered(failure),
            // The reading of the PDF stopped before its end: it is read as one past the limits.
            Err(_) => return unanswered(Failure::OutOfLimits),
        };
        let document = serde_json::json!({
            "type": "document",
            "source": {
                "type": "base64",
                "media_type": "application/pdf",
                "data": BASE64.encode(&pdf),
            },
        });
        self.ask(
            key,
            Asked {
                model: question.model,
                about: document,
                question: question.question,
                schema: question.schema,
                max_tokens: question.max_tokens,
            },
        )
        .await
    }

    /// Sends one message about a block, the image or the document, followed by the question, its
    /// answer held to the schema. A request past `MOST_REQUEST_BYTES` is refused before it is sent.
    async fn ask(&self, key: &str, asked: Asked<'_>) -> Answered {
        let body = serde_json::json!({
            "model": asked.model,
            "max_tokens": asked.max_tokens,
            "messages": [{
                "role": "user",
                "content": [
                    asked.about,
                    { "type": "text", "text": asked.question },
                ],
            }],
            "output_config": {
                "format": { "type": "json_schema", "schema": asked.schema },
            },
        });
        let Ok(body) = serde_json::to_vec(&body) else {
            return unanswered(Failure::Unexpected);
        };
        if body.len() > MOST_REQUEST_BYTES {
            return unanswered(Failure::OutOfLimits);
        }
        let Ok(response) = self
            .http
            .post(format!("{}/v1/messages", self.base))
            .header("x-api-key", key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .body(body)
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

/// What one message asks: the model, the block it is about, the question and the schema of the
/// answer.
struct Asked<'a> {
    model: &'a str,
    about: serde_json::Value,
    question: &'a str,
    schema: &'a serde_json::Value,
    max_tokens: u32,
}

/// No answer, and nothing taken: the API answered no message.
fn unanswered(failure: Failure) -> Answered {
    Answered {
        usage: None,
        answer: Err(failure),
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
