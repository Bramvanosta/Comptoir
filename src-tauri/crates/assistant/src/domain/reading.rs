use chrono::{DateTime, Utc};
use uuid::Uuid;

/// A reading by AI: one message the provider answered, kept with its moment, the model that
/// read, the tokens it took in and gave out, and its cost at that model's price at the moment of
/// the reading, in millionths of a dollar, as the provider bills in dollars. Prices change: the
/// cost is the one computed then, never computed again. A reading that never reached the provider
/// cost nothing and is no reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiReading {
    pub id: Uuid,
    pub at: DateTime<Utc>,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// In millionths of a dollar.
    pub cost: u64,
}
