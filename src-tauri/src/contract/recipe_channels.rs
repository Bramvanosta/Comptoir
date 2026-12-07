//! The wire types of the channels on the page of a recipe (CPT-14.7): each channel as its card
//! shows it, sold there with its margin and its sale, or not; what the toolbar and the section say
//! of them; and the margin a sale typed in the sheet "Vendre sur …" would have. Every figure and
//! every word is written by the core in French, in the words of the mockups of M2.

use serde::Serialize;
use specta::Type;

use super::channels::ShownSale;
use super::full_costs::ShownMargin;

/// A channel as the card of the page of a recipe shows it: its name, its target as the card
/// writes it (`Objectif 40 %`) and as the sheet says it after the name of the recipe
/// (`objectif 40 %`), both `null` until typed, and, where the recipe is sold, its margin with every
/// figure of the card and its sale as it is kept, which the sheet starts from; both `null` where it
/// is not sold, or its sale is waiting to be stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownChannelOfARecipe {
    pub channel_id: String,
    pub name: String,
    pub target_shown: Option<String>,
    pub target_said: Option<String>,
    pub margin: Option<ShownMargin>,
    pub sale: Option<ShownSale>,
}

/// The channels of a recipe as its page shows them: whether the venue is subject to VAT, which
/// hides the VAT when it is not (Q-1103); what the toolbar says after the batch (`vendue sur 3
/// canaux`, `coût incomplet`), `null` for a recipe sold nowhere whose cost is complete; what the
/// section "Par canal" says after its title (`prix saisis TTC, marge et taux de marque hors
/// taxes`); and every channel, in the order they were created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownChannelsOfARecipe {
    pub subject_to_vat: bool,
    pub subtitle_shown: Option<String>,
    pub meta_shown: String,
    pub channels: Vec<ShownChannelOfARecipe>,
}
