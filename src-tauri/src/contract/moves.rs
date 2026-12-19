//! The wire types of the move of an offer to another article and of the merge of two articles
//! (CPT-15.11): what the sheets `Article-deplacer-offre` and `Article-fusionner` show of what a
//! move or a merge changes, every name, price and sentence written by the core, and the data of
//! their refusals.

use serde::Serialize;
use specta::Type;

use super::articles::Named;
use super::channels::ChannelsNamed;

/// A line of what changes, as the sheet shows it: what it is about (`Beurre doux`), what is said
/// under it (`sans offre jusqu'ici`, `null` for nothing) and its value (`la retient, 8,90 € /
/// kg`, `null` for none).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownChange {
    pub label: String,
    pub detail: Option<String>,
    pub value: Option<String>,
}

/// What moving an offer to an article changes, as the sheet `Article-deplacer-offre` shows it,
/// written nowhere: its title (`Déplacer l'offre de Grossiste exemple`), its text with the pack and
/// the price of the offer (`Carton de 10 kg à 89,00 €. Elle part avec son prix vers l'article que
/// tu choisis.`), the note under the article chosen (`Un article qui se dose en grammes, comme le
/// conditionnement de l'offre : carton de 10 kg.`, no possessive before the pack's name, whose
/// gender is not known), and the lines of "Ce qui change": the article that gains the offer and
/// whether it becomes its preferred offer, the article it leaves and its preferred offer kept, then
/// each recipe of the article that gains it whose material, missing an article today, misses none
/// once moved. `becomesPreferred` says whether the offer is the preferred offer of the article it
/// goes to once moved, `preferredKeptOfferId` the preferred offer the article it leaves keeps,
/// `null` when it is left without offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownOfferMove {
    pub offer_id: String,
    pub article_id: String,
    pub title: String,
    pub text: String,
    pub note: String,
    pub changes: Vec<ShownChange>,
    pub becomes_preferred: bool,
    pub preferred_kept_offer_id: Option<String>,
    pub recipes_completed: Vec<Named>,
}

/// An offer moved by a merge, by its supplier and its pack as its line writes it (`Grossiste
/// exemple, carton de 10 kg`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferMovedShown {
    pub offer_id: String,
    pub shown: String,
}

/// What merging an article into the one kept changes, or changed once merged, as the sheet
/// `Article-fusionner` shows it: its title (`Fusionner Beurre doux`) and its text, the lines of
/// "Ce que la fusion change" (each recipe that follows, `Beurre doux devient Beurre doux 82 %`,
/// with its cost per unit once merged, `0,38 € / pièce`, then `Offres reprises` and
/// `Offre retenue`), the offers moved, the preferred offer of the
/// article kept once merged (`null` when neither article has offers), the recipes that follow and
/// those that hold both articles, which will hold the article kept on two lines, said in one
/// sentence (`null` when none does). `note` is said under the article kept (`Du même type,
/// Ingrédient. Ses offres et ses prix restent les siens.`), `footnote` under what changes: the
/// sentence on the recipes that hold both, or what a recipe holding both keeps, then where the
/// merge is undone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownArticleMerge {
    pub kept_article_id: String,
    pub merged_article_id: String,
    pub title: String,
    pub text: String,
    pub changes: Vec<ShownChange>,
    pub offers_moved: Vec<OfferMovedShown>,
    pub preferred_offer_id: Option<String>,
    pub recipes_following: Vec<Named>,
    pub recipes_holding_both: Vec<Named>,
    pub holding_both_said: Option<String>,
    pub note: String,
    pub footnote: String,
}

/// The pack of an offer that does not convert to the unit of an article: the field of the form
/// it is about (`articleId` for a move, `keptArticleId` for a merge, `offerId`, `articleId` or
/// `packSize` for a line of an invoice), the offer, `null` for a line linked to an article or
/// created, the line of the invoice it is on, absent but at the recording of an invoice, and the
/// conversion the article lacks, from the dimension of the pack to the dimension it is dosed in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PackNotConverting {
    pub field: String,
    pub offer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = String, optional)]
    pub line_id: Option<String>,
    pub from: String,
    pub to: String,
}

/// The recipes that hold the article merged in a quantity that does not convert to the unit of the
/// article kept, which a merge is refused for, on the field of the form it is about,
/// `mergedArticleId`: each once, in the order of their names, by its identifier and its name, their
/// names joined as French writes a list (`« Flan exemple » et « Omelette exemple »`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct QuantitiesNotConverting {
    pub field: String,
    pub recipes: Vec<Named>,
    pub recipes_shown: String,
}

/// The channels the article merged is sold or packaging on, which a merge is refused for, on the
/// field of the form it is about, `mergedArticleId`: each once, in the order of their names, and
/// their names joined as French writes a list, as `ChannelsNamed` writes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsOfAField {
    pub field: String,
    pub channels: Vec<Named>,
    pub channels_shown: String,
}

impl ChannelsOfAField {
    /// The channels named on the field given.
    pub fn on(field: &str, channels: ChannelsNamed) -> Self {
        Self {
            field: field.to_string(),
            channels: channels.channels,
            channels_shown: channels.channels_shown,
        }
    }
}
