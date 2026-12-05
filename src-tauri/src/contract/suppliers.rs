//! The wire types of the suppliers, in the shape of the JSON of the routes of the TypeScript server
//! they replaced (removed in CPT-06.20).

use serde::{Deserialize, Serialize};
use specta::Type;

use super::articles::Named;
use super::quantity::Quantity;
use super::reading::{given, present};

/// A supplier: who sells articles. `note` is `null` when it has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Supplier {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
}

/// A supplier as the list shows it, with how many offers it has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListedSupplier {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub offer_count: u32,
}

/// A supplier as its line in the list of the screen shows it: its name, its note, `null` when it
/// has none, the number of its offers written (`4 offres`), and whether it has any: one without
/// is deleted behind the banner that brings it back, one with offers is refused at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSupplier {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub offers_shown: String,
    pub has_offers: bool,
}

/// The suppliers as the list of the screen shows them, in the order of French, and their number
/// written (`7 fournisseurs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownSuppliers {
    pub suppliers: Vec<ShownSupplier>,
    pub count_shown: String,
}

/// Every supplier, sorted by its name whatever the case of its letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Suppliers {
    pub suppliers: Vec<ListedSupplier>,
}

/// What creates a supplier. A note is a text of at most 2000 characters once trimmed, which may
/// hold line breaks; empty, it is no note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct SupplierCreation {
    pub name: String,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub note: Option<String>,
}

/// What changes a supplier: only the fields given change, and a note given as `null`, or empty, is
/// removed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct SupplierChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
}

/// The supplier that has the name, as it is written; absent when it was deleted while the refusal
/// was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct SupplierNameAlreadyUsed {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Named, optional)]
    pub supplier: Option<Named>,
}

/// The offers of a supplier a deletion is refused for, their number written (`2 offres`), and
/// what to do of them first, agreeing with their number (`Supprime-les d'abord depuis la page de
/// leur article`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInUse {
    pub offers: Vec<OfferOfSupplier>,
    pub offers_shown: String,
    pub removal_shown: String,
}

/// An offer of a supplier, with its article and its pack: `pack` as a person knows it, `packShown`
/// as a screen writes it (`plaque de 1 kg`, or its size alone), `packSize` the quantity it is sold
/// in, `packName` `null` when the pack has no name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferOfSupplier {
    pub offer_id: String,
    pub article_id: String,
    pub article_name: String,
    pub pack: String,
    pub pack_shown: String,
    pub pack_size: Quantity,
    pub pack_name: Option<String>,
}
