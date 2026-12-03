use comptoir_kernel::Refusal;

/// The most characters a key has once trimmed: Anthropic's are about a hundred.
pub const MAXIMUM_KEY_LENGTH: usize = 200;

/// Why a key typed is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyOutcome {
    /// Nothing once trimmed.
    Empty,
    /// More than `MAXIMUM_KEY_LENGTH` characters once trimmed.
    TooLong,
    /// A space, a line break, a control or a format character inside: a key is one word.
    NotOneWord,
}

/// The key of the provider, as the person typed it, trimmed: one word of printable characters.
/// Its debug form and its ending never show it whole.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "ApiKey(…{})", self.ending())
    }
}

impl ApiKey {
    /// The key a text holds, trimmed, or why it is refused; the message never repeats the text.
    pub fn parse(text: &str) -> Result<Self, Refusal<ApiKeyOutcome>> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(Refusal {
                outcome: ApiKeyOutcome::Empty,
                message: "the key is empty".to_string(),
            });
        }
        if trimmed.chars().count() > MAXIMUM_KEY_LENGTH {
            return Err(Refusal {
                outcome: ApiKeyOutcome::TooLong,
                message: format!("the key is longer than {MAXIMUM_KEY_LENGTH} characters"),
            });
        }
        if trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || is_a_format_character(c))
        {
            return Err(Refusal {
                outcome: ApiKeyOutcome::NotOneWord,
                message: "the key holds a space, a line break or an invisible character"
                    .to_string(),
            });
        }
        Ok(Self(trimmed.to_string()))
    }

    /// The key as it is sent to the provider and kept in the store.
    pub fn as_sent(&self) -> &str {
        &self.0
    }

    /// Its last four characters, the only part ever shown.
    pub fn ending(&self) -> String {
        let characters: Vec<char> = self.0.chars().collect();
        let start = characters.len().saturating_sub(4);
        characters[start..].iter().collect()
    }
}

/// A character of the general category Cf, which a key never holds: the zero width space and
/// joiners, the marks of direction, the byte order mark.
fn is_a_format_character(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
    )
}
