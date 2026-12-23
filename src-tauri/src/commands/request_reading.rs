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
use comptoir_journal::{
    ChangeAction, ChangeJournalReading, ListChangesPorts, ValueAsked, WriteReading,
    read_listed_writes,
};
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
use comptoir_profitability::{
    APPLIANCE_OBJECT_KIND, CHANNEL_OBJECT_KIND, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, KWH_PRICE_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND,
    SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, TARGET_HOURLY_RATE_OBJECT_KIND,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, ArticleReading, ArticleUnitPrice, LastPriceChangePorts, OFFER_OBJECT_KIND,
    OfferPricesNowAndAfter, OfferReading, PURCHASE_PRICE_OBJECT_KIND, PurchasePriceReading,
    SUPPLIER_OBJECT_KIND, SupplierReading, VARIANT_OBJECT_KIND, list_articles, read_prices_added,
};
use comptoir_recipes::{
    self as recipes, ComponentHeldContent, DraftLineOf, DraftToCreate, IngredientReading,
    RecipeReading, Step, StepDescription, list_recipes,
};
use comptoir_requests::{
    AcceptRequestPorts, Asked, DecideRequestRequest, Request, RequestId, RequestOutcome,
    RequestReading, RequestStateKind, whether_it_accepts,
};
use uuid::Uuid;

use super::articles::failed;
use super::doses::{dose_of_a_request, preview_article_dose_inner, units_said};
use super::full_costs::{costs_at_another_price, full_cost_of_a_recipe_to_be};
use super::journal::actor_of;
use super::journal_said::{counted_as, said_of};
use super::moves::{ArticleMergeAsked, MergePreviewed, merge_previewed_with_its_costs};
use super::offer_comparison::{changed, detail_of, per_unit_shown, recipes_counted};
use super::offers::shown_pack;
use super::recipe_draft::{
    DraftCreationPorts, DraftRead, draft_read, key_of_a_new_article, with_its_first_letter,
};
use super::recipes::batch_shown;
use super::requested::{
    FORECAST_CHARGE_CHANGE_KIND, FORECAST_SCENARIO_CHANGE_KIND, OperationsOfTheRequests,
    SqlitePurchasingPorts, owner_of_a_change, whole_recipe_read,
};
use super::requests::{
    ONLY_REFUSED, Refused, decisions_of, named_with_its_owner, not_decided, operation_refused_said,
    request_said, told_of, when_said,
};
use super::steps::step_totals_said;
use super::supplier_report::type_said;
use super::undo::changed_since_said;
use crate::contract::{
    CountedParts, ErrorDto, JournalActor, RequestAsks, RequestFigure, RequestLine,
    RequestNotAccepted, RequestObjectOpened, RequestOpens, RequestSection, RequestStateShown,
    ShownArticleDose, ShownChange, ShownDoseRow, ShownRequestToDecide,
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

/// The kinds of the objects of the forecast a request deletes (CPT-27.34).
const FORECAST_SALE: &str = comptoir_forecast::SALE_OBJECT_KIND;
const FORECAST_CHARGE: &str = comptoir_forecast::CHARGE_OBJECT_KIND;
const FORECAST_STAFF_MEMBER: &str = comptoir_forecast::STAFF_MEMBER_OBJECT_KIND;
const FORECAST_INVESTMENT: &str = comptoir_forecast::INVESTMENT_OBJECT_KIND;
const FORECAST_FINANCING: &str = comptoir_forecast::FINANCING_OBJECT_KIND;
const FORECAST_SCENARIO: &str = comptoir_forecast::SCENARIO_OBJECT_KIND;

/// What a count of nothing says on a line of a deletion.
const NONE: &str = "aucun";

/// What a recipe that holds nothing says where it serves.
const IN_NO_RECIPE: &str = "aucune recette";

/// What a deletion says under what it takes with it.
const DELETION_UNDONE_HERE: &str = "Valid\u{E9}e, la suppression s'annule ici.";

/// What a merge says under what it changes.
const MERGE_UNDONE_HERE: &str = "Valid\u{E9}e, la fusion s'annule ici.";

/// What a change of dose says under what it changes.
const DOSE_UNDONE_HERE: &str = "Valid\u{E9}e, le changement de dosage s'annule ici.";

/// What the prices of a supplier and a recipe written whole say under what they change.
const WHOLE: &str = "Se valide ou se refuse en entier.";

/// What a request accepted says in place of what it would change: its changes are in the journal.
const ACCEPTED: &str = "Valid\u{E9}e : ce qu'elle a chang\u{E9} est dans le journal.";

/// What a request refused says changed, in its section "La demande".
const NOTHING: &str = "rien";

/// What a price that does not exist yet on its day says.
const NO_PRICE: &str = "sans prix";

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
    counted_parts: CountedParts,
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
    let mut asking = read_listed_writes(ports, &[request.asked_in])
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .next()
        .ok_or_else(|| ErrorDto::database("the write of an asking is not in the journal"))?;
    named_with_its_owner(journal, &request, &mut asking.object_names).await?;
    // Only a request waiting would change anything: a decided one is read without its figures,
    // never against today, and without the dry run of its acceptance.
    let waiting = request.state.kind() == RequestStateKind::Waiting;
    let not_accepted = if waiting {
        let dosing = matches!(request.asks, Asked::Dose { .. });
        not_accepted(purchasing, journal, request_id, dosing).await?
    } else {
        None
    };
    let told = told_of(&asking);
    let said = request_said(&told, &asking.object_names);
    let actor = actor_of(&asking.actor, journal);
    let when = when_said(journal.station_time, request.asked_at);
    let name = name_of(&actor);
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
        icon: None,
        title: said.object,
        subtitle: String::new(),
        tags: Vec::new(),
        sections: Vec::new(),
        footnote: None,
        accept_shown: None,
        not_accepted: None,
        opens: None,
    };
    let accept_shown = match &request.asks {
        Asked::Deletion { object } => {
            shown.subtitle = format!("Suppression demand\u{E9}e {by}");
            shown.footnote = Some(DELETION_UNDONE_HERE.to_string());
            if waiting {
                shown.sections =
                    vec![deletion_section(costs, &request, &object.kind, &object.id).await?];
            }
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
            shown.footnote = Some(WHOLE.to_string());
            let asked: Vec<(comptoir_purchasing::OfferId, Amount)> = prices
                .iter()
                .map(|price| (price.offer_id.into(), price.amount.clone()))
                .collect();
            if waiting {
                shown.sections = prices_sections(costs, &asked, *day, counted_parts).await?;
            }
            if prices.len() == 1 {
                "Valider le prix".to_string()
            } else {
                format!("Valider les {} prix", number(prices.len()))
            }
        }
        Asked::WholeRecipe { recipe } => {
            shown.asks = RequestAsks::WholeRecipe;
            shown.subtitle = format!("Propos\u{E9}e {by}");
            shown.footnote = Some(WHOLE.to_string());
            if waiting
                && let Some((icon, tags, sections)) =
                    whole_recipe_sections(purchasing, costs, recipe, counted_parts).await?
            {
                shown.icon = Some(icon);
                shown.tags = tags;
                shown.sections = sections;
            } else {
                // Decided, or not read whole: the icon its acceptance would give it still says
                // what it is.
                shown.icon = whole_recipe_icon(purchasing, recipe).await?;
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
            shown.footnote = Some(MERGE_UNDONE_HERE.to_string());
            let asked = ArticleMergeAsked {
                kept_article_id: *kept_article_id,
                merged_article_id: *merged_article_id,
                preferred_offer_id: *preferred_offer_id,
            };
            // A merge its preview refuses can only be refused: `notAccepted` says why.
            if waiting
                && let Ok(previewed) =
                    merge_previewed_with_its_costs(purchasing, costs, asked, counted_parts).await?
            {
                shown.sections = merge_sections(&previewed, kept_name.clone());
            }
            "Fusionner".to_string()
        }
        Asked::Dose { article_id, dose } => {
            shown.asks = RequestAsks::Dose;
            let typed = dose_of_a_request(dose);
            let units = typed
                .as_ref()
                .map(|typed| units_said(typed.unit.into()))
                .unwrap_or("une autre unit\u{E9}");
            shown.subtitle = format!("Dosage en {units} demand\u{E9} {by}");
            shown.footnote = Some(DOSE_UNDONE_HERE.to_string());
            // A change its preview refuses can only be refused: `notAccepted` says why.
            let previewed = match typed {
                Some(typed) if waiting => Some(
                    preview_article_dose_inner(
                        purchasing,
                        costs,
                        *article_id,
                        typed,
                        counted_parts,
                    )
                    .await,
                ),
                _ => None,
            };
            match previewed {
                Some(Ok(previewed)) => {
                    shown.sections = dose_sections(&previewed);
                    previewed.action
                }
                _ => format!("Doser en {units}"),
            }
        }
    };
    let refused = request.state.kind() == RequestStateKind::Refused;
    let (icon, opens) = icon_and_opens(purchasing, journal, &request, refused).await?;
    shown.icon = shown.icon.or(icon);
    shown.opens = opens;
    match request.state.kind() {
        RequestStateKind::Waiting if not_accepted.is_none() => {
            shown.accept_shown = Some(accept_shown);
        }
        RequestStateKind::Waiting => {}
        RequestStateKind::Accepted | RequestStateKind::Refused => {
            decided(journal, &request, &name, &when, &mut shown).await?;
        }
    }
    shown.not_accepted = not_accepted;
    Ok(shown)
}

/// The name of an actor as the inspector says it: `Assistant exemple`, `Ce poste`.
fn name_of(actor: &JournalActor) -> String {
    match actor {
        JournalActor::Person { name_shown, .. }
        | JournalActor::Assistant { name_shown, .. }
        | JournalActor::System { name_shown, .. } => name_shown.clone(),
    }
}

/// A request decided, as its inspector says it (`Activite-demande-refusee`): its subtitle says who
/// decided it and when (`Suppression refusée par ce poste à 15:44`), and "La demande" who asked
/// it and when, who decided it and when, and, once refused, that nothing changed; an acceptance
/// says under it that what it changed is in the journal. Who decided it is the person of the entry
/// of its decision, read as the connector's `list_requests` reads it.
async fn decided<J>(
    journal: &JournalPorts<'_, J>,
    request: &Request,
    asked_by: &str,
    asked_when: &str,
    shown: &mut ShownRequestToDecide,
) -> Result<(), ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let Some(at) = request.state.decided_at() else {
        return Ok(());
    };
    let decision = decisions_of(journal, std::slice::from_ref(request))
        .await?
        .into_iter()
        .next()
        .flatten()
        .ok_or_else(|| ErrorDto::database("the decision of a request is not in the journal"))?;
    let is_refused = request.state.kind() == RequestStateKind::Refused;
    let decider = name_of(&decision.actor);
    // A person is said in the middle of a sentence in lower case, `ce poste`; an assistant and the
    // system keep their names.
    let decider_in_a_sentence = match decision.actor {
        JournalActor::Person { .. } => with_its_first_letter(&decider, char::to_lowercase),
        _ => decider.clone(),
    };
    let when = when_said(journal.station_time, at);
    let by = format!("par {decider_in_a_sentence} {when}");
    let (refused, accepted) = match &request.asks {
        Asked::Deletion { .. } => ("Suppression refus\u{E9}e", "Suppression valid\u{E9}e"),
        Asked::Merge { .. } => ("Fusion refus\u{E9}e", "Fusion valid\u{E9}e"),
        Asked::Dose { .. } => ("Dosage refus\u{E9}", "Dosage valid\u{E9}"),
        Asked::SupplierPrices { .. } => ("Refus\u{E9}s", "Valid\u{E9}s"),
        Asked::WholeRecipe { .. } => ("Refus\u{E9}e", "Valid\u{E9}e"),
    };
    shown.subtitle = format!("{} {by}", if is_refused { refused } else { accepted });
    // The prices of a supplier keep the day they start from, which says what was decided.
    if let Asked::SupplierPrices { day, .. } = &request.asks {
        let from = said_day_beside(day, &journal.station_time.today());
        shown.subtitle = format!("{}, \u{E0} partir du {from}", shown.subtitle);
    }
    let mut asked = line("Demand\u{E9}e par", asked_by);
    asked.detail = Some(asked_when.to_string());
    let mut decided = line(
        if is_refused {
            "Refus\u{E9}e par"
        } else {
            "Valid\u{E9}e par"
        },
        decider,
    );
    decided.detail = Some(when);
    let mut lines = vec![asked, decided];
    if is_refused {
        lines.push(line("Ce qui a chang\u{E9}", NOTHING));
    }
    shown.sections = vec![section("La demande", None, lines)];
    shown.footnote = (!is_refused).then(|| ACCEPTED.to_string());
    Ok(())
}

/// What a request refused opens, by the kind of the object a deletion names: the page of the
/// recipe, the article or the supplier it belongs to, reached through the fields by which an
/// object names its owner (a component or a step its recipe, a variant its article; an offer its
/// article and a price its offer, these two read from the stores), or the screen of Rentabilité
/// that lists it (a channel, a sale and its packaging on Canaux; an appliance and the price of the
/// kWh on Appareils; a fixed charge, its amounts and the settings of the work on Établissement;
/// an object of the forecast, or a change of a charge or of a scenario, on the screen of
/// Prévisionnel that lists it). Every kind a deletion may be asked of has one.
fn opened_for(
    kind: &str,
) -> Option<(&'static [(&'static str, &'static str)], RequestObjectOpened)> {
    const NO_OWNER: &[(&str, &str)] = &[];
    Some(match kind {
        RECIPE => (NO_OWNER, RequestObjectOpened::Recipe),
        COMPONENT => (&[(COMPONENT, "recipeId")], RequestObjectOpened::Recipe),
        STEP => (&[(STEP, "recipeId")], RequestObjectOpened::Recipe),
        ARTICLE_OBJECT_KIND => (NO_OWNER, RequestObjectOpened::Article),
        VARIANT_OBJECT_KIND => (
            &[(VARIANT_OBJECT_KIND, "articleId")],
            RequestObjectOpened::Article,
        ),
        // Their article is read from the stores (`offer_of`).
        OFFER_OBJECT_KIND | PURCHASE_PRICE_OBJECT_KIND => (NO_OWNER, RequestObjectOpened::Article),
        SUPPLIER_OBJECT_KIND => (NO_OWNER, RequestObjectOpened::Supplier),
        CHANNEL_OBJECT_KIND | SALE_OBJECT_KIND | SALE_PACKAGING_OBJECT_KIND => {
            (NO_OWNER, RequestObjectOpened::Channels)
        }
        APPLIANCE_OBJECT_KIND | KWH_PRICE_OBJECT_KIND => {
            (NO_OWNER, RequestObjectOpened::Appliances)
        }
        FIXED_CHARGE_OBJECT_KIND
        | FIXED_CHARGE_AMOUNT_OBJECT_KIND
        | TARGET_HOURLY_RATE_OBJECT_KIND
        | PRODUCTION_HOURS_OBJECT_KIND => (NO_OWNER, RequestObjectOpened::Venue),
        // The screens of Prévisionnel that show each object of the forecast (CPT-27.34).
        FORECAST_SALE => (NO_OWNER, RequestObjectOpened::ForecastSales),
        FORECAST_CHARGE | FORECAST_CHARGE_CHANGE_KIND | FORECAST_STAFF_MEMBER => {
            (NO_OWNER, RequestObjectOpened::ForecastCharges)
        }
        FORECAST_INVESTMENT => (NO_OWNER, RequestObjectOpened::ForecastInvestments),
        FORECAST_FINANCING => (NO_OWNER, RequestObjectOpened::ForecastFinancing),
        FORECAST_SCENARIO | FORECAST_SCENARIO_CHANGE_KIND => {
            (NO_OWNER, RequestObjectOpened::ForecastScenarios)
        }
        _ => return None,
    })
}

/// The words of what opens a kind of page.
fn opens_said(kind: RequestObjectOpened) -> &'static str {
    match kind {
        RequestObjectOpened::Recipe => "Ouvrir la recette",
        RequestObjectOpened::Article => "Ouvrir l'article",
        RequestObjectOpened::Supplier => "Ouvrir le fournisseur",
        RequestObjectOpened::Channels => "Ouvrir les canaux",
        RequestObjectOpened::Appliances => "Ouvrir les appareils",
        RequestObjectOpened::Venue => "Ouvrir l'\u{E9}tablissement",
        RequestObjectOpened::ForecastSales => "Ouvrir les ventes",
        RequestObjectOpened::ForecastCharges => "Ouvrir les charges",
        RequestObjectOpened::ForecastInvestments => "Ouvrir les investissements",
        RequestObjectOpened::ForecastFinancing => "Ouvrir le financement",
        RequestObjectOpened::ForecastScenarios => "Ouvrir les sc\u{E9}narios",
    }
}

/// Whether the journal says an object is gone: its latest entry deletes it. An object the journal
/// holds no entry of is there.
async fn is_gone<J>(journal: &JournalPorts<'_, J>, kind: &str, id: &str) -> Result<bool, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let latest = journal
        .journal
        .latest_entries_of_the_objects(kind, &[id.to_string()])
        .await
        .map_err(ErrorDto::database)?;
    Ok(latest
        .iter()
        .any(|recorded| recorded.entry.action() == ChangeAction::Deleted))
}

/// The owner an object names by a field, as the journal holds it now; none when it holds none.
async fn owner_named<J>(
    journal: &JournalPorts<'_, J>,
    kind: &str,
    id: &str,
    field: &str,
) -> Result<Option<String>, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let asked = [ValueAsked {
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        field: field.to_string(),
        at_or_before: i64::MAX,
    }];
    let values = journal
        .journal
        .entry_values_at(&asked)
        .await
        .map_err(ErrorDto::database)?;
    Ok(values
        .into_iter()
        .next()
        .flatten()
        .and_then(|value| value.as_str().map(str::to_string)))
}

/// The icon of the object of a request, as the catalogue keys it, and, once `refused`, what opens
/// it, while it and what it belongs to are there (`opened_for`); a request waiting or accepted
/// opens nothing, so what would open is not read. A recipe or an article deleted has its icon,
/// the article a merge merges its own; an object gone has none, nor a recipe written whole, whose
/// icon its request gives (`whole_recipe_icon`), nor the prices of a supplier, which the badge of
/// a supplier draws.
async fn icon_and_opens<J>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    request: &Request,
    refused: bool,
) -> Result<(Option<String>, Option<RequestOpens>), ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    match &request.asks {
        Asked::Deletion { object } => {
            let icon = match object.kind.as_str() {
                RECIPE => recipe_icon(purchasing, &object.id).await?,
                ARTICLE_OBJECT_KIND => article_icon(purchasing, &object.id).await?,
                _ => None,
            };
            if !refused {
                return Ok((icon, None));
            }
            let opens = deletion_opens(purchasing, journal, &object.kind, &object.id).await?;
            Ok((icon, opens))
        }
        Asked::WholeRecipe { .. } => Ok((None, None)),
        Asked::SupplierPrices { .. } if !refused => Ok((None, None)),
        Asked::SupplierPrices { supplier_id, .. } => Ok((
            None,
            page_opens(
                purchasing,
                RequestObjectOpened::Supplier,
                &supplier_id.to_string(),
            )
            .await?,
        )),
        Asked::Merge {
            merged_article_id, ..
        } => {
            let merged = merged_article_id.to_string();
            match article_icon(purchasing, &merged).await? {
                Some(icon) if !refused => Ok((Some(icon), None)),
                Some(icon) => Ok((
                    Some(icon),
                    page_opens(purchasing, RequestObjectOpened::Article, &merged).await?,
                )),
                // The article merged is gone: no icon of another under its name.
                None => Ok((None, None)),
            }
        }
        Asked::Dose { article_id, .. } => {
            let article = article_id.to_string();
            match article_icon(purchasing, &article).await? {
                Some(icon) if !refused => Ok((Some(icon), None)),
                Some(icon) => Ok((
                    Some(icon),
                    page_opens(purchasing, RequestObjectOpened::Article, &article).await?,
                )),
                None => Ok((None, None)),
            }
        }
    }
}

/// What opens the page of the object a deletion names, or of what it belongs to: none when the
/// object or its owner is gone.
async fn deletion_opens<J>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    kind: &str,
    id: &str,
) -> Result<Option<RequestOpens>, ErrorDto>
where
    J: ChangeJournalReading,
    <J as ChangeJournalReading>::Error: Display,
{
    let Some((owners, opened)) = opened_for(kind) else {
        return Ok(None);
    };
    // An offer and a price name their owner in the stores, which say too whether they are there.
    if kind == OFFER_OBJECT_KIND || kind == PURCHASE_PRICE_OBJECT_KIND {
        let Some(offer) = offer_of(purchasing, kind, id).await? else {
            return Ok(None);
        };
        let article = Uuid::from(offer.article_id()).to_string();
        return page_opens(purchasing, opened, &article).await;
    }
    if is_gone(journal, kind, id).await? {
        return Ok(None);
    }
    let mut owner = id.to_string();
    for (of_kind, field) in owners {
        match owner_named(journal, of_kind, &owner, field).await? {
            Some(found) => owner = found,
            None => return Ok(None),
        }
    }
    page_opens(purchasing, opened, &owner).await
}

/// The offer a deletion of an offer or of one of its prices names, while both are there.
async fn offer_of(
    purchasing: &SqlitePurchasingPorts<'_>,
    kind: &str,
    id: &str,
) -> Result<Option<comptoir_purchasing::Offer>, ErrorDto> {
    let Ok(id) = Uuid::parse_str(id) else {
        return Ok(None);
    };
    let unit = purchasing.unit;
    let offer_id = if kind == PURCHASE_PRICE_OBJECT_KIND {
        let found = unit
            .find_purchase_price(id.into())
            .await
            .map_err(ErrorDto::database)?;
        match found {
            Some(price) => price.offer_id(),
            None => return Ok(None),
        }
    } else {
        id.into()
    };
    unit.find_offer(offer_id).await.map_err(ErrorDto::database)
}

/// What opens a page: a recipe, an article or a supplier by its identifier, while it is there; a
/// screen of Rentabilité, which lists its objects, without one.
async fn page_opens(
    purchasing: &SqlitePurchasingPorts<'_>,
    kind: RequestObjectOpened,
    id: &str,
) -> Result<Option<RequestOpens>, ErrorDto> {
    let unit = purchasing.unit;
    let is_there = match kind {
        RequestObjectOpened::Recipe
        | RequestObjectOpened::Article
        | RequestObjectOpened::Supplier => {
            let Ok(uuid) = Uuid::parse_str(id) else {
                return Ok(None);
            };
            match kind {
                RequestObjectOpened::Recipe => unit
                    .find_recipe(uuid.into())
                    .await
                    .map_err(ErrorDto::database)?
                    .is_some(),
                RequestObjectOpened::Article => unit
                    .find_article(uuid.into())
                    .await
                    .map_err(ErrorDto::database)?
                    .is_some(),
                _ => unit
                    .find_supplier(uuid.into())
                    .await
                    .map_err(ErrorDto::database)?
                    .is_some(),
            }
        }
        RequestObjectOpened::Channels
        | RequestObjectOpened::Appliances
        | RequestObjectOpened::Venue
        | RequestObjectOpened::ForecastSales
        | RequestObjectOpened::ForecastCharges
        | RequestObjectOpened::ForecastInvestments
        | RequestObjectOpened::ForecastFinancing
        | RequestObjectOpened::ForecastScenarios => {
            return Ok(Some(RequestOpens {
                label: opens_said(kind).to_string(),
                kind,
                id: None,
            }));
        }
    };
    Ok(is_there.then(|| RequestOpens {
        label: opens_said(kind).to_string(),
        kind,
        id: Some(id.to_string()),
    }))
}

/// The icon of a recipe, while it is there.
async fn recipe_icon(
    purchasing: &SqlitePurchasingPorts<'_>,
    id: &str,
) -> Result<Option<String>, ErrorDto> {
    let Ok(id) = Uuid::parse_str(id) else {
        return Ok(None);
    };
    let found = purchasing
        .unit
        .find_recipe(id.into())
        .await
        .map_err(ErrorDto::database)?;
    Ok(found.map(|recipe| recipe.icon().name().to_string()))
}

/// The icon of an article, while it is there.
async fn article_icon(
    purchasing: &SqlitePurchasingPorts<'_>,
    id: &str,
) -> Result<Option<String>, ErrorDto> {
    let Ok(id) = Uuid::parse_str(id) else {
        return Ok(None);
    };
    let found = purchasing
        .unit
        .find_article(id.into())
        .await
        .map_err(ErrorDto::database)?;
    Ok(found.map(|article| article.icon().as_str().to_string()))
}

/// The icon of the recipe a request writes whole, as its acceptance would create it: the one it
/// gives, else the one suggested by its name and its category; none when it is not read. Whatever
/// the state of the request.
async fn whole_recipe_icon(
    purchasing: &SqlitePurchasingPorts<'_>,
    recipe: &serde_json::Value,
) -> Result<Option<String>, ErrorDto> {
    let Ok(draft) = whole_recipe_read(recipe) else {
        return Ok(None);
    };
    let ports = DraftCreationPorts {
        unit: purchasing.unit,
        ingredients: &IngredientsOfPurchasing,
        ids: purchasing.ids,
        actor: purchasing.actor,
    };
    match draft_read(&ports, &draft).await {
        Ok(read) => Ok(Some(icon_of_the_recipe_to_create(&read.to_create))),
        Err(failure @ ErrorDto::Database { .. }) => Err(failure),
        Err(_) => Ok(None),
    }
}

/// The icon a recipe to create takes: the one it gives, else the one suggested by its name and the
/// icon of its category.
fn icon_of_the_recipe_to_create(to_create: &DraftToCreate) -> String {
    match &to_create.recipe.icon {
        Some(icon) => icon.clone(),
        None => recipes::icon_suggested_for_a_recipe(
            &to_create.recipe.name,
            to_create.recipe.category_icon,
        )
        .name()
        .to_string(),
    }
}

/// Why the request can no longer be accepted, read by accepting it in a unit that keeps nothing;
/// none when it would be accepted.
async fn not_accepted<J>(
    purchasing: &SqlitePurchasingPorts<'_>,
    journal: &JournalPorts<'_, J>,
    id: RequestId,
    dosing: bool,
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
        operation if of_the_operation => {
            operation_refused_said(operation, Refused::WouldBe, dosing)
        }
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
    // A change removed takes nothing with it: its charge or its scenario stays.
    if owner_of_a_change(&object.kind).is_some() {
        return others;
    }
    for other in request.objects.iter().filter(|other| *other != object) {
        match others.iter_mut().find(|(kind, _)| *kind == other.kind) {
            Some((_, count)) => *count += 1,
            None => others.push((other.kind.clone(), 1)),
        }
    }
    others
}

/// The figures the lines of the requests waiting say (`Activite-demandes`), read for every request
/// listed at once: the batch of each recipe whose deletion is asked and the channels it is sold on,
/// the recipes that name each article a merge merges, and the articles kept, which a recipe written
/// whole does not create. A decided request says none: what it would change against today means
/// nothing once it is decided.
pub(super) struct FiguresOfTheLines {
    batches: HashMap<Uuid, String>,
    channels: HashMap<Uuid, Vec<String>>,
    /// The recipes one of whose components names each article a merge waiting merges, each once.
    recipes_naming: HashMap<Uuid, Vec<Uuid>>,
    /// The names of the articles kept, as a draft folds them (`key_of_a_new_article`).
    articles_kept: Vec<String>,
}

/// Whether a request waits: the figures of a line are those of a request waiting alone.
fn is_waiting(request: &Request) -> bool {
    request.state.kind() == RequestStateKind::Waiting
}

/// The names of the new articles of the lines of a recipe written whole, as the wire keeps them.
pub(super) fn new_article_names(recipe: &serde_json::Value) -> Vec<&str> {
    let lines = recipe
        .get("lines")
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    lines
        .iter()
        .filter(|line| {
            line.pointer("/content/kind")
                .and_then(serde_json::Value::as_str)
                == Some(NEW_INGREDIENT)
        })
        .filter_map(|line| {
            line.pointer("/content/name")
                .and_then(serde_json::Value::as_str)
        })
        .collect()
}

/// The kind of a line of a recipe written whole that creates its article, as `DraftLineKept`
/// writes it.
const NEW_INGREDIENT: &str = "new_ingredient";

impl FiguresOfTheLines {
    /// How many articles a recipe written whole would create, as its draft makes them: each name
    /// once by the draft's own key, and, for a request waiting, none whose name folds as an
    /// article kept now, as the inspector counts them; none for another request.
    pub(super) fn new_articles(&self, request: &Request) -> Option<usize> {
        let Asked::WholeRecipe { recipe } = &request.asks else {
            return None;
        };
        let mut new: Vec<String> = Vec::new();
        for key in new_article_names(recipe)
            .into_iter()
            .filter_map(key_of_a_new_article)
        {
            if (is_waiting(request) && self.articles_kept.contains(&key)) || new.contains(&key) {
                continue;
            }
            new.push(key);
        }
        Some(new.len())
    }

    /// What the line of the deletion of a recipe says before the time it was asked: its batch and
    /// the channels it is sold on (`8 parts par fournée, vendue sur 2 canaux.`); none for another
    /// object, a recipe gone or a request decided.
    pub(super) fn of_a_deletion(&self, request: &Request) -> Option<String> {
        let Asked::Deletion { object } = &request.asks else {
            return None;
        };
        if object.kind != RECIPE || !is_waiting(request) {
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

    /// How many recipes a merge waiting repoints: those one of whose components names the article
    /// merged now, each once. The preview of the merge reads them on its side
    /// (`recipes_following`), which the inspector says: two reads of the same recipes, which
    /// agree. None for another request or one decided.
    pub(super) fn recipes_repointed(&self, request: &Request) -> Option<usize> {
        let Asked::Merge {
            merged_article_id, ..
        } = &request.asks
        else {
            return None;
        };
        if !is_waiting(request) {
            return None;
        }
        self.recipes_naming.get(merged_article_id).map(Vec::len)
    }
}

/// The figures of the lines of the requests waiting, in as many reads whatever their number: the
/// recipes with their components once when a recipe's deletion or a merge waits, the channels
/// with their sales once when a recipe's deletion does, and the articles once when a recipe
/// written whole with a new article does.
pub(super) async fn figures_of_the_lines<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    requests: &[&Request],
) -> Result<FiguresOfTheLines, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let waiting = || {
        requests
            .iter()
            .filter(|request| request.state.kind() == RequestStateKind::Waiting)
    };
    let deleted: Vec<Uuid> = waiting()
        .filter_map(|request| match &request.asks {
            Asked::Deletion { object } if object.kind == RECIPE => Uuid::parse_str(&object.id).ok(),
            _ => None,
        })
        .collect();
    let merged: Vec<Uuid> = waiting()
        .filter_map(|request| match &request.asks {
            Asked::Merge {
                merged_article_id, ..
            } => Some(*merged_article_id),
            _ => None,
        })
        .collect();
    let mut figures = FiguresOfTheLines {
        batches: HashMap::new(),
        channels: HashMap::new(),
        recipes_naming: merged.iter().map(|id| (*id, Vec::new())).collect(),
        articles_kept: Vec::new(),
    };
    let creates_articles = waiting().any(|request| {
        matches!(&request.asks, Asked::WholeRecipe { recipe } if !new_article_names(recipe).is_empty())
    });
    if creates_articles {
        figures.articles_kept = list_articles(costs.costs.purchasing)
            .await
            .map_err(ErrorDto::database)?
            .iter()
            .map(|article| article.name().folded().to_string())
            .collect();
    }
    if deleted.is_empty() && merged.is_empty() {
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
        for component in recipe.components() {
            if let ComponentHeldContent::Ingredient { article_id, .. } = component.content()
                && let Some(naming) = figures.recipes_naming.get_mut(&Uuid::from(*article_id))
                && !naming.contains(&id)
            {
                naming.push(id);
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
    counted_parts: CountedParts,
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
        let costed = costs_at_another_price(&on_the_day(costs, &on), prices, counted_parts).await?;
        sections.push(what_it_changes(&costed));
    }
    Ok(sections)
}

/// The recipes whose cost per unit changes, counted, and the one most hit: the one whose cost per
/// unit changes the most in proportion of its cost before, a cost from nothing above any
/// proportion, the first given of equals.
fn what_it_changes(costed: &CostsAtAnotherPrice) -> RequestSection {
    let recipes = changed(costed);
    let most_hit = recipes
        .iter()
        .copied()
        .map(|recipe| {
            let change = HowMuchItChanges::of(
                recipe.before.per_unit.amount(),
                recipe.after.per_unit.amount(),
            );
            (recipe, change)
        })
        .fold(
            None::<(&RecipeAtAnotherPrice, HowMuchItChanges)>,
            |most, one| match most {
                Some(most) if !one.1.is_more_than(&most.1) => Some(most),
                _ => Some(one),
            },
        )
        .map(|(recipe, _)| recipe);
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

/// How much a cost per unit changes, whatever its way: in proportion of its cost before, or from
/// a cost of nothing, which no proportion measures and which is more than any.
#[derive(Debug, Clone, PartialEq)]
enum HowMuchItChanges {
    InProportion(comptoir_kernel::Ratio),
    FromNothing,
}

impl HowMuchItChanges {
    fn of(before: &Amount, after: &Amount) -> Self {
        let difference = after.minus(before);
        let magnitude = if difference.sign() == Sign::Negative {
            Amount::zero().minus(&difference)
        } else {
            difference
        };
        match magnitude.euros().divided_by(before.euros()) {
            Ok(ratio) => Self::InProportion(ratio),
            Err(_) => Self::FromNothing,
        }
    }

    fn is_more_than(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::FromNothing, Self::InProportion(_)) => true,
            (Self::InProportion(one), Self::InProportion(other)) => {
                one.compare(other) == Sign::Positive
            }
            _ => false,
        }
    }
}

/// The recipe written whole of a request, read as its operation reads it, before it exists: its
/// icon, its tags, its components (an article, a recipe or a new article without an offer), its
/// steps and their totals, and the full cost it would have (`Activite-demande-recette`). None
/// when it is not read: the request can then only be refused, which `notAccepted` says.
async fn whole_recipe_sections<P, R, I, A, V>(
    purchasing: &SqlitePurchasingPorts<'_>,
    costs: &FullCostsPorts<'_, P, R, I, A, V, SqliteFailure>,
    recipe: &serde_json::Value,
    counted_parts: CountedParts,
) -> Result<Option<WholeRecipeShown>, ErrorDto>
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
    let read = match draft_read(&ports, &draft).await {
        Ok(read) => read,
        Err(failure @ ErrorDto::Database { .. }) => return Err(failure),
        Err(_) => return Ok(None),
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
    let mut new_on_a_line: Vec<Uuid> = Vec::new();
    for line in &to_create.lines {
        if let DraftLineOf::Article(id) = line.of
            && new_ids.contains(&Uuid::from(id))
            && !new_on_a_line.contains(&Uuid::from(id))
        {
            new_on_a_line.push(Uuid::from(id));
        }
    }
    let new_count = new_on_a_line.len();
    let mut components_meta = number(to_create.lines.len());
    if new_count > 0 {
        let new = counted(new_count, "nouvel article", "nouveaux articles");
        components_meta = format!("{components_meta}, dont {new}");
    }
    // A step whose appliance's name is one of the venue's uses it, as a step typed by hand does.
    let defined: Vec<(&str, Step)> = to_create
        .steps
        .iter()
        .enumerate()
        .filter_map(|(at, content)| {
            let text = content.text.as_str();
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
            .map(|step| (text, step))
        })
        .collect();
    let steps: Vec<Step> = defined.iter().map(|(_, step)| step.clone()).collect();
    let for_the_steps: Vec<recipes::Appliance> =
        appliances.iter().map(as_a_step_reads_it).collect();
    let totals: Vec<String> = step_totals_said(&steps, &for_the_steps)
        .into_iter()
        .map(|fact| format!("{} {}", fact.value, fact.said))
        .collect();
    let steps_meta = if totals.is_empty() {
        number(defined.len())
    } else {
        format!(
            "{}, avec {}",
            number(defined.len()),
            joined_in_french(&totals)
        )
    };
    let step_lines = defined
        .iter()
        .enumerate()
        .map(|(at, (text, _))| RequestLine {
            label: format!("{}. {text}", at + 1),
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
    let mut tags = Vec::new();
    if let Some(category) = category_of(purchasing, to_create).await? {
        tags.push(category);
    }
    if let Ok(r#yield) = recipes::Yield::define(
        yield_quantity.clone(),
        to_create.recipe.r#yield.noun.as_deref(),
    ) {
        tags.push(batch_shown(&r#yield));
    }
    let icon = icon_of_the_recipe_to_create(to_create);
    let mut sections = vec![
        section("Composants", Some(components_meta), lines),
        section("\u{C9}tapes", Some(steps_meta), step_lines),
    ];
    // A cost the domain cannot compute (a fault of the stores, never of the request) is left out.
    let Some((cost, cost_shown)) =
        full_cost_of_a_recipe_to_be(costs, recipe_to_cost, new_to_cost, counted_parts).await?
    else {
        return Ok(Some((icon, tags, sections)));
    };
    let total = cost.total(super::full_costs::counted_of(counted_parts));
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
    sections.push(cost_section);
    Ok(Some((icon, tags, sections)))
}

/// A recipe written whole as its inspector shows it: its icon, its tags and its sections.
type WholeRecipeShown = (String, Vec<String>, Vec<RequestSection>);

/// The name of the category a recipe written whole is put in: a new one, or one kept; none when
/// it is in none.
async fn category_of(
    purchasing: &SqlitePurchasingPorts<'_>,
    to_create: &recipes::DraftToCreate,
) -> Result<Option<String>, ErrorDto> {
    if let Some(category) = &to_create.new_category {
        return Ok(Some(category.name().value().to_string()));
    }
    let Some(id) = to_create.recipe.category_id else {
        return Ok(None);
    };
    let categories = recipes::list_categories(purchasing.unit)
        .await
        .map_err(ErrorDto::database)?;
    Ok(categories
        .iter()
        .find(|category| category.id() == id)
        .map(|category| category.name().value().to_string()))
}

/// What a merge changes, as its preview says it, and the cost of each recipe that follows the
/// article kept before and after it (`Activite-demande-fusion`). The recipes repointed are those
/// that name the article merged now, as the preview reads them; the line of the request reads
/// them on its side, and the two agree.
fn merge_sections(previewed: &MergePreviewed, kept: String) -> Vec<RequestSection> {
    let merge = &previewed.shown;
    let following: Vec<&str> = merge
        .recipes_following
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    let mut repointed = line("Recettes repoint\u{E9}es", number(following.len()));
    repointed.detail = (!following.is_empty()).then(|| following.join(", "));
    let of_the_preview = |change: &ShownChange| RequestLine {
        label: change.label.clone(),
        detail: change.detail.clone(),
        before: None,
        value: change.value.clone(),
        icon: None,
        warns: false,
    };
    let lines = vec![
        line("Devient", kept),
        repointed,
        of_the_preview(&previewed.offers_moved),
        of_the_preview(&previewed.preferred_offer),
    ];
    let ids: Vec<&str> = merge
        .recipes_following
        .iter()
        .map(|recipe| recipe.id.as_str())
        .collect();
    let cost_lines = previewed
        .costs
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

/// What a change of dose would change, as its inspector says it from its preview, the sheet "Doser
/// … en …" in the sections of a request (decided by Bram on 2026-12-23): the weights it needs, the
/// offers, the lines of the recipes, the packaging and the invoices to review it touches, each with
/// what becomes of it, then "Ce que ça change" with the recipes whose cost would be incomplete. A
/// change its sales block shows what blocks it alone.
fn dose_sections(previewed: &ShownArticleDose) -> Vec<RequestSection> {
    if let Some(blocked) = &previewed.blocked {
        let mut said = line(&blocked.title, String::new());
        said.value = None;
        said.detail = Some(blocked.text.clone());
        said.warns = true;
        return vec![section("Ce que le dosage change", None, vec![said])];
    }
    let mut sections = Vec::new();
    if !previewed.weights.is_empty() {
        let weights = previewed
            .weights
            .iter()
            .map(|weight| {
                let value = weight.value.as_ref().map_or_else(
                    || "inconnu".to_string(),
                    |held| format!("{} {}", held.value, mass_unit_said(held.unit)),
                );
                let mut weighed = line(&weight.label, value);
                weighed.detail = Some(weight.hint.clone());
                weighed
            })
            .collect();
        sections.push(section("Poids", None, weights));
    }
    let rows = |title: &str, rows: &[ShownDoseRow]| {
        (!rows.is_empty()).then(|| {
            let lines = rows
                .iter()
                .map(|row| RequestLine {
                    label: row.title.clone(),
                    detail: Some(row.detail.clone()),
                    before: None,
                    value: row
                        .tag
                        .clone()
                        .or_else(|| match (&row.value, &row.unit_shown) {
                            (Some(value), Some(unit)) if !value.is_empty() => {
                                Some(format!("{value} {unit}"))
                            }
                            _ => None,
                        }),
                    icon: None,
                    warns: row.warns,
                })
                .collect();
            section(title, Some(number(rows.len())), lines)
        })
    };
    sections.extend(rows("Offres", &previewed.offers));
    sections.extend(rows("Recettes", &previewed.recipes));
    sections.extend(rows("Emballages", &previewed.packaging));
    if !previewed.invoices.is_empty() {
        let invoices = previewed
            .invoices
            .iter()
            .map(|invoice| {
                let mut named = line(&invoice.title, String::new());
                named.value = None;
                named.detail = Some(invoice.detail.clone());
                named.warns = invoice.warns;
                named
            })
            .collect();
        let mut to_review = section(
            "Factures \u{E0} relire",
            Some(number(previewed.invoices.len())),
            invoices,
        );
        to_review.note = previewed.invoices_said.clone();
        sections.push(to_review);
    }
    let mut changes: Vec<RequestLine> = previewed
        .changes
        .iter()
        .map(|change| RequestLine {
            label: change.label.clone(),
            detail: None,
            before: change.before.clone(),
            value: Some(change.value.clone()),
            icon: None,
            warns: false,
        })
        .collect();
    if let Some(incomplete) = &previewed.incomplete {
        let mut said = line(&incomplete.title, String::new());
        said.value = None;
        said.detail = Some(incomplete.text.clone());
        said.warns = true;
        changes.push(said);
    }
    if !changes.is_empty() || previewed.changes_said.is_some() {
        let mut changed = section("Ce que \u{E7}a change", None, changes);
        changed.note = previewed.changes_said.clone();
        sections.push(changed);
    }
    sections
}

/// The unit of a weight as a line writes it after its value: `g`, `kg`.
fn mass_unit_said(unit: crate::contract::Unit) -> &'static str {
    match unit {
        crate::contract::Unit::Kilogram => "kg",
        _ => "g",
    }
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
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        super::read_request_inner(&purchasing, &journal, &costs, counted_parts, id).await
    }
}

#[cfg(test)]
mod tests {
    use comptoir_kernel::Amount;

    use super::HowMuchItChanges;

    fn change(before: u32, after: u32) -> HowMuchItChanges {
        HowMuchItChanges::of(&Amount::of_cents(before), &Amount::of_cents(after))
    }

    /// CPT-16.17: a cost per unit that was nothing is the most hit, above any proportion, and two
    /// proportions rank by their size whatever their way.
    #[test]
    fn a_cost_from_nothing_is_more_hit_than_any_proportion() {
        assert_eq!(change(0, 10), HowMuchItChanges::FromNothing);
        assert!(change(0, 10).is_more_than(&change(100, 300)));
        assert!(!change(100, 300).is_more_than(&change(0, 10)));
        assert!(!change(0, 10).is_more_than(&change(0, 20)));
        assert!(change(100, 300).is_more_than(&change(100, 110)));
        assert!(change(100, 10).is_more_than(&change(100, 150)));
    }
}
