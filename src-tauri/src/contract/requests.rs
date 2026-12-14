//! The wire types of the requests to validate (CPT-16.11): what an assistant asks, as the tools of
//! the connector send it, the requests as Activité lists them, every text written by the core, and
//! the refusals of a request and of the prices of a supplier.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use uuid::Uuid;

use super::journal::JournalActor;

/// What an assistant asks, as a tool of the connector sends it to `ask_request_inner`, which no
/// window calls: the deletion or the removal of an object by the kind the journal names it with
/// (`recipe`, `recipe-component`, `fixed-charge-amount`…) and its identifier; the prices of offers
/// of one supplier from one day, each amount as it was typed; a recipe written whole, as a draft
/// kept is written (`DraftCreation`); the merge of an article into another, with the offer the
/// kept article prefers after it when the assistant chose one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(
    tag = "asks",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum RequestAsked {
    Deletion {
        object_kind: String,
        object_id: Uuid,
    },
    SupplierPrices {
        supplier_id: Uuid,
        day: String,
        prices: Vec<AskedPriceTyped>,
    },
    WholeRecipe {
        recipe: Value,
    },
    Merge {
        merged_article_id: Uuid,
        kept_article_id: Uuid,
        #[serde(default)]
        preferred_offer_id: Option<Uuid>,
    },
}

/// A price of the prices of a supplier asked: its offer and the amount of its pack, excluding tax,
/// as it was typed (`14,10`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AskedPriceTyped {
    pub offer_id: Uuid,
    pub amount: String,
}

/// Where a request is: waiting for the person, accepted or refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RequestStateShown {
    Waiting,
    Accepted,
    Refused,
}

/// What a request asks, by its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RequestAsks {
    Deletion,
    SupplierPrices,
    WholeRecipe,
    Merge,
}

/// The requests a list asks: those of the states given, the waiting ones when it gives none.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequestQuery {
    #[serde(default)]
    #[specta(optional)]
    pub states: Vec<RequestStateShown>,
}

/// The requests listed, the latest asked first, and the count of those waiting written as the
/// toolbar of Activité says it (`3 demandes à valider`, `1 demande à valider`, `Aucune demande à
/// valider`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRequests {
    pub count_shown: String,
    pub requests: Vec<ShownRequest>,
}

/// A request as its line says it: the assistant that asked it, the verb of what it asks
/// (`demande de supprimer la recette`, `propose de changer 6 prix de`), its object
/// (`Tarte fine aux pommes`, `Grossiste exemple`), and what it holds with the time it was asked
/// (`5 composants, 4 étapes. Demandé à 15:40.`); its state, what it asks, its time at the station
/// and its instant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRequest {
    pub id: String,
    pub state: RequestStateShown,
    pub asks: RequestAsks,
    pub actor: JournalActor,
    pub verb_shown: String,
    pub object_shown: String,
    pub detail_shown: String,
    pub time: String,
    pub asked_at: String,
}

/// Why a request is not accepted or refused, as the screen says it, written by the core: `Cette
/// demande a déjà été validée ou refusée.`, `Pâte sucrée (copie) a changé depuis, à 15:42. La
/// demande ne peut plus qu'être refusée.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestNotDecided {
    pub said: String,
}

/// Why a price of the prices of a supplier refuses the whole list: an offer none has, an offer of
/// another supplier, an offer that has a price that day already or twice in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PriceOfTheListReason {
    UnknownOffer,
    OfferOfAnotherSupplier,
    DateAlreadyPriced,
}

/// The price that refuses the prices of a supplier: its place in the list, counted from 0, its
/// offer, why, and the sentence the screen says (`Le prix 3 de la liste est refusé : son offre a
/// déjà un prix ce jour-là.`). Nothing of the list is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PriceOfTheListRefused {
    pub place: u32,
    pub offer_id: String,
    pub reason: PriceOfTheListReason,
    pub said: String,
}
