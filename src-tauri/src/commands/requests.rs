//! The requests to validate (CPT-16.11): asked by the tools of the connector (`ask_request_inner`,
//! which no window calls), listed on top of Activité with their count, accepted and refused by the
//! person; every sentence of a request written here, for its line and for the journal.

use std::collections::HashMap;
use std::fmt::Display;

use chrono::{DateTime, Utc};
use comptoir_journal::{ChangeJournalReading, ListedChange, ObjectName, ValueAsked, WriteReading};
use comptoir_kernel::{Refusal, StationTime, said_day_beside, shown_count};
use comptoir_purchasing::{ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, SUPPLIER_OBJECT_KIND};
use comptoir_requests::{
    AskRequestPorts, AskRequestRequest, Asked, AskedPrice, JournalObject, Request, RequestOutcome,
    RequestReading, RequestStateKind, ask_request, list_requests, list_waiting_requests,
};
use serde_json::Value;

use super::articles::failed;
use super::input::{typed_amount, typed_date};
use super::journal::actor_of;
use super::journal_said::{names_shown, others_shown};
use super::requested::{DELETABLE_KINDS, OperationsOfTheRequests, SqlitePurchasingPorts};
use super::undo::listed_write;
use crate::contract::{
    ErrorDto, RequestAsked, RequestAsks, RequestQuery, RequestStateShown, ShownRequest,
    ShownRequests, sentence_of,
};
use crate::journal::JournalPorts;

/// Asks a request for the assistant of the ports: what it asks read as the tools send it, its
/// operation checked by its own rules in a unit that keeps nothing, then the request kept waiting.
/// Gives the identifier of the request, or the refusal of its operation as its command refuses
/// it, or `not_an_assistant` for a person.
pub async fn ask_request_inner(
    ports: &SqlitePurchasingPorts<'_>,
    asked: RequestAsked,
) -> Result<String, ErrorDto> {
    let asks = asked_of(asked, ports.station_time)?;
    let operations = OperationsOfTheRequests { purchasing: ports };
    let asking = AskRequestPorts {
        writes: ports.unit,
        ids: ports.ids,
        operations: &operations,
    };
    let request = AskRequestRequest {
        asks,
        actor: ports.actor.clone(),
    };
    match ask_request(asking, request).await.map_err(failed)? {
        Ok(request) => Ok(request.id.to_string()),
        Err(refusal) => Err(not_decided(refusal, None)),
    }
}

/// What the tools send, read: a deletion of a kind a request deletes, the day of the prices
/// against today at the venue and each amount as it was typed, refused on its field.
fn asked_of(asked: RequestAsked, station_time: &dyn StationTime) -> Result<Asked, ErrorDto> {
    Ok(match asked {
        RequestAsked::Deletion {
            object_kind,
            object_id,
        } => {
            if !DELETABLE_KINDS.contains(&object_kind.as_str()) {
                let message = format!("no deletion is asked of an object of kind {object_kind}");
                return Err(ErrorDto::invalid_input("objectKind", &message));
            }
            Asked::Deletion {
                object: JournalObject {
                    kind: object_kind,
                    id: object_id.to_string(),
                },
            }
        }
        RequestAsked::SupplierPrices {
            supplier_id,
            day,
            prices,
        } => {
            let day = typed_date("day", &day, &station_time.today())?;
            let prices = prices
                .iter()
                .enumerate()
                .map(|(place, price)| {
                    let field = format!("prices.{place}.amount");
                    Ok(AskedPrice {
                        offer_id: price.offer_id,
                        amount: typed_amount(&field, &price.amount)?,
                    })
                })
                .collect::<Result<Vec<_>, ErrorDto>>()?;
            Asked::SupplierPrices {
                supplier_id,
                day,
                prices,
            }
        }
        RequestAsked::WholeRecipe { recipe } => Asked::WholeRecipe { recipe },
        RequestAsked::Merge {
            merged_article_id,
            kept_article_id,
            preferred_offer_id,
        } => Asked::Merge {
            merged_article_id,
            kept_article_id,
            preferred_offer_id,
        },
    })
}

/// What `accept_request` and `refuse_request` refuse with, said in French; a later change, by the
/// sentence `changed` gives.
pub(super) fn not_decided(
    refusal: Refusal<RequestOutcome<ErrorDto>>,
    changed: Option<String>,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let said = |said: &str| crate::contract::RequestNotDecided {
        said: said.to_string(),
    };
    match refusal.outcome {
        RequestOutcome::NotAnAssistant => ErrorDto::NotAnAssistant { message },
        RequestOutcome::NotAPerson => ErrorDto::NotAPerson { message },
        RequestOutcome::UnknownRequest => ErrorDto::UnknownRequest {
            message,
            data: said("Cette demande n'existe pas."),
        },
        RequestOutcome::NoLongerWaiting => ErrorDto::NoLongerWaiting {
            message,
            data: said("Cette demande a d\u{E9}j\u{E0} \u{E9}t\u{E9} valid\u{E9}e ou refus\u{E9}e."),
        },
        RequestOutcome::ChangedSince(_) => ErrorDto::ChangedSince {
            message,
            data: said(&changed.unwrap_or_else(|| {
                "Ce qu'elle demande a chang\u{E9} depuis. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
                    .to_string()
            })),
        },
        RequestOutcome::Operation(refused) => refused,
    }
}

/// The requests of the states the query gives, the waiting ones when it gives none, the latest
/// asked first, each said as its line says it from the entry of its asking, and the count of the
/// requests waiting, written as the toolbar says it.
pub async fn list_requests_inner<R, J>(
    requests: &R,
    journal: &JournalPorts<'_, J>,
    query: RequestQuery,
) -> Result<ShownRequests, ErrorDto>
where
    R: RequestReading,
    R::Error: Display,
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    let states: Vec<RequestStateKind> = query.states.iter().map(|state| kind_of(*state)).collect();
    let listed = list_requests(requests, &states)
        .await
        .map_err(ErrorDto::database)?;
    let waiting = if states.is_empty() {
        listed.len()
    } else {
        list_waiting_requests(requests)
            .await
            .map_err(ErrorDto::database)?
            .len()
    };
    let mut shown = Vec::with_capacity(listed.len());
    for request in &listed {
        shown.push(request_shown(journal, request).await?);
    }
    Ok(ShownRequests {
        count_shown: requests_to_validate_said(waiting),
        requests: shown,
    })
}

fn kind_of(state: RequestStateShown) -> RequestStateKind {
    match state {
        RequestStateShown::Waiting => RequestStateKind::Waiting,
        RequestStateShown::Accepted => RequestStateKind::Accepted,
        RequestStateShown::Refused => RequestStateKind::Refused,
    }
}

/// The count of the requests waiting as the toolbar of Activité says it: `3 demandes à valider`,
/// `1 demande à valider`, `Aucune demande à valider`.
pub fn requests_to_validate_said(count: usize) -> String {
    if count == 0 {
        return "Aucune demande \u{E0} valider".to_string();
    }
    let count = u64::try_from(count).expect("requests are asked one by one: far fewer than 2^64");
    format!(
        "{} \u{E0} valider",
        shown_count(count, "demande", "demandes")
    )
}

/// A request as its line says it, its names read from the entry of its asking as they were then.
async fn request_shown<J>(
    journal: &JournalPorts<'_, J>,
    request: &Request,
) -> Result<ShownRequest, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    let Some(asking) = listed_write(journal, request.asked_in).await? else {
        return Err(ErrorDto::database(
            "the write of an asking is not in the journal",
        ));
    };
    let ListedChange {
        entry,
        actor,
        object_names,
        at_the_station,
        ..
    } = asking;
    let told = AskedTold::of(|field| {
        entry
            .fields()
            .iter()
            .find(|change| change.name() == field)
            .and_then(|change| change.after().cloned())
    });
    let said = request_said(&told, &object_names);
    let held = held_said(journal, request, &told, &object_names).await?;
    let asked_when = when_said(journal.station_time, request.asked_at);
    let asked = format!("Demand\u{E9} {asked_when}.");
    Ok(ShownRequest {
        id: request.id.to_string(),
        state: match request.state.kind() {
            RequestStateKind::Waiting => RequestStateShown::Waiting,
            RequestStateKind::Accepted => RequestStateShown::Accepted,
            RequestStateKind::Refused => RequestStateShown::Refused,
        },
        asks: match &request.asks {
            Asked::Deletion { .. } => RequestAsks::Deletion,
            Asked::SupplierPrices { .. } => RequestAsks::SupplierPrices,
            Asked::WholeRecipe { .. } => RequestAsks::WholeRecipe,
            Asked::Merge { .. } => RequestAsks::Merge,
        },
        actor: actor_of(&actor, journal.station, &journal.assistant_names),
        verb_shown: said.asked,
        object_shown: said.object,
        detail_shown: match held {
            Some(held) => format!("{held} {asked}"),
            None => asked,
        },
        time: at_the_station.time.format("%H:%M").to_string(),
        asked_at: request
            .asked_at
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
    })
}

/// When an instant was at the venue, as a sentence says it beside today: `à 15:40`, `le 30 nov. à
/// 15:40` on another day.
pub(super) fn when_said(station_time: &dyn StationTime, instant: DateTime<Utc>) -> String {
    let at = station_time.at_the_station(instant);
    let today = station_time.today();
    let time = at.time.format("%H:%M");
    if at.day == today {
        format!("\u{E0} {time}")
    } else {
        format!("le {} \u{E0} {time}", said_day_beside(&at.day, &today))
    }
}

/// What the entry of an asking says is asked, read from its fields: what it asks, the kind of the
/// object of a deletion, the number of the prices, their day, and the name of a recipe written
/// whole.
pub(super) struct AskedTold {
    pub(super) asks: String,
    pub(super) object_kind: Option<String>,
    pub(super) prices: Vec<String>,
    pub(super) day: Option<String>,
    pub(super) recipe_name: Option<String>,
}

/// The fields of the entry of an asking the sentences of a request read.
pub(super) const TOLD_FIELDS: [&str; 5] = ["asks", "objectKind", "prices", "day", "recipe"];

impl AskedTold {
    /// What is asked, from the value each field of the asking has.
    pub(super) fn of(value_of: impl Fn(&str) -> Option<Value>) -> Self {
        let text = |field: &str| match value_of(field) {
            Some(Value::String(text)) => Some(text),
            _ => None,
        };
        let prices = match value_of("prices") {
            Some(Value::Array(prices)) => prices
                .iter()
                .filter_map(|price| price.get("offerId").and_then(Value::as_str))
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        };
        let recipe_name = value_of("recipe").and_then(|recipe| {
            recipe
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        Self {
            asks: text("asks").unwrap_or_default(),
            object_kind: text("objectKind"),
            prices,
            day: text("day"),
            recipe_name,
        }
    }
}

/// A request as a sentence says it: the verb of the asking (`demande de supprimer la recette`),
/// that of its refusal (`a refusé de supprimer`), and its object (`Pâte sucrée (copie)`).
pub(super) struct RequestSaid {
    pub(super) asked: String,
    pub(super) refused: String,
    pub(super) object: String,
}

/// What a request asks as its sentences say it, its object named from the names of the entry of
/// its asking: the object of a deletion, as the journal names it; the supplier of prices; the
/// article merged.
pub(super) fn request_said(told: &AskedTold, names: &[ObjectName]) -> RequestSaid {
    let said = |verb: &str, infinitive: String, noun: Option<&str>, object: String| {
        let asked = match noun {
            Some(noun) => format!("{verb} de {infinitive} {noun}"),
            None => format!("{verb} de {infinitive}"),
        };
        RequestSaid {
            asked,
            refused: format!("a refus\u{E9} de {infinitive}"),
            object,
        }
    };
    match told.asks.as_str() {
        "deletion" => {
            let kind = told.object_kind.as_deref().unwrap_or_default();
            let (infinitive, noun, object) = deletion_said(kind, names);
            said("demande", infinitive.to_string(), noun, object)
        }
        "supplier-prices" => {
            let count = u64::try_from(told.prices.len()).unwrap_or(u64::MAX);
            let supplier = names_shown(SUPPLIER_OBJECT_KIND, names).supplier;
            let infinitive = format!("changer {} de", shown_count(count, "prix", "prix"));
            said("propose", infinitive, None, supplier)
        }
        "whole-recipe" => {
            let name = told
                .recipe_name
                .clone()
                .unwrap_or_else(|| "sans nom".to_string());
            said("propose", "cr\u{E9}er la recette".to_string(), None, name)
        }
        _ => {
            let merged = names
                .first()
                .and_then(|named| named.name.clone())
                .unwrap_or_else(|| "sans nom".to_string());
            said("propose", "fusionner".to_string(), None, merged)
        }
    }
}

/// The deletion of an object of a kind as a sentence says it: its infinitive, the noun of the kind
/// the asking says after it and the refusal leaves out (`supprimer` `la recette`), and its object;
/// an object without a name of its own by what it belongs to (`retirer un composant de` `Tarte
/// fine aux pommes`).
fn deletion_said(kind: &str, names: &[ObjectName]) -> (&'static str, Option<&'static str>, String) {
    let shown = names_shown(kind, names);
    let at = |article: &str, supplier: &str| format!("{article} chez {supplier}");
    let on = |product: &str, channel: &str| format!("{product} sur {channel}");
    match kind {
        "recipe" => ("supprimer", Some("la recette"), shown.name),
        "article" => ("supprimer", Some("l'article"), shown.name),
        "supplier" => ("supprimer", Some("le fournisseur"), shown.name),
        "channel" => ("supprimer", Some("le canal"), shown.name),
        "appliance" => ("supprimer", Some("l'appareil"), shown.name),
        "fixed-charge" => ("supprimer", Some("la charge fixe"), shown.name),
        "offer" => (
            "supprimer une offre de",
            None,
            at(&shown.article, &shown.supplier),
        ),
        "variant" => ("supprimer une variante de", None, shown.article),
        "purchase-price" => (
            "retirer un prix de",
            None,
            at(&shown.article, &shown.supplier),
        ),
        "recipe-component" => ("retirer un composant de", None, shown.recipe),
        "recipe-step" => ("retirer une \u{E9}tape de", None, shown.recipe),
        "fixed-charge-amount" => ("retirer un montant de", None, shown.charge),
        "target-hourly-rate" => ("retirer le taux horaire cible du", None, shown.name),
        "production-hours" => (
            "retirer la saisie des heures de production du",
            None,
            shown.name,
        ),
        "kwh-price" => ("retirer le prix du kWh du", None, shown.name),
        "sale" => (
            "arr\u{EA}ter de vendre",
            None,
            on(&shown.product, &shown.channel),
        ),
        "sale-packaging" => (
            "retirer un emballage de",
            None,
            on(&shown.product, &shown.channel),
        ),
        _ => ("supprimer", None, "un objet".to_string()),
    }
}

/// What a request holds, said before the time it was asked: what a deletion deletes with its
/// object, counted by kind (`5 composants, 3 étapes.`); the articles of the prices, three named
/// and the others counted, and their day (`Sucre, Oeufs, Thé vert et 3 autres, à partir du 1er
/// déc.`); the components, the new articles and the steps of a recipe; the article a merge keeps.
async fn held_said<J>(
    journal: &JournalPorts<'_, J>,
    request: &Request,
    told: &AskedTold,
    names: &[ObjectName],
) -> Result<Option<String>, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    Ok(match &request.asks {
        Asked::Deletion { object } => {
            let mut others: Vec<(String, u64)> = Vec::new();
            for other in request.objects.iter().filter(|other| *other != object) {
                match others.iter_mut().find(|(kind, _)| *kind == other.kind) {
                    Some((_, count)) => *count += 1,
                    None => others.push((other.kind.clone(), 1)),
                }
            }
            others_shown(&others)
        }
        Asked::SupplierPrices { day, .. } => {
            let articles = articles_of_offers(journal, &told.prices).await?;
            let today = journal.station_time.today();
            let named = names_with_the_others(&articles);
            // A day said with its month shortened ends the sentence with its own full stop.
            let from = said_day_beside(day, &today);
            let end = if from.ends_with('.') { "" } else { "." };
            Some(format!("{named}, \u{E0} partir du {from}{end}"))
        }
        Asked::WholeRecipe { recipe } => {
            let counted = |count: usize| u64::try_from(count).unwrap_or(u64::MAX);
            let of = |field: &str| recipe.get(field).and_then(Value::as_array);
            let lines = of("lines").map_or(&[][..], Vec::as_slice);
            let new = lines.iter().filter(|line| {
                line.pointer("/content/kind").and_then(Value::as_str) == Some(NEW_INGREDIENT)
            });
            let components = counted(lines.len());
            let articles = counted(new.count());
            let steps = counted(of("steps").map_or(0, Vec::len));
            let mut held = shown_count(components, "composant", "composants");
            if articles > 0 {
                let new = shown_count(articles, "nouvel article", "nouveaux articles");
                held = format!("{held} dont {new}");
            }
            Some(format!(
                "{held}, {}.",
                shown_count(steps, "\u{E9}tape", "\u{E9}tapes")
            ))
        }
        Asked::Merge { .. } => {
            let kept = names
                .get(1)
                .and_then(|named| named.name.clone())
                .unwrap_or_else(|| "sans nom".to_string());
            Some(format!("dans {kept}."))
        }
    })
}

/// The kind of a line of a recipe written whole that creates its article, as `DraftLineKept`
/// writes it.
const NEW_INGREDIENT: &str = "new_ingredient";

/// How many names a list of names says before it counts the others.
const NAMED_BEFORE_THE_OTHERS: usize = 3;

/// Names said in a sentence, the first three, then the others counted: `Sucre, Oeufs, Thé vert et
/// 3 autres`, `Sucre et Oeufs`.
fn names_with_the_others(names: &[String]) -> String {
    match names.len() {
        0 => "aucun article".to_string(),
        1 => names[0].clone(),
        count if count <= NAMED_BEFORE_THE_OTHERS => {
            format!("{} et {}", names[..count - 1].join(", "), names[count - 1])
        }
        count => {
            let others = u64::try_from(count - NAMED_BEFORE_THE_OTHERS).unwrap_or(u64::MAX);
            format!(
                "{} et {}",
                names[..NAMED_BEFORE_THE_OTHERS].join(", "),
                shown_count(others, "autre", "autres")
            )
        }
    }
}

/// The names of the articles of offers, in the order of the offers, as the journal holds them
/// now: two reads, the articles of the offers, then their names.
async fn articles_of_offers<J>(
    journal: &JournalPorts<'_, J>,
    offers: &[String],
) -> Result<Vec<String>, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let latest = |kind: &str, id: &str, field: &str| ValueAsked {
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        field: field.to_string(),
        at_or_before: i64::MAX,
    };
    let asked: Vec<ValueAsked> = offers
        .iter()
        .map(|offer| latest(OFFER_OBJECT_KIND, offer, "articleId"))
        .collect();
    let articles = journal
        .journal
        .entry_values_at(&asked)
        .await
        .map_err(ErrorDto::database)?;
    let ids: Vec<Option<String>> = articles
        .into_iter()
        .map(|article| article.and_then(|id| id.as_str().map(str::to_string)))
        .collect();
    let asked: Vec<ValueAsked> = ids
        .iter()
        .flatten()
        .map(|article| latest(ARTICLE_OBJECT_KIND, article, "name"))
        .collect();
    let named = journal
        .journal
        .entry_values_at(&asked)
        .await
        .map_err(ErrorDto::database)?;
    let by_id: HashMap<&String, Option<Value>> = ids.iter().flatten().zip(named).collect();
    Ok(ids
        .iter()
        .map(|id| {
            id.as_ref()
                .and_then(|id| by_id.get(id).cloned().flatten())
                .and_then(|name| name.as_str().map(str::to_string))
                .unwrap_or_else(|| "sans nom".to_string())
        })
        .collect())
}
