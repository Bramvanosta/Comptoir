//! The total weight of the ingredients of a recipe: what its components weigh into the bowl, their
//! loss not applied, which is not its yield (decisions.md, "The total weight of the ingredients of
//! a recipe"). Pure: computed with the material cost, from the conversions its lines are costed
//! with.

use comptoir_kernel::{Conversion, Quantity, Ratio, Unit};

/// The quantity counted in a unit: exactly inside its dimension, otherwise with the first of the
/// conversions given that links the two dimensions; none when none does. The one rule by which a
/// line of a cost converts its quantity to the unit of its price, and a line its weight to grams.
pub(crate) fn converted_to(
    quantity: &Quantity,
    unit: Unit,
    conversions: &[Conversion],
) -> Option<Quantity> {
    if quantity.dimension() == unit.dimension() {
        return quantity.in_unit(unit, None).ok();
    }
    conversions
        .iter()
        .find_map(|conversion| quantity.in_unit(unit, Some(conversion)).ok())
}

/// Whether the quantity counts in the unit, by the one rule a line of a cost converts its quantity
/// to the unit of its price with (`converted_to`): what a merge of two articles asks of each
/// component of the article merged before it names the article kept (CPT-15.17), so that no merge
/// leaves the cost of a recipe incomplete.
pub fn quantity_converts_to(quantity: &Quantity, unit: Unit, conversions: &[Conversion]) -> bool {
    converted_to(quantity, unit, conversions).is_some()
}

/// What an ingredient weighs, in grams: its quantity when it is a mass, otherwise its quantity
/// converted with the conversions its cost converts with; none when none converts it.
pub(crate) fn weight_of_an_ingredient(
    quantity: &Quantity,
    conversions: &[Conversion],
) -> Option<Quantity> {
    converted_to(quantity, Unit::Gram, conversions)
}

/// What a nested recipe weighs, in grams: its quantity when it is a mass, otherwise the weight of
/// the ingredients of that recipe for its yield, times the quantity used, a quantity of the
/// dimension of that yield; none when that weight is not known whole, or when the quantity is not
/// of the dimension of the yield.
pub(crate) fn weight_of_a_nested_recipe(
    quantity: &Quantity,
    nested_yield: &Quantity,
    nested_weight: &IngredientsWeight,
) -> Option<Quantity> {
    if let Some(weight) = weight_of_an_ingredient(quantity, &[]) {
        return Some(weight);
    }
    let whole = nested_weight.whole()?;
    let used = quantity.in_unit(nested_yield.unit(), None).ok()?;
    let share = used.value().divided_by(nested_yield.value()).ok()?;
    Some(whole.times(&share))
}

/// The total weight of the ingredients of a recipe, in grams: the sum of the weights of its lines
/// that have one, the lines offered on demand left out as the cost leaves them out, and how many
/// lines have no weight known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngredientsWeight {
    /// The sum of the weights known, in grams; none when no line has one, a recipe without
    /// components included.
    pub known: Option<Quantity>,
    /// The lines that count whose weight is not known: an ingredient whose quantity does not
    /// convert to a mass, a nested recipe whose own weight is not known whole.
    pub lines_without_a_weight: usize,
}

impl IngredientsWeight {
    /// The total of the weights of the lines that count, each known or not.
    pub(crate) fn of<'a>(weights: impl IntoIterator<Item = Option<&'a Quantity>>) -> Self {
        let mut grams: Option<Ratio> = None;
        let mut lines_without_a_weight = 0;
        for weight in weights {
            // Never none: every weight is a mass.
            match weight.and_then(|weight| weight.in_unit(Unit::Gram, None).ok()) {
                None => lines_without_a_weight += 1,
                Some(weight) => {
                    grams = Some(
                        grams
                            .map_or_else(|| weight.value().clone(), |sum| sum.plus(weight.value())),
                    );
                }
            }
        }
        let known = grams.map(|grams| Quantity::of(grams, Unit::Gram));
        Self {
            known,
            lines_without_a_weight,
        }
    }

    /// The weight when every line that counts has one, none otherwise.
    #[must_use]
    pub fn whole(&self) -> Option<&Quantity> {
        self.known
            .as_ref()
            .filter(|_| self.lines_without_a_weight == 0)
    }
}
