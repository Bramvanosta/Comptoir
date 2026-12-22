//! The wire types of the change journal, in the shape of the JSON of the routes they replace
//! (`journal-schemas.ts` of the Node server, removed in CPT-05.9), but for the actor: there is no
//! account, so an actor is told apart by its kind, the person at a station, an assistant on a
//! station with the name it declared, or the system with its name; and the journal holds no
//! secret, so a field is only its values.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;

use super::reading::present;

/// Which page of the journal is asked: the entries of one actor when `actor` is given, after the
/// page whose `next` is given as `after`, both opaque, given back as a page gave them; and only the
/// writes one of whose objects is named, at its entry, by a name that holds `search`, whatever its
/// accents, its ligatures and its case, when it is given and holds more than spaces.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct JournalQuery {
    /// The key of an actor, as a change or the actors give it in `actor.key`.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub actor: Option<String>,
    /// The mark of the next page, as a page gives it in `next`.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub after: Option<String>,
    /// The text searched in the names the journal held, as a person types it.
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub search: Option<String>,
}

/// A page of the journal: fifty changes at most, one per write, the latest first, today and
/// yesterday at the station, which the changes are grouped under, and the mark of the next page,
/// `null` on the last.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct JournalPage {
    pub today: String,
    pub yesterday: String,
    pub changes: Vec<JournalChange>,
    pub next: Option<String>,
}

/// One write of the journal, told by one of its entries (the deletion it recorded last, otherwise
/// its first): when, by whom, what was done to which object, named as it was then, its fields with
/// their values, and where its write started, `null` for a write from nowhere else; the identifier
/// of the write (`write`) and every entry of it, the one it is told by included, in the order of
/// their recording (`entries`). `day` and `time` (`14:12`) are those of the station when the change
/// was made; `happenedAt` the instant, in UTC.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JournalChange {
    pub id: String,
    pub write: String,
    pub happened_at: String,
    pub day: String,
    pub time: String,
    pub actor: JournalActor,
    pub action: JournalAction,
    pub object: JournalObject,
    pub fields: Vec<JournalField>,
    pub source: Option<JournalSource>,
    pub entries: Vec<JournalEntry>,
    /// The write this one undoes, when it is an undo, `null` otherwise.
    pub undoes: Option<String>,
    /// The write that undid this one, while that undo is in effect, `null` for a write that
    /// stands.
    pub undone_by: Option<String>,
}

/// One entry of a write: what was done to which object, named as it was then, and its fields with
/// their values.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct JournalEntry {
    pub id: String,
    pub action: JournalAction,
    pub object: JournalObject,
    pub fields: Vec<JournalField>,
}

/// Where the write of an entry started: `photo` for a recipe created from a draft read from a
/// photo of its sheet, `invoice` for the recording of an invoice and its undo (CPT-29.17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum JournalSource {
    Photo,
    Invoice,
}

impl JournalSource {
    /// The source of the write on the wire.
    pub fn of(source: comptoir_journal::Source) -> Self {
        match source {
            comptoir_journal::Source::Photo => Self::Photo,
            comptoir_journal::Source::Invoice => Self::Invoice,
        }
    }
}

/// Who made a change, told apart by its kind, with the key that lists its changes alone. The
/// person and an assistant act on a station, named by its identifier; the system is one actor on
/// every station.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JournalActor {
    /// The person at a station, named as a change says it: `Ce poste`, `Import du 20 déc.`.
    #[serde(rename_all = "camelCase")]
    Person {
        key: String,
        station: String,
        name_shown: String,
    },
    /// An assistant on a station: the name it declared, as it was then, and the one screens say.
    #[serde(rename_all = "camelCase")]
    Assistant {
        key: String,
        name: String,
        station: String,
        name_shown: String,
    },
    /// The system, named after what acted, and that name as a change says it in French
    /// (`Ouverture` for `opening`), the name itself for one the core does not know.
    #[serde(rename_all = "camelCase")]
    System {
        key: String,
        name: String,
        name_shown: String,
    },
}

/// What happened to the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum JournalAction {
    Created,
    Changed,
    Deleted,
}

/// The object of a change, with what names it as it was at the time of the change: itself when it
/// has a name of its own, otherwise the objects it refers to; empty when nothing names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct JournalObject {
    pub kind: String,
    pub id: String,
    pub names: Vec<JournalObjectName>,
}

/// An object and its name at the time of the change, `null` when no entry until then held it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct JournalObjectName {
    pub kind: String,
    pub id: String,
    pub name: Option<String>,
}

/// A field with its values as the journal keeps them, in the JSON form of the field: none before
/// for a created object, none after for a deleted one; a value may be `null`.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct JournalField {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = JsonValue, optional)]
    pub before: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = JsonValue, optional)]
    pub after: Option<Value>,
}

/// A page of the journal as the Activité page shows it: its changes, one per write, grouped by
/// their day at the station, the latest first, the mark of the next page, `null` on the last, and, on a page asked
/// after a mark that holds changes, how many it adds, written: `3 modifications de plus.`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownJournalPage {
    pub days: Vec<ShownJournalDay>,
    pub next: Option<String>,
    pub added_shown: Option<String>,
}

/// The changes of one day at the station, in the order of the page, under the day written:
/// `Aujourd'hui`, `Hier` or `28 nov. 2026`. `continued` when the day goes on from the last day of
/// the page before, whose changes these follow: only the first day of a page can be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownJournalDay {
    pub heading_shown: String,
    pub continued: bool,
    pub changes: Vec<ShownJournalChange>,
}

/// One change, a write, as the page says it, told by one of its entries (`id`, the deletion it
/// recorded last, otherwise its first) and named by `write`: who, the sentence of the catalog
/// chosen by `said` and the action, the names it says, each written (`sans nom` for one no entry
/// named), what changed, written whole (`Crème citron : 550 g devient 600 g.`), opened by where
/// its write started (`Depuis une photo.`) and closed by the other objects of the write counted
/// by kind (`8 composants, 5 étapes.`), `null` when nothing is said of it, and its time at the
/// station (`14:12`); `happenedAt` the instant, in UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownJournalChange {
    pub id: String,
    pub write: String,
    pub happened_at: String,
    pub time: String,
    pub actor: JournalActor,
    pub action: JournalAction,
    pub said: JournalSaid,
    pub names_shown: JournalNamesShown,
    pub detail_shown: Option<String>,
    /// The verb of a change of a request, written by the core, which the page says instead of
    /// the catalog's: `demande de supprimer la recette`, `a refusé de supprimer`; `null` for any
    /// other change (CPT-16.11).
    pub verb_shown: Option<String>,
    /// The request a refusal refuses, which its line opens in the inspector of the request;
    /// `null` for any other change (CPT-16.21).
    pub request: Option<String>,
    /// The write this one undoes, when it is an undo: the page says it "a annulé un changement
    /// de" its object; `null` otherwise.
    pub undoes: Option<String>,
    /// The write that undid this one, while that undo is in effect: the page tags it "Annulé" and
    /// offers to bring it back; `null` for a write that stands.
    pub undone_by: Option<String>,
}

/// Which sentences of the catalog say a change, by the kind of its object: `other` for a kind the
/// journal does not tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum JournalSaid {
    Article,
    Supplier,
    Offer,
    Variant,
    PurchasePrice,
    Recipe,
    Component,
    Step,
    Category,
    Venue,
    FixedCharge,
    FixedChargeAmount,
    TargetHourlyRate,
    ProductionHours,
    Appliance,
    KwhPrice,
    Channel,
    Sale,
    SalePackaging,
    /// A request of an assistant, its asking or its refusal, said by `verbShown` (CPT-16.11).
    Request,
    /// An invoice, recorded or put back to review (CPT-29.17), named by its number.
    Invoice,
    /// The forecast, started or changed (CPT-27.21), named by nothing: a station keeps one.
    Forecast,
    /// A sale of the forecast, named by its name (CPT-27.21).
    ForecastSale,
    /// A charge of the forecast, named by its name (CPT-27.22).
    ForecastCharge,
    /// A person of the staff of the forecast, named by their name (CPT-27.22).
    ForecastStaffMember,
    /// An investment of the forecast, named by its name (CPT-27.32).
    ForecastInvestment,
    /// A loan or an aid of the forecast, named by its name (CPT-27.32).
    ForecastFinancing,
    /// A scenario of the forecast, named by its name (CPT-27.24).
    ForecastScenario,
    Other,
}

/// The names the sentence of a change says, as they were then, each written: the object itself (a
/// dated value of a setting by its day, `1er nov. 2026`), the article and the supplier it refers
/// to, the recipe a component or a step belongs to, what a component is (its article or the recipe
/// it nests), the fixed charge an amount belongs to, and the channel and the product a sale or a
/// packaging is of, the article a packaging is then; `sans nom` for one no entry named, `sans
/// numéro` for an invoice without a number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct JournalNamesShown {
    pub name: String,
    pub article: String,
    pub supplier: String,
    pub recipe: String,
    pub component: String,
    pub charge: String,
    pub channel: String,
    pub product: String,
}

/// Every actor of the journal once, the one whose latest entry was recorded last first, each with
/// its count and its hue; and the number of every write, written (`9`), the count of the chip that
/// keeps every actor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JournalActors {
    pub actors: Vec<CountedActor>,
    pub count_shown: String,
}

/// An actor of the journal with the number of its writes written (`5`) and the hue of its badge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CountedActor {
    pub actor: JournalActor,
    pub count_shown: String,
    pub hue: ActorHue,
}

/// The hue of the badge of an actor: `slate` for the person at any station, the station's name
/// telling two apart, `blue` for an assistant, `grey` for the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ActorHue {
    Slate,
    Blue,
    Grey,
}

/// A value of the journal as TypeScript reads it: any JSON. The answers carry `serde_json::Value`,
/// whose own description specta refuses to export (its whole numbers may exceed a `number`); this
/// type only describes it, and is never made. It derives `Serialize` only for `#[serde(untagged)]`,
/// the attribute specta reads, which no derive but serde's may carry.
#[derive(Serialize, Type)]
#[serde(untagged)]
#[expect(dead_code, reason = "the description of a value, never made")]
pub enum JsonValue {
    Null,
    Boolean(bool),
    // Any number: a `number` of TypeScript, which specta writes `number | null` for an `f64`.
    Number(i32),
    Text(String),
    List(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}
