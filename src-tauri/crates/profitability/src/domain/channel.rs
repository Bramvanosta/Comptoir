use comptoir_kernel::{Amount, Name, Ratio, Refusal, Sign, folded_for_a_search};

use super::venue::Venue;

identifier!(
    /// The identifier of a channel, made by the core (UUID v7).
    ChannelId
);

/// How the name of a channel is called in the refusal of a text that is not a name.
const SAID_OF_THE_NAME: &str = "the name of a channel";

/// The rates of a channel are in percent and below this one: a whole price is never a tax or a
/// margin.
const WHOLE_PERCENT: i32 = 100;

/// The fields of a channel a person types, which a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelField {
    Name,
    DefaultVatRate,
    FlatAmountPerPiece,
    TargetMarginRate,
}

impl ChannelField {
    /// Every field, in the order the settings of a channel show them and a change lists those
    /// that differ.
    pub const ALL: [Self; 4] = [
        Self::Name,
        Self::DefaultVatRate,
        Self::FlatAmountPerPiece,
        Self::TargetMarginRate,
    ];
}

/// Why a write of a channel is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `name_already_used`: another channel has the name, whatever its accents and the case of
    /// its letters.
    NameAlreadyUsed,
    /// `invalid_vat_rate`: the default VAT rate is below zero, or 100 % or more.
    InvalidVatRate,
    /// `invalid_flat_amount`: the flat amount per piece is below zero.
    InvalidFlatAmount,
    /// `invalid_target_margin_rate`: the target margin rate is below zero, or 100 % or more.
    InvalidTargetMarginRate,
    /// `unknown_channel`: no channel has the identifier.
    UnknownChannel,
}

impl ChannelOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<ChannelField> {
        match self {
            Self::InvalidName | Self::NameAlreadyUsed => Some(ChannelField::Name),
            Self::InvalidVatRate => Some(ChannelField::DefaultVatRate),
            Self::InvalidFlatAmount => Some(ChannelField::FlatAmountPerPiece),
            Self::InvalidTargetMarginRate => Some(ChannelField::TargetMarginRate),
            Self::UnknownChannel => None,
        }
    }
}

/// The message of a name another channel has already.
pub const CHANNEL_NAME_ALREADY_USED_MESSAGE: &str = "the name is already used by another \
     channel, whatever its accents and the case of its letters";

/// The message of a default VAT rate below zero, or of 100 % or more.
pub const VAT_RATE_MESSAGE: &str =
    "the default VAT rate of a channel is 0 % or more and below 100 %, such as 5,5 %";

/// The message of a flat amount per piece below zero.
pub const FLAT_AMOUNT_MESSAGE: &str =
    "the flat amount per piece of a channel is zero or more, excluding tax, such as 0,15 €";

/// The message of a target margin rate below zero, or of 100 % or more.
pub const TARGET_MARGIN_RATE_MESSAGE: &str =
    "the target margin rate of a channel is 0 % or more and below 100 %, such as 35 %";

pub fn unknown_channel_message(id: ChannelId) -> String {
    format!("no channel has the identifier {id}")
}

fn refused<T>(outcome: ChannelOutcome, message: &str) -> Result<T, Refusal<ChannelOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

/// What a channel is defined with, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelDescription {
    pub id: ChannelId,
    pub name: String,
    /// The default VAT rate in percent, 0 or more and below 100; none until one is typed.
    pub default_vat_rate: Option<Ratio>,
    /// The flat amount per piece excluding tax, zero or more; none until one is typed.
    pub flat_amount_per_piece: Option<Amount>,
    /// The target margin rate in percent, 0 or more and below 100; none until one is typed.
    pub target_margin_rate: Option<Ratio>,
}

/// What a person changes of a channel: only the fields given change. A name, once given, is
/// changed, never removed; a setting given as none is emptied.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChannelChange {
    pub name: Option<String>,
    pub default_vat_rate: Option<Option<Ratio>>,
    pub flat_amount_per_piece: Option<Option<Amount>>,
    pub target_margin_rate: Option<Option<Ratio>>,
}

/// The channel once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelChanging {
    pub channel: Channel,
    pub changed_fields: Vec<ChannelField>,
}

/// A way of selling: a name, which belongs to one channel whatever its accents and the case of
/// its letters, and its settings, each none until it is typed: the default VAT rate a product sold
/// on it takes unless it has its own (Q-1005), the flat amount per piece it adds to the cost of each
/// piece sold on it, excluding tax (Q-310), and the margin rate it aims at (Q-1004). Never changed:
/// a change gives another channel.
#[derive(Debug, Clone)]
pub struct Channel {
    id: ChannelId,
    name: Name,
    default_vat_rate: Option<Ratio>,
    flat_amount_per_piece: Option<Amount>,
    target_margin_rate: Option<Ratio>,
}

/// Two channels are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Channel {
    fn eq(&self, other: &Self) -> bool {
        ChannelField::ALL
            .into_iter()
            .all(|field| self.has_same(field, other))
            && self.id == other.id
    }
}

impl Eq for Channel {}

impl Channel {
    /// The channel a description defines, or the refusal of a name that is not one of one line,
    /// then of a default VAT rate, of a flat amount per piece and of a target margin rate out of
    /// their bounds. A refusal never repeats the name.
    pub fn define(description: ChannelDescription) -> Result<Self, Refusal<ChannelOutcome>> {
        let ChannelDescription {
            id,
            name,
            default_vat_rate,
            flat_amount_per_piece,
            target_margin_rate,
        } = description;
        Ok(Self {
            id,
            name: name_of(&name)?,
            default_vat_rate: vat_rate_of(default_vat_rate)?,
            flat_amount_per_piece: flat_amount_of(flat_amount_per_piece)?,
            target_margin_rate: target_margin_rate_of(target_margin_rate)?,
        })
    }

    /// The channel a person creates by its name alone, its settings typed afterwards on its page.
    pub fn named(id: ChannelId, name: &str) -> Result<Self, Refusal<ChannelOutcome>> {
        Self::define(ChannelDescription {
            id,
            name: name.to_string(),
            default_vat_rate: None,
            flat_amount_per_piece: None,
            target_margin_rate: None,
        })
    }

    pub fn id(&self) -> ChannelId {
        self.id
    }

    /// The name, of one line of 1 to 120 characters.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The name as two channels are told apart by: without its accents, in lower case, its
    /// ligatures as two letters, as a search folds it.
    pub fn folded_name(&self) -> String {
        folded_for_a_search(self.name.value())
    }

    /// Whether the two channels have the same name, whatever its accents and the case of its
    /// letters.
    pub fn has_the_name_of(&self, other: &Self) -> bool {
        self.folded_name() == other.folded_name()
    }

    /// The default VAT rate in percent, as it was typed: 11/2 for 5,5 %. Kept whether the venue
    /// is subject to VAT or not; what a price uses is `default_vat_rate_at`.
    pub fn default_vat_rate(&self) -> Option<&Ratio> {
        self.default_vat_rate.as_ref()
    }

    /// The default VAT rate the products of the channel take at the venue: none when the venue is
    /// not subject to VAT, where no rate is required nor used (Q-1103), whatever the channel holds.
    pub fn default_vat_rate_at(&self, venue: &Venue) -> Option<&Ratio> {
        if venue.is_subject_to_vat() {
            self.default_vat_rate()
        } else {
            None
        }
    }

    /// The flat amount per piece excluding tax, as it was typed.
    pub fn flat_amount_per_piece(&self) -> Option<&Amount> {
        self.flat_amount_per_piece.as_ref()
    }

    /// The target margin rate in percent, as it was typed: 35 for 35 %.
    pub fn target_margin_rate(&self) -> Option<&Ratio> {
        self.target_margin_rate.as_ref()
    }

    /// This channel with the fields a change gives, and which of them differ: none when every
    /// field given has the value it had, however it is written, and the channel is then this one.
    /// A change of the case of the letters of its name is a change. Refused as a definition is.
    pub fn changed_by(
        &self,
        change: ChannelChange,
    ) -> Result<ChannelChanging, Refusal<ChannelOutcome>> {
        let ChannelChange {
            name,
            default_vat_rate,
            flat_amount_per_piece,
            target_margin_rate,
        } = change;
        let channel = Self {
            id: self.id,
            name: match name {
                Some(text) => name_of(&text)?,
                None => self.name.clone(),
            },
            default_vat_rate: match default_vat_rate {
                Some(rate) => vat_rate_of(rate)?,
                None => self.default_vat_rate.clone(),
            },
            flat_amount_per_piece: match flat_amount_per_piece {
                Some(amount) => flat_amount_of(amount)?,
                None => self.flat_amount_per_piece.clone(),
            },
            target_margin_rate: match target_margin_rate {
                Some(rate) => target_margin_rate_of(rate)?,
                None => self.target_margin_rate.clone(),
            },
        };
        let changed_fields: Vec<ChannelField> = ChannelField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, &channel))
            .collect();
        Ok(ChannelChanging {
            channel: if changed_fields.is_empty() {
                self.clone()
            } else {
                channel
            },
            changed_fields,
        })
    }

    fn has_same(&self, field: ChannelField, other: &Self) -> bool {
        match field {
            ChannelField::Name => self.name.value() == other.name.value(),
            ChannelField::DefaultVatRate => self.default_vat_rate == other.default_vat_rate,
            ChannelField::FlatAmountPerPiece => {
                self.flat_amount_per_piece == other.flat_amount_per_piece
            }
            ChannelField::TargetMarginRate => self.target_margin_rate == other.target_margin_rate,
        }
    }
}

fn name_of(text: &str) -> Result<Name, Refusal<ChannelOutcome>> {
    Name::parse(text, SAID_OF_THE_NAME).map_err(|refusal| Refusal {
        outcome: ChannelOutcome::InvalidName,
        message: refusal.message,
    })
}

/// Whether a rate in percent is 0 or more and below 100.
fn is_a_rate(rate: &Ratio) -> bool {
    rate.sign() != Sign::Negative && rate.compare(&Ratio::of(WHOLE_PERCENT, 1)) == Sign::Negative
}

fn vat_rate_of(rate: Option<Ratio>) -> Result<Option<Ratio>, Refusal<ChannelOutcome>> {
    match rate {
        Some(rate) if !is_a_rate(&rate) => {
            refused(ChannelOutcome::InvalidVatRate, VAT_RATE_MESSAGE)
        }
        rate => Ok(rate),
    }
}

fn flat_amount_of(amount: Option<Amount>) -> Result<Option<Amount>, Refusal<ChannelOutcome>> {
    match amount {
        Some(amount) if amount.sign() == Sign::Negative => {
            refused(ChannelOutcome::InvalidFlatAmount, FLAT_AMOUNT_MESSAGE)
        }
        amount => Ok(amount),
    }
}

fn target_margin_rate_of(rate: Option<Ratio>) -> Result<Option<Ratio>, Refusal<ChannelOutcome>> {
    match rate {
        Some(rate) if !is_a_rate(&rate) => refused(
            ChannelOutcome::InvalidTargetMarginRate,
            TARGET_MARGIN_RATE_MESSAGE,
        ),
        rate => Ok(rate),
    }
}
