use std::fmt;

use crate::ratio::{Ratio, Refusal, Sign};

/// What a quantity measures. Two quantities of one dimension convert exactly into each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    Mass,
    Volume,
    Piece,
}

impl fmt::Display for Dimension {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Mass => "mass",
            Self::Volume => "volume",
            Self::Piece => "piece",
        })
    }
}

/// What a quantity is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    Gram,
    Kilogram,
    Millilitre,
    Litre,
    Piece,
}

impl Unit {
    /// Every unit, in the order a message lists them.
    pub const ALL: [Self; 5] = [
        Self::Gram,
        Self::Kilogram,
        Self::Millilitre,
        Self::Litre,
        Self::Piece,
    ];

    /// The name of the unit, as it travels: `gram`, `kilogram`, `millilitre`, `litre`, `piece`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Gram => "gram",
            Self::Kilogram => "kilogram",
            Self::Millilitre => "millilitre",
            Self::Litre => "litre",
            Self::Piece => "piece",
        }
    }

    pub fn dimension(self) -> Dimension {
        match self {
            Self::Gram | Self::Kilogram => Dimension::Mass,
            Self::Millilitre | Self::Litre => Dimension::Volume,
            Self::Piece => Dimension::Piece,
        }
    }

    /// How many of the smallest unit of its dimension one of this unit holds.
    fn size(self) -> i32 {
        match self {
            Self::Gram | Self::Millilitre | Self::Piece => 1,
            Self::Kilogram | Self::Litre => 1000,
        }
    }

    /// The reference quantity of a unit, the one a price or a cost is given for: one kilogram for
    /// grams or kilograms, one litre for millilitres or litres, one piece for pieces. A person
    /// reads a price per kilogram and not per gram, per litre and not per millilitre.
    pub fn reference_quantity(self) -> Quantity {
        let unit = match self.dimension() {
            Dimension::Mass => Self::Kilogram,
            Dimension::Volume => Self::Litre,
            Dimension::Piece => Self::Piece,
        };
        Quantity::of(1, unit)
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// Why a quantity is refused a conversion, an addition or a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuantityOutcome {
    /// Going from one dimension to another needs the conversion that links them.
    MissingConversion { from: Dimension, to: Dimension },
}

/// An exact amount of a unit: a third of a litre stays a third of a litre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantity {
    value: Ratio,
    unit: Unit,
}

impl Quantity {
    pub fn of(value: impl Into<Ratio>, unit: Unit) -> Self {
        Self {
            value: value.into(),
            unit,
        }
    }

    pub fn value(&self) -> &Ratio {
        &self.value
    }

    pub fn unit(&self) -> Unit {
        self.unit
    }

    pub fn dimension(&self) -> Dimension {
        self.unit.dimension()
    }

    /// This quantity counted in another unit: exactly inside its dimension; towards another
    /// dimension with the conversion that links the two, in either direction, or a refusal that
    /// names the missing conversion.
    pub fn in_unit(
        &self,
        unit: Unit,
        conversion: Option<&Conversion>,
    ) -> Result<Self, Refusal<QuantityOutcome>> {
        let (from, to) = (self.dimension(), unit.dimension());
        if from == to {
            return Ok(self.in_unit_of_same_dimension(unit));
        }
        let Some(rate) = conversion.and_then(|conversion| conversion.rate(from, to)) else {
            return Err(Refusal::new(
                QuantityOutcome::MissingConversion { from, to },
                format!(
                    "the conversion from {from} to {to} is missing: a quantity in {} cannot be counted in {unit}",
                    self.unit
                ),
            ));
        };
        let converted = in_smallest_unit(self).times(&rate);
        Ok(Self::of(converted.times(&Ratio::of(1, unit.size())), unit))
    }

    /// The sum, in the smaller of the two units inside a dimension (1 kg plus 250 g is 1 250 g).
    /// Across two dimensions the other quantity is converted and the sum is in this one's unit.
    pub fn plus(
        &self,
        other: &Self,
        conversion: Option<&Conversion>,
    ) -> Result<Self, Refusal<QuantityOutcome>> {
        let unit = if self.dimension() == other.dimension() {
            smaller_unit(self.unit, other.unit)
        } else {
            self.unit
        };
        let converted = other.in_unit(unit, conversion)?;
        let sum = self
            .in_unit_of_same_dimension(unit)
            .value
            .plus(&converted.value);
        Ok(Self::of(sum, unit))
    }

    #[must_use]
    pub fn times(&self, factor: &Ratio) -> Self {
        Self::of(self.value.times(factor), self.unit)
    }

    /// The sign of this quantity minus the other, whatever units they are written in.
    pub fn compare(
        &self,
        other: &Self,
        conversion: Option<&Conversion>,
    ) -> Result<Sign, Refusal<QuantityOutcome>> {
        let converted = other.in_unit(self.unit, conversion)?;
        Ok(self.value.compare(&converted.value))
    }

    /// This quantity counted in another unit as a cost counts it: exactly inside its dimension,
    /// otherwise with the first of the conversions given that links the two dimensions; none when
    /// none does. A volume and pieces never convert into each other this way, as no conversion of
    /// an article links them.
    pub fn converted_with(&self, unit: Unit, conversions: &[Conversion]) -> Option<Self> {
        if self.dimension() == unit.dimension() {
            return Some(self.in_unit_of_same_dimension(unit));
        }
        conversions
            .iter()
            .find_map(|conversion| self.in_unit(unit, Some(conversion)).ok())
    }

    /// This quantity counted in another unit through its mass when no one conversion links them,
    /// a volume to pieces or pieces to a volume: first to grams, then from grams, each with a
    /// conversion given, exact. What a change of the unit an article is dosed in rewrites, never
    /// what a cost converts. None when the conversions given do not reach the unit.
    pub fn through_its_mass(&self, unit: Unit, conversions: &[Conversion]) -> Option<Self> {
        if let Some(converted) = self.converted_with(unit, conversions) {
            return Some(converted);
        }
        let in_grams = self.converted_with(Unit::Gram, conversions)?;
        in_grams.converted_with(unit, conversions)
    }

    fn in_unit_of_same_dimension(&self, unit: Unit) -> Self {
        let sizes = Ratio::of(self.unit.size(), unit.size());
        Self::of(self.value.times(&sizes), unit)
    }
}

fn smaller_unit(first: Unit, second: Unit) -> Unit {
    if first.size() <= second.size() {
        first
    } else {
        second
    }
}

fn in_smallest_unit(quantity: &Quantity) -> Ratio {
    quantity.value.times(&Ratio::from(quantity.unit.size()))
}

fn is_positive(quantity: &Quantity) -> bool {
    quantity.value.sign() == Sign::Positive
}

/// Why two quantities define no conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConversionDefinitionOutcome {
    /// Both quantities are of one dimension.
    SameDimension,
    /// A quantity is not above zero.
    NotPositive,
}

/// What links two dimensions for one article: this much of one is that much of the other, such
/// as 60 g for 1 piece or 1 030 g for 1 l. It converts in both directions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    quantity: Quantity,
    equivalent: Quantity,
}

impl Conversion {
    /// The conversion two quantities above zero of two dimensions define, or why they define none.
    pub fn between(
        quantity: Quantity,
        equivalent: Quantity,
    ) -> Result<Self, Refusal<ConversionDefinitionOutcome>> {
        if quantity.dimension() == equivalent.dimension() {
            return Err(Refusal::new(
                ConversionDefinitionOutcome::SameDimension,
                format!(
                    "a conversion links two dimensions, such as 60 g for 1 piece: both quantities are a {}",
                    quantity.dimension()
                ),
            ));
        }
        if !is_positive(&quantity) || !is_positive(&equivalent) {
            return Err(Refusal::new(
                ConversionDefinitionOutcome::NotPositive,
                "a conversion needs two quantities above zero, such as 60 g for 1 piece"
                    .to_string(),
            ));
        }
        Ok(Self {
            quantity,
            equivalent,
        })
    }

    /// How many of the smallest unit of a dimension one of the smallest unit of another is, or
    /// nothing when this conversion does not link the two.
    fn rate(&self, from: Dimension, to: Dimension) -> Option<Ratio> {
        let (source, target) = if self.quantity.dimension() == from {
            (&self.quantity, &self.equivalent)
        } else {
            (&self.equivalent, &self.quantity)
        };
        if source.dimension() != from || target.dimension() != to {
            return None;
        }
        let source = in_smallest_unit(source);
        // Never a division by zero: both quantities of a conversion are above zero.
        Some(in_smallest_unit(target).times(&Ratio::of(
            source.denominator().clone(),
            source.numerator().clone(),
        )))
    }
}
