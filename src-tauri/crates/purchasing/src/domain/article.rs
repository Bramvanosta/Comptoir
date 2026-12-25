use std::fmt;

use comptoir_icons::{IconKey, suggested_for};
use comptoir_kernel::{Conversion, Dimension, Name, Quantity, Refusal, Sign, Unit};
use uuid::Uuid;

use super::allergen::{Allergens, AllergensChange, AllergensOutcome};
use super::label_name::{LabelName, LabelNameOutcome};
use super::named;
use super::nutrition::{NutritionChange, SourcedValues, ValuesOutcome, ValuesStamp};
use super::variant::Variant;

/// The identifier of an article, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ArticleId(Uuid);

impl From<Uuid> for ArticleId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ArticleId> for Uuid {
    fn from(id: ArticleId) -> Self {
        id.0
    }
}

impl fmt::Display for ArticleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// What an article is bought for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleType {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

impl ArticleType {
    /// Every type, in the order a message lists them.
    pub const ALL: [Self; 3] = [Self::Ingredient, Self::Packaging, Self::ResoldAsItIs];

    /// The word of the type, as the change journal and the interface write it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Ingredient => "ingredient",
            Self::Packaging => "packaging",
            Self::ResoldAsItIs => "resold_as_it_is",
        }
    }

    /// The icon of an article of the type whose name suggests none: the wheat of an ingredient,
    /// the parcel of packaging, the tea of a product resold as it is.
    pub fn icon(self) -> IconKey {
        let key = match self {
            Self::Ingredient => "wheat",
            Self::Packaging => "package",
            Self::ResoldAsItIs => "the",
        };
        IconKey::of(key).expect("the icon of a type is in the catalogue")
    }
}

/// The fields of an article a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleField {
    Name,
    Type,
    Unit,
    PieceWeight,
    LitreWeight,
    Icon,
    /// The allergens it contains, with the cereals of its gluten and the nuts of its fruits à
    /// coque.
    Allergens,
    /// Its traces.
    Traces,
    /// Its seven values per 100 g.
    Nutrition,
    /// Where its values come from, with the day of their last change and the offer of that day.
    ValuesSource,
    /// Its name on the label.
    LabelName,
}

impl ArticleField {
    /// Every field, in the order a change lists those that differ.
    pub const ALL: [Self; 11] = [
        Self::Name,
        Self::Type,
        Self::Unit,
        Self::PieceWeight,
        Self::LitreWeight,
        Self::Icon,
        Self::Allergens,
        Self::Traces,
        Self::Nutrition,
        Self::ValuesSource,
        Self::LabelName,
    ];

    /// The fields an article is defined with, which its creation journals: an article is created
    /// with its allergens not typed.
    pub const OF_A_DEFINITION: [Self; 6] = [
        Self::Name,
        Self::Type,
        Self::Unit,
        Self::PieceWeight,
        Self::LitreWeight,
        Self::Icon,
    ];
}

/// The weights of an article, the fields a refusal of a weight is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeightField {
    PieceWeight,
    LitreWeight,
}

impl WeightField {
    fn said(self) -> &'static str {
        match self {
            Self::PieceWeight => "the weight of a piece",
            Self::LitreWeight => "the weight of a litre",
        }
    }
}

impl From<WeightField> for ArticleField {
    fn from(field: WeightField) -> Self {
        match field {
            WeightField::PieceWeight => Self::PieceWeight,
            WeightField::LitreWeight => Self::LitreWeight,
        }
    }
}

/// Why an article is refused, with the field the refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleDefinitionOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: the weight of a piece or of a litre is not a mass above zero.
    InvalidWeight { field: WeightField },
    /// `invalid_icon`: the key is none of the catalogue of the icons.
    InvalidIcon,
}

impl ArticleDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> ArticleField {
        match self {
            Self::InvalidName => ArticleField::Name,
            Self::InvalidWeight { field } => field.into(),
            Self::InvalidIcon => ArticleField::Icon,
        }
    }
}

/// What an article is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleDescription {
    pub id: ArticleId,
    pub name: String,
    pub article_type: ArticleType,
    /// The unit the article is dosed in.
    pub unit: Unit,
    /// What a piece of the article weighs, when it is known.
    pub piece_weight: Option<Quantity>,
    /// What a litre of the article weighs, when it is known.
    pub litre_weight: Option<Quantity>,
    /// The key of its icon in the catalogue; none for the icon its name suggests, or its type's
    /// when its name suggests none.
    pub icon: Option<String>,
}

/// What a person changes of an article: only the fields given change. A weight given as
/// `Some(None)` is removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArticleChange {
    pub name: Option<String>,
    pub article_type: Option<ArticleType>,
    pub unit: Option<Unit>,
    pub piece_weight: Option<Option<Quantity>>,
    pub litre_weight: Option<Option<Quantity>>,
    /// The key of its icon in the catalogue.
    pub icon: Option<String>,
    /// The keys of the allergens it contains, `gluten` or `milk`: given, it is typed from then on,
    /// none meaning it contains none. Only an ingredient or a product resold holds them.
    pub allergens: Option<Vec<String>>,
    /// The keys of the cereals of its gluten, `wheat` or `spelt`.
    pub cereals: Option<Vec<String>>,
    /// The keys of the nuts of its fruits à coque, `hazelnuts`: named apart from the allergen
    /// `nuts`.
    pub nut_kinds: Option<Vec<String>>,
    /// The keys of its traces, the "peut contenir" its supplier prints.
    pub traces: Option<Vec<String>>,
    /// Its seven values per 100 g, typed together, or none of them to take them away (AL,
    /// choice 2). Only an ingredient or a product resold holds them.
    pub nutrition: Option<NutritionChange>,
    /// The key of where its values come from, `supplier_label`, `supplier_sheet`,
    /// `reference_table` or `estimated` (AL, choice 6).
    pub values_source: Option<String>,
    /// Its name on the label, the words to emphasise between single asterisks; an empty text
    /// gives it its name (AL, choice 5).
    pub label_name: Option<String>,
}

impl ArticleChange {
    fn allergens_change(&self) -> AllergensChange {
        AllergensChange {
            allergens: self.allergens.clone(),
            cereals: self.cereals.clone(),
            nut_kinds: self.nut_kinds.clone(),
            traces: self.traces.clone(),
        }
    }
}

/// Why a change of an article is refused: as a definition is, for its allergens, for its values or
/// for its name on the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleChangeOutcome {
    Definition(ArticleDefinitionOutcome),
    Allergens(AllergensOutcome),
    Values(ValuesOutcome),
    LabelName(LabelNameOutcome),
}

impl ArticleChangeOutcome {
    /// The field the refusal is about.
    pub fn field(&self) -> ArticleField {
        match self {
            Self::Definition(outcome) => outcome.field(),
            Self::Allergens(AllergensOutcome::InvalidTraces { .. }) => ArticleField::Traces,
            Self::Allergens(_) => ArticleField::Allergens,
            Self::Values(ValuesOutcome::InvalidValues {
                field: super::nutrition::ValuesField::Source,
            }) => ArticleField::ValuesSource,
            Self::Values(_) => ArticleField::Nutrition,
            Self::LabelName(_) => ArticleField::LabelName,
        }
    }
}

impl ArticleChange {
    /// Whether it gives the values or their source, which are then stamped with the day and the
    /// preferred offer of the article.
    pub fn gives_values(&self) -> bool {
        self.nutrition.is_some() || self.values_source.is_some()
    }
}

/// The article once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleChanging {
    pub article: Article,
    pub changed_fields: Vec<ArticleField>,
}

pub(super) fn refusal_of_weight(
    weight: Option<&Quantity>,
    field: WeightField,
) -> Option<Refusal<ArticleDefinitionOutcome>> {
    let weight = weight?;
    let said = field.said();
    let refused = |message: String| Refusal {
        outcome: ArticleDefinitionOutcome::InvalidWeight { field },
        message,
    };
    if weight.dimension() != Dimension::Mass {
        return Some(refused(format!(
            "{said} is a mass, in grams or kilograms, such as 60 g: it was given in {}",
            weight.unit()
        )));
    }
    (weight.value().sign() != Sign::Positive)
        .then(|| refused(format!("{said} is a mass above zero, such as 60 g")))
}

fn conversion_of(weight: Option<&Quantity>, weighed: Unit) -> Option<Conversion> {
    // Always defined: a weight of an article is a mass above zero, and what it weighs is not a
    // mass.
    Conversion::between(weight?.clone(), Quantity::of(1, weighed)).ok()
}

/// Anything bought: an ingredient, a packaging or a product resold as it is, dosed in a unit, with
/// what a piece and what a litre of it weigh when they are known. Both weights mean something
/// whatever the unit: a fruit dosed in grams has a weight per piece. It has an icon of the
/// catalogue, which its name suggests when it is defined without one. An ingredient or a product
/// resold has its allergens and its traces, not typed until they are; a packaging never has them
/// (AL, choice 1). Never changed: a change gives another article.
#[derive(Debug, Clone)]
pub struct Article {
    id: ArticleId,
    name: Name,
    article_type: ArticleType,
    unit: Unit,
    piece_weight: Option<Quantity>,
    litre_weight: Option<Quantity>,
    icon: IconKey,
    /// Boxed together: seven exact values and a name on the label are far larger than the other
    /// fields, which an article is moved with.
    facts: Box<FoodFacts>,
}

/// What an ingredient or a product resold holds for its label: its allergens and its traces, its
/// values with their source, and its name on the label.
#[derive(Debug, Clone, Default)]
struct FoodFacts {
    allergens: Allergens,
    values: Option<SourcedValues>,
    label_name: Option<LabelName>,
}

/// Two articles are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Article {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && ArticleField::ALL.iter().all(|&f| self.has_same(f, other))
    }
}

impl Eq for Article {}

impl Article {
    /// The article a description defines, or the refusal of a name that is not one, of a weight
    /// that is not a mass above zero, or of a key that is none of the catalogue of the icons.
    pub fn define(
        description: ArticleDescription,
    ) -> Result<Self, Refusal<ArticleDefinitionOutcome>> {
        let name =
            Name::parse(&description.name, named::OF_AN_ARTICLE).map_err(|refusal| Refusal {
                outcome: ArticleDefinitionOutcome::InvalidName,
                message: refusal.message,
            })?;
        let refusal =
            refusal_of_weight(description.piece_weight.as_ref(), WeightField::PieceWeight).or_else(
                || refusal_of_weight(description.litre_weight.as_ref(), WeightField::LitreWeight),
            );
        if let Some(refusal) = refusal {
            return Err(refusal);
        }
        let icon = match description.icon {
            Some(key) => IconKey::of(&key).ok_or_else(|| Refusal {
                outcome: ArticleDefinitionOutcome::InvalidIcon,
                message: format!("the icon \"{key}\" is none of the catalogue"),
            })?,
            None => suggested_for(name.value()).unwrap_or(description.article_type.icon()),
        };
        Ok(Self {
            id: description.id,
            name,
            article_type: description.article_type,
            unit: description.unit,
            piece_weight: description.piece_weight,
            litre_weight: description.litre_weight,
            icon,
            facts: Box::default(),
        })
    }

    /// This article with these allergens, refused `not_a_food` for a packaging that would be given
    /// them typed.
    pub fn with_allergens(self, allergens: Allergens) -> Result<Self, Refusal<AllergensOutcome>> {
        if allergens.is_typed() && self.article_type == ArticleType::Packaging {
            return Err(not_a_food(
                &self.name,
                "allergens",
                AllergensOutcome::NotAFood,
            ));
        }
        let facts = Box::new(FoodFacts {
            allergens,
            ..*self.facts
        });
        Ok(Self { facts, ..self })
    }

    /// This article with these values, refused `not_a_food` for a packaging that would be given
    /// some.
    pub fn with_values(
        self,
        values: Option<SourcedValues>,
    ) -> Result<Self, Refusal<ValuesOutcome>> {
        if values.is_some() && self.article_type == ArticleType::Packaging {
            return Err(not_a_food(
                &self.name,
                "nutrition values",
                ValuesOutcome::NotAFood,
            ));
        }
        let facts = Box::new(FoodFacts {
            values,
            ..*self.facts
        });
        Ok(Self { facts, ..self })
    }

    /// This article with this name on the label, refused `not_a_food` for a packaging that would
    /// be given one.
    pub fn with_label_name(
        self,
        label_name: Option<LabelName>,
    ) -> Result<Self, Refusal<LabelNameOutcome>> {
        if label_name.is_some() && self.article_type == ArticleType::Packaging {
            return Err(not_a_food(
                &self.name,
                "name on a label",
                LabelNameOutcome::NotAFood,
            ));
        }
        let facts = Box::new(FoodFacts {
            label_name,
            ..*self.facts
        });
        Ok(Self { facts, ..self })
    }

    pub fn id(&self) -> ArticleId {
        self.id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn article_type(&self) -> ArticleType {
        self.article_type
    }

    /// The unit the article is dosed in.
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// What a piece of the article weighs, when it is known.
    pub fn piece_weight(&self) -> Option<&Quantity> {
        self.piece_weight.as_ref()
    }

    /// What a litre of the article weighs, when it is known.
    pub fn litre_weight(&self) -> Option<&Quantity> {
        self.litre_weight.as_ref()
    }

    /// The icon of the article, a key of the catalogue.
    pub fn icon(&self) -> IconKey {
        self.icon
    }

    /// Its allergens and its traces, not typed while they are not, always for a packaging.
    pub fn allergens(&self) -> &Allergens {
        &self.facts.allergens
    }

    /// Its values per 100 g with their source, their day and their offer; none while they are not
    /// typed, always for a packaging.
    pub fn values(&self) -> Option<&SourcedValues> {
        self.facts.values.as_ref()
    }

    /// Its name on the label as typed; none when its name stands for it.
    pub fn label_name(&self) -> Option<&LabelName> {
        self.facts.label_name.as_ref()
    }

    /// Whether it is to complete: an ingredient or a product resold whose allergens or values are
    /// not typed (AL, choice 8); a packaging never is (choice 1).
    pub fn is_to_complete(&self) -> bool {
        self.article_type != ArticleType::Packaging
            && (!self.allergens().is_typed() || self.values().is_none())
    }

    /// The name its label writes: its name on the label, or its name with nothing marked.
    pub fn name_on_the_label(&self) -> LabelName {
        self.label_name()
            .cloned()
            .unwrap_or_else(|| LabelName::of_the_name(&self.name))
    }

    /// The fields its creation or its deletion journals: those of its definition, its allergens
    /// and its traces once typed, its values and their source once typed, and its name on the
    /// label once typed.
    pub fn journaled_fields(&self) -> Vec<ArticleField> {
        ArticleField::ALL
            .into_iter()
            .filter(|&field| match field {
                ArticleField::Allergens | ArticleField::Traces => self.allergens().is_typed(),
                ArticleField::Nutrition | ArticleField::ValuesSource => self.values().is_some(),
                ArticleField::LabelName => self.label_name().is_some(),
                _ => true,
            })
            .collect()
    }

    /// This article with the fields a change gives, and which of them differ: none when every
    /// field given has the value it had, and the article is then this one. A new name keeps the
    /// icon. Refused as a definition is, then as its allergens are (`Allergens::changed_by`), its
    /// values (`SourcedValues::changed_by`, stamped with the day and the offer given) and its name
    /// on the label (`LabelName::parse`), and `not_a_food` when any of them is given to a
    /// packaging. An article that becomes packaging gives up its allergens, its values and its
    /// name on the label.
    pub fn changed_by(
        &self,
        change: ArticleChange,
        stamp: &ValuesStamp,
    ) -> Result<ArticleChanging, Refusal<ArticleChangeOutcome>> {
        self.changed_on(change, Some(stamp))
    }

    /// This article with the fields of its definition a change gives, as `changed_by` changes
    /// them: for a change of its dose, which gives neither values nor their source.
    pub(crate) fn changed_in_its_definition(
        &self,
        change: ArticleChange,
    ) -> Result<ArticleChanging, Refusal<ArticleChangeOutcome>> {
        debug_assert!(!change.gives_values(), "a change of dose gives no values");
        self.changed_on(change, None)
    }

    fn changed_on(
        &self,
        change: ArticleChange,
        stamp: Option<&ValuesStamp>,
    ) -> Result<ArticleChanging, Refusal<ArticleChangeOutcome>> {
        let allergens_change = change.allergens_change();
        let gives_values = change.gives_values();
        let (nutrition, values_source, label_name) = (
            change.nutrition.clone(),
            change.values_source.clone(),
            change.label_name.clone(),
        );
        let article = Self::define(ArticleDescription {
            id: self.id,
            name: change.name.unwrap_or_else(|| self.name.value().to_string()),
            article_type: change.article_type.unwrap_or(self.article_type),
            unit: change.unit.unwrap_or(self.unit),
            piece_weight: change
                .piece_weight
                .unwrap_or_else(|| self.piece_weight.clone()),
            litre_weight: change
                .litre_weight
                .unwrap_or_else(|| self.litre_weight.clone()),
            icon: Some(
                change
                    .icon
                    .unwrap_or_else(|| self.icon.as_str().to_string()),
            ),
        })
        .map_err(|refusal| Refusal {
            outcome: ArticleChangeOutcome::Definition(refusal.outcome),
            message: refusal.message,
        })?;
        let refused_allergens = |refusal: Refusal<AllergensOutcome>| Refusal {
            outcome: ArticleChangeOutcome::Allergens(refusal.outcome),
            message: refusal.message,
        };
        if article.article_type == ArticleType::Packaging {
            let name = &article.name;
            if Allergens::changed_by_any(&allergens_change) {
                let refusal = not_a_food(name, "allergens", AllergensOutcome::NotAFood);
                return Err(refused_allergens(refusal));
            }
            if gives_values {
                let refusal = not_a_food(name, "nutrition values", ValuesOutcome::NotAFood);
                return Err(Refusal {
                    outcome: ArticleChangeOutcome::Values(refusal.outcome),
                    message: refusal.message,
                });
            }
            if label_name.is_some() {
                let refusal = not_a_food(name, "name on a label", LabelNameOutcome::NotAFood);
                return Err(Refusal {
                    outcome: ArticleChangeOutcome::LabelName(refusal.outcome),
                    message: refusal.message,
                });
            }
            return Ok(self.changed_to(article));
        }
        let allergens = self
            .allergens()
            .changed_by(&allergens_change)
            .map_err(refused_allergens)?;
        let values = match stamp {
            Some(stamp) => SourcedValues::changed_by(
                self.values(),
                nutrition.as_ref(),
                values_source.as_deref(),
                stamp,
            ),
            // A change without a stamp gives no values: they stay as they are.
            None => Ok(self.values().cloned()),
        }
        .map_err(|refusal| Refusal {
            outcome: ArticleChangeOutcome::Values(refusal.outcome),
            message: refusal.message,
        })?;
        let label_name = match label_name {
            Some(text) => LabelName::parse(&text).map_err(|refusal| Refusal {
                outcome: ArticleChangeOutcome::LabelName(refusal.outcome),
                message: refusal.message,
            })?,
            None => self.label_name().cloned(),
        };
        let article = Self {
            facts: Box::new(FoodFacts {
                allergens,
                values,
                label_name,
            }),
            ..article
        };
        Ok(self.changed_to(article))
    }

    /// This article as another, with the fields whose value differs: none when every field has
    /// the value it had, and the article is then this one.
    pub fn changed_to(&self, article: Self) -> ArticleChanging {
        let changed_fields: Vec<ArticleField> = ArticleField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, &article))
            .collect();
        ArticleChanging {
            article: if changed_fields.is_empty() {
                self.clone()
            } else {
                article
            },
            changed_fields,
        }
    }

    /// The conversions the article holds, for what is computed from it: a piece to its mass, a
    /// volume to its mass.
    pub fn conversions(&self) -> Vec<Conversion> {
        conversion_of(self.piece_weight.as_ref(), Unit::Piece)
            .into_iter()
            .chain(conversion_of(self.litre_weight.as_ref(), Unit::Litre))
            .collect()
    }

    /// The article as an offer of one of its variants converts: the weight of a piece and of a
    /// litre of the variant where it has them, the article's where it has none. Its name, its type
    /// and its unit stay the article's.
    pub fn as_its_variant(&self, variant: &Variant) -> Self {
        Self {
            piece_weight: variant
                .piece_weight()
                .cloned()
                .or_else(|| self.piece_weight.clone()),
            litre_weight: variant
                .litre_weight()
                .cloned()
                .or_else(|| self.litre_weight.clone()),
            ..self.clone()
        }
    }

    /// Whether a field has the same value in the other article: a name as it is written, a weight
    /// of the same value in the same unit.
    fn has_same(&self, field: ArticleField, other: &Self) -> bool {
        match field {
            ArticleField::Name => self.name.value() == other.name.value(),
            ArticleField::Type => self.article_type == other.article_type,
            ArticleField::Unit => self.unit == other.unit,
            ArticleField::PieceWeight => self.piece_weight == other.piece_weight,
            ArticleField::LitreWeight => self.litre_weight == other.litre_weight,
            ArticleField::Icon => self.icon == other.icon,
            ArticleField::Allergens => {
                match (self.allergens().as_typed(), other.allergens().as_typed()) {
                    (None, None) => true,
                    (Some(mine), Some(theirs)) => {
                        mine.contained() == theirs.contained()
                            && mine.cereals() == theirs.cereals()
                            && mine.nuts() == theirs.nuts()
                    }
                    _ => false,
                }
            }
            ArticleField::Traces => {
                let traces = |allergens: &Allergens| allergens.as_typed().map(|t| t.traces());
                traces(self.allergens()) == traces(other.allergens())
            }
            ArticleField::Nutrition => {
                self.values().map(SourcedValues::values)
                    == other.values().map(SourcedValues::values)
            }
            ArticleField::ValuesSource => match (self.values(), other.values()) {
                (None, None) => true,
                (Some(mine), Some(theirs)) => mine.has_same_source(theirs),
                _ => false,
            },
            ArticleField::LabelName => {
                self.label_name().map(LabelName::typed) == other.label_name().map(LabelName::typed)
            }
        }
    }
}

fn not_a_food<O>(name: &Name, what: &str, outcome: O) -> Refusal<O> {
    Refusal {
        outcome,
        message: format!(
            "the article \"{}\" is packaging, which holds no {what}",
            name.value()
        ),
    }
}
