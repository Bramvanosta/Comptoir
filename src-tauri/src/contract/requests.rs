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
/// kept article prefers after it when the assistant chose one; the change of the unit an article
/// is dosed in, as `change_article_dose` is sent it.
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
    Dose {
        article_id: Uuid,
        dose: super::ArticleDoseTyped,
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
    Dose,
}

/// The requests a list asks: those of the states given, the waiting ones when it gives none.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequestQuery {
    #[serde(default)]
    #[specta(optional)]
    pub states: Vec<RequestStateShown>,
}

/// The requests listed, the waiting ones the earliest asked first, then the decided ones the latest
/// decided first, the count of those waiting written as the toolbar of Activité says it (`3
/// demandes à valider`, `1 demande à valider`, `Aucune demande à valider`), and that count alone,
/// written as the heading of "À valider" says it (`3`, `0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRequests {
    pub count_shown: String,
    pub waiting_shown: String,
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

/// Which requests a page of them asks (CPT-16.5), as a tool of the connector reads them: those of
/// the states given, the waiting ones when it gives none, as the window asks them; how many come
/// before the page, and how many it holds at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPageAsked {
    pub states: Vec<RequestStateShown>,
    pub skipped: usize,
    pub count: usize,
}

/// A page of the requests (CPT-16.5): each as its line says it with its decision, the count of the
/// requests waiting written as the toolbar says it, and how many requests the states asked hold
/// across every page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageOfRequests {
    pub count_shown: String,
    pub requests: Vec<RequestWithItsDecision>,
    pub total: usize,
}

/// A request as its line says it, and who decided it and when, `null` while it waits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestWithItsDecision {
    #[serde(flatten)]
    pub request: ShownRequest,
    pub decided: Option<RequestDecided>,
}

/// Who decided a request, a person at a station, its day and its time at the station (`15:42`) and
/// its instant, in UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestDecided {
    pub actor: JournalActor,
    pub day: String,
    pub time: String,
    pub decided_at: String,
}

/// Why a request is not accepted or refused, as the screen says it, written by the core: `Cette
/// demande a déjà été validée ou refusée.`, `Pâte sucrée (copie) a changé depuis, à 15:42. La
/// demande ne peut plus qu'être refusée.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestNotDecided {
    pub said: String,
}

/// A request accepted or refused: the write that journaled its decision, whose line of the journal
/// has it as its `write` (`ShownJournalChange`), so that a screen tells that line from the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestDecisionWritten {
    pub write: String,
}

/// The refusal of the operation of a request at its acceptance, as its command refuses it, and
/// what the screen says of it, written by the core: `Cette recette ne peut pas être supprimée tant
/// qu'elle est vendue sur « Commande » et « Marché ». La demande ne peut plus qu'être refusée.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OperationNotAccepted {
    pub said: String,
    pub refused: Box<super::ErrorDto>,
}

/// Why a price of the prices of a supplier refuses the whole list: an offer none has, an offer of
/// another supplier, an offer that has a price that day already, an offer given twice in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PriceOfTheListReason {
    UnknownOffer,
    OfferOfAnotherSupplier,
    DateAlreadyPriced,
    OfferGivenTwice,
}

/// The price that refuses the prices of a supplier: its place in the list, counted from 0, the path
/// of its offer in the list (`prices.2.offerId`), its offer, why, and the sentence the screen says,
/// counting from 1 (`Le prix 3 de la liste est refusé : son offre a déjà un prix ce jour-là.`).
/// Nothing of the list is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PriceOfTheListRefused {
    pub place: u32,
    pub field: String,
    pub offer_id: String,
    pub reason: PriceOfTheListReason,
    pub said: String,
}

/// A request as its inspector shows it before it is accepted or refused (CPT-16.17), every word
/// and figure written by the core: the icon of its object as the catalogue keys it (`tarte`,
/// `beurre`), none for the prices of a supplier, which the badge of a supplier draws, or for an
/// object gone; its title (`Pâte sucrée (copie)`, `6 prix de Grossiste exemple`) and its subtitle
/// (`Suppression demandée par Assistant exemple à 15:40`), its tags (`Tartes et flans`, `8
/// parts`), what it would change in sections, the sentence under them (`Validée, la suppression
/// s'annule ici.`), none when its sections say it, the words of its button of acceptance
/// (`Supprimer`, `Valider les 6 prix`), none when it can only be refused, and then why
/// (`notAccepted`). Once decided (CPT-16.21), its subtitle says who decided it (`Suppression
/// refusée par ce poste à 15:44`), a section "La demande" who asked it and who decided it, and a
/// request refused what opens its object (`Ouvrir la recette`) while it is there.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownRequestToDecide {
    pub id: String,
    pub state: RequestStateShown,
    pub asks: RequestAsks,
    pub actor: JournalActor,
    pub icon: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub tags: Vec<String>,
    pub sections: Vec<RequestSection>,
    pub footnote: Option<String>,
    pub accept_shown: Option<String>,
    pub not_accepted: Option<RequestNotAccepted>,
    pub opens: Option<RequestOpens>,
}

/// What the inspector of a request refused opens: its words (`Ouvrir la recette`, `Ouvrir les
/// canaux`) and the page, by its kind and the identifier of its object; none for a screen of
/// Rentabilité, which lists its objects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestOpens {
    pub label: String,
    pub kind: RequestObjectOpened,
    pub id: Option<String>,
}

/// The pages the inspector of a request opens: a recipe, an article, a supplier, the screens
/// Canaux, Appareils and Établissement of Rentabilité, or those of Prévisionnel that list the
/// objects of the forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RequestObjectOpened {
    Recipe,
    Article,
    Supplier,
    Channels,
    Appliances,
    Venue,
    ForecastSales,
    ForecastCharges,
    ForecastInvestments,
    ForecastFinancing,
    ForecastScenarios,
}

/// A section of the inspector of a request: its title (`Ce qui part avec elle`, `Les prix`,
/// `Composants`), its meta (`6, dont 2 nouveaux articles`), its lines, its figure (`au moins
/// 0,92 €` `par pièce`) and the sentence under it, each when it has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestSection {
    pub title: String,
    pub meta: Option<String>,
    pub lines: Vec<RequestLine>,
    pub figure: Option<RequestFigure>,
    pub note: Option<String>,
}

/// A line of a section: its label (`Composants`, `Sucre semoule`), its detail (`sac de 10 kg`,
/// `Nouvel article, sans offre`), its value before (`1,35 € / kg`) and its value (`1,41 € / kg`,
/// `4`, `aucune recette`), the icon of what it names, and whether it calls for attention, as a new
/// article without an offer does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestLine {
    pub label: String,
    pub detail: Option<String>,
    pub before: Option<String>,
    pub value: Option<String>,
    pub icon: Option<String>,
    pub warns: bool,
}

/// A figure of a section, its value and its unit apart: `au moins 0,92 €` and `par pièce`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestFigure {
    pub value: String,
    pub unit: String,
}

/// Why a request can only be refused now, as its inspector says it (`Pâte sucrée (copie) a changé
/// depuis, à 15:42. La demande ne peut plus qu'être refusée.`), with the refusal its acceptance
/// would answer.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestNotAccepted {
    pub said: String,
    pub refused: super::ErrorDto,
}
