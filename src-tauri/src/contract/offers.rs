//! The wire types of the offers, in the shape of the JSON of the routes of the TypeScript server
//! they replaced (removed in CPT-06.20).

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::articles::{ArticleUnitPrice, Named, ShownUnitPrice, ShownWeight};
use super::purchase_prices::PurchasePriceAddition;
use super::quantity::{Quantity, Ratio, TypedQuantity};
use super::reading::{given, present};
use super::variants::{ShownVariant, Variant};

/// The current price of an offer: the one of its purchase prices with the latest date up to today
/// at the venue, the day it applies from and the amount of the pack in euros, excluding tax.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CurrentPrice {
    pub date: String,
    pub amount: Ratio,
}

/// What tells an offer from another beside its pack, each `null` when the offer has none: the
/// brand of the product, its range, its label as a free text, the link to its page at the
/// supplier, and a note.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
pub struct OfferDetails {
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    pub link: Option<String>,
    pub note: Option<String>,
}

/// An offer: a supplier and a pack for one article. `packName` is `null` when the pack has no
/// name, and `currentPrice` when the offer has no purchase price dated today or before. The
/// variant of its article it belongs to, `null` for an article without variants, and whether it is
/// the preferred offer of that variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub id: String,
    pub supplier: Named,
    pub pack_size: Quantity,
    pub pack_name: Option<String>,
    pub is_preferred: bool,
    pub current_price: Option<CurrentPrice>,
    pub details: OfferDetails,
    pub variant_id: Option<String>,
    pub is_preferred_in_variant: bool,
}

/// An offer as the list of the offers of its article answers it: the offer, and the unit price
/// the article has from it today at the venue, an offer of a variant converting with the weights
/// of its variant. Its variant as `Offer` gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferWithItsUnitPrice {
    pub id: String,
    pub supplier: Named,
    pub pack_size: Quantity,
    pub pack_name: Option<String>,
    pub is_preferred: bool,
    pub current_price: Option<CurrentPrice>,
    pub unit_price: ArticleUnitPrice,
    pub details: OfferDetails,
    pub variant_id: Option<String>,
    pub is_preferred_in_variant: bool,
}

/// The offers of one article, each with its unit price: the preferred one first, then by the name
/// of the supplier whatever the case of its letters, then by the pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OffersWithTheirUnitPrices {
    pub offers: Vec<OfferWithItsUnitPrice>,
}

/// How the unit price of an offer compares with the one of the preferred offer: less, more, or the
/// same once its difference is written to one decimal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum DifferenceWay {
    Less,
    More,
    Same,
}

/// The difference of the unit price of an offer to the one of the preferred offer: its way, its
/// size in percent of the latter, written to one decimal without a sign (`5,3`), and in euros for
/// the reference quantity of the article, without a sign (`0,19 €`), with that quantity as a
/// sentence ends with it (`par kg`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OfferDifference {
    pub way: DifferenceWay,
    pub percent: String,
    pub amount: String,
    pub per: String,
}

/// An offer as the page of its article shows it, every value written: its pack as a person names
/// it (`plaque de 1 kg`, or its size alone, `500 g`) and the same at the start of a sentence
/// (`Plaque de 1 kg`), the amount of its current price (`9,40 €`), `null` without one, the unit
/// price the article has from it, and its difference to the preferred offer, `null` for the
/// preferred offer itself, for an offer or a preferred offer without a unit price, and when the
/// preferred offer costs nothing, which no percentage compares with. The size of its pack and its
/// name as the fields of its change hold them (`2,5` and `kilogram`, `seau`), its details, and its
/// variant as `Offer` gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownOffer {
    pub id: String,
    pub supplier: Named,
    pub is_preferred: bool,
    pub pack: String,
    pub pack_size_held: ShownWeight,
    pub pack_name: Option<String>,
    pub pack_starting_a_sentence: String,
    pub current_price: Option<String>,
    pub unit_price: ShownUnitPrice,
    pub difference: Option<OfferDifference>,
    pub details: OfferDetails,
    pub variant_id: Option<String>,
    pub is_preferred_in_variant: bool,
}

/// The offers of one article, each with its unit price, in the order of their list, and its
/// variants, the variant for the article first, then by name in the order of French; no variant for
/// an article without variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OffersAndVariantsOfArticle {
    pub offers: Vec<OfferWithItsUnitPrice>,
    pub variants: Vec<Variant>,
}

/// The offers of one article as its page shows them, in the order of their list: the preferred one
/// first, then by the name of the supplier whatever the case of its letters, then by the pack. And
/// the variants of the article, as the page of the article shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownOffers {
    pub offers: Vec<ShownOffer>,
    pub variants: Vec<ShownVariant>,
    /// Whether the offers can be compared, as the comparison of the offers rules it: it opens on
    /// two offers or more, of one variant or of an article without variants (CPT-15.1).
    pub can_be_compared: bool,
    /// Today at the venue as the field of the day of a price holds it (`30 nov. 2026`), the day
    /// the price of a new offer applies from unless the person types another.
    pub today_shown: String,
}

/// What adds an offer to an article: its supplier, which does not change afterwards, the quantity
/// it is sold in as typed, above zero, in any unit, and what the pack is called as typed, if
/// anything, empty for nothing, and its details as typed, each left out or empty for none, the variant of the article it
/// belongs to, and its first price.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OfferAddition {
    pub supplier_id: Uuid,
    pub pack_size: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub pack_name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub brand: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub range: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub link: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub note: Option<String>,
    /// The variant of the article the offer belongs to: required when the article has variants,
    /// refused when it has none.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub variant_id: Option<Uuid>,
    /// Its first price, its day and its amount as typed, added with the offer in one write: the
    /// offer is not added when the price is refused. Left out for an offer without a price yet.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = PurchasePriceAddition, optional)]
    pub price: Option<PurchasePriceAddition>,
}

/// What changes the pack and the details of an offer: only the fields given change, as typed, and
/// a name of the pack or a detail given as `null`, or empty, is removed. Which offer is the preferred one is not changed
/// here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OfferChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub pack_size: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub pack_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub brand: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub range: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub label: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub link: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
}

/// What chooses the preferred offer of an article: one of its offers, which becomes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreferredOfferChoice {
    pub offer_id: Uuid,
}
