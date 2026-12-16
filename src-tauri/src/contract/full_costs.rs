//! The full cost of a recipe and the margins of a product on the channels, as the screens of M2
//! show them (CPT-14.12): every amount, percentage, duration and sentence written by the core in
//! French, the words of the mockups of `docs/design/prune-a/build/screens-m2.mjs`, the shares of a
//! bar drawn as numbers of SVG. Each read is asked with the parts the costs count, as the station
//! chose them in Réglages (Q-1006, decided on 2026-12-16); the figures it answers count those.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::channels::SoldProduct;

/// The parts of a full cost the figures count beside its material, which they always count, as
/// the station chose them in Réglages (Q-1006, decided on 2026-12-16): its labour, its energy and
/// its share of the workshop; none of the three is the material alone. A part not counted stays in
/// the breakdown, out of the cost. The costs of a channel always count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CountedParts {
    pub labour: bool,
    pub energy: bool,
    pub workshop: bool,
}

impl CountedParts {
    /// Every part counted: what a station that chose nothing counts.
    pub const ALL: Self = Self {
        labour: true,
        energy: true,
        workshop: true,
    };
}

/// A part of the full cost of a recipe, in the order the panel lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FullCostPartKind {
    Material,
    Labour,
    Energy,
    Workshop,
}

/// Where a part is drawn on a bar of 100, as numbers of SVG (`drawnStart`, `drawnWidth`, `53.5`),
/// and its share said for assistive technology (`54 %`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DrawnShare {
    pub shown: String,
    pub drawn_start: String,
    pub drawn_width: String,
}

/// A part of the full cost as the panel of the recipe shows it: its kind, its label (`Matière`,
/// `Matière connue` when it misses an article), what it is made of written (`1 h 12 de travail à
/// 20,00 € de l'heure`, `1 h 12 de travail, hors du coût` when it is not counted), its amount for
/// the reference quantity of the yield (`2,00 €`), whether the total counts it (a part left out is
/// shown struck through), whether it misses something (a
/// setting of the venue, a price), and its part of the cost stack, `null` when it is not counted or
/// the total is nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFullCostPart {
    pub part: FullCostPartKind,
    pub label_shown: String,
    pub detail_shown: String,
    pub value_shown: String,
    pub is_counted: bool,
    pub is_incomplete: bool,
    pub share: Option<DrawnShare>,
}

/// What a cost misses, said: what is missing by its name (`Purée de framboise`, `Four à sole`,
/// `Prix du kWh`) and why (`aucune offre`, `appareil inconnu, étape 3`, `réglage de l'établissement,
/// non saisi`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownMissing {
    pub name: String,
    pub said_shown: String,
}

/// A setting of the venue a cost may miss, which the panel opens to type it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum VenueSettingShown {
    TargetHourlyRate,
    ProductionHours,
    KwhPrice,
}

/// What the line of a cause of an incomplete cost leads to: the article to give a price to, in
/// Articles; the name a step holds without an appliance, to link in Appareils; the setting of the
/// venue to type; or nothing, for a recipe without a working time, whose steps are on its page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CauseAction {
    GivePrice {
        #[serde(rename = "articleId")]
        article_id: String,
    },
    Link {
        name: String,
    },
    TypeSetting {
        setting: VenueSettingShown,
    },
    None,
}

/// A cause of an incomplete full cost as a line of the panel of its recipe says it: what is missing
/// (`Purée de framboise`, `« Four à sole », étape 3`, `Prix du kWh`), why (`aucune offre, donc aucun
/// prix`, `offre sans prix`, `appareil inconnu`, `réglage de l'établissement, non saisi`), and what
/// its button leads to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCause {
    pub label_shown: String,
    pub detail_shown: String,
    pub action: CauseAction,
}

/// The full cost of a recipe as the panel of its page shows it, every value written: the cost for
/// the reference quantity of its yield (`3,74 €`, `au moins 3,70 €` when incomplete), the same
/// without `au moins` (`3,70 €`), and that quantity (`par pièce`, `par kg`), the batch (`44,93 €`)
/// and its yield (`12 pièces`), said in one sentence (`44,93 € la fournée de 12 pièces, avant les
/// coûts de chaque canal.`), its four parts with their shares of the cost stack, said in one text
/// for assistive technology (`Matière 21 %, Main d'oeuvre 53 %, ...`), the label of its total
/// (`Par pièce`, `Au moins, par pièce`), and what it misses: by its name and why, and as the panel
/// says it, the title of its callout (`Au moins 3,70 € par pièce`), its sentence (`Le prix du kWh
/// manque : l'énergie de chaque recette n'est pas comptée.`) and each cause, `null` and none when it
/// is complete. What the parts counted leave out, said beside the title (`sans main d'oeuvre ni
/// énergie`, `matière seule`), `null` when every part is counted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownFullCost {
    pub recipe_id: String,
    pub counted_parts: CountedParts,
    pub left_out_shown: Option<String>,
    pub cost_shown: String,
    pub amount_shown: String,
    pub per_shown: String,
    pub batch_shown: String,
    pub yield_shown: String,
    pub batch_said: String,
    pub is_incomplete: bool,
    pub parts: Vec<ShownFullCostPart>,
    pub shares_shown: String,
    pub total_label_shown: String,
    pub missing: Vec<ShownMissing>,
    pub at_least_said: Option<String>,
    pub incomplete_said: Option<String>,
    pub causes: Vec<ShownCause>,
}

/// Where a margin stands against the target of its channel (Q-1009): reached at the target or
/// above, under it, incomplete when the cost misses something, without a target on the channel, or
/// without a VAT rate, so that the margin is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MarginStateShown {
    Reached,
    Under,
    Incomplete,
    NoTarget,
    NoVatRate,
}

/// The margin of a product on a channel, per piece, as its card and its row show it, every value
/// written: its price typed (`6,90 €`), its VAT rate (`10 %`, `null` at a venue not subject to VAT
/// or when it is missing), its price excluding tax (`6,27 €`), the cost of the recipe or of the
/// article before the channel (`3,74 €`), its packaging and the flat amount of the channel (`0,28
/// €`, `aucun`), the full cost on the channel (`4,02 €`, `au moins 4,02 €`), the margin (`1,19 €`)
/// and its rate (`22,8 %`), `au plus` before both when the cost is incomplete, its state, where the
/// rate and the target are drawn on a bar of 100, and the note of its minimum price (`Il faudrait
/// 6,54 € TTC pour atteindre 35 %.`). The margin, its rate and the price excluding tax are `null`
/// when the VAT rate is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownMargin {
    pub channel_id: String,
    pub product: SoldProduct,
    pub counted_parts: CountedParts,
    pub price_shown: String,
    pub vat_rate_shown: Option<String>,
    pub price_excluding_tax_shown: Option<String>,
    pub cost_before_the_channel_shown: String,
    pub packaging_shown: String,
    pub flat_amount_shown: String,
    pub full_cost_shown: String,
    pub margin_shown: Option<String>,
    pub rate_shown: Option<String>,
    pub at_most_shown: Option<String>,
    pub state: MarginStateShown,
    pub rate_drawn: Option<String>,
    pub target_drawn: Option<String>,
    pub note_shown: Option<String>,
    pub missing: Vec<ShownMissing>,
}

/// A channel as the page of a product shows it: its name, its target (`Objectif 40 %`, `null`
/// until typed), and the margin of the product on it, `null` when it is not sold there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownChannelOfAProduct {
    pub channel_id: String,
    pub name: String,
    pub target_shown: Option<String>,
    pub margin: Option<ShownMargin>,
}

/// What a tile of a recipe shows on a channel: the recipe sold there, not sold there, on no channel
/// at a station that has none yet, or a base, whose yield is a mass or a volume and which no channel
/// sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TileOnAChannel {
    Sold,
    NotSold,
    NoChannel,
    Base,
}

/// The margin rate of a tile: written (`11,9 %`, `incomplet`), its state, and where the rate and
/// the target are drawn on a bar of 100.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRateOfATile {
    pub rate_shown: String,
    pub state: MarginStateShown,
    pub rate_drawn: Option<String>,
    pub target_drawn: Option<String>,
}

/// The tile of a recipe in the list of recipes on a channel: what it is there, its cost (the full
/// cost on the channel of a recipe sold, its own full cost otherwise, a base's per kilogram or
/// litre), with `au moins` when incomplete, the figure alone (`3,74 €`) and the unit after it as
/// the tile writes it (`/ pièce`, `/ kg`), the word of its unit (`pièce`, `kg`), its rate when it is
/// sold, `incomplet` for an incomplete cost wherever it is, none otherwise, its foot (`Pas vendue
/// ici`, `Sur aucun canal` on a station without a channel, `La TVA manque`, `Au moins : Purée de
/// framboise, aucune offre`) and whether it warns, and whether it is among those to look at (under
/// the target, incomplete, or without a VAT rate), which come first. A recipe sold also has its
/// selling price as typed on the channel (`Vendue 6,90 € TTC`, `Vendue 6,90 €` at a venue not
/// subject to VAT), and what its bar says, on two lines: the price, the channel, the full cost and
/// the margin (`Vendue 6,90 € TTC sur Salon de thé, coût complet 3,74 €, marge 2,53 €`), then the
/// rate, the target and where it stands (`Taux de marque 40,3 %, objectif 40 % : objectif
/// atteint`); both are `null` for a recipe not sold there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRecipeTile {
    pub recipe_id: String,
    pub on_the_channel: TileOnAChannel,
    pub cost_shown: String,
    pub amount_shown: String,
    pub per_shown: String,
    pub unit_shown: String,
    pub is_incomplete: bool,
    pub sold_at_shown: Option<String>,
    pub margin_said: Option<String>,
    pub rate: Option<ShownRateOfATile>,
    pub foot_shown: Option<String>,
    pub is_foot_a_warning: bool,
    pub is_to_look_at: bool,
}
