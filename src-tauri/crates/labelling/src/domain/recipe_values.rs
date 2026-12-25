use comptoir_kernel::{Dimension, Quantity, Ratio, Unit};

use super::composition::{
    ArticleFacts, ArticleId, ComponentContent, ComponentId, ComponentToLabel, Composition,
};
use super::values::{NutritionValues, written_kcal};

/// A recipe's nutrition values, drawn from its components, cuisson comprise: none for a recipe
/// marked without them (AL, choice 16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeValues {
    /// Marked "sans valeurs nutritionnelles": its allergens alone.
    WithoutNutritionValues,
    Drawn(Box<DrawnValues>),
}

/// The values of a recipe drawn from its components: its batch, exact, what each component brings
/// to it, and its values per 100 g of what comes out of the oven and per piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawnValues {
    /// What a batch holds, the components that count for nothing left out; its energy by Annex
    /// XIV.
    pub batch: NutritionValues,
    /// In the order of the recipe, a component on demand left out (AL, choice 9).
    pub components: Vec<ComponentValues>,
    pub per_hundred_grams: PerHundredGrams,
    /// For a yield in pieces, the batch divided by its pieces; none otherwise (AL, choice 15).
    pub per_piece: Option<NutritionValues>,
}

/// The values of 100 g of a recipe, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PerHundredGrams {
    Given(Box<NutritionValues>),
    /// A yield in pieces whose piece is not weighed after baking yet: per 100 g waits for "Poids
    /// après cuisson", per piece is given (AL, choice 14).
    WaitsForTheWeightAfterBaking,
    /// A yield in a volume, which weighs nothing known.
    NotAMass,
}

/// What a component brings to a batch: the weight it puts into the bowl, its loss not applied,
/// none when it is not known, and how it counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentValues {
    pub id: ComponentId,
    /// As the recipe holds it.
    pub name: String,
    pub note: Option<String>,
    /// In grams.
    pub weight: Option<Quantity>,
    pub counted: Counted,
}

/// How a component counts in the values of its recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted {
    /// What it brings to a batch.
    Values(Box<NutritionValues>),
    /// Nothing, and why: it is named.
    ForNothing(CountedForNothing),
}

/// Why a component counts for nothing in the values of its recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CountedForNothing {
    /// Its article has no values typed.
    NotTyped,
    /// Its quantity, in millilitres or in pieces, converts to no weight; or a base taken in a
    /// unit of no dimension of its yield, whose share of its batch is not known.
    NoWeight,
    /// It is a recipe marked without nutrition values.
    WithoutNutritionValues,
}

impl CountedForNothing {
    /// What a screen says of it: `valeurs pas saisies`, `sans poids`, `sans valeurs
    /// nutritionnelles`.
    pub fn said(self) -> &'static str {
        match self {
            Self::NotTyped => "valeurs pas saisies",
            Self::NoWeight => "sans poids",
            Self::WithoutNutritionValues => "sans valeurs nutritionnelles",
        }
    }
}

impl RecipeValues {
    /// The values of the recipe, drawn from its components at any depth and the facts of the
    /// articles they reach.
    pub fn of(composition: &Composition, facts: &[ArticleFacts]) -> Self {
        if composition.without_nutrition_values {
            return Self::WithoutNutritionValues;
        }
        let components: Vec<ComponentValues> = (composition.components.iter())
            .filter(|component| !component.on_demand)
            .map(|component| ComponentValues::of(component, facts))
            .collect();
        let batch = (components.iter())
            .filter_map(ComponentValues::values)
            .fold(NutritionValues::zero(), |batch, values| batch.plus(values));
        let per_hundred_grams = per_hundred_grams(composition, &batch);
        let per_piece =
            pieces_of(composition).and_then(|pieces| per(&batch, &pieces, &Ratio::one()));
        Self::Drawn(Box::new(DrawnValues {
            batch,
            components,
            per_hundred_grams,
            per_piece,
        }))
    }

    /// The values drawn, none for a recipe marked without them.
    pub fn drawn(&self) -> Option<&DrawnValues> {
        match self {
            Self::WithoutNutritionValues => None,
            Self::Drawn(drawn) => Some(drawn),
        }
    }
}

impl DrawnValues {
    /// The components that count for nothing, each with why, in the order of the recipe.
    pub fn counted_for_nothing(
        &self,
    ) -> impl Iterator<Item = (&ComponentValues, CountedForNothing)> {
        (self.components.iter()).filter_map(|component| match component.counted {
            Counted::Values(_) => None,
            Counted::ForNothing(why) => Some((component, why)),
        })
    }

    /// Whether per 100 g waits for the weight of a piece after baking.
    pub fn waits_for_the_weight_after_baking(&self) -> bool {
        self.per_hundred_grams == PerHundredGrams::WaitsForTheWeightAfterBaking
    }
}

impl ComponentValues {
    fn of(component: &ComponentToLabel, facts: &[ArticleFacts]) -> Self {
        let (weight, counted) = match &component.content {
            ComponentContent::Article(article) => {
                article_brings(*article, &component.quantity, facts)
            }
            ComponentContent::Recipe(base) => base_brings(base, &component.quantity, facts),
        };
        Self {
            id: component.id,
            name: component.name.clone(),
            note: component.note.clone(),
            weight: weight.map(|grams| Quantity::of(grams, Unit::Gram)),
            counted,
        }
    }

    /// What it brings, none when it counts for nothing.
    pub fn values(&self) -> Option<&NutritionValues> {
        match &self.counted {
            Counted::Values(values) => Some(values.as_ref()),
            Counted::ForNothing(_) => None,
        }
    }

    /// Its energy by Annex XIV written in kcal, as the detail of the values writes what each
    /// component brings: `2 623 kcal`; none when it counts for nothing.
    pub fn energy_written(&self) -> Option<String> {
        self.values()
            .map(|values| written_kcal(&values.energy_kcal()))
    }
}

/// The weight in grams an article's quantity puts into the bowl, and what it brings: its values
/// per 100 g times its weight, divided by 100.
fn article_brings(
    article: ArticleId,
    quantity: &Quantity,
    facts: &[ArticleFacts],
) -> (Option<Ratio>, Counted) {
    let facts = facts.iter().find(|known| known.article == article);
    let weight = weight_of_an_article(quantity, facts);
    let counted = match (facts.and_then(|facts| facts.values.as_ref()), &weight) {
        (None, _) => Counted::ForNothing(CountedForNothing::NotTyped),
        (Some(_), None) => Counted::ForNothing(CountedForNothing::NoWeight),
        (Some(values), Some(grams)) => {
            Counted::Values(Box::new(values.times(&grams.times(&hundredth()))))
        }
    };
    (weight, counted)
}

/// The weight of a base's quantity, and what it brings: its batch times the share of its batch
/// the recipe takes, its quantity divided by its yield.
fn base_brings(
    base: &Composition,
    quantity: &Quantity,
    facts: &[ArticleFacts],
) -> (Option<Ratio>, Counted) {
    let share = share_of_its_batch(quantity, &base.r#yield);
    let weight = weight_of_a_base(quantity, share.as_ref(), base, facts);
    let counted = match (RecipeValues::of(base, facts), share) {
        (RecipeValues::WithoutNutritionValues, _) => {
            Counted::ForNothing(CountedForNothing::WithoutNutritionValues)
        }
        (RecipeValues::Drawn(_), None) => Counted::ForNothing(CountedForNothing::NoWeight),
        (RecipeValues::Drawn(drawn), Some(share)) => {
            Counted::Values(Box::new(drawn.batch.times(&share)))
        }
    };
    (weight, counted)
}

/// What an article's quantity weighs in grams: its quantity in a mass, otherwise converted with
/// the conversions its cost converts with; none when none converts it.
fn weight_of_an_article(quantity: &Quantity, facts: Option<&ArticleFacts>) -> Option<Ratio> {
    let conversions = facts.map_or(&[][..], |facts| &facts.conversions[..]);
    (quantity.converted_with(Unit::Gram, conversions)).map(|grams| grams.value().clone())
}

/// A mass in grams, none for another quantity.
fn grams_of(quantity: &Quantity) -> Option<Ratio> {
    (quantity.in_unit(Unit::Gram, None).ok()).map(|grams| grams.value().clone())
}

/// What a base's quantity weighs in grams: its quantity in a mass, otherwise the weight of the
/// base's own ingredients for its yield times its share; none when one of those has none.
fn weight_of_a_base(
    quantity: &Quantity,
    share: Option<&Ratio>,
    base: &Composition,
    facts: &[ArticleFacts],
) -> Option<Ratio> {
    if quantity.dimension() == Dimension::Mass {
        return grams_of(quantity);
    }
    Some(ingredients_weight(base, facts)?.times(share?))
}

/// What the components of a recipe weigh together in grams for its yield, a component on demand
/// left out; none when one of them has no weight known, or when it has none.
fn ingredients_weight(composition: &Composition, facts: &[ArticleFacts]) -> Option<Ratio> {
    let mut weights = (composition.components.iter())
        .filter(|component| !component.on_demand)
        .map(|component| weight_into_the_bowl(component, facts))
        .peekable();
    weights.peek()?;
    weights.try_fold(Ratio::zero(), |sum, weight| Some(sum.plus(&weight?)))
}

/// What a component puts into the bowl of its recipe in grams, its loss not applied: an article
/// by its quantity in a mass or converted, a base by its quantity in a mass or by the weight of
/// its own ingredients for its share of its batch; none when it is not known. The list of
/// ingredients orders its parts by it (CPT-26.8).
pub(super) fn weight_into_the_bowl(
    component: &ComponentToLabel,
    facts: &[ArticleFacts],
) -> Option<Ratio> {
    match &component.content {
        ComponentContent::Article(article) => {
            let facts = facts.iter().find(|known| known.article == *article);
            weight_of_an_article(&component.quantity, facts)
        }
        ComponentContent::Recipe(base) => {
            let share = share_of_its_batch(&component.quantity, &base.r#yield);
            weight_of_a_base(&component.quantity, share.as_ref(), base, facts)
        }
    }
}

/// The share of its batch a quantity of a base takes: the quantity divided by the yield, both of
/// one dimension; none otherwise.
fn share_of_its_batch(quantity: &Quantity, r#yield: &Quantity) -> Option<Ratio> {
    let used = quantity.in_unit(r#yield.unit(), None).ok()?;
    used.value().divided_by(r#yield.value()).ok()
}

/// The pieces of a yield in pieces, none for another yield.
fn pieces_of(composition: &Composition) -> Option<Ratio> {
    (composition.r#yield.dimension() == Dimension::Piece)
        .then(|| composition.r#yield.value().clone())
}

/// Per 100 g: the batch divided by the pieces times the weight of a piece after baking, or by the
/// yield when it is a weight, times 100.
fn per_hundred_grams(composition: &Composition, batch: &NutritionValues) -> PerHundredGrams {
    let r#yield = &composition.r#yield;
    let grams = match r#yield.dimension() {
        Dimension::Mass => grams_of(r#yield),
        Dimension::Volume => return PerHundredGrams::NotAMass,
        Dimension::Piece => {
            let Some(weight) = &composition.weight_after_baking else {
                return PerHundredGrams::WaitsForTheWeightAfterBaking;
            };
            grams_of(weight).map(|piece| piece.times(r#yield.value()))
        }
    };
    let hundred = Ratio::from(100);
    match grams.and_then(|grams| per(batch, &grams, &hundred)) {
        Some(values) => PerHundredGrams::Given(Box::new(values)),
        None => PerHundredGrams::WaitsForTheWeightAfterBaking,
    }
}

/// The batch divided by a whole, times a part of it; none for a whole of zero.
fn per(batch: &NutritionValues, whole: &Ratio, part: &Ratio) -> Option<NutritionValues> {
    Some(batch.times(&part.divided_by(whole).ok()?))
}

fn hundredth() -> Ratio {
    Ratio::of(1, 100)
}
