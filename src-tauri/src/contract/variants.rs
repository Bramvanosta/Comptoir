//! The wire types of the variants of an article (docs/decisions.md, "variants of an article (J)").

use serde::{Deserialize, Serialize};
use specta::Type;

use super::articles::{ArticleUnitPrice, ShownWeight};
use super::quantity::{Quantity, TypedQuantity};
use super::reading::{given, present};

/// A variant of an article as the page of its article shows it, every value written: its name,
/// how many offers it has (`2 offres`, `1 offre`, `aucune offre`), whether it is the variant for the
/// article, the one whose preferred offer is the article's, each weight it holds of its own, its
/// value as a field holds it, and the unit price of the article at its preferred offer
/// (`13,95 € / kg`), `null` without offer or without a unit price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownVariant {
    pub id: String,
    pub name: String,
    pub offer_count: u32,
    pub offers_shown: String,
    pub is_for_the_article: bool,
    pub piece_weight: Option<ShownWeight>,
    pub litre_weight: Option<ShownWeight>,
    pub unit_price: Option<String>,
}

/// A variant of an article as the assistant reads it: its name, how many offers it has, whether it
/// is the variant for the article, the one whose preferred offer is the article's, each weight it
/// holds of its own, `null` for one its article's counts for, and the unit price of the article at
/// its preferred offer, `null` without offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub id: String,
    pub name: String,
    pub offer_count: u32,
    pub is_for_the_article: bool,
    pub piece_weight: Option<Quantity>,
    pub litre_weight: Option<Quantity>,
    pub unit_price: Option<ArticleUnitPrice>,
}

/// What creates the first variants of an article that has none: the name of the variant every
/// current offer of the article goes into, and the name of a new variant, without offer yet, with
/// each weight as typed when it weighs otherwise than its article, left out for none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VariantsCreation {
    pub first_name: String,
    pub name: String,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub piece_weight: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub litre_weight: Option<TypedQuantity>,
}

/// What adds a variant to an article that has variants: its name as typed, and each weight as
/// typed when it weighs otherwise than its article, left out for none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VariantAddition {
    pub name: String,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub piece_weight: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub litre_weight: Option<TypedQuantity>,
}

/// What changes a variant: only the fields given change, the name and the weights as typed, a
/// weight given as `null` or blank is removed, so that the article's counts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VariantChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<TypedQuantity>, optional)]
    pub piece_weight: Option<Option<TypedQuantity>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<TypedQuantity>, optional)]
    pub litre_weight: Option<Option<TypedQuantity>>,
}
