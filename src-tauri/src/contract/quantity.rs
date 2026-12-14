use comptoir_kernel as kernel;
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

/// An exact number as it travels: the numerator divided by the denominator, two whole numbers in
/// base ten written as texts, since a number would round. Answered in lowest terms; read as given,
/// the operation checking its digits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Ratio {
    pub numerator: String,
    pub denominator: String,
}

impl Ratio {
    pub fn of(ratio: &kernel::Ratio) -> Self {
        Self {
            numerator: ratio.numerator().to_string(),
            denominator: ratio.denominator().to_string(),
        }
    }
}

/// A unit a quantity is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum Unit {
    Gram,
    Kilogram,
    Millilitre,
    Litre,
    Piece,
}

impl From<kernel::Unit> for Unit {
    fn from(unit: kernel::Unit) -> Self {
        match unit {
            kernel::Unit::Gram => Self::Gram,
            kernel::Unit::Kilogram => Self::Kilogram,
            kernel::Unit::Millilitre => Self::Millilitre,
            kernel::Unit::Litre => Self::Litre,
            kernel::Unit::Piece => Self::Piece,
        }
    }
}

impl From<Unit> for kernel::Unit {
    fn from(unit: Unit) -> Self {
        match unit {
            Unit::Gram => Self::Gram,
            Unit::Kilogram => Self::Kilogram,
            Unit::Millilitre => Self::Millilitre,
            Unit::Litre => Self::Litre,
            Unit::Piece => Self::Piece,
        }
    }
}

/// What a quantity measures: a mass, a volume or pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    Mass,
    Volume,
    Piece,
}

impl From<kernel::Dimension> for Dimension {
    fn from(dimension: kernel::Dimension) -> Self {
        match dimension {
            kernel::Dimension::Mass => Self::Mass,
            kernel::Dimension::Volume => Self::Volume,
            kernel::Dimension::Piece => Self::Piece,
        }
    }
}

/// A quantity as a person types it: a decimal text and its unit; written back as it was typed
/// when a tool of the connector hands it to a request (CPT-16.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars", rename = "QuantityInput")]
pub struct TypedQuantity {
    /// A decimal number, its decimals after a comma, such as `1,5` or `250`.
    pub value: String,
    pub unit: Unit,
}

/// An exact value in a unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Quantity {
    pub value: Ratio,
    pub unit: Unit,
}

impl Quantity {
    pub fn of(quantity: &kernel::Quantity) -> Self {
        Self {
            value: Ratio::of(quantity.value()),
            unit: quantity.unit().into(),
        }
    }
}
