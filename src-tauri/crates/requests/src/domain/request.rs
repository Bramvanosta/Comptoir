//! A request to validate (CPT-16.2): a write an assistant asks, kept waiting until a person accepts
//! it, which runs its operation, or refuses it, which changes nothing; and what tells that one of
//! its objects changed since it was asked.

use std::fmt;

use chrono::{DateTime, SecondsFormat, Utc};
use comptoir_journal::{
    ChangeAction, ChangeEntry, FieldChange, LaterChange, ObjectChange, OwnedBy, RecordedEntry,
    StationId, WriteId, journaled_ratio,
};
use comptoir_kernel::{Amount, CalendarDay};
use serde_json::{Value, json};
use uuid::Uuid;

/// The word of the glossary for a request, as the change journal names it: the kind the journal
/// knows as asked, whose creation its pages leave out.
pub const REQUEST_OBJECT_KIND: &str = comptoir_journal::ASKED_OBJECT_KIND;

/// The identifier of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(Uuid);

impl RequestId {
    pub fn uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for RequestId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.hyphenated().fmt(f)
    }
}

/// An object as the change journal names it: the kind its context gives it and its identifier.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct JournalObject {
    pub kind: String,
    pub id: String,
}

/// The price of one offer among the prices of a supplier asked together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskedPrice {
    pub offer_id: Uuid,
    /// The amount of the pack, excluding tax.
    pub amount: Amount,
}

/// What a request asks, as data its operation reads when it runs: the requests Bram kept on
/// 2026-12-04, the merge of two articles (CPT-15.14) and the change of the unit an article is
/// dosed in (CPT-6, decided on 2026-12-23). The rules of each are those of its
/// operation, which the app crate composes: nothing here judges them.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    /// The deletion or the removal of one object, by its kind and its identifier.
    Deletion { object: JournalObject },
    /// The prices of offers of one supplier, each from one day.
    SupplierPrices {
        supplier_id: Uuid,
        day: CalendarDay,
        prices: Vec<AskedPrice>,
    },
    /// A recipe written whole, as the tool that asks it sends it, a JSON value its operation reads
    /// (CPT-16.12).
    WholeRecipe { recipe: Value },
    /// The merge of the article `merged` into the article `kept`, which stays, with the offer the
    /// kept article prefers after it when the assistant chose one (CPT-15.4).
    Merge {
        merged_article_id: Uuid,
        kept_article_id: Uuid,
        preferred_offer_id: Option<Uuid>,
    },
    /// The change of the unit the article is dosed in, as the tool that asks it sends it, a JSON
    /// value its operation reads: the unit, the weights and the values typed (CPT-6).
    Dose { article_id: Uuid, dose: Value },
}

impl Asked {
    /// The word the journal keeps for what is asked.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Deletion { .. } => "deletion",
            Self::SupplierPrices { .. } => "supplier-prices",
            Self::WholeRecipe { .. } => "whole-recipe",
            Self::Merge { .. } => "merge",
            Self::Dose { .. } => "dose",
        }
    }

    /// The identifiers of the objects what is asked names, whatever their kinds: the supplier and
    /// each offer of the prices, the two articles of a merge and the offer it prefers, the article
    /// of a change of dose. The object of a deletion is named with its kind (`Request::objects`); a
    /// recipe written whole names its objects through the entries its operation records.
    pub fn named_ids(&self) -> Vec<String> {
        match self {
            Self::Deletion { .. } | Self::WholeRecipe { .. } => Vec::new(),
            Self::SupplierPrices {
                supplier_id,
                prices,
                ..
            } => std::iter::once(*supplier_id)
                .chain(prices.iter().map(|price| price.offer_id))
                .map(|id| id.to_string())
                .collect(),
            Self::Merge {
                merged_article_id,
                kept_article_id,
                preferred_offer_id,
            } => [
                Some(*merged_article_id),
                Some(*kept_article_id),
                *preferred_offer_id,
            ]
            .into_iter()
            .flatten()
            .map(|id| id.to_string())
            .collect(),
            Self::Dose { article_id, .. } => vec![article_id.to_string()],
        }
    }

    /// The fields of the entry of the asking that say what is asked, each with its value.
    fn fields(&self) -> Vec<FieldChange> {
        let mut fields = vec![FieldChange::created("asks", json!(self.word()))];
        match self {
            Self::Deletion { object } => {
                fields.push(FieldChange::created("objectKind", json!(object.kind)));
                fields.push(FieldChange::created("objectId", json!(object.id)));
            }
            Self::SupplierPrices {
                supplier_id,
                day,
                prices,
            } => {
                let prices: Vec<Value> = prices
                    .iter()
                    .map(|price| {
                        json!({
                            "offerId": price.offer_id.to_string(),
                            "amount": journaled_ratio(Some(price.amount.euros())),
                        })
                    })
                    .collect();
                fields.push(FieldChange::created(
                    "supplierId",
                    json!(supplier_id.to_string()),
                ));
                fields.push(FieldChange::created("day", json!(day.to_string())));
                fields.push(FieldChange::created("prices", Value::Array(prices)));
            }
            Self::WholeRecipe { recipe } => {
                fields.push(FieldChange::created("recipe", recipe.clone()));
            }
            Self::Merge {
                merged_article_id,
                kept_article_id,
                preferred_offer_id,
            } => {
                fields.push(FieldChange::created(
                    "mergedArticleId",
                    json!(merged_article_id.to_string()),
                ));
                fields.push(FieldChange::created(
                    "keptArticleId",
                    json!(kept_article_id.to_string()),
                ));
                fields.push(FieldChange::created(
                    "preferredOfferId",
                    preferred_offer_id.map_or(Value::Null, |id| json!(id.to_string())),
                ));
            }
            Self::Dose { article_id, dose } => {
                fields.push(FieldChange::created(
                    "articleId",
                    json!(article_id.to_string()),
                ));
                fields.push(FieldChange::created("dose", dose.clone()));
            }
        }
        fields
    }
}

/// Where a request is: waiting for a person, or decided by one, once and for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestState {
    /// Asked, nothing written yet.
    Waiting,
    /// Accepted by the person at `at`: its operation ran in the write `write`. Undoing that write
    /// later leaves it accepted.
    Accepted { at: DateTime<Utc>, write: WriteId },
    /// Refused by the person at `at`: nothing of it was written.
    Refused { at: DateTime<Utc> },
}

/// Which of its states a request is in, without the time and the write of a decision: what the
/// requests are listed by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestStateKind {
    Waiting,
    Accepted,
    Refused,
}

impl RequestStateKind {
    /// The word the journal and the store keep for the state.
    pub fn word(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Accepted => Decision::Accepted.word(),
            Self::Refused => Decision::Refused.word(),
        }
    }
}

/// The decision a person takes on a waiting request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Decision {
    Accepted,
    Refused,
}

impl Decision {
    /// The word the journal keeps for the state the decision gives.
    pub fn word(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Refused => "refused",
        }
    }
}

impl RequestState {
    /// When it was decided; none while it waits.
    pub fn decided_at(&self) -> Option<DateTime<Utc>> {
        match self {
            Self::Waiting => None,
            Self::Accepted { at, .. } | Self::Refused { at } => Some(*at),
        }
    }

    /// Which state it is, without the time and the write of its decision.
    pub fn kind(&self) -> RequestStateKind {
        match self {
            Self::Waiting => RequestStateKind::Waiting,
            Self::Accepted { .. } => RequestStateKind::Accepted,
            Self::Refused { .. } => RequestStateKind::Refused,
        }
    }

    /// The word the journal keeps for the state.
    pub fn word(&self) -> &'static str {
        self.kind().word()
    }
}

/// A request to validate: who asked it, the name the assistant declared, on which station, when,
/// in which write it was journaled, from which entry of the journal it is checked, what it asks,
/// the objects it is about, and its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: RequestId,
    /// The name the assistant declared, such as `Assistant exemple`.
    pub asked_by: String,
    pub station: StationId,
    pub asked_at: DateTime<Utc>,
    /// The write that journaled the asking.
    pub asked_in: WriteId,
    /// The recording number of the last entry the journal held when the request was checked, in
    /// the unit that ran its operation at the asking, 0 for an empty journal: an entry recorded
    /// after it about one of its objects (`is_about`) changed them since, even one recorded before
    /// the asking was kept.
    pub asked_after: i64,
    pub asks: Asked,
    /// The objects the request is about by their kind and identifier, each once: the object of a
    /// deletion, and those its operation changed or deleted when it was checked (what a deletion
    /// takes with it, the offers a merge moves).
    pub objects: Vec<JournalObject>,
    /// The identifiers what it asks names (`Asked::named_ids`), each once: the objects of these
    /// identifiers whatever their kinds, and those that name one of them as their owner (`OwnedBy`),
    /// are what the request is about, as its `objects` are.
    pub named: Vec<String>,
    /// The identifiers its operation named by a field of an identifier when it was checked, each
    /// once, those it created left out since they are made again at the acceptance: the value of
    /// such a field of an object it created (a recipe's category, a step's appliance) or the value
    /// after of one it changed (a component switched to another article). Only an entry of the
    /// object itself is about the request: another object put in the same category, or on the
    /// same appliance, since is not.
    pub referenced: Vec<String>,
    pub state: RequestState,
}

/// A time as the entries of the requests keep it.
fn journaled_time(time: DateTime<Utc>) -> Value {
    json!(time.to_rfc3339_opts(SecondsFormat::Nanos, true))
}

impl Request {
    pub fn is_waiting(&self) -> bool {
        self.state == RequestState::Waiting
    }

    /// The entry of the asking: the request created waiting, with what it asks.
    pub fn asked(&self) -> ObjectChange {
        let mut fields = vec![FieldChange::created(
            "state",
            json!(RequestState::Waiting.word()),
        )];
        fields.extend(self.asks.fields());
        ObjectChange {
            object_kind: REQUEST_OBJECT_KIND.to_string(),
            object_id: self.id.to_string(),
            action: ChangeAction::Created,
            fields,
        }
    }

    /// The entry of the decision: the request no longer waiting, with the assistant that asked it
    /// and the time it asked, which Activité says ("Demandé par Assistant exemple à 15:40.").
    pub fn decided(&self, decision: Decision) -> ObjectChange {
        let kept = |name: &str, value: Value| FieldChange::changed(name, value.clone(), value);
        ObjectChange {
            object_kind: REQUEST_OBJECT_KIND.to_string(),
            object_id: self.id.to_string(),
            action: ChangeAction::Changed,
            fields: vec![
                FieldChange::changed(
                    "state",
                    json!(RequestState::Waiting.word()),
                    json!(decision.word()),
                ),
                kept("askedBy", json!(self.asked_by)),
                kept("askedAt", journaled_time(self.asked_at)),
            ],
        }
    }

    /// The latest of `later`, the entries recorded after `asked_after` in the order of their
    /// recording, that is about one of the objects of the request (`is_about`) and whose write is
    /// still in effect, as the change that makes the request stale; none when none is. A write and
    /// its undo net out, as `WriteToUndo::undoable` nets them: a write undone no longer counts,
    /// nor does its undo while in effect, and an undo of that undo puts the write back. `later`
    /// may hold entries about other objects, which are left out.
    pub fn changed_since(&self, later: &[RecordedEntry], owned: &[OwnedBy]) -> Option<LaterChange> {
        let write_of = |entry: &ChangeEntry| entry.write().unwrap_or(WriteId::new(entry.id()));
        let mut in_effect: Vec<WriteId> = Vec::new();
        let mut cancelling: Vec<(WriteId, WriteId)> = Vec::new();
        let mut seen: Vec<WriteId> = Vec::new();
        for recorded in later {
            let write = write_of(&recorded.entry);
            if seen.contains(&write) {
                continue;
            }
            seen.push(write);
            match recorded.entry.undoes() {
                Some(undone) if in_effect.contains(&undone) => {
                    in_effect.retain(|standing| *standing != undone);
                    cancelling.push((write, undone));
                }
                Some(undone) if cancelling.iter().any(|(undo, _)| *undo == undone) => {
                    cancelling.retain(|(undo, _)| *undo != undone);
                    in_effect.push(write);
                }
                _ => in_effect.push(write),
            }
        }
        let latest = later
            .iter()
            .filter(|recorded| in_effect.contains(&write_of(&recorded.entry)))
            .filter(|recorded| self.is_about(&recorded.entry, owned))
            .max_by_key(|recorded| recorded.recording_number)?;
        let entry = &latest.entry;
        Some(LaterChange {
            write: write_of(entry),
            object_kind: entry.object_kind().to_string(),
            object_id: entry.object_id().to_string(),
            happened_at: entry.happened_at(),
        })
    }

    /// Whether `entry` is about one of the objects of the request: an entry of one of `objects`,
    /// an entry of an object of an identifier of `named` or `referenced`, whatever its kind, or
    /// one of a kind of `owned` that names one of `objects` or `named` by its field, before or
    /// after, such as a component added to a recipe whose deletion is asked or a price added to an
    /// offer whose price is asked. An object that names one of `referenced` is not: a recipe
    /// created in the category of a recipe written whole is no change of that request.
    pub fn is_about(&self, entry: &ChangeEntry, owned: &[OwnedBy]) -> bool {
        let same = self
            .objects
            .iter()
            .any(|object| object.kind == entry.object_kind() && object.id == entry.object_id());
        let by_id = self
            .named
            .iter()
            .chain(&self.referenced)
            .any(|id| id == entry.object_id());
        let ids = self.objects.iter().map(|object| object.id.as_str());
        let owner = ids
            .chain(self.named.iter().map(String::as_str))
            .any(|id| names_as_its_owner(entry, id, owned));
        same || by_id || owner
    }
}

fn names_as_its_owner(entry: &ChangeEntry, owner: &str, owned: &[OwnedBy]) -> bool {
    owned
        .iter()
        .filter(|owned| owned.object_kind == entry.object_kind())
        .any(|owned| {
            entry.fields().iter().any(|field| {
                field.name() == owned.field
                    && [field.before(), field.after()]
                        .into_iter()
                        .flatten()
                        .any(|value| value.as_str() == Some(owner))
            })
        })
}

/// A field that names an object by its identifier: `offerId`, `articleId`.
const IDENTIFIER_FIELD_SUFFIX: &str = "Id";

/// What a request is about (`Request`): its `objects`, its `named` and its `referenced`
/// identifiers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WhatItIsAbout {
    pub objects: Vec<JournalObject>,
    pub named: Vec<String>,
    pub referenced: Vec<String>,
}

/// What a request is about, read from what it asks and the entries its operation recorded when it
/// was checked.
pub fn what_it_is_about(asks: &Asked, written: &[ChangeEntry]) -> WhatItIsAbout {
    let mut objects: Vec<JournalObject> = Vec::new();
    let mut keep = |kind: &str, id: &str| {
        if !objects
            .iter()
            .any(|kept| kept.kind == kind && kept.id == id)
        {
            objects.push(JournalObject {
                kind: kind.to_string(),
                id: id.to_string(),
            });
        }
    };
    if let Asked::Deletion { object } = asks {
        keep(&object.kind, &object.id);
    }
    let created: Vec<&str> = written
        .iter()
        .filter(|entry| entry.action() == ChangeAction::Created)
        .map(ChangeEntry::object_id)
        .collect();
    let named: Vec<String> = asks.named_ids();
    let mut referenced: Vec<String> = Vec::new();
    for entry in written {
        if entry.action() != ChangeAction::Created {
            keep(entry.object_kind(), entry.object_id());
        }
        let ids = entry
            .fields()
            .iter()
            .filter(|field| field.name().ends_with(IDENTIFIER_FIELD_SUFFIX))
            .filter_map(|field| field.after().and_then(Value::as_str));
        for id in ids {
            let known = named.iter().chain(&referenced).any(|kept| kept == id);
            if !created.contains(&id) && !known {
                referenced.push(id.to_string());
            }
        }
    }
    WhatItIsAbout {
        objects,
        named,
        referenced,
    }
}
