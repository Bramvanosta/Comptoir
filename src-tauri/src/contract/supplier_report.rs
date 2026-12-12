//! The wire types of the supplier report (CPT-15.8): the report under Achats and the purchases of
//! one supplier, every figure, day, count and sentence written by the core in the words of the
//! mockups `Rapport-fournisseur`, `Rapport-un-fournisseur` and `Rapport-prix-inchanges`. A day is
//! sent as the wire writes it (`2026-09-01`) and shown as a sentence says it (`le 1er sept. 2026`).

use serde::Serialize;
use specta::Type;

use super::purchase_prices::ShownPurchasePrices;

/// The tone a text is shown in: plain, good (a price that fell), bad (recipes under their target)
/// or muted (nothing to count, a price that did not move, the day of a latest price).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Plain,
    Good,
    Bad,
    Muted,
}

/// A text with the tone it is shown in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Toned {
    pub shown: String,
    pub tone: Tone,
}

/// A day the report can be read since, as the pop-up "Depuis" offers it: the day as the wire
/// writes it (`2026-09-01`), as the pop-up says it (`le 1er sept. 2026`), and whether it is the
/// day the report is read since when none is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReportDayChoice {
    pub day: String,
    pub shown: String,
    pub is_default: bool,
}

/// What is bought from one supplier, as its line in the report shows it: its name, its note
/// (`Sans note` without one), its preferred offers counted (`6`), its other offers (`1`, `aucune`
/// muted), its offers whose price changed since the day (`1`, `aucun` muted) and the day of its
/// latest price up to today (`le 3 nov.`, `aucun prix` without one), muted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInTheReport {
    pub id: String,
    pub name: String,
    pub note_shown: String,
    pub preferred_offers_shown: String,
    pub other_offers: Toned,
    pub changed_prices: Toned,
    pub latest_price: Toned,
}

/// An article cheaper elsewhere, as "Moins cher ailleurs" shows it: the article, the key of its
/// icon, its cheapest offer, which "Comparer les offres" selects, and what it costs against its
/// preferred one
/// (`Grossiste exemple, carton de 10 kg : 8,90 € / kg, 5,3 % de moins que l'offre retenue`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CheaperElsewhereShown {
    pub article_id: String,
    pub offer_id: String,
    pub name: String,
    pub icon: String,
    pub said: String,
}

/// An offer whose price changed since the day, as its line in "Prix changés" shows it: its
/// article and the key of its icon, its pack (`cagette de 5 kg`), its supplier, the unit price of
/// its article at its current price (`3,20 €`) and its unit (`/ kg`, `null` when the pack does not
/// convert and the prices are the pack's), the price before and the day the current one counts
/// from (`2,80 € avant le 17 nov.`), its change (`+14,3 %`, a fall in the good tone), and the
/// recipes that reach its article at any depth, with those under their target on the channel
/// shown (`6, dont 1 sous l'objectif`, in the bad tone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangedPriceShown {
    pub offer_id: String,
    pub article_id: String,
    pub name: String,
    pub icon: String,
    pub pack: String,
    pub supplier_id: String,
    pub supplier_name: String,
    pub price: String,
    pub per: Option<String>,
    pub before: String,
    pub change: Toned,
    pub recipes: Toned,
}

/// The supplier report as its screen shows it, read since a day on today at the venue: the day
/// as the wire writes it and as "Depuis" says it, the days "Depuis" offers, from the latest, the
/// subtitle (`6 fournisseurs, 4 prix changés depuis le 1er sept.`); what is bought from each
/// supplier with the meta of its section (`16 offres retenues`); the articles cheaper elsewhere
/// (`1`) and the prices changed (`4, dont 4 en hausse`), both kept by the search, the largest rise
/// first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSupplierReport {
    pub since: String,
    pub since_shown: String,
    pub choices: Vec<ReportDayChoice>,
    pub subtitle: String,
    pub suppliers_shown: String,
    pub suppliers: Vec<SupplierInTheReport>,
    pub cheaper_elsewhere_shown: String,
    pub cheaper_elsewhere: Vec<CheaperElsewhereShown>,
    pub changed_prices_shown: String,
    pub changed_prices: Vec<ChangedPriceShown>,
}

/// An offer of one supplier, as its line in "Ce qui s'achète ici" shows it: its article, the key
/// of its icon, its type and its count of offers (`Ingrédient, 2 offres`), its pack at the start
/// of a sentence (`Plaque de 1 kg`), whether it is preferred and the price of its pack
/// (`retenue, 9,40 € la plaque`, `sans prix` without one), the unit price of its article
/// (`9,40 €`) and its unit (`/ kg`, `null` when the pack does not convert), the day the price
/// counts from (`depuis le 12 nov.`), both `null` without a price, its change since the day
/// (`+5,0 %`, `inchangé` muted) and the count of the recipes that reach its article (`6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferBoughtShown {
    pub offer_id: String,
    pub article_id: String,
    pub name: String,
    pub icon: String,
    pub subtitle: String,
    pub pack: String,
    pub detail: String,
    pub price: Option<String>,
    pub per: Option<String>,
    pub price_since: Option<String>,
    pub change: Toned,
    pub recipes_shown: String,
}

/// The curve of the prices of one offer since the day, under "Évolution des prix": the article
/// and the pack it is titled with, what it is labelled with
/// (`Beurre doux 82 %, plaque de 1 kg, depuis le 1er sept.`), and its points as the price history
/// of an article sends them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PriceCurve {
    pub offer_id: String,
    pub name: String,
    pub label: String,
    pub prices: ShownPurchasePrices,
}

/// What "Évolution des prix" says when no offer has more than one price since the day: its title
/// (`Aucun prix n'a changé`) and its text (`Un seul prix par offre, depuis le 8 sept. 2026.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct UnchangedPrices {
    pub title: String,
    pub text: String,
}

/// The purchases of one supplier as its screen shows them, read since a day on today at the
/// venue: the supplier, its subtitle (`Minimum de commande : 60 €, 2 offres retenues`), the day
/// as the wire writes it and as a heading says it (`le 1er sept.`), its offers counted
/// (`2 offres`) and each of them; the curve of each offer with more than one price since the day,
/// in the order of the offers, or what is said when there is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownPurchasesOfSupplier {
    pub supplier_id: String,
    pub name: String,
    pub subtitle: String,
    pub since: String,
    pub since_shown: String,
    pub offers_shown: String,
    pub offers: Vec<OfferBoughtShown>,
    pub curves: Vec<PriceCurve>,
    pub unchanged: Option<UnchangedPrices>,
}
