//! The wire types of the comparison of the offers of an article and of the last change of its
//! price (CPT-15.9), every figure, day, count and sentence written by the core in the words of the
//! mockups `Article-comparer-offres` and `Article-hausse`.

use serde::Serialize;
use specta::Type;

use super::categories::Category;
use super::supplier_report::Toned;

/// An offer compared with the preferred one, as its line shows it: its supplier with what is said
/// under its name (`Offre retenue` for the preferred offer, the note of the supplier for another,
/// `Sans note` without one), its pack at the start of a sentence (`Carton de 10 kg`) and the price
/// of the pack (`carton de 10 kg à 89,00 €`, `sans prix` without a price), what the article costs
/// per unit from it (`8,90 €`, `/ kg`, `depuis le 20 oct.`; the amount of the pack without a unit
/// when the pack does not convert, nothing without a price), and its difference with the preferred
/// offer (`Retenue` in the good tone for the preferred offer itself, `-5,3 %` in the good tone for
/// one that costs less per unit, `+2,1 %` for one that costs more, `même prix`), `null` when either
/// has no unit price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownComparedOffer {
    pub offer_id: String,
    pub supplier_id: String,
    pub supplier_name: String,
    pub supplier_said: String,
    pub pack: String,
    pub detail: String,
    pub price: Option<String>,
    pub per: Option<String>,
    pub price_since: Option<String>,
    pub difference: Option<Toned>,
    pub is_preferred: bool,
    pub is_selected: bool,
}

/// A figure with what it is a figure of: `0,50 €`, `de moins par kg`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct FigureShown {
    pub value: String,
    pub unit: String,
}

/// A recipe whose cost per unit making the offer preferred would change, as its line shows it:
/// its name, the key of its icon, its category (`null` in none), its cost per unit at that offer
/// (`3,73 € / pièce`, after `au moins` when it misses something) and today's (`3,74 € avant`), and
/// its rate on the channel shown at that offer (`40,5 %` in the good tone at its target, in the
/// bad tone under it), or why it has none there: `base` for a recipe whose yield is a mass or a
/// volume, `Pas vendue ici`, `Sur aucun canal` at a station without a channel, `incomplet`, `La TVA
/// manque`, each muted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeIfChosen {
    pub recipe_id: String,
    pub name: String,
    pub icon: String,
    pub category: Option<Category>,
    pub cost_shown: String,
    pub before_shown: String,
    pub rate: Toned,
}

/// What making the offer selected preferred would change: the title of the section (`Si tu
/// retiens Grossiste exemple`) and its count (`6 recettes`), the name of the channel its rates are
/// on (`null` at a station without a channel), each recipe whose cost per unit changes; its
/// difference per unit with the preferred offer (`0,50 €`, `de moins par kg`; `null` when either has no unit price or they cost
/// the same), and the sentence (`6 recettes moins chères, aucune ne passe sous son objectif.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IfChosen {
    pub title: String,
    pub recipes_shown: String,
    pub channel_name: Option<String>,
    pub recipes: Vec<RecipeIfChosen>,
    pub figure: Option<FigureShown>,
    pub said: String,
}

/// The offers of an article compared, as the screen `Article-comparer-offres` shows them: the
/// article, its subtitle (`Comparer les offres, 2 offres`), the count of the offers (`2`), the
/// offers of the variant of the offer selected, the preferred one first, what the inspector says of
/// the offer selected, the preferred one too (`Carton de 10 kg, 8,90 € / kg`), and what making the
/// offer selected preferred would change, `null` when it is the preferred one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownOfferComparison {
    pub article_id: String,
    pub name: String,
    pub icon: String,
    pub subtitle: String,
    pub offers_shown: String,
    pub offers: Vec<ShownComparedOffer>,
    pub selected_said: String,
    pub if_chosen: Option<IfChosen>,
    /// The variant of the offers compared, which "Ajouter une offre" adds an offer to; `null` for
    /// an article without variants (CPT-15.1).
    pub variant_id: Option<String>,
}

/// A recipe whose cost per unit a change of price changed, as its line shows it: its name, its
/// detail (`par pièce`, `au moins, par pièce` when its cost misses something), its cost per unit
/// before (`2,86 €`) and today (`2,88 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeChanged {
    pub recipe_id: String,
    pub name: String,
    pub detail: String,
    pub before: String,
    pub after: String,
}

/// The tone of a callout: one that warns, or one that informs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CalloutTone {
    Warn,
    Info,
}

/// What the last change of the price of the preferred offer of an article did, as `Article-hausse`
/// shows it: its title (`Ce que la hausse a changé`, `Ce que la baisse a changé`) and the tone of
/// its callout (`warn` after a rise, `info` after a fall), the count of the recipes (`6 recettes`),
/// each recipe whose cost per unit changed, and one sentence for each margin under its target after
/// the change that the change lowered, whether it fell below it or was under it already
/// (`Paris-brest individuel passe de 31,5 % à 31,2 % sur Salon de thé, sous l'objectif de 40 %.`),
/// and for each margin the change raised to its target (`Tartelette citron meringuée passe de 39,6 %
/// à 40,3 % sur Salon de thé et atteint l'objectif de 40 %.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPriceChange {
    pub title: String,
    pub tone: CalloutTone,
    pub recipes_shown: String,
    pub recipes: Vec<RecipeChanged>,
    pub said: Vec<String>,
}
