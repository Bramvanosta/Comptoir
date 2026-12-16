//! The wire types of what the screen Canaux reads beside the channels (CPT-13.11): the products a
//! channel may still sell, searched by the core, each with the full cost it would have there; and
//! the choices of the pop-ups of a product on a channel, its VAT and its packaging. Every figure
//! and every word is written by the core in French, in the words of the mockups of M2.

use serde::Serialize;
use specta::Type;

use super::channels::SoldProduct;
use super::full_costs::{CountedParts, ShownMargin, ShownMissing};

/// A product a channel may sell and does not sell yet, as the search under its table proposes it:
/// the product, its name, the key of its icon, its category, `null` for an article or a recipe in
/// none, its subtitle (`Revendu tel quel, 1,10 € la pièce`, `Recette, Tartes et flans`), and the
/// full cost one piece would have on the channel, sold without packaging, of the parts counted as
/// asked: written (`1,10 €`, `au moins 3,70 €`), what it is made of (`son prix d'achat, sans main
/// d'oeuvre ni atelier`, `son coût complet par pièce, sans énergie`), whether it misses something,
/// and what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductProposal {
    pub product: SoldProduct,
    pub name: String,
    pub icon: String,
    pub category_id: Option<String>,
    pub subtitle_shown: String,
    pub counted_parts: CountedParts,
    pub full_cost_shown: String,
    pub full_cost_detail_shown: String,
    pub is_incomplete: bool,
    pub missing: Vec<ShownMissing>,
}

/// The products a channel may still sell whose name holds the search: the recipes, then the
/// articles resold as they are, each kind in the order of French and twenty at most, and how many
/// there are as a polite status says them (`1 proposition`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductProposals {
    pub proposals: Vec<ProductProposal>,
    pub proposals_shown: String,
}

/// A choice of the pop-up of VAT of a product on a channel: as it is written
/// (`5,5 %, celle du canal`, `10 %`), the rate to send as typed to choose it (`10`, empty for the
/// rate of the channel, which removes the product's own), whether it is the channel's, and whether
/// the product has it now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VatRateChoice {
    pub label_shown: String,
    pub vat_rate: String,
    pub is_the_channels: bool,
    pub is_chosen: bool,
}

/// A choice of the pop-up of packaging of a product on a channel: an article of the type packaging,
/// by its identifier, its name, the key of its icon and its unit price today at the venue written
/// (`0,28 € la pièce`, `sans prix`); or none, `aucun`, with no identifier, icon nor price. Whether
/// the product is packed in it there now, `aucun` for a product without packaging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PackagingChoice {
    pub article_id: Option<String>,
    pub name: String,
    pub icon: Option<String>,
    pub unit_price_shown: Option<String>,
    pub is_chosen: bool,
}

/// A product sold on a channel as a row of the table of Canaux shows it: its sale, which names the
/// row, its removal and the undo of its removal, a product sold again being another sale; its name,
/// the key of its icon, its subtitle (`Tartes et flans`, the category of a recipe, `Recette` for one
/// in none, `Revendu tel quel` for an article, then `, coût incomplet` when its full cost misses
/// something), the names of the articles that pack it there (`Boîte à tartelette`), `null`
/// without packaging, its margin and its rate as their cells write them (`0,57 €`,
/// `au plus 22,90 €`; `11,9 %`, `au plus 50,3 %`, `TVA manquante`), the margin `null` without a VAT
/// rate, whether it is to look at (under the target, incomplete or without a VAT rate), which the
/// table marks, and its margin with every figure of its row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductSoldOnChannel {
    pub sale_id: String,
    pub name: String,
    pub icon: String,
    pub subtitle_shown: String,
    pub packaging_named: Option<String>,
    pub margin_cell_shown: Option<String>,
    pub rate_cell_shown: String,
    pub is_to_look_at: bool,
    pub margin: ShownMargin,
}

/// The products sold on a channel as the section of Canaux shows them: whether the venue is
/// subject to VAT, which hides the VAT when it is not (Q-1103), how many there are and how many
/// to look at (`5, dont 1 sous l'objectif`, `4, dont 3 à regarder`, `aucun`), and the products,
/// those to look at first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductsSoldOnChannel {
    pub subject_to_vat: bool,
    pub products_shown: String,
    pub products: Vec<ProductSoldOnChannel>,
}
