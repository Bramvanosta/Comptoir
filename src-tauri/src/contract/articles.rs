//! The wire types of the articles, in the shape of the JSON of the routes of the TypeScript server
//! they replaced (removed in CPT-06.20).

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::article_facts::{ArticleFacts, ShownAllergens, TypedValues};
use super::quantity::{Dimension, Quantity, Ratio, TypedQuantity, Unit};
use super::reading::{given, present};
use super::variants::ShownVariant;

/// What an article is bought for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ArticleType {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

/// An article. `pieceWeight` is what a piece of it weighs and `litreWeight` what a litre of it
/// weighs, `null` when it is not known; `icon` the key of its icon in the catalogue of
/// `packages/icons`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub unit: Unit,
    pub piece_weight: Option<Quantity>,
    pub litre_weight: Option<Quantity>,
    pub icon: String,
}

/// An object by its identifier and its name as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Named {
    pub id: String,
    pub name: String,
}

/// The preferred offer of an article, as the list of the articles shows it: its supplier and its
/// pack. `packName` is `null` when the pack has no name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PreferredOffer {
    pub id: String,
    pub supplier: Named,
    pub pack_size: Quantity,
    pub pack_name: Option<String>,
}

/// The word of a unit price that is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Priced {
    Priced,
}

/// The word of a unit price that is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotPriced {
    NotPriced,
}

/// Why an article has no unit price, when nothing converts: no offer, or no price today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NoUnitPriceReason {
    NoOffer,
    NoPrice,
}

/// The word of an article whose pack does not convert to its unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PackDoesNotConvert {
    PackDoesNotConvert,
}

/// The conversion an article lacks, from the dimension of the pack to the one of the article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct MissingConversion {
    pub from: Dimension,
    pub to: Dimension,
}

/// The unit price of an article, or why it has none: told apart by `outcome`, then by `reason`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum ArticleUnitPrice {
    /// The exact amount in euros, excluding tax, of the reference quantity `per`, from the current
    /// price of the offer `offerId`, which applies from `priceDate`.
    #[serde(rename_all = "camelCase")]
    Priced {
        outcome: Priced,
        amount: Ratio,
        per: Quantity,
        offer_id: String,
        price_date: String,
    },
    /// No offer, or no price of the preferred offer dated today or before at the venue.
    NotPriced {
        outcome: NotPriced,
        reason: NoUnitPriceReason,
    },
    /// The pack of the preferred offer does not convert to the unit of the article.
    #[serde(rename_all = "camelCase")]
    PackDoesNotConvert {
        outcome: NotPriced,
        reason: PackDoesNotConvert,
        missing_conversion: MissingConversion,
    },
}

/// An article as the list shows it: the article, how many offers it has, its preferred offer,
/// `null` without an offer, and its unit price today at the venue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListedArticle {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub unit: Unit,
    pub piece_weight: Option<Quantity>,
    pub litre_weight: Option<Quantity>,
    pub icon: String,
    pub offer_count: u32,
    pub preferred_offer: Option<PreferredOffer>,
    pub unit_price: ArticleUnitPrice,
}

/// Every article, sorted by its name whatever the case of its letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Articles {
    pub articles: Vec<ListedArticle>,
}

/// What the list of the articles keeps: the articles whose name holds `search`, whatever its
/// accents, its ligatures and the case of its letters, empty for every name, and of `type`, `null`
/// for every type, without the article `without`, `null` for none (the article an offer moves
/// from, or that is merged).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ArticleFilter {
    pub search: String,
    // Given, `null` or a type: never left out.
    #[serde(rename = "type", deserialize_with = "Option::deserialize")]
    #[specta(type = Option<ArticleType>)]
    pub article_type: Option<ArticleType>,
    // Given, `null` or an identifier: never left out.
    #[serde(deserialize_with = "Option::deserialize")]
    #[specta(type = Option<Uuid>)]
    pub without: Option<Uuid>,
}

/// The preferred offer of an article as its line in the list shows it: the name of its supplier,
/// the name of its pack, `null` when it has none, the size of its pack written (`1 kg`), and the
/// name of its variant, which its detail starts with (`64 %, sachet de 1 kg`), `null` for an
/// article without variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPreferredOffer {
    pub supplier_name: String,
    pub pack_name: Option<String>,
    pub pack_size: String,
    pub variant_name: Option<String>,
}

/// Why an article has no unit price, as its line in the list says it: no offer, no price, the
/// weight of a piece or of a litre the pack needs to convert, or a pack that no weight converts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NoUnitPriceKind {
    NoOffer,
    NoPrice,
    MissingPieceWeight,
    MissingLitreWeight,
    PackDoesNotConvert,
}

/// The unit price of an article as its line in the list shows it, told apart by `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(untagged)]
pub enum ShownUnitPrice {
    /// The unit price for the reference quantity, written (`9,40 € / kg`), and the day its price
    /// applies from, written (`12 nov. 2026`); the same apart, as a table or a figure draws them:
    /// its amount (`9,40 €`), the word of its reference unit (`kg`), and its day as a line writes it
    /// beside the price, without its year when it is of this year at the venue (`12 nov.`), and
    /// how many days before today that day is; and since when, as a sentence says it, with the
    /// invoice its price came from (`depuis le 28 nov., facture EX-2041`, CPT-29.17).
    Priced {
        outcome: Priced,
        shown: String,
        since: String,
        #[serde(rename = "amountShown")]
        amount_shown: String,
        #[serde(rename = "referenceUnitShown")]
        reference_unit_shown: String,
        #[serde(rename = "sinceBeside")]
        since_beside: String,
        /// How many days before today at the venue its price is: the window says it old past the
        /// days the station sets.
        #[serde(rename = "daysOld")]
        days_old: u32,
        #[serde(rename = "sinceShown")]
        since_shown: String,
    },
    /// The kind of the reason the article has no unit price.
    NotPriced {
        outcome: NotPriced,
        reason: NoUnitPriceKind,
    },
}

/// An article as its line in the list shows it: its name, its type and the key of its icon, how
/// many offers it has, as
/// a number the screen decides by and written (`2 offres`), how many variants it has, the same way
/// (`3 variantes`, `null` for an article without variants), its preferred offer, `null` without an
/// offer, and its unit price today at the venue. Its allergens as its row writes them and its
/// energy per 100 g (`565 kcal`), `null` for a packaging and the energy `null` while its values
/// are not typed; and whether it is to complete, its allergens or its values not typed (AL,
/// choice 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownArticle {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub icon: String,
    pub offer_count: u32,
    pub offers_shown: String,
    pub variant_count: u32,
    pub variants_shown: Option<String>,
    pub preferred_offer: Option<ShownPreferredOffer>,
    pub unit_price: ShownUnitPrice,
    pub allergens_shown: Option<ShownAllergens>,
    pub energy_shown: Option<String>,
    pub to_complete: bool,
}

/// The list of the articles as a person reads it: the articles its filter keeps, in its order,
/// those without a unit price first, then in the order of French; `count` the number of every
/// article, whatever the filter keeps, and written (`9 articles`), `keptShown` the number of the
/// articles kept written, and `withoutPriceShown` the number of every article without a unit
/// price written (`1`), `null` when every article has one, the number of every article to
/// complete written (`1`), `null` when none is, and the age in days of the price of every article
/// that has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownArticles {
    pub articles: Vec<ShownArticle>,
    pub count: u32,
    pub count_shown: String,
    pub kept_shown: String,
    pub without_price_shown: Option<String>,
    pub to_complete_shown: Option<String>,
    /// How many days before today the price of every article that has one is, kept or not: the
    /// window counts those grown old.
    pub days_old_of_every_price: Vec<u32>,
}

/// A weight of an article as its conversions show it: its value as a field holds it (`60`, `1,032`)
/// and its unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownWeight {
    pub value: String,
    pub unit: Unit,
}

/// A conversion an article can hold: what a piece of it weighs, or what a litre of it weighs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Conversion {
    PieceWeight,
    LitreWeight,
}

/// An article as its page shows it: its name, its type, the key of its icon, its unit, the unit of its reference
/// quantity (`kilogram` for an article in grams), which an offer is first given in, and its
/// conversions written, what a piece of it weighs and what a litre of it weighs, `null` when it is
/// not known; and the conversions its form shows, in their order: the weight of a piece unless the
/// article is dosed by volume, the weight of a litre unless it is dosed in pieces, since no
/// conversion links a volume and pieces, and a weight it holds whatever its unit, so that it can be
/// seen and removed. Its variants, the variant for the article first, then by name in the order of
/// French; none for an article without variants. Its facts for the label, its allergens, its
/// values and the form of the sheet "Modifier", `null` for a packaging, which holds none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArticleOnItsPage {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub icon: String,
    pub unit: Unit,
    pub reference_unit: Unit,
    pub piece_weight: Option<ShownWeight>,
    pub litre_weight: Option<ShownWeight>,
    pub conversions: Vec<Conversion>,
    pub variants: Vec<ShownVariant>,
    pub facts: Option<ArticleFacts>,
}

/// What creates an article: its name as typed, which the core trims and whose runs of spaces it
/// makes one, each weight as typed, a mass above zero, in grams or kilograms, and the key of its
/// icon in the catalogue, left out for the icon its name suggests, or its type's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArticleCreation {
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub unit: Unit,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub piece_weight: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedQuantity, optional)]
    pub litre_weight: Option<TypedQuantity>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
    /// Its first offer, created with it in one unit, then its preferred offer: none for an
    /// article created without one.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = FirstOfferCreation, optional)]
    pub first_offer: Option<FirstOfferCreation>,
}

/// The first offer of an article created with it: its supplier, its pack as typed, and the amount
/// of that pack before tax as typed (`9,40`), its price from today at the venue, none for an offer
/// without a price yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FirstOfferCreation {
    pub supplier_id: Uuid,
    pub pack_size: TypedQuantity,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub pack_name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub amount: Option<String>,
}

/// What changes an article: only the fields given change, the name and the weights as typed, a
/// weight given as `null` is removed, and the icon is a key of the catalogue. Its facts for the
/// label (CPT-26.17): the keys of the allergens it contains, of the cereals of its gluten, of the
/// nuts of its fruits à coque and of its traces, each list given replacing what was typed, the
/// article typed from then on, an empty list meaning none; its seven values as typed, together or
/// none of them to take them away, and the key of their source; and its name on the label, the
/// words to emphasise between asterisks, empty for its name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArticleChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(rename = "type", default, deserialize_with = "present")]
    #[specta(type = ArticleType, optional)]
    pub article_type: Option<ArticleType>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Unit, optional)]
    pub unit: Option<Unit>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<TypedQuantity>, optional)]
    pub piece_weight: Option<Option<TypedQuantity>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<TypedQuantity>, optional)]
    pub litre_weight: Option<Option<TypedQuantity>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Vec<String>, optional)]
    pub allergens: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Vec<String>, optional)]
    pub cereals: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Vec<String>, optional)]
    pub nut_kinds: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Vec<String>, optional)]
    pub traces: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = TypedValues, optional)]
    pub nutrition: Option<TypedValues>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub values_source: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub label_name: Option<String>,
}

/// What uses an article: one of its offers, or a recipe it is a component of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ArticleUseKind {
    Offer,
    Recipe,
}

/// One thing that uses an article, by its identifier and the name a person knows it by: an offer
/// by its supplier and its pack as it is said (`Moulin exemple, sac, 25 kg`), a recipe by its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleUse {
    pub kind: ArticleUseKind,
    pub id: String,
    pub name: String,
}

/// What uses an article, as its deletion names it: its offers, then the recipes it is a component
/// of, each once. Empty when nothing uses it. And how many recipes use it, written (`6 recettes`,
/// `0 recette`), as the inspector of the article says it; how many offers it has, written
/// (`2 offres`, `1 offre`), as the question before its deletion says they go with it (CPT-10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArticleUses {
    pub uses: Vec<ArticleUse>,
    pub recipes_shown: String,
    pub offers_shown: String,
}

/// The article that has the name, as it is written; absent when it was deleted while the refusal
/// was written. At the recording of an invoice, the line that creates the article of the name;
/// absent otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleNameAlreadyUsed {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Named, optional)]
    pub article: Option<Named>,
    #[serde(rename = "lineId", skip_serializing_if = "Option::is_none")]
    #[specta(type = String, optional)]
    pub line_id: Option<String>,
}

/// The recipes that use an article as an ingredient, which a change to packaging is refused for:
/// each use, and what French says of them, their names joined as it writes a list and the noun and
/// the verb agreeing with their number (`la recette « Flan exemple » l'utilise`, `les recettes
/// « Flan exemple » et « Tarte exemple » l'utilisent`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UsesAsAnIngredient {
    pub uses: Vec<ArticleUse>,
    pub recipes_using_it: String,
}

/// Every use of the article a refusal is about, which its message names three of at most, and
/// all of them in a sentence as French writes a list: each offer by its supplier and its pack as
/// the line of the offer writes it, each recipe by its name (`l'offre « Moulin exemple, sac de
/// 25 kg » et la recette « Flan exemple »`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UsesOfAnArticle {
    pub uses: Vec<ArticleUse>,
    pub uses_shown: String,
}
