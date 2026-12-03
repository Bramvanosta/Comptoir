use comptoir_kernel::{BigInt, Quantity, Ratio, Refusal, Sign, Unit, optional_line_of};

/// The most characters the name of a pack has, counted once trimmed.
pub const MAXIMUM_PACK_NAME_LENGTH: usize = 60;

/// Why a pack is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackDefinitionOutcome {
    /// `invalid_pack_size`: the size is not above zero.
    InvalidPackSize,
    /// `invalid_pack_name`: the name is not one line of 60 characters at most.
    InvalidPackName,
}

/// What a pack is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackDescription {
    /// The pack size: the quantity the offer is sold in, above zero, in any unit.
    pub size: Quantity,
    /// What the pack is called, such as "plaque" or "sac". Empty once trimmed, it is no name.
    pub name: Option<String>,
}

const SAID_OF_THE_NAME: &str = "the name of a pack";
const ONE_PIECE: &str = "piece";
const SEVERAL_PIECES: &str = "pieces";
const DECIMAL_SEPARATOR: char = ',';
const DECIMAL_BASE: u32 = 10;
// A denominator of 40 digits that divides a power of ten divides the 133rd at most (2 to the
// 132nd has 40 digits): past it, the number has no finite decimal writing.
const MOST_DECIMALS: u32 = 133;
const BETWEEN_THE_NAME_AND_THE_SIZE: &str = ", ";

/// A unit as a person writes it after a number. A piece is written whole: it has no symbol.
fn written_unit(unit: Unit) -> Option<&'static str> {
    match unit {
        Unit::Gram => Some("g"),
        Unit::Kilogram => Some("kg"),
        Unit::Millilitre => Some("ml"),
        Unit::Litre => Some("l"),
        Unit::Piece => None,
    }
}

/// How many decimals the number is written with exactly: none for a whole number, nothing for a
/// number no finite decimal writes (a third).
fn decimals_of(number: &Ratio) -> Option<u32> {
    let zero = BigInt::from(0);
    let base = BigInt::from(DECIMAL_BASE);
    let (mut decimals, mut power) = (0, BigInt::from(1));
    while &power % number.denominator() != zero {
        if decimals == MOST_DECIMALS {
            return None;
        }
        decimals += 1;
        power *= &base;
    }
    Some(decimals)
}

/// A number above zero as a person reads it: every decimal it has after a comma, none added, none
/// rounded (`0,25`); the exact fraction when no finite decimal writes it (`1/3`).
fn said_number(number: &Ratio) -> String {
    let Some(decimals) = decimals_of(number) else {
        return number.to_string();
    };
    let digits =
        (number.numerator() * BigInt::from(DECIMAL_BASE).pow(decimals)) / number.denominator();
    let digits = digits.to_string();
    if decimals == 0 {
        return digits;
    }
    let decimals = decimals as usize;
    let padded = format!("{digits:0>width$}", width = decimals + 1);
    let (whole, after) = padded.split_at(padded.len() - decimals);
    format!("{whole}{DECIMAL_SEPARATOR}{after}")
}

fn said_size(size: &Quantity) -> String {
    let number = said_number(size.value());
    match written_unit(size.unit()) {
        Some(unit) => format!("{number} {unit}"),
        None if size.value().compare(&Ratio::one()) == Sign::Zero => {
            format!("{number} {ONE_PIECE}")
        }
        None => format!("{number} {SEVERAL_PIECES}"),
    }
}

/// What an offer is sold in: the pack size, a quantity above zero in any unit, and the name of the
/// pack when it has one, such as "plaque" or "sac". Never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    size: Quantity,
    name: Option<String>,
}

impl Pack {
    /// The pack a description defines, or the refusal of a size or of a name that is not one.
    pub fn define(description: PackDescription) -> Result<Self, Refusal<PackDefinitionOutcome>> {
        if description.size.value().sign() != Sign::Positive {
            return Err(Refusal {
                outcome: PackDefinitionOutcome::InvalidPackSize,
                message: "the pack size of an offer is a quantity above zero, such as 1 kg"
                    .to_string(),
            });
        }
        let name = optional_line_of(description.name.as_deref(), MAXIMUM_PACK_NAME_LENGTH)
            .map_err(|what| Refusal {
                outcome: PackDefinitionOutcome::InvalidPackName,
                message: format!("{SAID_OF_THE_NAME} {what}"),
            })?;
        Ok(Self {
            size: description.size,
            name,
        })
    }

    /// The pack size.
    pub fn size(&self) -> &Quantity {
        &self.size
    }

    /// The name, one line of 1 to 60 characters.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Whether the two packs have the same size: the same value in the same unit.
    pub fn has_same_size_as(&self, other: &Self) -> bool {
        self.size == other.size
    }

    /// The pack as it is said to a person, in a refusal or in what uses an article or a supplier:
    /// its name when it has one, then its size in the unit as it was written, `plaque, 1 kg` or
    /// `500 g`. The number has a comma before its decimals and is never rounded; a size no finite
    /// decimal writes is its exact fraction, `1/3 l`. A screen formats for itself, from the size
    /// and the name.
    pub fn said(&self) -> String {
        let size = said_size(&self.size);
        match &self.name {
            Some(name) => format!("{name}{BETWEEN_THE_NAME_AND_THE_SIZE}{size}"),
            None => size,
        }
    }
}
