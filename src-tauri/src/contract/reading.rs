//! How a field that may be left out of the arguments of a command is read: absent, it is `None`;
//! given, it is read as its type reads it, so that `null` is refused where the route refused it
//! and is a value where the route took it. And the field a refusal of what the arguments hold is
//! about.

use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;

/// A field that may be left out but not given as `null`: `Some` of its value when it is given.
pub fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// A field that may be left out, given, or given as `null`: `Some(None)` when it is `null`, so a
/// change tells a field it removes from one it leaves.
pub fn given<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// The field of the arguments a refusal is about: `name`, `pieceWeight.value`; and, for a text a
/// person typed, why it was refused, which a screen says in its own words: absent for any other
/// refusal of what the arguments hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct InvalidInput {
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = TypedRefusal, optional)]
    pub reason: Option<TypedRefusal>,
}

/// Why a text a person typed, a name or a number, is refused: a name empty once trimmed, longer
/// than it may be, or holding what a line never holds; a text that is no decimal number, one whose
/// point could separate thousands as well as decimals (`1.250`), a number that is not above zero,
/// one below zero, a percentage that is not below a hundred, a quantity that is not a mass, and a
/// number that is no whole number of minutes up to 30 days, as the time of a step is; a number
/// that is no whole number, and one beyond the bounds of its field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TypedRefusal {
    Empty,
    TooLong,
    NotOneLine,
    NotANumber,
    Ambiguous,
    NotAboveZero,
    BelowZero,
    NotBelowAHundred,
    NotAMass,
    NotADuration,
    /// A key of the assistant holding a space, a line break or an invisible character.
    NotOneWord,
    /// A text no day is read from, in French or as the wire writes it.
    NotADay,
    /// A text that is not the address of a page on the web, `https://` or `http://` and a host.
    NotALink,
    /// A number that is no whole number, as the weeks worked in a year are.
    NotAWholeNumber,
    /// A number beyond the bounds of its field: hours above those of a week, weeks outside 1 to 52.
    OutOfRange,
}
