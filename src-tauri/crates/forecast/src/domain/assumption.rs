use comptoir_kernel::{MAXIMUM_TEXT_LENGTH, Refusal, optional_text_of};

/// Where an assumption of the forecast comes from (decisions.md, "The forecast, redrawn from a
/// spreadsheet", choice 15): what every assumption holds, with an optional note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssumptionSource {
    /// `measured`, "Mesuré": read on past sales or past bills.
    Measured,
    /// `contract`, "Contrat": written in a contract signed.
    Contract,
    /// `quote`, "Devis": the figure of a quote.
    Quote,
    /// `survey`, "Sondage": what a survey gave.
    Survey,
    /// `estimated`, "Estimé": the person's estimate.
    Estimated,
    /// `to_estimate`, "À estimer": not estimated yet.
    ToEstimate,
}

impl AssumptionSource {
    /// Every source, in the order a person is offered them.
    pub const ALL: [Self; 6] = [
        Self::Measured,
        Self::Contract,
        Self::Quote,
        Self::Survey,
        Self::Estimated,
        Self::ToEstimate,
    ];

    /// The key of the source, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Contract => "contract",
            Self::Quote => "quote",
            Self::Survey => "survey",
            Self::Estimated => "estimated",
            Self::ToEstimate => "to_estimate",
        }
    }

    /// The source of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.key() == key)
    }
}

/// Why a note is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoteOutcome {
    /// `invalid_note`: the note is longer than the kernel's longest text, or holds a control or
    /// format character other than a line break.
    InvalidNote,
}

/// What a person writes of an assumption, where it comes from or what to look at again: a text
/// of one or several lines, carried into the export (choice 10). Never empty: an empty note is no
/// note.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Note(String);

impl Note {
    /// The note a text holds, trimmed, composed and with one kind of line break, of the kernel's
    /// longest text at most; none for no text and for one empty once trimmed. A refusal never
    /// repeats the text.
    pub fn parse(text: Option<&str>) -> Result<Option<Self>, Refusal<NoteOutcome>> {
        let kept = optional_text_of(text, MAXIMUM_TEXT_LENGTH).map_err(|said| Refusal {
            outcome: NoteOutcome::InvalidNote,
            message: format!("the note {said}"),
        })?;
        Ok(kept.map(Self))
    }

    /// The note as it is kept.
    pub fn value(&self) -> &str {
        &self.0
    }
}
