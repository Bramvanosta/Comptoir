//! The name of an article on a label: a variant of its name, the words to emphasise between single
//! asterisks, a compound article's own list in it (CPT-26.2; AL, choice 5; article 21(1) and
//! Annex VII part E of Regulation (EU) 1169/2011).

use comptoir_kernel::{Name, Refusal, optional_line_of};

/// The most characters a name on the label has, its asterisks counted: room for a compound
/// article's own list.
pub const MAXIMUM_LABEL_NAME_LENGTH: usize = 500;

/// Why a name on the label is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LabelNameOutcome {
    /// `invalid_label_name`: an asterisk is left open, two asterisks mark nothing, or the text is
    /// not one line of 500 characters at most.
    InvalidLabelName,
    /// `not_a_food`: a packaging has no name on a label (AL, choice 1).
    NotAFood,
}

/// A part of a name on the label: words as they are written, marked to be emphasised or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelPart {
    pub text: String,
    pub marked: bool,
}

/// The name of an article on its label, as parts marked or not: "farine de *blé*" is "farine de "
/// then "blé" marked. Typed, it is one line, its asterisks paired, each pair around words; the
/// article's name stands for it when none is typed, nothing marked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelName {
    typed: String,
    parts: Vec<LabelPart>,
}

impl LabelName {
    /// The name on the label a text holds: none for an empty text, the article's name then
    /// standing for it. Refused `invalid_label_name` for an asterisk left open, two asterisks
    /// around nothing, or a text that is not one line of 500 characters at most.
    pub fn parse(text: &str) -> Result<Option<Self>, Refusal<LabelNameOutcome>> {
        let refused = |what: &str| Refusal {
            outcome: LabelNameOutcome::InvalidLabelName,
            message: format!("the name on the label {what}"),
        };
        let Some(typed) = optional_line_of(Some(text), MAXIMUM_LABEL_NAME_LENGTH)
            .map_err(|said| refused(&said))?
        else {
            return Ok(None);
        };
        let pieces: Vec<&str> = typed.split('*').collect();
        if pieces.len().is_multiple_of(2) {
            return Err(refused(
                "leaves an asterisk open: put the words to emphasise between two, such as farine de *blé*",
            ));
        }
        let mut parts = Vec::new();
        for (at, piece) in pieces.into_iter().enumerate() {
            let marked = at % 2 == 1;
            if marked && piece.trim().is_empty() {
                return Err(refused(
                    "marks nothing between two asterisks: put words between them, such as farine de *blé*",
                ));
            }
            if !piece.is_empty() {
                parts.push(LabelPart {
                    text: piece.to_string(),
                    marked,
                });
            }
        }
        Ok(Some(Self { typed, parts }))
    }

    /// The article's name as the name on its label, nothing marked, an asterisk it holds written
    /// as it is.
    pub fn of_the_name(name: &Name) -> Self {
        let text = name.value().to_string();
        Self {
            parts: vec![LabelPart {
                text: text.clone(),
                marked: false,
            }],
            typed: text,
        }
    }

    /// The name as it was typed, its asterisks kept: "farine de *blé*"; the article's name for a
    /// name on the label it stands for.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Its parts, marked or not, in their order.
    pub fn parts(&self) -> &[LabelPart] {
        &self.parts
    }

    /// The name as a label writes it, without its asterisks: "farine de blé".
    pub fn written(&self) -> String {
        self.parts.iter().map(|part| part.text.as_str()).collect()
    }

    /// The words it marks, in their order: "blé".
    pub fn marked(&self) -> Vec<&str> {
        self.parts
            .iter()
            .filter(|part| part.marked)
            .map(|part| part.text.as_str())
            .collect()
    }
}
