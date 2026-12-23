//! The requests to validate (CPT-16.11): asked by the tools of the connector (`ask_request_inner`,
//! which no window calls), listed on top of Activité with their count, accepted and refused by the
//! person; every sentence of a request written here, for its line and for the journal.

use std::collections::HashMap;
use std::fmt::Display;

use chrono::{DateTime, Utc};
use comptoir_journal::{
    ActorKey, ChangeAction, ChangeJournalReading, ListChangesPorts, ListedChange, ObjectName,
    ValueAsked, WriteId, WriteReading, read_listed_writes,
};
use comptoir_kernel::{
    BEFORE_A_COLON, Refusal, StationTime, said_day_beside, shown_count, shown_number,
};
use comptoir_purchasing::{ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, SUPPLIER_OBJECT_KIND};
use comptoir_recipes::RecipeReading;
use comptoir_requests::{
    AcceptRequestPorts, AskRequestPorts, AskRequestRequest, Asked, AskedPrice,
    DecideRequestRequest, Decided, JournalObject, Request, RequestId, RequestOutcome,
    RequestReading, RequestState, RequestStateKind, accept_request, ask_request, list_requests,
    list_waiting_requests, refuse_request,
};
use serde_json::Value;
use uuid::Uuid;

use super::articles::failed;
use super::input::{typed_amount, typed_date};
use super::journal::actor_of;
use super::journal_said::{names_shown, others_shown};
use super::request_reading::{FiguresOfTheLines, figures_of_the_lines};
use super::requested::{
    DELETABLE_KINDS, FORECAST_CHARGE_CHANGE_KIND, FORECAST_SCENARIO_CHANGE_KIND,
    OperationsOfTheRequests, SqlitePurchasingPorts, owner_of_a_change,
};
use super::undo::changed_since_said;
use crate::contract::{
    ErrorDto, PageOfRequests, RequestAsked, RequestAsks, RequestDecided, RequestDecisionWritten,
    RequestPageAsked, RequestQuery, RequestStateShown, RequestWithItsDecision, ShownRequest,
    ShownRequests, sentence_of,
};
use crate::journal::JournalPorts;
use crate::journal_to_read::OBJECT_NAMINGS;
use crate::profitability::{FullCostsPorts, VenueReadings};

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

/// What a tool of the connector answers beside a request it asked: nothing changed yet, the
/// request waiting for a person in Activité, who accepts or refuses it.
pub fn request_waiting_said() -> String {
    format!(
        "Rien n'est encore chang\u{E9}{BEFORE_A_COLON} la demande attend qu'une personne la valide dans Activit\u{E9}."
    )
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
        RequestAsked::Dose { article_id, dose } => Asked::Dose {
            article_id,
            dose: serde_json::to_value(dose)
                .unwrap_or_else(|e| panic!("A dose typed is written as JSON: {e}")),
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
        RequestOutcome::NotAnAssistant => ErrorDto::NotAnAssistant {
            message,
            data: said("Seul un assistant demande\u{A0}: une personne modifie elle-m\u{EA}me."),
        },
        RequestOutcome::NotAPerson => ErrorDto::NotAPerson {
            message,
            data: said("Seule une personne valide ou refuse une demande."),
        },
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

/// What `accept_request` and `refuse_request` refuse with, each refusal said in French: the
/// refusal of the operation too, which `not_decided` gives as its command refuses, kept beside
/// what the screen says of it (`operation_refused`), whatever its kind: an operation answers
/// `database` or `invalid_input` as its own lasting refusal (a sale no longer there, a price list
/// refused), while a failure of the stores leaves before any refusal, unwrapped.
fn decision_refused(
    refusal: Refusal<RequestOutcome<ErrorDto>>,
    changed: Option<String>,
    dosing: bool,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match not_decided(refusal, changed) {
        refused @ (ErrorDto::NotAnAssistant { .. }
        | ErrorDto::NotAPerson { .. }
        | ErrorDto::UnknownRequest { .. }
        | ErrorDto::NoLongerWaiting { .. }
        | ErrorDto::ChangedSince { .. }) => refused,
        refused => ErrorDto::OperationRefused {
            message,
            data: crate::contract::OperationNotAccepted {
                said: operation_refused_said(&refused, Refused::Now, dosing),
                refused: Box::new(refused),
            },
        },
    }
}

/// When the operation of a request is refused: at the acceptance, or were it accepted now, as
/// its inspector says it before the person answers.
#[derive(Clone, Copy)]
pub(super) enum Refused {
    Now,
    WouldBe,
}

/// Why the operation of a request is refused, as the row and the inspector of the request say it,
/// before the request can only be refused: what keeps a recipe or an article from its deletion,
/// or an article from a change of its dose (`dosing`), named; any other refusal in one sentence,
/// in the mood `when` gives.
pub(super) fn operation_refused_said(refused: &ErrorDto, when: Refused, dosing: bool) -> String {
    let why = match refused {
        ErrorDto::ArticleSold { data, .. } if dosing => format!(
            "Cet article ne peut pas changer de dosage tant qu'il est vendu sur {}.",
            data.channels_shown
        ),
        ErrorDto::RecipeSold { data, .. } => format!(
            "Cette recette ne peut pas \u{EA}tre supprim\u{E9}e tant qu'elle est vendue sur {}.",
            data.channels_shown
        ),
        ErrorDto::RecipeInUse { data, .. } => format!(
            "Cette recette ne peut pas \u{EA}tre supprim\u{E9}e tant qu'elle est utilis\u{E9}e dans {}.",
            data.uses_shown
        ),
        ErrorDto::ArticleSold { data, .. } => format!(
            "Cet article ne peut pas \u{EA}tre supprim\u{E9} tant qu'il est vendu sur {}.",
            data.channels_shown
        ),
        _ => match when {
            Refused::Now => "Son op\u{E9}ration est refus\u{E9}e maintenant.".to_string(),
            Refused::WouldBe => "Son op\u{E9}ration serait refus\u{E9}e maintenant.".to_string(),
        },
    };
    format!("{why} {ONLY_REFUSED}")
}

/// The requests of the states the query gives, the waiting ones when it gives none, the waiting
/// ones the earliest asked first, then the decided ones the latest decided first, each said as its
/// line says it from the entry of its asking, and the count of the requests waiting, written as
/// the toolbar says it. As many reads whatever the number of
/// requests: the requests, the waiting ones when the states asked leave them out, the writes of every
/// asking with their names (one read, then one per level of names), the articles of every
/// offer the prices name (two), and the figures of the lines (CPT-16.17): the recipes with their
/// components once, the channels with their sales once.
pub async fn list_requests_inner<R, J, P, RR, I, A, V, E>(
    requests: &R,
    journal: &JournalPorts<'_, J>,
    costs: &FullCostsPorts<'_, P, RR, I, A, V, E>,
    query: RequestQuery,
) -> Result<ShownRequests, ErrorDto>
where
    R: RequestReading,
    R::Error: Display,
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: comptoir_purchasing::ArticleReading<Error = E>,
    RR: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (listed, waiting) = requests_and_waiting(requests, &query.states).await?;
    let shown = requests_shown(journal, costs, &listed).await?;
    let waiting_count =
        u64::try_from(waiting).expect("requests are asked one by one: far fewer than 2^64");
    Ok(ShownRequests {
        count_shown: requests_to_validate_said(waiting),
        waiting_shown: shown_number(waiting_count),
        requests: shown,
    })
}

/// A page of the requests of the states asked, the waiting ones when it asks none, in the order
/// of `list_requests`, each as its line on top of Activité says it, the words
/// `list_requests_inner` gives it,
/// with who decided it and when, read from the entry of its decision; the count of the requests
/// waiting as the toolbar says it, and how many requests the states hold (CPT-16.5): what the tool
/// `list_requests` of the connector answers. As many reads whatever the number of requests: those
/// of `list_requests_inner` for the requests of the page alone, and the decisions of the page in
/// one read when one of them is decided.
pub async fn list_requests_of_a_page_inner<R, J, P, RR, I, A, V, E>(
    requests: &R,
    journal: &JournalPorts<'_, J>,
    costs: &FullCostsPorts<'_, P, RR, I, A, V, E>,
    asked: RequestPageAsked,
) -> Result<PageOfRequests, ErrorDto>
where
    R: RequestReading,
    R::Error: Display,
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: comptoir_purchasing::ArticleReading<Error = E>,
    RR: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (listed, waiting) = requests_and_waiting(requests, &asked.states).await?;
    let total = listed.len();
    let page: Vec<Request> = listed
        .into_iter()
        .skip(asked.skipped)
        .take(asked.count)
        .collect();
    let shown = requests_shown(journal, costs, &page).await?;
    let decided = decisions_of(journal, &page).await?;
    Ok(PageOfRequests {
        count_shown: requests_to_validate_said(waiting),
        requests: shown
            .into_iter()
            .zip(decided)
            .map(|(request, decided)| RequestWithItsDecision { request, decided })
            .collect(),
        total,
    })
}

/// The requests of the states asked, the waiting ones when none is, in the order of
/// `list_requests` (the waiting ones the earliest asked first, then the decided ones the latest
/// decided first), and how many requests wait: counted among those listed when the waiting ones
/// are among them, read apart otherwise. One read, two when the states asked leave out the
/// waiting ones.
async fn requests_and_waiting<R>(
    requests: &R,
    states: &[RequestStateShown],
) -> Result<(Vec<Request>, usize), ErrorDto>
where
    R: RequestReading,
    R::Error: Display,
{
    let kinds: Vec<RequestStateKind> = states.iter().map(|state| kind_of(*state)).collect();
    let listed = list_requests(requests, &kinds)
        .await
        .map_err(ErrorDto::database)?;
    let waiting = if kinds.is_empty() || kinds.contains(&RequestStateKind::Waiting) {
        listed.iter().filter(|request| request.is_waiting()).count()
    } else {
        list_waiting_requests(requests)
            .await
            .map_err(ErrorDto::database)?
            .len()
    };
    Ok((listed, waiting))
}

/// Who decided each request and when, in their order, `None` for one waiting: the person of the
/// entry of its decision, the latest entry of a request, a change, read in one read for the
/// requests decided, none when every request waits; its time, that of the request. A latest entry
/// that is not a change, or none, is a broken journal: a database error.
pub(super) async fn decisions_of<J>(
    journal: &JournalPorts<'_, J>,
    requests: &[Request],
) -> Result<Vec<Option<RequestDecided>>, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let decided: Vec<String> = requests
        .iter()
        .filter(|request| !request.is_waiting())
        .map(|request| request.id.to_string())
        .collect();
    let entries = if decided.is_empty() {
        Vec::new()
    } else {
        journal
            .journal
            .latest_entries_of_the_objects(comptoir_requests::REQUEST_OBJECT_KIND, &decided)
            .await
            .map_err(ErrorDto::database)?
    };
    requests
        .iter()
        .map(|request| {
            let at = match request.state {
                RequestState::Waiting => return Ok(None),
                RequestState::Accepted { at, .. } | RequestState::Refused { at } => at,
            };
            let id = request.id.to_string();
            let entry = entries
                .iter()
                .find(|recorded| {
                    recorded.entry.object_id() == id
                        && recorded.entry.action() == ChangeAction::Changed
                })
                .ok_or_else(|| {
                    ErrorDto::database("the decision of a request is not in the journal")
                })?;
            let actor = ActorKey::of(entry.entry.actor(), entry.entry.station());
            let at_the_station = journal.station_time.at_the_station(at);
            Ok(Some(RequestDecided {
                actor: actor_of(&actor, journal),
                day: at_the_station.day.to_string(),
                time: at_the_station.time.format("%H:%M").to_string(),
                decided_at: at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            }))
        })
        .collect()
}

/// The request of the identifier as its line on top of Activit\u{E9} says it, the words
/// `list_requests_inner` gives it, read with the same reads: what a tool of the connector answers
/// beside a request it asked (CPT-16.3). A request none has is refused `unknown_request`.
pub async fn request_line_inner<R, J, P, RR, I, A, V, E>(
    requests: &R,
    journal: &JournalPorts<'_, J>,
    costs: &FullCostsPorts<'_, P, RR, I, A, V, E>,
    id: &str,
) -> Result<ShownRequest, ErrorDto>
where
    R: RequestReading,
    R::Error: Display,
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: comptoir_purchasing::ArticleReading<Error = E>,
    RR: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let unknown = || {
        let refusal = Refusal {
            outcome: RequestOutcome::UnknownRequest,
            message: format!("no request has the identifier {id}"),
        };
        not_decided(refusal, None)
    };
    let request_id = Uuid::parse_str(id).map_err(|_| unknown())?;
    let found = requests
        .find_request(RequestId::from(request_id))
        .await
        .map_err(ErrorDto::database)?;
    let request = found.ok_or_else(unknown)?;
    let mut shown = requests_shown(journal, costs, &[request]).await?;
    shown.pop().ok_or_else(unknown)
}

/// The requests as their lines say them, each from the entry of its asking, in their order.
async fn requests_shown<J, P, RR, I, A, V, E>(
    journal: &JournalPorts<'_, J>,
    costs: &FullCostsPorts<'_, P, RR, I, A, V, E>,
    listed: &[Request],
) -> Result<Vec<ShownRequest>, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: comptoir_purchasing::ArticleReading<Error = E>,
    RR: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let writes: Vec<WriteId> = listed.iter().map(|request| request.asked_in).collect();
    let ports = ListChangesPorts {
        journal: journal.journal,
        namings: OBJECT_NAMINGS,
        station_time: journal.station_time,
    };
    let mut askings: HashMap<WriteId, ListedChange> = read_listed_writes(ports, &writes)
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .map(|asking| (asking.write, asking))
        .collect();
    let mut told = Vec::with_capacity(listed.len());
    for request in listed {
        let Some(mut asking) = askings.remove(&request.asked_in) else {
            return Err(ErrorDto::database(
                "the write of an asking is not in the journal",
            ));
        };
        named_with_its_owner(journal, request, &mut asking.object_names).await?;
        let of_the_asking = told_of(&asking);
        told.push((request, asking, of_the_asking));
    }
    let mut offers: Vec<String> = Vec::new();
    for (_, _, of_the_asking) in &told {
        for offer in &of_the_asking.prices {
            if !offers.contains(offer) {
                offers.push(offer.clone());
            }
        }
    }
    let articles: HashMap<String, String> = offers
        .iter()
        .cloned()
        .zip(articles_of_offers(journal, &offers).await?)
        .collect();
    let of_the_lines: Vec<&Request> = listed.iter().collect();
    let figures = figures_of_the_lines(costs, &of_the_lines).await?;
    Ok(told
        .into_iter()
        .map(|(request, asking, of_the_asking)| {
            request_shown(
                journal,
                request,
                asking,
                &of_the_asking,
                &articles,
                &figures,
            )
        })
        .collect())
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

/// What the entry of an asking says is asked.
pub(super) fn told_of(asking: &ListedChange) -> AskedTold {
    AskedTold::of(|field| {
        asking
            .entry
            .fields()
            .iter()
            .find(|change| change.name() == field)
            .and_then(|change| change.after().cloned())
    })
}

/// The names of the asking of the removal of a change of a charge or of a scenario of the forecast,
/// which has no entry of its own, given the name of the charge or the scenario it belongs to, as
/// the journal holds it now: the object its operation changed when the request was checked
/// (CPT-27.34). Any other request keeps its names.
pub(super) async fn named_with_its_owner<J>(
    journal: &JournalPorts<'_, J>,
    request: &Request,
    names: &mut Vec<ObjectName>,
) -> Result<(), ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let Asked::Deletion { object } = &request.asks else {
        return Ok(());
    };
    let Some(kind) = owner_of_a_change(&object.kind) else {
        return Ok(());
    };
    let Some(owner) = request.objects.iter().find(|other| other.kind == kind) else {
        return Ok(());
    };
    let asked = [ValueAsked {
        object_kind: owner.kind.clone(),
        object_id: owner.id.clone(),
        field: "name".to_string(),
        at_or_before: i64::MAX,
    }];
    let read = journal
        .journal
        .entry_values_at(&asked)
        .await
        .map_err(ErrorDto::database)?;
    let name = match read.into_iter().next().flatten() {
        Some(Value::String(name)) => Some(name),
        _ => None,
    };
    names.push(ObjectName {
        kind: owner.kind.clone(),
        id: owner.id.clone(),
        name,
    });
    Ok(())
}

/// A request as its line says it, its names read from the entry of its asking as they were then,
/// the articles of the offers of prices from `articles`.
fn request_shown<J>(
    journal: &JournalPorts<'_, J>,
    request: &Request,
    asking: ListedChange,
    told: &AskedTold,
    articles: &HashMap<String, String>,
    figures: &FiguresOfTheLines,
) -> ShownRequest {
    let ListedChange {
        actor,
        object_names,
        at_the_station,
        ..
    } = asking;
    let said = request_said(told, &object_names);
    let held = held_said(
        journal.station_time,
        request,
        told,
        &object_names,
        articles,
        figures,
    );
    let asked_when = when_said(journal.station_time, request.asked_at);
    let asked = format!("Demand\u{E9} {asked_when}.");
    ShownRequest {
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
            Asked::Dose { .. } => RequestAsks::Dose,
        },
        actor: actor_of(&actor, journal),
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
    }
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
/// object of a deletion, the offers of the prices, and the name of a recipe written
/// whole.
pub(super) struct AskedTold {
    pub(super) asks: String,
    pub(super) object_kind: Option<String>,
    pub(super) prices: Vec<String>,
    pub(super) recipe_name: Option<String>,
}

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
/// article merged; the article dosed again.
pub(super) fn request_said(told: &AskedTold, names: &[ObjectName]) -> RequestSaid {
    let said = |verb: &str, infinitive: String, noun: Option<&str>, object: String| {
        // "de" elided before a vowel, as French writes it: "demande d'arrêter de vendre".
        let of = if infinitive.starts_with(['a', 'e', 'i', 'o', 'u', '\u{E9}']) {
            format!("d'{infinitive}")
        } else {
            format!("de {infinitive}")
        };
        let asked = match noun {
            Some(noun) => format!("{verb} {of} {noun}"),
            None => format!("{verb} {of}"),
        };
        RequestSaid {
            asked,
            refused: format!("a refus\u{E9} {of}"),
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
        "dose" => {
            let article = names_shown(ARTICLE_OBJECT_KIND, names).name;
            said("propose", "doser".to_string(), None, article)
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
        "forecast-sale" => ("supprimer", Some("la vente"), shown.name),
        "forecast-charge" => ("supprimer", Some("la charge"), shown.name),
        "forecast-staff-member" => ("retirer", Some("du personnel"), shown.name),
        "forecast-investment" => ("supprimer", Some("l'investissement"), shown.name),
        "forecast-financing" => ("supprimer", Some("le financement"), shown.name),
        "forecast-scenario" => ("supprimer", Some("le sc\u{E9}nario"), shown.name),
        FORECAST_CHARGE_CHANGE_KIND => match owner_named(names, "forecast-charge") {
            Some(charge) => ("retirer une \u{E9}volution de", None, charge),
            None => (
                "retirer une \u{E9}volution d'une",
                None,
                "charge".to_string(),
            ),
        },
        FORECAST_SCENARIO_CHANGE_KIND => match owner_named(names, "forecast-scenario") {
            Some(scenario) => ("retirer un changement de", None, scenario),
            None => (
                "retirer un changement d'un",
                None,
                "sc\u{E9}nario".to_string(),
            ),
        },
        _ => ("supprimer", None, "un objet".to_string()),
    }
}

/// The name of the owner of a change removed, among the names of its asking, when the journal
/// held one.
fn owner_named(names: &[ObjectName], kind: &str) -> Option<String> {
    names
        .iter()
        .find(|named| named.kind == kind)
        .and_then(|named| named.name.clone())
}

/// What a request holds, said before the time it was asked: what a deletion deletes with its
/// object, counted by kind (`5 composants, 3 étapes.`); the articles of the prices, three named
/// and the others counted, and their day (`Sucre, oeufs, thé vert et 3 autres, à partir du 1er
/// déc.`); the components, the new articles and the steps of a recipe; the article a merge keeps;
/// the unit a change of dose asks (`en pièces.`).
fn held_said(
    station_time: &dyn StationTime,
    request: &Request,
    told: &AskedTold,
    names: &[ObjectName],
    articles_of_the_offers: &HashMap<String, String>,
    figures: &FiguresOfTheLines,
) -> Option<String> {
    if let Some(said) = figures.of_a_deletion(request) {
        return Some(said);
    }
    match &request.asks {
        Asked::Deletion { object } => {
            let mut others: Vec<(String, u64)> = Vec::new();
            // A change removed takes nothing with it: its charge or its scenario stays.
            let taken = owner_of_a_change(&object.kind).is_none();
            for other in (request.objects.iter()).filter(|other| taken && *other != object) {
                match others.iter_mut().find(|(kind, _)| *kind == other.kind) {
                    Some((_, count)) => *count += 1,
                    None => others.push((other.kind.clone(), 1)),
                }
            }
            others_shown(&others)
        }
        Asked::SupplierPrices { day, .. } => {
            let articles: Vec<String> = told
                .prices
                .iter()
                .map(|offer| {
                    articles_of_the_offers
                        .get(offer)
                        .cloned()
                        .unwrap_or_else(|| "sans nom".to_string())
                })
                .collect();
            let today = station_time.today();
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
            let components = counted(lines.len());
            let articles = counted(figures.new_articles(request).unwrap_or_default());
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
            Some(match figures.recipes_repointed(request) {
                None | Some(0) => format!("dans {kept}."),
                Some(count) => {
                    let count = u64::try_from(count).unwrap_or(u64::MAX);
                    let repointed =
                        shown_count(count, "recette repoint\u{E9}e", "recettes repoint\u{E9}es");
                    format!("dans {kept}, {repointed}.")
                }
            })
        }
        Asked::Dose { dose, .. } => Some(super::doses::unit_of_a_dose_asked(dose).map_or_else(
            || "dans une autre unit\u{E9}.".to_string(),
            |unit| format!("en {}.", super::doses::units_said(unit)),
        )),
    }
}

/// A name with its first letter in lower case, as a sentence says it after another.
fn in_lower_case_first(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// How many names a list of names says before it counts the others.
const NAMED_BEFORE_THE_OTHERS: usize = 3;

/// Names said in a sentence, the first three, then the others counted, the names after the first
/// in lower case, as `Activite-demandes` writes them: `Sucre semoule, oeufs entiers liquides, thé
/// vert en vrac et 3 autres`, `Sucre et oeufs`.
fn names_with_the_others(names: &[String]) -> String {
    let names: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(at, name)| {
            if at == 0 {
                name.clone()
            } else {
                in_lower_case_first(name)
            }
        })
        .collect();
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
    if offers.is_empty() {
        return Ok(Vec::new());
    }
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

/// What a request that a later change made stale says after the change.
pub(super) const ONLY_REFUSED: &str = "La demande ne peut plus qu'\u{EA}tre refus\u{E9}e.";

/// Accepts the waiting request that has the identifier, for the person of the ports: its operation
/// runs through the use case of its context, in the same unit as the request accepted, so that
/// both are kept or neither. Refused, with nothing written and the request still waiting, when a
/// later write changed one of its objects since it was asked, said by the journal (`Pâte sucrée
/// (copie) a changé depuis, à 15:42. La demande ne peut plus qu'être refusée.`), or when its
/// operation refuses, as its command refuses; refused when it is decided already or unknown.
/// Gives the write that journaled the acceptance.
pub async fn accept_request_inner<J>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    id: Uuid,
) -> Result<RequestDecisionWritten, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    let operations = OperationsOfTheRequests { purchasing };
    let owned = crate::undo::owned();
    let ports = AcceptRequestPorts {
        writes: purchasing.unit,
        operations: &operations,
        owned: &owned,
    };
    let request = DecideRequestRequest {
        request: RequestId::from(id),
        actor: purchasing.actor.clone(),
    };
    let refusal = match accept_request(ports, request).await.map_err(failed)? {
        Ok(decided) => return Ok(written(&decided)),
        Err(refusal) => refusal,
    };
    let changed = match &refusal.outcome {
        RequestOutcome::ChangedSince(later) => {
            Some(changed_since_said(journal, later, ONLY_REFUSED).await?)
        }
        _ => None,
    };
    // Only a refusal of the operation is said by what it asks.
    let dosing = match &refusal.outcome {
        RequestOutcome::Operation(_) => purchasing
            .unit
            .find_request(RequestId::from(id))
            .await
            .map_err(ErrorDto::database)?
            .is_some_and(|request| matches!(request.asks, Asked::Dose { .. })),
        _ => false,
    };
    Err(decision_refused(refusal, changed, dosing))
}

/// The write that journaled a decision, as the line of the journal names it.
fn written(decided: &Decided) -> RequestDecisionWritten {
    RequestDecisionWritten {
        write: decided.write.to_string(),
    }
}

/// Refuses the waiting request that has the identifier, for the person of the ports: nothing is
/// written but its state. Refused when it is decided already or unknown. Gives the write that
/// journaled the refusal.
pub async fn refuse_request_inner(
    purchasing: &SqlitePurchasingPorts<'_>,
    id: Uuid,
) -> Result<RequestDecisionWritten, ErrorDto> {
    let request = DecideRequestRequest {
        request: RequestId::from(id),
        actor: purchasing.actor.clone(),
    };
    match refuse_request::<_, ErrorDto>(purchasing.unit, request)
        .await
        .map_err(failed)?
    {
        Ok(decided) => Ok(written(&decided)),
        Err(refusal) => Err(decision_refused(refusal, None, false)),
    }
}

/// The Tauri commands of the requests, each its operation on the database of the application; no
/// window asks a request.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, RequestDecisionWritten, RequestQuery, ShownRequests};
    use crate::journal::Journal;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The requests of the states asked, the waiting ones when none is, the waiting ones
    /// the earliest asked first, then the decided ones the latest decided first, each as its line
    /// says it, and the count of those waiting.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_requests(
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        query: RequestQuery,
    ) -> Result<ShownRequests, ErrorDto> {
        let journal = journal.ports().await?;
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_requests_inner(purchasing.unit, &journal, &costs, query).await
    }

    /// Accepts a waiting request: its operation and the request accepted, in one unit.
    #[tauri::command]
    #[specta::specta]
    pub async fn accept_request(
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<RequestDecisionWritten, ErrorDto> {
        let journal = journal.ports().await?;
        super::accept_request_inner(&purchasing.ports().await, &journal, id).await
    }

    /// Refuses a waiting request: nothing changes but its state.
    #[tauri::command]
    #[specta::specta]
    pub async fn refuse_request(
        purchasing: State<'_, Purchasing>,
        id: Uuid,
    ) -> Result<RequestDecisionWritten, ErrorDto> {
        super::refuse_request_inner(&purchasing.ports().await, id).await
    }
}

/// What the journal says of the requests a page of it holds: the values of each request as the
/// journal holds them now, read in one read. An asking is never a line of the day, the journal's
/// read leaves it out (`ChangeEntry::is_an_asking`): a request waiting shows only under `À
/// valider`, and one decided is said by its decision's line, a refusal or an acceptance, with the
/// assistant that asked.
pub(super) struct RequestsOfAPage {
    values: HashMap<(String, &'static str), Value>,
}

/// The fields of a request the journal's lines read: those of its asking.
const FIELDS_READ: [&str; 6] = [
    "asks",
    "objectKind",
    "prices",
    "recipe",
    "askedBy",
    "askedAt",
];

/// A change of the journal as the page says it when a request is part of it: the verb, the object
/// and the detail of an asking or a refusal; for an acceptance, the detail opened by who asked.
pub(super) enum RequestLine {
    /// A refusal, of the request of the identifier.
    Said {
        request: String,
        verb: String,
        object: String,
        detail: Option<String>,
    },
    /// The write of an acceptance, told by its operation: `Demandé par Assistant exemple à 15:40.`
    Accepted { asked: String },
}

impl RequestsOfAPage {
    /// The requests of the changes, each read once.
    pub(super) async fn of<J>(
        journal: &JournalPorts<'_, J>,
        changes: &[ListedChange],
    ) -> Result<Self, ErrorDto>
    where
        J: ChangeJournalReading,
        <J as ChangeJournalReading>::Error: Display,
    {
        let mut ids: Vec<String> = Vec::new();
        for change in changes {
            let told = std::iter::once(&change.entry);
            let all = change.entries.iter().map(|listed| &listed.entry);
            for entry in told.chain(all) {
                let id = entry.object_id().to_string();
                if entry.object_kind() == comptoir_requests::REQUEST_OBJECT_KIND
                    && !ids.contains(&id)
                {
                    ids.push(id);
                }
            }
        }
        let keys: Vec<(String, &'static str)> = ids
            .iter()
            .flat_map(|id| FIELDS_READ.iter().map(move |field| (id.clone(), *field)))
            .collect();
        if keys.is_empty() {
            return Ok(Self {
                values: HashMap::new(),
            });
        }
        let asked: Vec<ValueAsked> = keys
            .iter()
            .map(|(id, field)| ValueAsked {
                object_kind: comptoir_requests::REQUEST_OBJECT_KIND.to_string(),
                object_id: id.clone(),
                field: (*field).to_string(),
                at_or_before: i64::MAX,
            })
            .collect();
        let read = journal
            .journal
            .entry_values_at(&asked)
            .await
            .map_err(ErrorDto::database)?;
        let values = keys
            .into_iter()
            .zip(read)
            .filter_map(|(key, value)| value.map(|value| (key, value)))
            .collect();
        Ok(Self { values })
    }

    fn value(&self, id: &str, field: &'static str) -> Option<Value> {
        self.values.get(&(id.to_string(), field)).cloned()
    }

    /// What the page says of a change a request is part of; nothing for any other.
    pub(super) fn line_of(
        &self,
        change: &ListedChange,
        station_time: &dyn StationTime,
    ) -> Option<RequestLine> {
        let entry = &change.entry;
        if entry.object_kind() == comptoir_requests::REQUEST_OBJECT_KIND {
            if entry.is_an_asking() {
                // The journal's read leaves an asking out; none reaches a page.
                return None;
            }
            let id = entry.object_id();
            let told = AskedTold::of(|field| {
                FIELDS_READ
                    .iter()
                    .find(|read| **read == field)
                    .and_then(|read| self.value(id, read))
            });
            let said = request_said(&told, &change.object_names);
            return Some(RequestLine::Said {
                request: id.to_string(),
                verb: said.refused,
                object: said.object,
                detail: Some(format!(
                    "{} Rien n'a chang\u{E9}.",
                    self.asked_by(id, station_time)
                )),
            });
        }
        let decision = change.entries.iter().find(|listed| {
            listed.entry.object_kind() == comptoir_requests::REQUEST_OBJECT_KIND
                && listed.entry.action() == comptoir_journal::ChangeAction::Changed
        })?;
        Some(RequestLine::Accepted {
            asked: self.asked_by(decision.entry.object_id(), station_time),
        })
    }

    /// Who asked the request and when, as the line of its decision says it: `Demandé par
    /// Assistant exemple à 15:40.`
    fn asked_by(&self, id: &str, station_time: &dyn StationTime) -> String {
        let by = self.value(id, "askedBy");
        let by = by
            .as_ref()
            .and_then(Value::as_str)
            .unwrap_or("un assistant");
        let at = self
            .value(id, "askedAt")
            .and_then(|at| at.as_str().and_then(|at| at.parse::<DateTime<Utc>>().ok()));
        match at {
            Some(at) => format!("Demand\u{E9} par {by} {}.", when_said(station_time, at)),
            None => format!("Demand\u{E9} par {by}."),
        }
    }
}

#[cfg(test)]
mod tests {
    use comptoir_journal::ObjectName;

    use super::{AskedTold, names_with_the_others, request_said};

    fn named(kind: &str, name: &str) -> ObjectName {
        ObjectName {
            kind: kind.to_string(),
            id: format!("{kind}-1"),
            name: Some(name.to_string()),
        }
    }

    fn deletion_of(kind: &str) -> AskedTold {
        AskedTold {
            asks: "deletion".to_string(),
            object_kind: Some(kind.to_string()),
            prices: Vec::new(),
            recipe_name: None,
        }
    }

    /// The sale of a recipe on a channel is said by both, "de" elided before the vowel of its
    /// verb, in the asking and in the refusal.
    #[test]
    fn a_sale_is_said_by_its_product_and_its_channel_de_elided() {
        let names = [
            named("channel", "Salon de th\u{E9}"),
            named("recipe", "Financier exemple"),
        ];

        let said = request_said(&deletion_of("sale"), &names);

        assert_eq!(said.asked, "demande d'arr\u{EA}ter de vendre");
        assert_eq!(said.refused, "a refus\u{E9} d'arr\u{EA}ter de vendre");
        assert_eq!(said.object, "Financier exemple sur Salon de th\u{E9}");
    }

    /// A kind with a name of its own says its noun when asked, not when refused; a component is
    /// said by its recipe.
    #[test]
    fn the_noun_of_a_kind_is_said_when_asked_and_left_out_when_refused() {
        let recipe = request_said(&deletion_of("recipe"), &[named("recipe", "Flan exemple")]);
        let component = request_said(
            &deletion_of("recipe-component"),
            &[
                named("recipe", "Flan exemple"),
                named("article", "Lait exemple"),
            ],
        );

        assert_eq!(
            (recipe.asked.as_str(), recipe.refused.as_str()),
            (
                "demande de supprimer la recette",
                "a refus\u{E9} de supprimer"
            )
        );
        assert_eq!(
            (component.asked.as_str(), component.object.as_str()),
            ("demande de retirer un composant de", "Flan exemple")
        );
    }

    /// Three names are said, the others counted, the names after the first in lower case.
    #[test]
    fn names_past_the_third_are_counted() {
        let names = |count: usize| {
            (1..=count)
                .map(|place| format!("Article {place}"))
                .collect::<Vec<_>>()
        };

        assert_eq!(names_with_the_others(&names(2)), "Article 1 et article 2");
        assert_eq!(
            names_with_the_others(&names(3)),
            "Article 1, article 2 et article 3"
        );
        assert_eq!(
            names_with_the_others(&names(4)),
            "Article 1, article 2, article 3 et 1 autre"
        );
        let accented = [
            "\u{C9}chalote exemple".to_string(),
            "\u{C9}pinard exemple".to_string(),
        ];
        assert_eq!(
            names_with_the_others(&accented),
            "\u{C9}chalote exemple et \u{E9}pinard exemple"
        );
    }
}
