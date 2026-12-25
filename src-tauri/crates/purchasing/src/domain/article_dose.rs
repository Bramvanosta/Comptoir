//! A change of the unit an article is dosed in (CPT-6, decisions.md, "Changing the dose of an
//! article"): what follows it in its offers, in the lines of the recipes that hold it and in the
//! quantities per piece of its packaging. Pure: the article, its offers, its variants, its lines
//! and its packaging are given. What still converts stays as typed; what would stop converting is
//! rewritten in the new unit, from a value given or exactly through its mass, or stays as it is
//! when nothing converts it, the cost of what holds it then incomplete; a quantity per piece of a
//! packaging, a bare number in the unit of its article, is always rewritten.

use comptoir_kernel::{Conversion, Dimension, Quantity, Ratio, Refusal, Sign, Unit};

use super::article::{
    Article, ArticleChange, ArticleChangeOutcome, ArticleChanging, ArticleDefinitionOutcome,
    ArticleField, WeightField,
};
use super::channel::{NamedChannel, PackagingId, channels_in_the_order_of_their_names};
use super::offer::{Offer, OfferChange, OfferId};
use super::recipe::{ComponentId, RecipeId};
use super::variant::{Variant, VariantId};

/// A line of a recipe that holds the article, as a change of its dose reads it: the line, its
/// recipe by its identifier and its name, its quantity, the variant it asks for and the offer it is
/// pinned on, whose weights convert it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentToDose {
    pub id: ComponentId,
    pub recipe_id: RecipeId,
    pub recipe_name: String,
    pub quantity: Quantity,
    pub variant_id: Option<VariantId>,
    pub offer_id: Option<OfferId>,
}

/// A packaging of a product on a channel that the article is, as a change of its dose reads it:
/// the packaging, its channel, the name of the product it packs, and its quantity per piece, a
/// number in the unit the article is dosed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagingToDose {
    pub id: PackagingId,
    pub channel: NamedChannel,
    pub product: String,
    pub quantity_per_piece: Ratio,
}

/// A row of a change of dose that a value may be given to: an offer, a line of a recipe, a
/// packaging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoseRow {
    Offer(OfferId),
    Component(ComponentId),
    Packaging(PackagingId),
}

/// The values a person gives in the new unit to the rows that would stop converting: the pack size
/// of an offer, the quantity of a line, the quantity per piece of a packaging, each a number above
/// zero in the unit the article is dosed in once changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValuesGiven {
    pub values: Vec<(DoseRow, Ratio)>,
}

impl ValuesGiven {
    fn of(&self, row: DoseRow) -> Option<&Ratio> {
        self.values
            .iter()
            .rev()
            .find(|(given, _)| *given == row)
            .map(|(_, value)| value)
    }
}

/// The dose a person asks: the unit, the weight of a piece and of a litre to keep with it when
/// given (none keeps the article's), and the values given to the rows that would stop converting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoseAsked {
    pub unit: Unit,
    pub piece_weight: Option<Quantity>,
    pub litre_weight: Option<Quantity>,
    pub given: ValuesGiven,
}

/// What becomes of a row once the article is dosed in the new unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fate {
    /// It is in the new unit already: it stays as it is.
    InTheUnit,
    /// It stays as it was typed and converts to the new unit, `converted` once counted in it.
    Converts { converted: Quantity },
    /// It is rewritten in the new unit: the value given, or, `given` false, the value its mass
    /// gives, exact.
    Rewritten { value: Quantity, given: bool },
    /// Nothing converts it and no value is given: it stays as it is, and what holds it has an
    /// incomplete cost.
    LeftWithout,
}

impl Fate {
    /// Whether the row is written again.
    pub fn is_rewritten(&self) -> bool {
        matches!(self, Self::Rewritten { .. })
    }
}

/// An offer of the article once dosed again: as it was, as it is after, and what became of its
/// pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferDosed {
    pub before: Offer,
    pub after: Offer,
    pub fate: Fate,
}

/// A line of a recipe once the article is dosed again: the line as it was, its quantity after,
/// and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDosed {
    pub component: ComponentToDose,
    pub quantity: Quantity,
    pub fate: Fate,
}

/// A packaging once the article is dosed again: the packaging as it was, its quantity per piece
/// after, in the new unit, and what became of it; `LeftWithout` keeps it as it was, which a change
/// refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagingDosed {
    pub packaging: PackagingToDose,
    pub quantity_per_piece: Ratio,
    pub fate: Fate,
}

/// What a change of the dose of an article does: the article before and after, the fields of it
/// that differ, its offers, its lines and its packaging, each as it becomes, in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleDose {
    pub before: Article,
    pub after: Article,
    pub changed_fields: Vec<ArticleField>,
    pub offers: Vec<OfferDosed>,
    pub components: Vec<ComponentDosed>,
    pub packaging: Vec<PackagingDosed>,
}

impl ArticleDose {
    /// The packaging no conversion rewrites and no value is given to, which a change refuses: a
    /// quantity per piece is counted in the unit of its article.
    pub fn packaging_without_a_value(&self) -> Vec<PackagingId> {
        self.packaging
            .iter()
            .filter(|dosed| dosed.fate == Fate::LeftWithout)
            .map(|dosed| dosed.packaging.id)
            .collect()
    }

    /// The recipes each once, in the order of their lines, that hold the article.
    pub fn recipes(&self) -> Vec<(RecipeId, String)> {
        let mut recipes: Vec<(RecipeId, String)> = Vec::new();
        for dosed in &self.components {
            let component = &dosed.component;
            if !recipes.iter().any(|(id, _)| *id == component.recipe_id) {
                recipes.push((component.recipe_id, component.recipe_name.clone()));
            }
        }
        recipes
    }
}

/// Why a change of the dose of an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleDoseOutcome {
    /// `same_unit`: the article is dosed in that unit already.
    SameUnit,
    /// `invalid_weight`: the weight of a piece or of a litre is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `article_sold`: the article would leave pieces while it has a price on these channels,
    /// where only what counts in pieces is sold (Q-1102); each once, in the order of their names.
    ArticleSold { channels: Vec<NamedChannel> },
    /// `invalid_value`: the value given to the row is not above zero.
    InvalidValue { row: DoseRow },
    /// `value_not_asked`: a value is given to a row that is none of the article's, or that still
    /// converts, which stays as it was typed.
    ValueNotAsked { row: DoseRow },
}

fn refused(outcome: ArticleDoseOutcome, message: String) -> Refusal<ArticleDoseOutcome> {
    Refusal { outcome, message }
}

/// The plural of a unit, as a message says it.
fn units(unit: Unit) -> &'static str {
    match unit {
        Unit::Gram => "grams",
        Unit::Kilogram => "kilograms",
        Unit::Millilitre => "millilitres",
        Unit::Litre => "litres",
        Unit::Piece => "pieces",
    }
}

/// What the article holds once dosed again, its offers, its lines and its packaging, as the
/// change and its preview judge it.
#[derive(Debug, Clone, Copy)]
pub struct HeldByTheArticle<'a> {
    pub offers: &'a [Offer],
    pub variants: &'a [Variant],
    pub components: &'a [ComponentToDose],
    pub packaging: &'a [PackagingToDose],
    /// The channels the article has a price on.
    pub sold_on: &'a [NamedChannel],
}

/// The article dosed in the unit asked, with the weights given, and what follows it, or why it is
/// refused: the unit it has already, then a weight that is not a mass above zero, then an article
/// sold that would leave pieces, then a value given that is not above zero or not asked. Each
/// offer, line and packaging is judged with the weights it converts with once changed: an offer
/// of a variant, and a line that asks for a variant or is pinned on an offer of one, with the
/// variant's where it has them, any other line with those of the variant of the preferred offer.
pub fn dosed_again(
    article: &Article,
    held: HeldByTheArticle<'_>,
    asked: &DoseAsked,
) -> Result<ArticleDose, Refusal<ArticleDoseOutcome>> {
    let unit = asked.unit;
    if article.unit() == unit {
        return Err(refused(
            ArticleDoseOutcome::SameUnit,
            format!(
                "the article \"{}\" is dosed in {} already",
                article.name().value(),
                units(unit)
            ),
        ));
    }
    let change = ArticleChange {
        unit: Some(unit),
        piece_weight: asked.piece_weight.clone().map(Some),
        litre_weight: asked.litre_weight.clone().map(Some),
        ..ArticleChange::default()
    };
    let ArticleChanging {
        article: after,
        changed_fields,
    } = article
        .changed_in_its_definition(change)
        .map_err(|refusal| match refusal.outcome {
            ArticleChangeOutcome::Definition(ArticleDefinitionOutcome::InvalidWeight { field }) => {
                refused(ArticleDoseOutcome::InvalidWeight { field }, refusal.message)
            }
            // The name, the icon and the allergens are the article's: never refused.
            ArticleChangeOutcome::Definition(
                ArticleDefinitionOutcome::InvalidName | ArticleDefinitionOutcome::InvalidIcon,
            )
            | ArticleChangeOutcome::Allergens(_)
            | ArticleChangeOutcome::Values(_)
            | ArticleChangeOutcome::LabelName(_) => {
                unreachable!(
                    "a change of dose keeps the name, the icon, the allergens, the values and the name on the label of the article"
                )
            }
        })?;
    let leaves_pieces =
        article.unit().dimension() == Dimension::Piece && unit.dimension() != Dimension::Piece;
    if leaves_pieces && !held.sold_on.is_empty() {
        let channels = channels_in_the_order_of_their_names(held.sold_on.to_vec());
        let said: Vec<String> = channels
            .iter()
            .map(|channel| format!("\"{}\"", channel.name))
            .collect();
        return Err(refused(
            ArticleDoseOutcome::ArticleSold { channels },
            format!(
                "the article \"{}\" cannot be dosed in {}: it is sold on {}, where only what counts in pieces is sold",
                article.name().value(),
                units(unit),
                said.join(", ")
            ),
        ));
    }
    let as_of = |variant_id: Option<VariantId>| -> Vec<Conversion> {
        variant_id
            .and_then(|id| held.variants.iter().find(|variant| variant.id() == id))
            .map_or_else(
                || after.conversions(),
                |variant| after.as_its_variant(variant).conversions(),
            )
    };
    let mut asked_rows: Vec<DoseRow> = Vec::new();
    let mut offers = Vec::new();
    for offer in held.offers {
        let row = DoseRow::Offer(offer.id());
        let size = offer.pack().size();
        let fate = fate_of(size, unit, &as_of(offer.variant_id()), &asked.given, row)?;
        if !matches!(fate, Fate::InTheUnit | Fate::Converts { .. }) {
            asked_rows.push(row);
        }
        let after_offer = match &fate {
            Fate::Rewritten { value, .. } => {
                let change = OfferChange {
                    pack_size: Some(value.clone()),
                    ..OfferChange::default()
                };
                // A pack of a size above zero with the name it had is always a pack.
                offer
                    .changed_by(change)
                    .map(|changing| changing.offer)
                    .unwrap_or_else(|_| offer.clone())
            }
            _ => offer.clone(),
        };
        offers.push(OfferDosed {
            before: offer.clone(),
            after: after_offer,
            fate,
        });
    }
    let preferred_variant = held
        .offers
        .iter()
        .find(|offer| offer.is_preferred())
        .and_then(Offer::variant_id);
    let mut components = Vec::new();
    for component in held.components {
        let row = DoseRow::Component(component.id);
        let variant = component
            .variant_id
            .or_else(|| {
                component
                    .offer_id
                    .and_then(|id| held.offers.iter().find(|offer| offer.id() == id))
                    .and_then(Offer::variant_id)
            })
            .or(preferred_variant);
        let fate = fate_of(
            &component.quantity,
            unit,
            &as_of(variant),
            &asked.given,
            row,
        )?;
        if !matches!(fate, Fate::InTheUnit | Fate::Converts { .. }) {
            asked_rows.push(row);
        }
        let quantity = match &fate {
            Fate::Rewritten { value, .. } => value.clone(),
            _ => component.quantity.clone(),
        };
        components.push(ComponentDosed {
            component: component.clone(),
            quantity,
            fate,
        });
    }
    let mut packaging = Vec::new();
    for packed in held.packaging {
        let row = DoseRow::Packaging(packed.id);
        asked_rows.push(row);
        let fate = match asked.given.of(row) {
            Some(value) => Fate::Rewritten {
                value: Quantity::of(positive(value, row)?.clone(), unit),
                given: true,
            },
            None => Quantity::of(packed.quantity_per_piece.clone(), article.unit())
                .through_its_mass(unit, &after.conversions())
                .map_or(Fate::LeftWithout, |value| Fate::Rewritten {
                    value,
                    given: false,
                }),
        };
        let quantity_per_piece = match &fate {
            Fate::Rewritten { value, .. } => value.value().clone(),
            _ => packed.quantity_per_piece.clone(),
        };
        packaging.push(PackagingDosed {
            packaging: packed.clone(),
            quantity_per_piece,
            fate,
        });
    }
    if let Some((row, _)) = asked
        .given
        .values
        .iter()
        .find(|(row, _)| !asked_rows.contains(row))
    {
        return Err(refused(
            ArticleDoseOutcome::ValueNotAsked { row: *row },
            "a value is given to a row that is none of the article's, or that still converts to the new unit and stays as it was typed".to_string(),
        ));
    }
    Ok(ArticleDose {
        before: article.clone(),
        after,
        changed_fields,
        offers,
        components,
        packaging,
    })
}

/// The value given to a row, refused unless above zero.
fn positive(value: &Ratio, row: DoseRow) -> Result<&Ratio, Refusal<ArticleDoseOutcome>> {
    if value.sign() == Sign::Positive {
        return Ok(value);
    }
    Err(refused(
        ArticleDoseOutcome::InvalidValue { row },
        "a value given to a row is a number above zero, in the unit the article is dosed in"
            .to_string(),
    ))
}

/// What becomes of a quantity of an offer or a line once the article is dosed in the unit, with
/// the conversions it converts with: in the unit already, converting as typed, or rewritten from
/// the value given or through its mass, or left without when neither.
fn fate_of(
    quantity: &Quantity,
    unit: Unit,
    conversions: &[Conversion],
    given: &ValuesGiven,
    row: DoseRow,
) -> Result<Fate, Refusal<ArticleDoseOutcome>> {
    if quantity.unit() == unit {
        return Ok(Fate::InTheUnit);
    }
    if let Some(converted) = quantity.converted_with(unit, conversions) {
        return Ok(Fate::Converts { converted });
    }
    if let Some(value) = given.of(row) {
        return Ok(Fate::Rewritten {
            value: Quantity::of(positive(value, row)?.clone(), unit),
            given: true,
        });
    }
    Ok(quantity
        .through_its_mass(unit, conversions)
        .map_or(Fate::LeftWithout, |value| Fate::Rewritten {
            value,
            given: false,
        }))
}
