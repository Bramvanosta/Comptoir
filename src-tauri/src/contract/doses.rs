//! The wire types of a change of the unit an article is dosed in (CPT-6): what a person asks, the
//! unit, the weights and the values typed where a row would stop converting, and what the sheet
//! "Doser … en …" shows of what follows, every name, number and sentence written by the core, as
//! the mockups `Dosage-convertit`, `Dosage-poids-manquant` and `Dosage-bloque` show them.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::articles::{Conversion, Named, ShownWeight};
use super::quantity::{TypedQuantity, Unit};

/// What a row of a change of dose is: an offer of the article, a line of a recipe that holds it,
/// a packaging of a product on a channel that it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub enum DoseRowKind {
    Offer,
    Component,
    Packaging,
}

/// A value typed in the new unit for a row that would stop converting: the pack size of an offer,
/// the quantity of a line, the quantity per piece of a packaging, a decimal text such as `60`.
/// Written back as it was typed when a tool of the connector asks the change as a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars", rename = "DoseValueInput")]
pub struct DoseValueTyped {
    pub kind: DoseRowKind,
    pub id: String,
    pub value: String,
}

/// The dose a person asks of an article: the unit, the weight of a piece and of a litre to keep
/// with it, each left out (or `null`) to keep the article's, and the values typed. Written back as
/// it was typed when a tool of the connector asks the change as a request (CPT-6, 2026-12-23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars", rename = "DoseInput")]
pub struct ArticleDoseTyped {
    pub unit: Unit,
    #[serde(default)]
    #[specta(optional)]
    pub piece_weight: Option<TypedQuantity>,
    #[serde(default)]
    #[specta(optional)]
    pub litre_weight: Option<TypedQuantity>,
    #[serde(default)]
    #[specta(optional)]
    pub values: Vec<DoseValueTyped>,
}

/// A weight the change needs, at the top of the sheet: which (`pieceWeight`, `litreWeight`), its
/// label (`Poids d'une pièce`), what the article holds, `null` for none, and what is said beside it
/// (`Ce que l'article tient déjà. Il convertit ce qui reste en grammes.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownDoseWeight {
    pub weight: Conversion,
    pub label: String,
    pub value: Option<ShownWeight>,
    pub hint: String,
}

/// What becomes of a row: in the new unit already, converting as typed, rewritten in the new unit,
/// or left without a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum DoseRowFate {
    InTheUnit,
    Converts,
    Rewritten,
    LeftWithout,
}

/// A row of the sheet: what it is, its identifier, its title (the supplier of an offer, the recipe
/// of a line, the product of a packaging), what is said under it (`Carton de 3 kg à 16,80 €, soit
/// 60 pièces`, `50 g, rien de saisi : coût incomplet`), whether that says a cost incomplete, what
/// becomes of it, its tag (`se convertit`, `déjà en pièces`), `null` for a field, and for a field the
/// value it holds first, as French writes it (`60`, empty for none), and the unit after it
/// (`pièces`). A recipe's row names it by `recipeId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownDoseRow {
    pub kind: DoseRowKind,
    pub id: String,
    pub title: String,
    pub detail: String,
    pub warns: bool,
    pub fate: DoseRowFate,
    pub tag: Option<String>,
    pub value: Option<String>,
    pub unit_shown: Option<String>,
    pub recipe_id: Option<String>,
}

/// A line of "Ce que ça change": what it is about (`Prix de l'offre retenue`, a recipe), its value
/// before, `null` when it says none, and after (`0,28 € / pièce`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownDoseChange {
    pub label: String,
    pub before: Option<String>,
    pub value: String,
}

/// A notice of the sheet: its title and its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownDoseNotice {
    pub title: String,
    pub text: String,
}

/// Why the change cannot be made, said in the sheet (Q-1102): its title (`Vendu sur le canal
/// Marché`), its text, and the channels the article is sold on, each with the words of the button
/// that opens it (`Ouvrir Marché`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownDoseBlock {
    pub title: String,
    pub text: String,
    pub channels: Vec<Named>,
    pub opens_shown: Vec<String>,
}

/// An invoice still to review with a line that holds the article, named in the sheet (CPT-6,
/// decided by Bram on 2026-12-23): its identifier, its title (`Facture GR-55140`, `Facture sans
/// numéro`), what is said under it, its supplier, its day and what its line becomes at its
/// recording (`Grossiste exemple, 18 déc. 2026. Sa ligne se compte en pièces.`), and whether that
/// says the recording would be refused until something is given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownDoseInvoice {
    pub invoice_id: String,
    pub title: String,
    pub detail: String,
    pub warns: bool,
}

/// What dosing an article in another unit would change, as the sheet shows it, written nowhere:
/// its title (`Doser Œufs exemple en pièces`), its text, the words of its button (`Doser en
/// pièces`), the weights it needs, the offers, the lines of the recipes and the packaging touched,
/// the invoices still to review that hold the article with what is said under them (`null` for
/// none), "Ce que ça change" with what is said under it (`Aucun coût ne change : chaque quantité garde son
/// poids.`, `null` for nothing), the recipes whose cost would be incomplete (`null` for none), what
/// blocks the change (`null` for nothing), and whether it can be made as typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownArticleDose {
    pub article_id: String,
    pub unit: Unit,
    pub title: String,
    pub text: String,
    pub action: String,
    pub weights: Vec<ShownDoseWeight>,
    pub offers: Vec<ShownDoseRow>,
    pub recipes: Vec<ShownDoseRow>,
    pub packaging: Vec<ShownDoseRow>,
    pub invoices: Vec<ShownDoseInvoice>,
    pub invoices_said: Option<String>,
    pub changes: Vec<ShownDoseChange>,
    pub changes_said: Option<String>,
    pub incomplete: Option<ShownDoseNotice>,
    pub blocked: Option<ShownDoseBlock>,
    pub can_dose: bool,
}

/// An article dosed in another unit: the write, which `undo_write` undoes, and the banner's
/// sentence (`Œufs exemple se dose en pièces. 2 offres et 3 recettes ajustées.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownArticleDosed {
    pub article_id: String,
    pub write: String,
    pub said: String,
}
