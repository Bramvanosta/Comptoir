use std::fmt;

use comptoir_kernel::{Conversion, Name, Quantity, Refusal, Unit, in_french_order};
use uuid::Uuid;

use super::article::{ArticleDefinitionOutcome, ArticleId, WeightField, refusal_of_weight};
use super::named;

/// The identifier of a variant of an article, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VariantId(Uuid);

impl From<Uuid> for VariantId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<VariantId> for Uuid {
    fn from(id: VariantId) -> Self {
        id.0
    }
}

impl fmt::Display for VariantId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The fields of a variant, those the change journal names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariantField {
    ArticleId,
    Name,
    PieceWeight,
    LitreWeight,
}

impl VariantField {
    /// Every field, in the order the change journal lists them.
    pub const ALL: [Self; 4] = [
        Self::ArticleId,
        Self::Name,
        Self::PieceWeight,
        Self::LitreWeight,
    ];

    /// The fields a person sets, in the order a change lists those that differ.
    const SET: [Self; 3] = [Self::Name, Self::PieceWeight, Self::LitreWeight];
}

impl From<WeightField> for VariantField {
    fn from(field: WeightField) -> Self {
        match field {
            WeightField::PieceWeight => Self::PieceWeight,
            WeightField::LitreWeight => Self::LitreWeight,
        }
    }
}

/// Why a variant is refused, with the field the refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariantDefinitionOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_weight`: the weight of a piece or of a litre is not a mass above zero.
    InvalidWeight { field: WeightField },
}

impl VariantDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> VariantField {
        match self {
            Self::InvalidName => VariantField::Name,
            Self::InvalidWeight { field } => field.into(),
        }
    }
}

/// What a variant is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantDescription {
    pub id: VariantId,
    /// The article the variant is one of: it never changes afterwards.
    pub article_id: ArticleId,
    pub name: String,
    /// What a piece of the variant weighs, when it weighs otherwise than its article.
    pub piece_weight: Option<Quantity>,
    /// What a litre of the variant weighs, when it weighs otherwise than its article.
    pub litre_weight: Option<Quantity>,
}

/// What a person changes of a variant: only the fields given change. A weight given as
/// `Some(None)` is removed, so that the article's counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VariantChange {
    pub name: Option<String>,
    pub piece_weight: Option<Option<Quantity>>,
    pub litre_weight: Option<Option<Quantity>>,
}

/// The variant once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantChanging {
    pub variant: Variant,
    pub changed_fields: Vec<VariantField>,
}

/// One kind of an article, such as "70 %" of a "Chocolat noir": a name that belongs to one
/// variant of its article whatever the case of its letters, and the weight of a piece and of a
/// litre when it weighs otherwise than its article. Its offers name it; which of them is its
/// preferred offer, and which variant is the variant for the article, is held by the offers of its
/// article (`ArticleOffers`). Never changed: a change gives another variant.
#[derive(Debug, Clone)]
pub struct Variant {
    id: VariantId,
    article_id: ArticleId,
    name: Name,
    piece_weight: Option<Quantity>,
    litre_weight: Option<Quantity>,
}

/// Two variants are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Variant {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.article_id == other.article_id
            && VariantField::SET.iter().all(|&f| self.has_same(f, other))
    }
}

impl Eq for Variant {}

fn refused_weight(refusal: Refusal<ArticleDefinitionOutcome>) -> Refusal<VariantDefinitionOutcome> {
    let outcome = match refusal.outcome {
        ArticleDefinitionOutcome::InvalidWeight { field } => {
            VariantDefinitionOutcome::InvalidWeight { field }
        }
        _ => unreachable!("only a weight is judged for a variant"),
    };
    Refusal {
        outcome,
        message: refusal.message,
    }
}

impl Variant {
    /// The variant a description defines, or the refusal of a name that is not one or of a
    /// weight that is not a mass above zero.
    pub fn define(
        description: VariantDescription,
    ) -> Result<Self, Refusal<VariantDefinitionOutcome>> {
        let name =
            Name::parse(&description.name, named::OF_A_VARIANT).map_err(|refusal| Refusal {
                outcome: VariantDefinitionOutcome::InvalidName,
                message: refusal.message,
            })?;
        let refusal =
            refusal_of_weight(description.piece_weight.as_ref(), WeightField::PieceWeight).or_else(
                || refusal_of_weight(description.litre_weight.as_ref(), WeightField::LitreWeight),
            );
        if let Some(refusal) = refusal {
            return Err(refused_weight(refusal));
        }
        Ok(Self {
            id: description.id,
            article_id: description.article_id,
            name,
            piece_weight: description.piece_weight,
            litre_weight: description.litre_weight,
        })
    }

    pub fn id(&self) -> VariantId {
        self.id
    }

    pub fn article_id(&self) -> ArticleId {
        self.article_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    /// What a piece of the variant weighs, when it weighs otherwise than its article.
    pub fn piece_weight(&self) -> Option<&Quantity> {
        self.piece_weight.as_ref()
    }

    /// What a litre of the variant weighs, when it weighs otherwise than its article.
    pub fn litre_weight(&self) -> Option<&Quantity> {
        self.litre_weight.as_ref()
    }

    /// This variant with the fields a change gives, and which of them differ: none when every
    /// field given has the value it had, and the variant is then this one. Refused as a
    /// definition is.
    pub fn changed_by(
        &self,
        change: VariantChange,
    ) -> Result<VariantChanging, Refusal<VariantDefinitionOutcome>> {
        let variant = Self::define(VariantDescription {
            id: self.id,
            article_id: self.article_id,
            name: change.name.unwrap_or_else(|| self.name.value().to_string()),
            piece_weight: change
                .piece_weight
                .unwrap_or_else(|| self.piece_weight.clone()),
            litre_weight: change
                .litre_weight
                .unwrap_or_else(|| self.litre_weight.clone()),
        })?;
        let changed_fields: Vec<VariantField> = VariantField::SET
            .into_iter()
            .filter(|&field| !self.has_same(field, &variant))
            .collect();
        Ok(VariantChanging {
            variant: if changed_fields.is_empty() {
                self.clone()
            } else {
                variant
            },
            changed_fields,
        })
    }

    /// The conversions the variant holds of its own, none where its article's count.
    pub fn conversions(&self) -> Vec<Conversion> {
        let of = |weight: Option<&Quantity>, weighed| {
            Conversion::between(weight?.clone(), Quantity::of(1, weighed)).ok()
        };
        of(self.piece_weight.as_ref(), Unit::Piece)
            .into_iter()
            .chain(of(self.litre_weight.as_ref(), Unit::Litre))
            .collect()
    }

    /// Whether a field has the same value in the other variant: a name as it is written, a
    /// weight of the same value in the same unit.
    fn has_same(&self, field: VariantField, other: &Self) -> bool {
        match field {
            VariantField::ArticleId => self.article_id == other.article_id,
            VariantField::Name => self.name.value() == other.name.value(),
            VariantField::PieceWeight => self.piece_weight == other.piece_weight,
            VariantField::LitreWeight => self.litre_weight == other.litre_weight,
        }
    }
}

/// The variants of one article in the order they are shown: the variant given first, the variant
/// for the article, then by name in the order of French, two names French orders alike by their
/// identifier as it is written, so that they never swap.
pub fn in_the_order_shown(mut variants: Vec<Variant>, first: Option<VariantId>) -> Vec<Variant> {
    variants.sort_by(|one, other| {
        let by_first = (Some(other.id) == first).cmp(&(Some(one.id) == first));
        by_first
            .then_with(|| in_french_order(one.name.value(), other.name.value()).into())
            .then_with(|| one.id.to_string().cmp(&other.id.to_string()))
    });
    variants
}
