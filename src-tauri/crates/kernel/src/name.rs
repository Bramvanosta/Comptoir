use std::hash::{Hash, Hasher};

use crate::one_line::{
    SAID_OF_A_CONTROL_OR_FORMAT_CHARACTER, holds_a_control_or_format_character, length_of,
    one_line_of,
};
use crate::ratio::{Refusal, Sign};

/// The most characters a name has.
pub const MAXIMUM_NAME_LENGTH: usize = 120;

/// The name of an object that has one of its own, such as an article or a recipe: one line of 1 to
/// 120 characters, trimmed, its runs of spaces made one space, composed (Unicode NFC). Two names
/// are the same when they are equal once folded, so whatever the case of their letters.
#[derive(Debug, Clone)]
pub struct Name {
    value: String,
    folded: String,
}

/// Two names are equal when they are the same name, whatever the case of their letters, as
/// `is_same_as` says.
impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        self.is_same_as(other)
    }
}

impl Eq for Name {}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.folded.hash(state);
    }
}

/// Why a text is refused as a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameOutcome {
    /// `invalid_name`: the text is not a name, in the words its caller calls the name by.
    InvalidName,
}

impl Name {
    /// The name a text holds. Its caller says how the name is called in a refusal, such as
    /// `the name of an article`: the refusal starts with it, and never repeats the text. Never
    /// panics.
    pub fn parse(text: &str, said_of_the_name: &str) -> Result<Self, Refusal<NameOutcome>> {
        let refused = |what: &str| {
            Refusal::new(
                NameOutcome::InvalidName,
                format!("{said_of_the_name} {what}"),
            )
        };
        let value = one_line_of(text);
        if value.is_empty() {
            return Err(refused(&format!(
                "is empty: expected 1 to {MAXIMUM_NAME_LENGTH} characters"
            )));
        }
        if length_of(&value) > MAXIMUM_NAME_LENGTH {
            return Err(refused(&format!(
                "has more than {MAXIMUM_NAME_LENGTH} characters"
            )));
        }
        if holds_a_control_or_format_character(&value) {
            return Err(refused(SAID_OF_A_CONTROL_OR_FORMAT_CHARACTER));
        }
        let folded = value.to_lowercase();
        Ok(Self { value, folded })
    }

    /// The name as it is written and shown.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The name in lower case: what tells two names apart, and what the names are sorted by.
    pub fn folded(&self) -> &str {
        &self.folded
    }

    /// Whether the two names are the same, whatever the case of their letters.
    pub fn is_same_as(&self, other: &Self) -> bool {
        self.folded == other.folded
    }

    /// Negative when this name comes before the other, positive when it comes after, zero when
    /// they are the same: the order of their folded forms, character by character, a shorter name
    /// first. It rests on nothing a machine sets, so it is the same everywhere; a screen sorts
    /// again for a language.
    pub fn compare(&self, other: &Self) -> Sign {
        // The order of UTF-8 bytes is the order of code points.
        self.folded.cmp(&other.folded).into()
    }
}
