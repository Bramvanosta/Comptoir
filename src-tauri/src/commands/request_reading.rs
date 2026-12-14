//! What a request would change, read before it is accepted or refused (CPT-16.17), as the
//! inspector of a request on Activité shows it (`Activite-demande-suppression`,
//! `Activite-demande-lot`, `Activite-demande-recette`, `Activite-demande-fusion`), and the figures
//! the line of a request says in the list (`Activite-demandes`). Every figure is the core's,
//! computed without keeping anything: what a deletion takes with it is what its operation deleted
//! when the request was checked; the prices of a supplier are costed on the day they start, at
//! another price as the supplier report costs several offers at once (CPT-15.7); a recipe written
//! whole is costed beside the recipes kept; a merge is its preview (`preview_article_merge`).
//! Whether the request would be accepted now is read by accepting it in a unit that keeps nothing
//! (`whether_it_accepts`), as `whether_it_undoes` reads an undo: the stated exception of
//! engineering.md, at the same cost. Every word is written here.

use std::collections::HashMap;
use std::fmt::Display;

use crate::purchasing::SqliteFailure;
use chrono::{DateTime, Utc};
use comptoir_journal::{ChangeJournalReading, ListChangesPorts, WriteReading, read_listed_writes};
use comptoir_kernel::{
    Amount, CalendarDay, Refusal, Sign, StationTime, TimeAtTheStation, UnitPrice,
    folded_for_a_search, joined_in_french, said_day_beside, shown_amount_per_reference_unit,
    shown_by_reference_unit, shown_count, shown_number, shown_quantity, shown_reference_unit,
    shown_unit_price_amount,
};
use comptoir_profitability::{
    self as profitability, ApplianceReading, ArticleToCost, ComponentToCost, CostsAtAnotherPrice,
    FullCostCause, IngredientToCost, MissingItemReason, NestedRecipeToCost, OfferAtAnotherPrice,
    PricesToChange, Product, RecipeAtAnotherPrice, RecipeToCost, SideOfThePricesGiven,
};
use comptoir_purchasing::{
    ArticleReading, ArticleUnitPrice, LastPriceChangePorts, OfferPricesNowAndAfter, OfferReading,
    PurchasePriceReading, list_articles, read_prices_added,
};
use comptoir_recipes::{
    self as recipes, DraftLineOf, IngredientReading, RecipeReading, Step, StepDescription,
    list_recipes,
};
use comptoir_requests::{
    AcceptRequestPorts, Asked, DecideRequestRequest, Request, RequestId, RequestOutcome,
    RequestReading, RequestStateKind, whether_it_accepts,
};
use uuid::Uuid;

use super::articles::failed;
use super::full_costs::{costs_at_another_price, full_cost_of_a_recipe_to_be};
use super::journal::actor_of;
use super::journal_said::{counted_as, said_of};
use super::moves::{ArticleMergeAsked, merge_previewed_with_its_costs};
use super::offer_comparison::{changed, detail_of, per_unit_shown, recipes_counted};
use super::offers::shown_pack;
use super::recipe_draft::{DraftCreationPorts, DraftRead, draft_read, with_its_first_letter};
use super::recipes::batch_shown;
use super::requested::{OperationsOfTheRequests, SqlitePurchasingPorts, whole_recipe_read};
use super::requests::{ONLY_REFUSED, not_decided, request_said, told_of, when_said};
use super::steps::step_totals_said;
use super::supplier_report::type_said;
use super::undo::changed_since_said;
use crate::contract::{
    ErrorDto, JournalActor, Labour, RequestAsks, RequestFigure, RequestLine, RequestNotAccepted,
    RequestSection, RequestStateShown, ShownRequestToDecide,
};
use crate::journal::JournalPorts;
use crate::journal_to_read::OBJECT_NAMINGS;
use crate::profitability::{
    AppliancesById, CostsPorts, FullCostsPorts, VenueReadings, step_to_cost,
};
use crate::recipes::{IngredientsOfPurchasing, as_a_step_reads_it};

/// The kinds of what a deletion of a recipe takes with it.
const COMPONENT: &str = comptoir_recipes::COMPONENT_OBJECT_KIND;
const STEP: &str = comptoir_recipes::STEP_OBJECT_KIND;
const RECIPE: &str = comptoir_recipes::RECIPE_OBJECT_KIND;

/// What a count of nothing says on a line of a deletion.
const NONE: &str = "aucun";

/// What a recipe that holds nothing says where it serves.
const IN_NO_RECIPE: &str = "aucune recette";

/// What a deletion says under what it takes with it.
const DELETION_UNDONE_HERE: &str = "Valid\u{E9}e, la suppression s'annule ici.";

/// What a merge says under what it changes.
const MERGE_UNDONE_HERE: &str = "Valid\u{E9}e, la fusion s'annule ici.";

/// What the prices of a supplier and a recipe written whole say under what they change.
const WHOLE: &str = "Se valide ou se refuse en entier.";

/// What a price that does not exist yet on its day says.
const NO_PRICE: &str = "sans prix";

/// What the operation of a request refused now says, before the request can only be refused.
const REFUSED_NOW: &str = "Son op\u{E9}ration serait refus\u{E9}e maintenant. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e.";

/// The time at the venue on a day other than today, the day the prices of a request start: the
/// costs read on that day read its prices, its settings and its charges.
struct OnTheDay<'a> {
    day: CalendarDay,
    station_time: &'a dyn StationTime,
}

impl StationTime for OnTheDay<'_> {
    fn at_the_station(&self, instant: DateTime<Utc>) -> TimeAtTheStation {
        self.station_time.at_the_station(instant)
    }

    fn today(&self) -> CalendarDay {
        self.day
    }
}

/// The ports of the full costs read on another day.
fn on_the_day<'a, P, R, I, A, V, E>(
    ports: &FullCostsPorts<'a, P, R, I, A, V, E>,
    day: &'a OnTheDay<'a>,
) -> FullCostsPorts<'a, P, R, I, A, V, E> {
    FullCostsPorts {
        costs: CostsPorts {
            purchasing: ports.costs.purchasing,
            station_time: day,
            recipes: ports.costs.recipes,
            ingredient_reading: ports.costs.ingredient_reading,
            appliances: ports.costs.appliances,
        },
        venue: ports.venue,
        not_kept: ports.not_kept,
    }
}

/// A line of a section with a label and a value alone.
fn line(label: &str, value: impl Into<String>) -> RequestLine {
    RequestLine {
        label: label.to_string(),
        detail: None,
        before: None,
        value: Some(value.into()),
        icon: None,
        warns: false,
    }
}

/// A section with a title and lines alone.
fn section(title: &str, meta: Option<String>, lines: Vec<RequestLine>) -> RequestSection {
    RequestSection {
        title: title.to_string(),
        meta,
        lines,
        figure: None,
        note: None,
    }
}

/// A count as it starts a meta or ends a line: `6`, `1 000`.
fn number(count: usize) -> String {
    shown_number(u64::try_from(count).unwrap_or(u64::MAX))
}

fn counted(count: usize, singular: &str, plural: &str) -> String {
    shown_count(u64::try_from(count).unwrap_or(u64::MAX), singular, plural)
}

/// The request that has the identifier as its inspector shows it: what it would change, every
/// figure the core's and nothing kept, and whether it can still be accepted, else why it can only
/// be refused, read by accepting it in a unit that keeps nothing. A request none has is refused
/// `unknown_request`.
pub async fn read_request_inner<J, P, R, I, A, V>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    costs: &FullCostsPorts<'_, P, R, I, A, V, SqliteFailure>,
    labour: Labour,
    id: Uuid,
) -> Result<ShownRequestToDecide, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: ArticleReading<Error = SqliteFailure>
        + OfferReading<Error = SqliteFailure>
        + PurchasePriceReading<Error = SqliteFailure>,
    R: RecipeReading<Error = SqliteFailure>,
    I: IngredientReading<Error = SqliteFailure>,
    A: ApplianceReading<Error = SqliteFailure>,
    V: VenueReadings<SqliteFailure>,
{
    let request_id = RequestId::from(id);
    let found = purchasing
        .unit
        .find_request(request_id)
        .await
        .map_err(ErrorDto::database)?;
    let Some(request) = found else {
        let refusal = Refusal {
            outcome: RequestOutcome::UnknownRequest,
            message: format!("no request has the identifier {id}"),
        };
        return Err(not_decided(refusal, None));
    };
    let ports = ListChangesPorts {
        journal: journal.journal,
        namings: OBJECT_NAMINGS,
        station_time: journal.station_time,
    };
    let asking = read_listed_writes(ports, &[request.asked_in])
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .next()
        .ok_or_else(|| ErrorDto::database("the write of an asking is not in the journal"))?;
    let not_accepted = not_accepted(purchasing, journal, request_id).await?;
    let told = told_of(&asking);
    let said = request_said(&told, &asking.object_names);
    let actor = actor_of(&asking.actor, journal.station, &journal.assistant_names);
    let when = when_said(journal.station_time, request.asked_at);
    let name = match &actor {
        JournalActor::Person { name_shown, .. }
        | JournalActor::Assistant { name_shown, .. }
        | JournalActor::System { name_shown, .. } => name_shown.clone(),
    };
    let by = format!("par {name} {when}");
    let mut shown = ShownRequestToDecide {
        id: request.id.to_string(),
        state: match request.state.kind() {
            RequestStateKind::Waiting => RequestStateShown::Waiting,
            RequestStateKind::Accepted => RequestStateShown::Accepted,
            RequestStateKind::Refused => RequestStateShown::Refused,
        },
        asks: RequestAsks::Deletion,
        actor,
        title: said.object,
        subtitle: String::new(),
        tags: Vec::new(),
        sections: Vec::new(),
        footnote: String::new(),
        accept_shown: None,
        not_accepted: None,
    };
    let accept_shown = match &request.asks {
        Asked::Deletion { object } => {
            shown.subtitle = format!("Suppression demand\u{E9}e {by}");
            shown.footnote = DELETION_UNDONE_HERE.to_string();
            shown.sections =
                vec![deletion_section(costs, &request, &object.kind, &object.id).await?];
            "Supprimer".to_string()
        }
        Asked::SupplierPrices { day, prices, .. } => {
            shown.asks = RequestAsks::SupplierPrices;
            let from = said_day_beside(day, &journal.station_time.today());
            shown.title = format!(
                "{} de {}",
                counted(prices.len(), "prix", "prix"),
                shown.title
            );
            shown.subtitle = format!("Propos\u{E9}s {by}, \u{E0} partir du {from}");
            shown.footnote = WHOLE.to_string();
            let asked: Vec<(comptoir_purchasing::OfferId, Amount)> = prices
                .iter()
                .map(|price| (price.offer_id.into(), price.amount.clone()))
                .collect();
            shown.sections = prices_sections(costs, &asked, *day, labour).await?;
            if prices.len() == 1 {
                "Valider le prix".to_string()
            } else {
                format!("Valider les {} prix", number(prices.len()))
            }
        }
        Asked::WholeRecipe { recipe } => {
            shown.asks = RequestAsks::WholeRecipe;
            shown.subtitle = format!("Propos\u{E9}e {by}");
            shown.footnote = WHOLE.to_string();
            if let Some((tags, sections)) =
                whole_recipe_sections(purchasing, costs, recipe, labour).await?
            {
                shown.tags = tags;
                shown.sections = sections;
            }
            "Cr\u{E9}er la recette".to_string()
        }
        Asked::Merge {
            merged_article_id,
            kept_article_id,
            preferred_offer_id,
        } => {
            shown.asks = RequestAsks::Merge;
            let kept_name = asking
                .object_names
                .get(1)
                .and_then(|named| named.name.clone())
                .unwrap_or_else(|| "sans nom".to_string());
            shown.subtitle = format!("Fusion demand\u{E9}e {by}");
            shown.footnote = MERGE_UNDONE_HERE.to_string();
            let asked = ArticleMergeAsked {
                kept_article_id: *kept_article_id,
                merged_article_id: *merged_article_id,
                preferred_offer_id: *preferred_offer_id,
            };
            // A merge its preview refuses can only be refused: `notAccepted` says why.
            if let Ok(previewed) =
                merge_previewed_with_its_costs(purchasing, costs, asked, labour).await
            {
                shown.sections = merge_sections(&previewed.0, &previewed.1, kept_name.clone());
            }
            "Fusionner".to_string()
        }
    };
    if not_accepted.is_none() {
        shown.accept_shown = Some(accept_shown);
    }
    shown.not_accepted = not_accepted;
    Ok(shown)
}

/// Why the request can no longer be accepted, read by accepting it in a unit that keeps nothing;
/// none when it would be accepted.
async fn not_accepted<J>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    id: RequestId,
) -> Result<Option<RequestNotAccepted>, ErrorDto>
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
        request: id,
        actor: purchasing.actor.clone(),
    };
    let Err(refusal) = whether_it_accepts(ports, request).await.map_err(failed)? else {
        return Ok(None);
    };
    let changed = match &refusal.outcome {
        RequestOutcome::ChangedSince(later) => {
            Some(changed_since_said(journal, later, ONLY_REFUSED).await?)
        }
        _ => None,
    };
    let of_the_operation = matches!(refusal.outcome, RequestOutcome::Operation(_));
    let refused = not_decided(refusal, changed);
    let said = match &refused {
        ErrorDto::UnknownRequest { data, .. }
        | ErrorDto::NoLongerWaiting { data, .. }
        | ErrorDto::ChangedSince { data, .. } => data.said.clone(),
        _ if of_the_operation => REFUSED_NOW.to_string(),
        _ => ONLY_REFUSED.to_string(),
    };
    Ok(Some(RequestNotAccepted { said, refused }))
}

/// What a deletion takes with it, counted by kind as its operation deleted it when the request
/// was checked: a recipe's components and steps, the channels it is sold on and the recipes it
/// serves in, as they are now (`Activite-demande-suppression`); any other object, each kind it
/// takes with it.
async fn deletion_section<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    request: &Request,
    kind: &str,
    id: &str,
) -> Result<RequestSection, ErrorDto>
where
    R: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let others = taken_with(request);
    let count_of = |kind: &str| {
        others
            .iter()
            .find(|(other, _)| other == kind)
            .map_or(0, |(_, count)| *count)
    };
    let title = "Ce qui part avec elle";
    if kind != RECIPE {
        let lines = others
            .iter()
            .map(|(kind, count)| {
                let (_, plural) = counted_as(said_of(kind));
                line(
                    &with_its_first_letter(plural, char::to_uppercase),
                    number(*count),
                )
            })
            .collect();
        return Ok(section(title, None, lines));
    }
    let recipe = Uuid::parse_str(id).map_err(ErrorDto::database)?;
    let channels = channels_selling(costs, &[recipe]).await?;
    let sold_on = channels.get(&recipe).cloned().unwrap_or_default();
    let holding = costs
        .costs
        .recipes
        .recipes_holding(recipe.into())
        .await
        .map_err(ErrorDto::database)?;
    let counted_or_none = |count: usize| {
        if count == 0 {
            NONE.to_string()
        } else {
            number(count)
        }
    };
    let mut prices = line("Prix sur les canaux", counted_or_none(sold_on.len()));
    prices.detail = (!sold_on.is_empty()).then(|| sold_on.join(", "));
    let mut serves = line(
        "Sert dans",
        if holding.is_empty() {
            IN_NO_RECIPE.to_string()
        } else {
            recipes_counted(holding.len())
        },
    );
    let names: Vec<&str> = holding.iter().map(|named| named.name.as_str()).collect();
    serves.detail = (!names.is_empty()).then(|| names.join(", "));
    Ok(section(
        title,
        None,
        vec![
            line("Composants", counted_or_none(count_of(COMPONENT))),
            line("\u{C9}tapes", counted_or_none(count_of(STEP))),
            prices,
            serves,
        ],
    ))
}

/// What the deletion of a request takes with its object, counted by kind in the order its
/// operation deleted them when the request was checked.
pub(super) fn taken_with(request: &Request) -> Vec<(String, usize)> {
    let mut others: Vec<(String, usize)> = Vec::new();
    let Asked::Deletion { object } = &request.asks else {
        return others;
    };
    for other in request.objects.iter().filter(|other| *other != object) {
        match others.iter_mut().find(|(kind, _)| *kind == other.kind) {
            Some((_, count)) => *count += 1,
            None => others.push((other.kind.clone(), 1)),
        }
    }
    others
}

/// The figures the lines of the requests say (`Activite-demandes`), read for every request listed at
/// once: the batch of each recipe whose deletion is asked and the channels it is sold on, and the
/// recipe of each component, which a merge repoints.
pub(super) struct FiguresOfTheLines {
    batches: HashMap<Uuid, String>,
    channels: HashMap<Uuid, Vec<String>>,
    recipes_of_components: HashMap<String, Uuid>,
}

impl FiguresOfTheLines {
    /// What the line of the deletion of a recipe says before the time it was asked: its batch and
    /// the channels it is sold on (`8 parts par fournée, vendue sur 2 canaux.`); none for another
    /// object, or a recipe gone.
    pub(super) fn of_a_deletion(&self, request: &Request) -> Option<String> {
        let Asked::Deletion { object } = &request.asks else {
            return None;
        };
        if object.kind != RECIPE {
            return None;
        }
        let id = Uuid::parse_str(&object.id).ok()?;
        let batch = self.batches.get(&id)?;
        let sold_on = self.channels.get(&id).map_or(0, Vec::len);
        Some(if sold_on == 0 {
            format!("{batch} par fourn\u{E9}e, sur aucun canal.")
        } else {
            let channels = counted(sold_on, "canal", "canaux");
            format!("{batch} par fourn\u{E9}e, vendue sur {channels}.")
        })
    }

    /// How many recipes a merge repoints: the recipes of the components its operation changed when
    /// the request was checked, each once.
    pub(super) fn recipes_repointed(&self, request: &Request) -> usize {
        let mut recipes: Vec<Uuid> = Vec::new();
        for object in request
            .objects
            .iter()
            .filter(|object| object.kind == COMPONENT)
        {
            if let Some(recipe) = self.recipes_of_components.get(&object.id)
                && !recipes.contains(recipe)
            {
                recipes.push(*recipe);
            }
        }
        recipes.len()
    }
}

/// The figures of the lines of the requests, in as many reads whatever their number: the recipes
/// with their components once when a recipe's deletion or a merge is among them, and the channels
/// with their sales once when a recipe's deletion is.
pub(super) async fn figures_of_the_lines<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    requests: &[&Request],
) -> Result<FiguresOfTheLines, ErrorDto>
where
    R: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let deleted: Vec<Uuid> = requests
        .iter()
        .filter_map(|request| match &request.asks {
            Asked::Deletion { object } if object.kind == RECIPE => Uuid::parse_str(&object.id).ok(),
            _ => None,
        })
        .collect();
    let merges = requests
        .iter()
        .any(|request| matches!(request.asks, Asked::Merge { .. }));
    let mut figures = FiguresOfTheLines {
        batches: HashMap::new(),
        channels: HashMap::new(),
        recipes_of_components: HashMap::new(),
    };
    if deleted.is_empty() && !merges {
        return Ok(figures);
    }
    let recipes = costs
        .costs
        .recipes
        .list_recipes_with_components()
        .await
        .map_err(ErrorDto::database)?;
    for recipe in &recipes {
        let id = Uuid::from(recipe.id());
        if deleted.contains(&id) {
            figures.batches.insert(id, batch_shown(recipe.r#yield()));
        }
        if merges {
            for component in recipe.components() {
                figures
                    .recipes_of_components
                    .insert(component.id().to_string(), id);
            }
        }
    }
    figures.channels = channels_selling(costs, &deleted).await?;
    Ok(figures)
}

/// The names of the channels each recipe given is sold on, in the order the channels were
/// created: as many reads whatever the number of recipes, the channels, then the sales of each.
pub(super) async fn channels_selling<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    recipes: &[Uuid],
) -> Result<HashMap<Uuid, Vec<String>>, ErrorDto>
where
    V: VenueReadings<E>,
    E: Display,
{
    let mut sold: HashMap<Uuid, Vec<String>> = HashMap::new();
    if recipes.is_empty() {
        return Ok(sold);
    }
    let channels = costs
        .venue
        .list_channels()
        .await
        .map_err(ErrorDto::database)?;
    for channel in &channels {
        let sales = costs
            .venue
            .sales_on_channel(channel.id())
            .await
            .map_err(ErrorDto::database)?;
        for sale in sales {
            let Product::Recipe(id) = sale.product() else {
                continue;
            };
            let id = Uuid::from(id);
            if recipes.contains(&id) {
                sold.entry(id)
                    .or_default()
                    .push(channel.name().value().to_string());
            }
        }
    }
    Ok(sold)
}

/// A unit price written with its unit (`1,35 € / kg`), or bare when the meta gives the unit.
fn price_written(price: &ArticleUnitPrice, with_its_unit: bool) -> String {
    match price {
        Ok(priced) if with_its_unit => {
            shown_amount_per_reference_unit(&priced.amount, priced.per.unit())
        }
        Ok(priced) => shown_unit_price_amount(&priced.amount),
        Err(_) => NO_PRICE.to_string(),
    }
}

/// The unit the prices of a list share, as the meta says it after their count: `le kg`, `la
/// pièce`; none when they are of several units or one has no unit price.
fn shared_unit(offers: &[OfferPricesNowAndAfter], day: &CalendarDay) -> Option<String> {
    let mut units = offers.iter().map(|offer| {
        offer
            .unit_price_after_on(day)
            .ok()
            .map(|priced| priced.per.unit().reference_quantity().unit())
    });
    let first = units.next()??;
    if !units.all(|unit| unit == Some(first)) {
        return None;
    }
    let word = shown_reference_unit(first);
    Some(if first == comptoir_kernel::Unit::Piece {
        format!("la {word}")
    } else {
        format!("le {word}")
    })
}

/// The prices of a supplier, each before and after on the day they start, and the recipes whose
/// cost per unit changes that day with the one most hit, costed at another price as the supplier
/// report costs several offers (`Activite-demande-lot`).
async fn prices_sections<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    asked: &[(comptoir_purchasing::OfferId, Amount)],
    day: CalendarDay,
    labour: Labour,
) -> Result<Vec<RequestSection>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E> + PurchasePriceReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let purchasing = costs.costs.purchasing;
    let ports = LastPriceChangePorts {
        articles: purchasing,
        offers: purchasing,
        prices: purchasing,
        station_time: costs.costs.station_time,
    };
    let Some(offers) = read_prices_added(ports, asked, day)
        .await
        .map_err(ErrorDto::database)?
    else {
        return Ok(Vec::new());
    };
    let unit = shared_unit(&offers, &day);
    let lines = offers
        .iter()
        .map(|offer| {
            let pack = shown_pack(offer.offer.pack());
            let is_preferred = offer.offer.is_preferred() || offer.offer.is_preferred_in_variant();
            RequestLine {
                label: offer.article.name().value().to_string(),
                detail: Some(if is_preferred {
                    pack
                } else {
                    format!("{pack}, pas retenue")
                }),
                before: Some(price_written(
                    &offer.unit_price_now_on(&day),
                    unit.is_none(),
                )),
                value: Some(price_written(
                    &offer.unit_price_after_on(&day),
                    unit.is_none(),
                )),
                icon: Some(offer.article.icon().as_str().to_string()),
                warns: false,
            }
        })
        .collect();
    let meta = match &unit {
        Some(unit) => format!("{}, {unit}", number(offers.len())),
        None => number(offers.len()),
    };
    let mut sections = vec![section("Les prix", Some(meta), lines)];
    let at: Vec<OfferAtAnotherPrice> = offers
        .iter()
        .filter_map(|offer| {
            let priced = offer.unit_price_after_on(&day).ok()?;
            Some(OfferAtAnotherPrice {
                offer_id: Uuid::from(offer.offer.id()).into(),
                price: UnitPrice::of(&priced.amount, &priced.per).ok()?,
            })
        })
        .collect();
    // Costed only when every price asked has a unit price, as the undo of prices is.
    if at.len() == offers.len() {
        let on = OnTheDay {
            day,
            station_time: costs.costs.station_time,
        };
        let prices = PricesToChange::OffersAtAnotherPrice {
            offers: at,
            side: SideOfThePricesGiven::After,
        };
        let costed = costs_at_another_price(&on_the_day(costs, &on), prices, labour).await?;
        sections.push(what_it_changes(&costed));
    }
    Ok(sections)
}

/// The recipes whose cost per unit changes, counted, and the one most hit: the one whose cost per
/// unit changes the most in proportion of its cost before, the first given of equals.
fn what_it_changes(costed: &CostsAtAnotherPrice) -> RequestSection {
    let recipes = changed(costed);
    let most_hit = recipes
        .iter()
        .copied()
        .filter_map(|recipe| Some((recipe, proportion_changed(recipe)?)))
        .fold(
            None::<(&RecipeAtAnotherPrice, comptoir_kernel::Ratio)>,
            |most, one| match most {
                Some(most) if most.1.compare(&one.1) != Sign::Negative => Some(most),
                _ => Some(one),
            },
        )
        .map(|(recipe, _)| recipe)
        .or_else(|| recipes.first().copied());
    let lines = most_hit
        .map(|recipe| RequestLine {
            label: recipe.name.clone(),
            detail: Some(format!("la plus touch\u{E9}e, {}", detail_of(recipe))),
            before: Some(per_unit_shown(&recipe.before)),
            value: Some(per_unit_shown(&recipe.after)),
            icon: None,
            warns: false,
        })
        .into_iter()
        .collect();
    section(
        "Ce que \u{E7}a change",
        Some(recipes_counted(recipes.len())),
        lines,
    )
}

/// How much the cost per unit of a recipe changes in proportion of its cost before, whatever its
/// way; none from a cost of nothing.
fn proportion_changed(recipe: &RecipeAtAnotherPrice) -> Option<comptoir_kernel::Ratio> {
    let before = recipe.before.per_unit.amount();
    let difference = recipe.after.per_unit.amount().minus(before);
    let magnitude = if difference.sign() == Sign::Negative {
        Amount::zero().minus(&difference)
    } else {
        difference
    };
    magnitude.euros().divided_by(before.euros()).ok()
}

/// The recipe written whole of a request, read as its operation reads it, before it exists: its
/// tags, its components (an article, a recipe or a new article without an offer), its steps and
/// their totals, and the full cost it would have (`Activite-demande-recette`). None when it is not
/// read: the request can then only be refused, which `notAccepted` says.
async fn whole_recipe_sections<P, R, I, A, V>(
    purchasing: &SqlitePurchasingPorts<'_>,
    costs: &FullCostsPorts<'_, P, R, I, A, V, SqliteFailure>,
    recipe: &serde_json::Value,
    labour: Labour,
) -> Result<Option<(Vec<String>, Vec<RequestSection>)>, ErrorDto>
where
    P: ArticleReading<Error = SqliteFailure> + OfferReading<Error = SqliteFailure>,
    R: RecipeReading<Error = SqliteFailure>,
    I: IngredientReading<Error = SqliteFailure>,
    A: ApplianceReading<Error = SqliteFailure>,
    V: VenueReadings<SqliteFailure>,
{
    let Ok(draft) = whole_recipe_read(recipe) else {
        return Ok(None);
    };
    let ports = DraftCreationPorts {
        unit: purchasing.unit,
        ingredients: &IngredientsOfPurchasing,
        ids: purchasing.ids,
        actor: purchasing.actor,
    };
    let Ok(read) = draft_read(&ports, &draft).await else {
        return Ok(None);
    };
    let articles = list_articles(purchasing.unit)
        .await
        .map_err(ErrorDto::database)?;
    let recipes = list_recipes(costs.costs.recipes)
        .await
        .map_err(ErrorDto::database)?;
    let appliances = costs
        .costs
        .appliances
        .list_appliances()
        .await
        .map_err(ErrorDto::database)?;
    let DraftRead {
        to_create,
        new_articles,
    } = &read;
    let new_ids: Vec<Uuid> = new_articles
        .iter()
        .map(|new| Uuid::from(new.article.id()))
        .collect();
    let mut components = Vec::with_capacity(to_create.lines.len());
    let mut lines = Vec::with_capacity(to_create.lines.len());
    for line_to_create in &to_create.lines {
        let quantity = shown_quantity(&line_to_create.quantity);
        let component_id = purchasing.ids.new_id().into();
        let shown = match line_to_create.of {
            DraftLineOf::Article(id) => {
                let id = Uuid::from(id);
                components.push(ComponentToCost::Ingredient(IngredientToCost {
                    id: component_id,
                    article_id: id.into(),
                    quantity: line_to_create.quantity.clone(),
                    quantity_bought: line_to_create.quantity.clone(),
                    offer_id: None,
                    variant_id: None,
                    on_demand: false,
                }));
                let new = new_articles
                    .iter()
                    .find(|new| Uuid::from(new.article.id()) == id)
                    .map(|new| &new.article);
                let article = new.or_else(|| {
                    articles
                        .iter()
                        .find(|article| Uuid::from(article.id()) == id)
                });
                RequestLine {
                    label: article.map_or_else(String::new, |a| a.name().value().to_string()),
                    detail: Some(if new.is_some() {
                        "Nouvel article, sans offre".to_string()
                    } else {
                        article
                            .map_or("", |a| type_said(a.article_type()))
                            .to_string()
                    }),
                    before: None,
                    value: Some(quantity),
                    icon: article.map(|a| a.icon().as_str().to_string()),
                    warns: new.is_some(),
                }
            }
            DraftLineOf::Recipe(id) => {
                let id = Uuid::from(id);
                components.push(ComponentToCost::Recipe(NestedRecipeToCost {
                    id: component_id,
                    recipe_id: id.into(),
                    quantity: line_to_create.quantity.clone(),
                    on_demand: false,
                }));
                let nested = recipes.iter().find(|listed| Uuid::from(listed.id) == id);
                let is_a_base = nested.is_some_and(|listed| {
                    listed.r#yield.quantity().unit() != comptoir_kernel::Unit::Piece
                });
                RequestLine {
                    label: nested.map_or_else(String::new, |n| n.name.value().to_string()),
                    detail: Some(
                        if is_a_base {
                            "Recette, base"
                        } else {
                            "Recette"
                        }
                        .to_string(),
                    ),
                    before: None,
                    value: Some(quantity),
                    icon: nested.map(|n| n.icon.name().to_string()),
                    warns: false,
                }
            }
        };
        lines.push(shown);
    }
    let new_count = to_create
        .lines
        .iter()
        .filter(
            |line| matches!(line.of, DraftLineOf::Article(id) if new_ids.contains(&Uuid::from(id))),
        )
        .count();
    let mut components_meta = number(to_create.lines.len());
    if new_count > 0 {
        let new = counted(new_count, "nouvel article", "nouveaux articles");
        components_meta = format!("{components_meta}, dont {new}");
    }
    // A step whose appliance's name is one of the venue's uses it, as a step typed by hand does.
    let steps: Vec<Step> = to_create
        .steps
        .iter()
        .enumerate()
        .filter_map(|(at, content)| {
            let mut content = content.clone();
            if let Some(name) = &content.appliance {
                let folded = folded_for_a_search(name);
                if let Some(found) = appliances.iter().find(|a| a.folded_name() == folded) {
                    content.appliance = None;
                    content.appliance_id = Some(Uuid::from(found.id()).into());
                }
            }
            Step::define(&StepDescription {
                id: purchasing.ids.new_id().into(),
                content,
                position: i64::try_from(at).unwrap_or(i64::MAX) + 1,
            })
            .ok()
        })
        .collect();
    let for_the_steps: Vec<recipes::Appliance> =
        appliances.iter().map(as_a_step_reads_it).collect();
    let totals: Vec<String> = step_totals_said(&steps, &for_the_steps)
        .into_iter()
        .map(|fact| format!("{} {}", fact.value, fact.said))
        .collect();
    let steps_meta = if totals.is_empty() {
        number(to_create.steps.len())
    } else {
        format!(
            "{}, avec {}",
            number(to_create.steps.len()),
            joined_in_french(&totals)
        )
    };
    let step_lines = to_create
        .steps
        .iter()
        .enumerate()
        .map(|(at, step)| RequestLine {
            label: format!("{}. {}", at + 1, step.text),
            detail: None,
            before: None,
            value: None,
            icon: None,
            warns: false,
        })
        .collect();
    let by_id: AppliancesById = appliances
        .iter()
        .map(|appliance| (appliance.id(), appliance.clone()))
        .collect();
    let yield_quantity = to_create.recipe.r#yield.quantity.clone();
    let recipe_to_cost = RecipeToCost {
        id: Uuid::from(to_create.recipe.id).into(),
        name: to_create.recipe.name.clone(),
        r#yield: yield_quantity.clone(),
        components,
        steps: steps
            .iter()
            .map(|step| step_to_cost(step, &by_id))
            .collect(),
    };
    let new_to_cost: Vec<ArticleToCost> = new_articles
        .iter()
        .map(|new| ArticleToCost {
            id: Uuid::from(new.article.id()).into(),
            name: new.article.name().value().to_string(),
            price: Err(profitability::NoUnitPriceReason::NoOffer),
            priced_on: None,
            offers: Vec::new(),
            conversions: new.article.conversions(),
            variants: Vec::new(),
        })
        .collect();
    let (cost, cost_shown) =
        full_cost_of_a_recipe_to_be(costs, recipe_to_cost, new_to_cost, labour).await?;
    let total = cost.total(super::full_costs::labour_of(labour));
    let without_a_price: Vec<String> = total
        .missing
        .iter()
        .filter_map(|cause| match cause {
            FullCostCause::Article(item)
                if matches!(
                    item.reason,
                    MissingItemReason::NoOffer | MissingItemReason::NoPrice
                ) =>
            {
                Some(item.article.name.clone())
            }
            _ => None,
        })
        .collect();
    let note = match without_a_price.as_slice() {
        [] => cost_shown.incomplete_said.clone(),
        [one] => Some(format!("{one} n'a pas de prix.")),
        many => {
            let names: Vec<String> = many
                .iter()
                .enumerate()
                .map(|(at, name)| {
                    if at == 0 {
                        name.clone()
                    } else {
                        with_its_first_letter(name, char::to_lowercase)
                    }
                })
                .collect();
            Some(format!("{} n'ont pas de prix.", joined_in_french(&names)))
        }
    };
    let mut tags = Vec::new();
    if let Ok(r#yield) =
        recipes::Yield::define(yield_quantity, to_create.recipe.r#yield.noun.as_deref())
    {
        tags.push(batch_shown(&r#yield));
    }
    let cost_section = RequestSection {
        title: "Co\u{FB}t de revient".to_string(),
        meta: cost_shown.is_incomplete.then(|| "incomplet".to_string()),
        lines: Vec::new(),
        figure: Some(RequestFigure {
            value: cost_shown.cost_shown.clone(),
            unit: cost_shown.per_shown.clone(),
        }),
        note: if cost_shown.is_incomplete { note } else { None },
    };
    Ok(Some((
        tags,
        vec![
            section("Composants", Some(components_meta), lines),
            section("\u{C9}tapes", Some(steps_meta), step_lines),
            cost_section,
        ],
    )))
}

/// What a merge changes, as its preview says it, and the cost of each recipe that follows the
/// article kept before and after it (`Activite-demande-fusion`).
fn merge_sections(
    merge: &crate::contract::ShownArticleMerge,
    costs: &[RecipeAtAnotherPrice],
    kept: String,
) -> Vec<RequestSection> {
    let following: Vec<&str> = merge
        .recipes_following
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    let mut repointed = line("Recettes repoint\u{E9}es", number(following.len()));
    repointed.detail = (!following.is_empty()).then(|| following.join(", "));
    let mut lines = vec![line("Devient", kept)];
    lines.push(repointed);
    lines.extend(
        merge
            .changes
            .iter()
            .filter(|change| change.label == "Offres reprises" || change.label == "Offre retenue")
            .map(|change| RequestLine {
                label: change.label.clone(),
                detail: change.detail.clone(),
                before: None,
                value: change.value.clone(),
                icon: None,
                warns: false,
            }),
    );
    let ids: Vec<&str> = merge
        .recipes_following
        .iter()
        .map(|recipe| recipe.id.as_str())
        .collect();
    let cost_lines = costs
        .iter()
        .filter(|recipe| ids.contains(&recipe.recipe_id.to_string().as_str()))
        .map(|recipe| RequestLine {
            label: recipe.name.clone(),
            detail: Some(shown_by_reference_unit(recipe.after.per_unit.unit())),
            before: Some(per_unit_shown(&recipe.before)),
            value: Some(per_unit_shown(&recipe.after)),
            icon: None,
            warns: false,
        })
        .collect();
    vec![
        section("Ce que la fusion change", None, lines),
        section("Co\u{FB}t", None, cost_lines),
    ]
}

/// The Tauri command of the inspector of a request, on the database of the application, with the
/// labour the station keeps.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::commands::sidebar::ShownOn;
    use crate::contract::{ErrorDto, ShownRequestToDecide};
    use crate::export::folder_of_the_data;
    use crate::journal::Journal;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// A request as its inspector shows it: what it would change, and whether it can still be
    /// accepted, else why it can only be refused. Nothing is kept.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_request(
        database: State<'_, Database>,
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        id: Uuid,
    ) -> Result<ShownRequestToDecide, ErrorDto> {
        let journal = journal.ports().await?;
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let labour = ShownOn::kept_in(folder_of_the_data(database.inner())).labour;
        super::read_request_inner(&purchasing, &journal, &costs, labour, id).await
    }
}
