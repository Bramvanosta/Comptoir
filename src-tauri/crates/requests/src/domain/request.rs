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

/// The word of the glossary for a request, as the change journal names it.
pub const REQUEST_OBJECT_KIND: &str = "request";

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
/// 2026-12-04 and the merge of two articles (CPT-15.14). The rules of each are those of its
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
    /// A recipe written whole, as the tool that asks it sends it (CPT-16.12).
    WholeRecipe { recipe: Value },
    /// The merge of the article `merged` into the article `kept`, which stays (CPT-15.4).
    Merge {
        merged_article_id: Uuid,
        kept_article_id: Uuid,
    },
}

impl Asked {
    /// The word the journal keeps for what is asked.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Deletion { .. } => "deletion",
            Self::SupplierPrices { .. } => "supplier-prices",
            Self::WholeRecipe { .. } => "whole-recipe",
            Self::Merge { .. } => "merge",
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
            } => {
                fields.push(FieldChange::created(
                    "mergedArticleId",
                    json!(merged_article_id.to_string()),
                ));
                fields.push(FieldChange::created(
                    "keptArticleId",
                    json!(kept_article_id.to_string()),
                ));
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
    /// The word the journal keeps for the state.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Accepted { .. } => Decision::Accepted.word(),
            Self::Refused { .. } => Decision::Refused.word(),
        }
    }
}

/// A request to validate: who asked it, the name the assistant declared, on which station, when,
/// in which write it was journaled, what it asks, the objects its operation wrote when it was
/// checked, and its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: RequestId,
    /// The name the assistant declared, such as `Assistant exemple`.
    pub asked_by: String,
    pub station: StationId,
    pub asked_at: DateTime<Utc>,
    /// The write that journaled the asking: an entry recorded after it about one of `objects`
    /// changed the request's objects since it was asked.
    pub asked_in: WriteId,
    pub asks: Asked,
    /// The objects the operation wrote when it was checked, at the asking, each once.
    pub objects: Vec<JournalObject>,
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

    /// The latest of `later`, entries recorded after the request was asked, that is about one of
    /// its objects (`is_about`), as the change that makes the request stale; none when none is.
    /// `later` may hold entries about other objects, which are left out.
    pub fn changed_since(&self, later: &[RecordedEntry], owned: &[OwnedBy]) -> Option<LaterChange> {
        let latest = later
            .iter()
            .filter(|recorded| self.is_about(&recorded.entry, owned))
            .max_by_key(|recorded| recorded.recording_number)?;
        let entry = &latest.entry;
        Some(LaterChange {
            write: entry.write().unwrap_or(WriteId::new(entry.id())),
            object_kind: entry.object_kind().to_string(),
            object_id: entry.object_id().to_string(),
            happened_at: entry.happened_at(),
        })
    }

    /// Whether `entry` is about one of the objects of the request: an entry of one of them, or
    /// one of a kind of `owned` that names one of them by its field, before or after, such as a
    /// component added to a recipe whose deletion is asked.
    pub fn is_about(&self, entry: &ChangeEntry, owned: &[OwnedBy]) -> bool {
        self.objects.iter().any(|object| {
            let same = object.kind == entry.object_kind() && object.id == entry.object_id();
            same || names_as_its_owner(entry, &object.id, owned)
        })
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

/// The objects of the entries an operation recorded, each once, in the order of their first
/// entry.
pub fn objects_of<'a>(written: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<JournalObject> {
    let mut objects: Vec<JournalObject> = Vec::new();
    for (kind, id) in written {
        if !objects
            .iter()
            .any(|kept| kept.kind == kind && kept.id == id)
        {
            objects.push(JournalObject {
                kind: kind.to_string(),
                id: id.to_string(),
            });
        }
    }
    objects
}
