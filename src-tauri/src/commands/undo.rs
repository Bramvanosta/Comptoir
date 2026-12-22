//! The operations of the undo of a write from the change journal (CPT-16.9): a write read to undo,
//! as the inspector of Activité and the sheet "Annuler ce changement ?" show it, and its undo.
//! Whether it undoes is read by undoing it in a unit that keeps nothing (`whether_it_undoes`), so
//! that the answer is the one the undo gives, the rules of each context included; what an undo of
//! purchase prices or of a preferred offer changes is costed at another price (CPT-15.7) as the
//! last change of a price is (CPT-15.9). Every sentence is written here; the interface computes
//! nothing.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Display;

use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeJournalReading, FieldChange, LaterChange,
    ListChangesPorts, ListedChange, ListedEntry, UndoOutcome, WriteId, WriteReading,
    read_listed_write, read_undone_writes,
};
use comptoir_kernel::{
    Amount, CalendarDay, Refusal, StationTime, TimeAtTheStation, UnitPrice, said_day_beside,
    shown_amount, shown_count,
};
use comptoir_profitability::{
    ApplianceReading, CostsAtAnotherPrice, OfferAtAnotherPrice, PricesToChange,
    SideOfThePricesGiven,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, ArticleReading, INVOICE_OBJECT_KIND, LastPriceChangePorts,
    OFFER_OBJECT_KIND, OfferPricesNowAndAfter, OfferReading, PURCHASE_PRICE_OBJECT_KIND,
    PurchasePriceReading, read_prices_undone,
};
use comptoir_recipes::{
    COMPONENT_OBJECT_KIND, IngredientReading, RECIPE_OBJECT_KIND, Recipe, RecipeReading,
    STEP_OBJECT_KIND,
};
use comptoir_sqlite::SqliteWriteUnit;
use uuid::Uuid;

use super::full_costs::costs_at_another_price;
use super::journal::{action_of, actor_of};
use super::journal_said::{
    QUANTITY_LABEL, named_in_a_sentence, names_shown, ratio_of, said_of, values_shown,
};
use super::offer_comparison::{changed, detail_of, per_unit_shown, recipes_counted};
use super::recipe_draft::with_its_first_letter;
use crate::contract::{
    CountedParts, ErrorDto, JournalActor, JournalNamesShown, JournalSaid, RecipeOfAnUndo,
    ShownObjectOfAWrite, ShownValueOfAWrite, ShownWriteToUndo, UndoReason, WholeObjectChange,
    WriteNotUndone, WriteNotUndoneShown, WriteUndone, sentence_of,
};
use crate::journal::JournalPorts;
use crate::journal_to_read::OBJECT_NAMINGS;
use crate::profitability::{FullCostsPorts, VenueReadings};
use crate::undo::{UndoWriteOutcome, UndoWriteRequest, undo_write, whether_it_undoes};

/// The reason the screens say for a refusal of the undo itself, the same for a write and for the
/// banner of a deletion. A write across contexts is refused only by the undo of one context, which
/// no command asks since CPT-16.18: said `not_undoable`, as a write no command undoes.
pub(crate) fn reason_of_the_undo(outcome: &UndoOutcome) -> UndoReason {
    match outcome {
        UndoOutcome::NothingToUndo => UndoReason::NothingToUndo,
        UndoOutcome::NameTaken => UndoReason::NameTaken,
        UndoOutcome::Gone => UndoReason::Gone,
        UndoOutcome::PlaceTaken => UndoReason::PlaceTaken,
        UndoOutcome::Unreadable => UndoReason::Unreadable,
        UndoOutcome::ChangedSince(_) => UndoReason::ChangedSince,
        UndoOutcome::NotUndoable | UndoOutcome::AcrossContexts => UndoReason::NotUndoable,
    }
}

/// The reason the screens say for a refusal of the undo of a write: the refusal of the undo, or
/// the refusal of a context by its own rules, which what changed since no longer meets
/// (`refused_since`).
pub(crate) fn reason_of_a_write(outcome: &UndoWriteOutcome) -> UndoReason {
    match outcome {
        UndoWriteOutcome::Undo(undo) => reason_of_the_undo(undo),
        UndoWriteOutcome::Purchasing(_)
        | UndoWriteOutcome::Recipes(_)
        | UndoWriteOutcome::Profitability(_)
        | UndoWriteOutcome::Forecast(_) => UndoReason::RefusedSince,
        UndoWriteOutcome::Request { .. } => UndoReason::NotUndoable,
    }
}

/// The refusal of the undo of a write, as its command answers it, its sentence as the sheet says
/// it (`refusal_said`).
async fn write_not_undone<J>(
    ports: &JournalPorts<'_, J>,
    write: WriteId,
    refusal: &Refusal<UndoWriteOutcome>,
) -> ErrorDto
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    match refusal_said(ports, write, refusal).await {
        Ok(said) => ErrorDto::WriteNotUndone {
            message: sentence_of(&refusal.message),
            data: WriteNotUndone {
                reason: reason_of_a_write(&refusal.outcome),
                said,
            },
        },
        Err(error) => error,
    }
}

/// The sentence of a reason a deletion does not come back: a deletion undone already is back.
pub(crate) fn deletion_reason_said(reason: UndoReason) -> &'static str {
    match reason {
        UndoReason::NothingToUndo => "C'est d\u{E9}j\u{E0} revenu.",
        reason => reason_said(reason),
    }
}

/// The sentence of a reason a write does not undo, other than a later change, which names it.
/// The core writes every reason; the screens show the sentence it gives.
pub(crate) fn reason_said(reason: UndoReason) -> &'static str {
    match reason {
        UndoReason::NothingToUndo => "Ce changement est d\u{E9}j\u{E0} annul\u{E9}.",
        UndoReason::NameTaken => "Son nom a \u{E9}t\u{E9} pris depuis.",
        UndoReason::Gone => "Ce dont il d\u{E9}pend a \u{E9}t\u{E9} supprim\u{E9} depuis.",
        UndoReason::PlaceTaken => "Sa place a \u{E9}t\u{E9} prise depuis.",
        UndoReason::Unreadable => "Le journal des modifications ne permet pas de le r\u{E9}tablir.",
        UndoReason::ChangedSince => {
            "Il a chang\u{E9} depuis. Annule d'abord ce changement-l\u{E0}."
        }
        UndoReason::NotUndoable => {
            concat!(
                "Ce changement a \u{E9}t\u{E9} fait par ",
                env!("COMPTOIR_PRODUCT_NAME"),
                " : il ne s'annule pas."
            )
        }
        UndoReason::RefusedSince => {
            "Ce qu'il touche a \u{E9}t\u{E9} utilis\u{E9} depuis : il ne s'annule plus."
        }
    }
}

/// The sentence of a refusal of the undo of a write: a later change named, a write with nothing
/// left to undo told apart by whether an undo undid it, what it did is no longer there (taken
/// away, or put back as it was by hand), or the journal holds no write of that identifier, every
/// other reason by `reason_said`.
async fn refusal_said<J>(
    ports: &JournalPorts<'_, J>,
    write: WriteId,
    refusal: &Refusal<UndoWriteOutcome>,
) -> Result<String, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    match &refusal.outcome {
        UndoWriteOutcome::Undo(UndoOutcome::ChangedSince(later)) => {
            changed_since_said(ports, later, UNDO_IT_FIRST).await
        }
        UndoWriteOutcome::Undo(UndoOutcome::NothingToUndo) => {
            let undone = read_undone_writes(ports.journal, &[write])
                .await
                .map_err(ErrorDto::database)?;
            if undone.undone_by(write).is_some() {
                return Ok(reason_said(UndoReason::NothingToUndo).to_string());
            }
            Ok(match listed_write(ports, write).await? {
                Some(_) => NOTHING_LEFT.to_string(),
                None => NO_SUCH_WRITE.to_string(),
            })
        }
        UndoWriteOutcome::Request { refusal: false } => Ok(AN_ASKING_IS_DECIDED.to_string()),
        UndoWriteOutcome::Request { refusal: true } => Ok(A_REFUSAL_STAYS.to_string()),
        outcome => Ok(reason_said(reason_of_a_write(outcome)).to_string()),
    }
}

/// What the asking of a request says when it is asked to undo.
const AN_ASKING_IS_DECIDED: &str = "Une demande ne s'annule pas : elle s'accepte ou se refuse.";

/// What the refusal of a request says when it is asked to undo.
const A_REFUSAL_STAYS: &str = "Un refus ne s'annule pas : la demande reste refus\u{E9}e.";

/// What a write that no undo undid says when nothing it did is left to undo.
const NOTHING_LEFT: &str = "Ce qu'il a fait n'est plus l\u{E0}.";

/// What an identifier no write of the journal has says.
const NO_SUCH_WRITE: &str = "Ce changement n'est pas dans le journal.";

/// The ports a write is read to undo through: the journal, the costs at another price, and the
/// unit of the database where it is undone without keeping anything, with the actor of the undo.
pub struct UndoReadPorts<'a, J, P, R, I, A, V, E> {
    pub journal: JournalPorts<'a, J>,
    pub costs: FullCostsPorts<'a, P, R, I, A, V, E>,
    pub unit: &'a SqliteWriteUnit,
    pub actor: &'a Actor,
    pub counted_parts: CountedParts,
}

/// A write of the journal, read with the names its objects had then.
pub(super) async fn listed_write<J>(
    ports: &JournalPorts<'_, J>,
    write: WriteId,
) -> Result<Option<ListedChange>, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    read_listed_write(
        ListChangesPorts {
            journal: ports.journal,
            namings: OBJECT_NAMINGS,
            station_time: ports.station_time,
        },
        write,
    )
    .await
    .map_err(ErrorDto::database)
}

/// What a write waiting on a later change says after it.
const UNDO_IT_FIRST: &str = "Annule d'abord ce changement-l\u{E0}.";

/// The sentence of a later change a write or a request waits on, then what to do: `Crème citron a
/// changé depuis, à 15:02. Annule d'abord ce changement-là.`, the day said before the time when it
/// is not today.
pub(super) async fn changed_since_said<J>(
    ports: &JournalPorts<'_, J>,
    later: &LaterChange,
    then: &str,
) -> Result<String, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    let read = listed_write(ports, later.write).await?;
    let named = read
        .as_ref()
        .and_then(|read| {
            read.entries.iter().find(|listed| {
                listed.entry.object_kind() == later.object_kind
                    && listed.entry.object_id() == later.object_id
            })
        })
        .map_or_else(
            || "Ce qu'il a chang\u{E9}".to_string(),
            |listed| {
                let kind = listed.entry.object_kind();
                named_in_a_sentence(kind, &names_shown(kind, &listed.object_names))
            },
        );
    let when = super::requests::when_said(ports.station_time, later.happened_at);
    Ok(format!("{named} a chang\u{E9} depuis, {when}. {then}"))
}

/// An object of the write as the inspector shows it, its values written as the detail writes them,
/// each with its row (`row_of`), and the icon of what a component is made of. A component added
/// or removed is one row (`whole_component`).
fn object_shown(listed: &ListedEntry, icon: Option<String>) -> ShownObjectOfAWrite {
    let entry = &listed.entry;
    let kind = entry.object_kind();
    let names = names_shown(kind, &listed.object_names);
    let said = said_of(kind);
    let values = values_shown(kind, entry.action(), entry.fields(), &listed.object_names);
    let whole = match entry.action() {
        ChangeAction::Created => Some(WholeObjectChange::Added),
        ChangeAction::Deleted => Some(WholeObjectChange::Removed),
        ChangeAction::Changed => None,
    };
    ShownObjectOfAWrite {
        icon,
        said,
        action: action_of(entry.action()),
        values: match (said, whole) {
            (JournalSaid::Component, Some(whole)) => vec![whole_component(&names, &values, whole)],
            _ => values
                .into_iter()
                .map(|(label, before, after)| row_of(said, &names, label, before, after))
                .collect(),
        },
        names_shown: names,
    }
}

/// The one row of a component added to a recipe or removed from it, rather than a row for its
/// article and one for its quantity, which goes with it: what it is with its quantity
/// (`bicarbonate alimentaire, 4 g`), and what the write did to it under it (acceptance of
/// 0.3.0-rc.2, CPT-34).
fn whole_component(
    names: &JournalNamesShown,
    values: &[(String, Option<String>, Option<String>)],
    whole: WholeObjectChange,
) -> ShownValueOfAWrite {
    let quantity = values
        .iter()
        .find(|(label, _, _)| label == QUANTITY_LABEL)
        .and_then(|(_, before, after)| before.as_ref().or(after.as_ref()));
    let title = quantity.map_or_else(
        || names.component.clone(),
        |quantity| format!("{}, {quantity}", names.component),
    );
    let detail = match whole {
        WholeObjectChange::Added => "Ajout\u{E9}",
        WholeObjectChange::Removed => "Retir\u{E9}",
    };
    ShownValueOfAWrite {
        label: COMPONENT_LABEL.to_string(),
        title,
        detail: Some(detail.to_string()),
        before: None,
        after: None,
        whole: Some(whole),
    }
}

/// The label of the row of a component added or removed whole.
const COMPONENT_LABEL: &str = "Composant";

/// A value of an object with its row in the inspector: a component titled by what it is, the value
/// under it in lower case; a price or an offer titled by the value, its supplier under it; any
/// other object titled by the value alone.
fn row_of(
    said: JournalSaid,
    names: &JournalNamesShown,
    label: String,
    before: Option<String>,
    after: Option<String>,
) -> ShownValueOfAWrite {
    let (title, detail) = match said {
        JournalSaid::Component => (
            names.component.clone(),
            Some(with_its_first_letter(&label, char::to_lowercase)),
        ),
        JournalSaid::PurchasePrice | JournalSaid::Offer => {
            (label.clone(), Some(names.supplier.clone()))
        }
        _ => (label.clone(), None),
    };
    ShownValueOfAWrite {
        label,
        title,
        detail,
        before,
        after,
        whole: None,
    }
}

/// The name of the object the line of the journal names, bold after its sentence, which titles
/// the inspector: an article, a supplier, a recipe, a category, the venue, a fixed charge, an
/// appliance or a channel by its own name; an offer, a variant and a price by their article; a
/// component and a step by their recipe; an amount by its charge; a dated value of a setting by
/// its day; a sale and its packaging by their channel; none for an object of no kind known.
fn object_named(said: JournalSaid, names: &JournalNamesShown) -> String {
    match said {
        JournalSaid::Offer | JournalSaid::Variant | JournalSaid::PurchasePrice => {
            names.article.clone()
        }
        JournalSaid::Component | JournalSaid::Step => names.recipe.clone(),
        JournalSaid::FixedChargeAmount => names.charge.clone(),
        JournalSaid::Sale | JournalSaid::SalePackaging => names.channel.clone(),
        JournalSaid::Invoice => format!("Facture {}", names.name),
        JournalSaid::Forecast => "Pr\u{E9}visionnel".to_string(),
        JournalSaid::Other => String::new(),
        _ => names.name.clone(),
    }
}

/// Whether a title shows an aid: its first word is `Aide`, whatever the case of its letters.
fn shows_an_aid(title: &str) -> bool {
    title
        .split_whitespace()
        .next()
        .is_some_and(|word| word.to_lowercase() == "aide")
}

/// What was done to the object `title` names, as the participle of the verb its line says,
/// agreeing with what the title shows: a recipe, a component (by its recipe), a step, a category,
/// a fixed charge and its amount, a request, an invoice, a sale, a charge and a person of the
/// forecast are feminine, and a loan or an aid of the forecast whose title shows an aid
/// (`Aide à la création`); a setting by its day, a sale and a packaging by their channel, an
/// investment, a loan, and every other object are masculine. An undo is `Annulé`.
fn done_said(
    said: JournalSaid,
    action: ChangeAction,
    is_an_undo: bool,
    title: &str,
) -> &'static str {
    if is_an_undo {
        return "Annul\u{E9}";
    }
    let feminine = matches!(
        said,
        JournalSaid::Recipe
            | JournalSaid::Component
            | JournalSaid::Step
            | JournalSaid::Category
            | JournalSaid::FixedCharge
            | JournalSaid::FixedChargeAmount
            | JournalSaid::Request
            | JournalSaid::Invoice
            | JournalSaid::ForecastSale
            | JournalSaid::ForecastCharge
            | JournalSaid::ForecastStaffMember
    ) || (said == JournalSaid::ForecastFinancing && shows_an_aid(title));
    let its_own = matches!(
        said,
        JournalSaid::Article
            | JournalSaid::Supplier
            | JournalSaid::Recipe
            | JournalSaid::Category
            | JournalSaid::Venue
            | JournalSaid::FixedCharge
            | JournalSaid::Appliance
            | JournalSaid::Channel
            | JournalSaid::Request
            | JournalSaid::Other
    );
    let dated = matches!(
        said,
        JournalSaid::TargetHourlyRate | JournalSaid::ProductionHours | JournalSaid::KwhPrice
    );
    let corrected = dated
        || matches!(
            said,
            JournalSaid::PurchasePrice | JournalSaid::FixedChargeAmount
        );
    let taken_off = dated
        || matches!(
            said,
            JournalSaid::Component | JournalSaid::FixedChargeAmount | JournalSaid::SalePackaging
        );
    let [masculine, feminine_one] = match action {
        ChangeAction::Created if said == JournalSaid::Sale => ["Mis en vente", "Mise en vente"],
        ChangeAction::Created if said == JournalSaid::Forecast => {
            ["Commenc\u{E9}", "Commenc\u{E9}e"]
        }
        ChangeAction::Created if its_own => ["Cr\u{E9}\u{E9}", "Cr\u{E9}\u{E9}e"],
        ChangeAction::Created if dated => ["Fix\u{E9}", "Fix\u{E9}e"],
        ChangeAction::Created => ["Ajout\u{E9}", "Ajout\u{E9}e"],
        ChangeAction::Changed if said == JournalSaid::Invoice => {
            ["Enregistr\u{E9}", "Enregistr\u{E9}e"]
        }
        ChangeAction::Changed if corrected => ["Corrig\u{E9}", "Corrig\u{E9}e"],
        ChangeAction::Changed => ["Modifi\u{E9}", "Modifi\u{E9}e"],
        ChangeAction::Deleted if said == JournalSaid::Sale => {
            ["Arr\u{EA}t\u{E9}", "Arr\u{EA}t\u{E9}e"]
        }
        ChangeAction::Deleted if taken_off => ["Retir\u{E9}", "Retir\u{E9}e"],
        ChangeAction::Deleted => ["Supprim\u{E9}", "Supprim\u{E9}e"],
    };
    if feminine { feminine_one } else { masculine }
}

/// An actor in the middle of a sentence: a person in lower case, `ce poste`; an assistant and the
/// system keep their names.
fn actor_in_a_sentence(actor: &JournalActor) -> String {
    match actor {
        JournalActor::Person { name_shown, .. } => {
            with_its_first_letter(name_shown, char::to_lowercase)
        }
        JournalActor::Assistant { name_shown, .. } | JournalActor::System { name_shown, .. } => {
            name_shown.clone()
        }
    }
}

/// When a write was done at the station, as the subtitle of the inspector says it: `aujourd'hui à
/// 14:12`, `hier à 09:05`, `le 28 nov. à 16:40`.
pub(super) fn when_said(station_time: &dyn StationTime, at: &TimeAtTheStation) -> String {
    let today = station_time.today();
    let time = at.time.format("%H:%M");
    if at.day == today {
        format!("aujourd'hui \u{E0} {time}")
    } else if at.day == today.previous() {
        format!("hier \u{E0} {time}")
    } else {
        format!("le {} \u{E0} {time}", said_day_beside(&at.day, &today))
    }
}

/// The identifier of the object of a kind an entry is named by, the first one at `nth` 0.
fn named_id(listed: &ListedEntry, kind: &str, nth: usize) -> Option<Uuid> {
    listed
        .object_names
        .iter()
        .filter(|named| named.kind == kind)
        .nth(nth)
        .and_then(|named| Uuid::parse_str(&named.id).ok())
}

/// The icon of a recipe, while it is there.
async fn recipe_icon<R, E>(recipes: &R, id: Uuid) -> Result<Option<String>, ErrorDto>
where
    R: RecipeReading<Error = E>,
    E: Display,
{
    let found = recipes
        .find_recipe(id.into())
        .await
        .map_err(ErrorDto::database)?;
    Ok(found.map(|recipe| recipe.icon().name().to_string()))
}

/// The icon of an article, while it is there.
async fn article_icon<P, E>(articles: &P, id: Uuid) -> Result<Option<String>, ErrorDto>
where
    P: ArticleReading<Error = E>,
    E: Display,
{
    let found = articles
        .find_article(id.into())
        .await
        .map_err(ErrorDto::database)?;
    Ok(found.map(|article| article.icon().as_str().to_string()))
}

/// What an icon is read from: an article, or a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum IconOf {
    Article(Uuid),
    Recipe(Uuid),
}

/// Where the icon of the object the title of a write names is read: the article of an article,
/// an offer, a variant or a price, the recipe of a recipe, a component or a step; none for any
/// other.
fn icon_of_the_title(listed: &ListedEntry) -> Option<IconOf> {
    let own = Uuid::parse_str(listed.entry.object_id()).ok();
    match said_of(listed.entry.object_kind()) {
        JournalSaid::Article => own.map(IconOf::Article),
        JournalSaid::Offer | JournalSaid::Variant | JournalSaid::PurchasePrice => {
            named_id(listed, ARTICLE_OBJECT_KIND, 0).map(IconOf::Article)
        }
        JournalSaid::Recipe => own.map(IconOf::Recipe),
        JournalSaid::Component | JournalSaid::Step => {
            named_id(listed, RECIPE_OBJECT_KIND, 0).map(IconOf::Recipe)
        }
        _ => None,
    }
}

/// Where the icon of what a component is made of is read: its article or the recipe it nests;
/// none for any other object.
fn icon_of_a_component(listed: &ListedEntry) -> Option<IconOf> {
    if listed.entry.object_kind() != COMPONENT_OBJECT_KIND {
        return None;
    }
    if let Some(article) = named_id(listed, ARTICLE_OBJECT_KIND, 0) {
        return Some(IconOf::Article(article));
    }
    // The recipe that holds the component is named first, the one it nests after it.
    named_id(listed, RECIPE_OBJECT_KIND, 1).map(IconOf::Recipe)
}

/// The icons of the articles and the recipes given, while they are there, each read once
/// however many objects of the write name it: a recipe written whole names its articles once
/// per component.
async fn icons_of<P, R, E>(
    articles: &P,
    recipes: &R,
    wanted: impl IntoIterator<Item = IconOf>,
) -> Result<HashMap<IconOf, Option<String>>, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E>,
    E: Display,
{
    let mut icons = HashMap::new();
    for of in wanted {
        if icons.contains_key(&of) {
            continue;
        }
        let icon = match of {
            IconOf::Article(id) => article_icon(articles, id).await?,
            IconOf::Recipe(id) => recipe_icon(recipes, id).await?,
        };
        icons.insert(of, icon);
    }
    Ok(icons)
}

/// The icon read of what it is read from, if any.
fn icon_in(icons: &HashMap<IconOf, Option<String>>, of: Option<IconOf>) -> Option<String> {
    of.and_then(|of| icons.get(&of).cloned().flatten())
}

/// The recipes the objects of a write reach at any depth: a recipe, and the recipe of a component
/// or a step, through the recipes that hold it; an article, of an offer, a variant or a price
/// too, through its components. Each once, by its name in the order French sorts them.
fn recipes_reached(entries: &[ListedEntry], recipes: &[Recipe]) -> Vec<RecipeOfAnUndo> {
    let mut reached: HashSet<String> = HashSet::new();
    let mut articles: HashSet<String> = HashSet::new();
    for listed in entries {
        let kind = listed.entry.object_kind();
        let named_of = |of_kind: &str| -> Vec<String> {
            listed
                .object_names
                .iter()
                .filter(|named| named.kind == of_kind)
                .map(|named| named.id.to_ascii_lowercase())
                .collect()
        };
        if kind == RECIPE_OBJECT_KIND {
            reached.insert(listed.entry.object_id().to_ascii_lowercase());
        } else if kind == COMPONENT_OBJECT_KIND || kind == STEP_OBJECT_KIND {
            // The recipe that holds the line is named first.
            reached.extend(named_of(RECIPE_OBJECT_KIND).into_iter().take(1));
        } else if kind == ARTICLE_OBJECT_KIND {
            articles.insert(listed.entry.object_id().to_ascii_lowercase());
        } else {
            reached.extend(named_of(RECIPE_OBJECT_KIND));
            articles.extend(named_of(ARTICLE_OBJECT_KIND));
        }
    }
    for recipe in recipes {
        let holds_an_article = recipe.components().iter().any(|component| {
            component
                .article_id()
                .is_some_and(|article| articles.contains(&article.to_string()))
        });
        if holds_an_article {
            reached.insert(recipe.id().to_string());
        }
    }
    loop {
        let holders: Vec<String> = recipes
            .iter()
            .filter(|recipe| !reached.contains(&recipe.id().to_string()))
            .filter(|recipe| {
                recipe.components().iter().any(|component| {
                    component
                        .nested_recipe_id()
                        .is_some_and(|nested| reached.contains(&nested.to_string()))
                })
            })
            .map(|recipe| recipe.id().to_string())
            .collect();
        if holders.is_empty() {
            break;
        }
        reached.extend(holders);
    }
    let mut named: Vec<RecipeOfAnUndo> = recipes
        .iter()
        .filter(|recipe| reached.contains(&recipe.id().to_string()))
        .map(|recipe| RecipeOfAnUndo {
            recipe_id: recipe.id().to_string(),
            name: recipe.name().value().to_string(),
            detail: None,
            now: None,
            after: None,
        })
        .collect();
    named.sort_by_key(|recipe| comptoir_kernel::folded_for_a_search(&recipe.name));
    named
}

/// The recipes whose cost per unit an undo changes, each now and after it.
fn recipes_costed(costs: &CostsAtAnotherPrice) -> Vec<RecipeOfAnUndo> {
    changed(costs)
        .into_iter()
        .map(|recipe| RecipeOfAnUndo {
            recipe_id: recipe.recipe_id.to_string(),
            name: recipe.name.clone(),
            detail: Some(detail_of(recipe)),
            now: Some(per_unit_shown(&recipe.before)),
            after: Some(per_unit_shown(&recipe.after)),
        })
        .collect()
}

/// The count of the recipes whose cost changes, said: `6 recettes changent de coût.`
fn costs_said(count: usize) -> String {
    match count {
        0 => "Aucune recette ne change de co\u{FB}t.".to_string(),
        1 => "1 recette change de co\u{FB}t.".to_string(),
        _ => format!("{} changent de co\u{FB}t.", recipes_counted(count)),
    }
}

/// The count of the recipes an undo reaches, said: `3 recettes sont concernées.`
fn reach_said(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 recette est concern\u{E9}e.".to_string()),
        _ => Some(format!("{} sont concern\u{E9}es.", recipes_counted(count))),
    }
}

/// The offer whose being preferred an undo brings back, and whether it is the preferred offer of
/// its article again, else of its variant alone: a write that changed only which offer of an
/// article, or of a variant, is preferred (`isPreferred`, `isPreferredInVariant`), the offer it
/// stopped being preferred. The article's preference is said only when `isPreferred` changed.
fn preferred_again(entries: &[ListedEntry]) -> Option<(Uuid, bool)> {
    const OF_THE_ARTICLE: &str = "isPreferred";
    const IN_THE_VARIANT: &str = "isPreferredInVariant";
    let is_a_preference =
        |field: &FieldChange| [OF_THE_ARTICLE, IN_THE_VARIANT].contains(&field.name());
    let only_preferences = !entries.is_empty()
        && entries.iter().all(|listed| {
            listed.entry.object_kind() == OFFER_OBJECT_KIND
                && listed.entry.action() == ChangeAction::Changed
                && listed.entry.fields().iter().all(is_a_preference)
        });
    if !only_preferences {
        return None;
    }
    let of_the_article = entries.iter().any(|listed| {
        listed
            .entry
            .fields()
            .iter()
            .any(|field| field.name() == OF_THE_ARTICLE)
    });
    let wanted = if of_the_article {
        OF_THE_ARTICLE
    } else {
        IN_THE_VARIANT
    };
    let before = entries.iter().find(|listed| {
        listed.entry.fields().iter().any(|field| {
            field.name() == wanted
                && field.before().and_then(serde_json::Value::as_bool) == Some(true)
        })
    })?;
    let offer = Uuid::parse_str(before.entry.object_id()).ok()?;
    Some((offer, of_the_article))
}

/// What an undo of one price of one offer brings back, said, and the value the inspector shows
/// for it, the current price before and after the write.
fn price_said(
    entry: &ChangeEntry,
    offer: &OfferPricesNowAndAfter,
    today: &comptoir_kernel::CalendarDay,
) -> (String, ShownValueOfAWrite) {
    let now = offer.now_on(today);
    let after = offer.after_on(today);
    let article = offer.article.name().value().to_string();
    let current_changes = now.map(|price| price.id()) != after.map(|price| price.id())
        || now.map(|price| price.amount()) != after.map(|price| price.amount());
    let id = entry.object_id();
    // The price that comes back is itself the current price again: said by `il`.
    let itself = after.is_some_and(|price| price.id().to_string() == id);
    let becomes = match after {
        Some(_) if current_changes && itself && entry.action() == ChangeAction::Deleted => {
            format!(" : il redevient le prix actuel de {article}")
        }
        Some(_) if itself => String::new(),
        Some(price) if current_changes => format!(
            " : {} redevient le prix actuel de {article}",
            shown_amount(price.amount())
        ),
        None if current_changes => format!(" : {article} n'a plus de prix actuel"),
        _ => String::new(),
    };
    let find = |prices: &[comptoir_purchasing::PurchasePrice]| {
        prices
            .iter()
            .find(|price| price.id().to_string() == id)
            .cloned()
    };
    let said = match entry.action() {
        ChangeAction::Created => find(&offer.now).map(|price| {
            format!(
                "Le prix de {} du {} est retir\u{E9}{becomes}.",
                shown_amount(price.amount()),
                said_day_beside(price.date(), today)
            )
        }),
        ChangeAction::Deleted => find(&offer.after).map(|price| {
            format!(
                "Le prix de {} du {} revient{becomes}.",
                shown_amount(price.amount()),
                said_day_beside(price.date(), today)
            )
        }),
        ChangeAction::Changed => find(&offer.after).map(|price| {
            format!(
                "Le prix du {} revient \u{E0} {}{becomes}.",
                said_day_beside(price.date(), today),
                shown_amount(price.amount())
            )
        }),
    }
    .unwrap_or_else(|| format!("Le prix de {article} revient{becomes}."));
    let value = ShownValueOfAWrite {
        label: "Prix".to_string(),
        title: "Prix".to_string(),
        detail: None,
        before: after.map(|price| shown_amount(price.amount())),
        after: now.map(|price| shown_amount(price.amount())),
        whole: None,
    };
    (said, value)
}

/// A sentence closed by its period, unless it ends with the period of an abbreviation: `28 nov.`.
fn closed(sentence: String) -> String {
    if sentence.ends_with('.') {
        sentence
    } else {
        format!("{sentence}.")
    }
}

/// Things listed as a sentence lists them: `A`, `A et B`, `A, B et C`.
fn listed_in_a_sentence(things: &[String]) -> String {
    match things {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} et {last}", first.join(", ")),
    }
}

/// A price of a recording as the undo says it, from the value its entry gives on the side given:
/// its article, the amount of its pack and its day, `Beurre doux 82 % à 9,60 € du 28 nov.`.
fn price_of_a_recording_said(listed: &ListedEntry, before: bool, today: &CalendarDay) -> String {
    let side = |name: &str| {
        listed
            .entry
            .fields()
            .iter()
            .find(|field| field.name() == name)
            .and_then(|field| {
                if before {
                    field.before()
                } else {
                    field.after()
                }
            })
    };
    let article = names_shown(PURCHASE_PRICE_OBJECT_KIND, &listed.object_names).article;
    let amount = side("amount")
        .and_then(ratio_of)
        .map(|euros| shown_amount(&Amount::of_euros(euros)));
    let day = side("date")
        .and_then(serde_json::Value::as_str)
        .and_then(|day| CalendarDay::parse(day).ok())
        .map(|day| said_day_beside(&day, today));
    match (amount, day) {
        (Some(amount), Some(day)) => format!("{article} \u{E0} {amount} du {day}"),
        (Some(amount), None) => format!("{article} \u{E0} {amount}"),
        _ => article,
    }
}

/// What the undo of a write that holds an invoice brings back, said whole (CPT-29.17): for a
/// recording, the invoice back to review, the prices it wrote taken away, those it corrected back
/// to their amount, and the articles it created deleted, `La facture EX-2041 revient à relire. 2
/// prix sont retirés : Beurre doux 82 % à 9,60 € du 28 nov. et Mascarpone 40 % à 3,40 € du 28 nov.
/// L'article Mascarpone 40 % est supprimé.`; for the undo of a recording, Rétablir, the invoice
/// recorded again with them. None for any other write.
fn recording_undo_said(entries: &[ListedEntry], today: &CalendarDay) -> Option<String> {
    let invoice = entries
        .iter()
        .find(|listed| listed.entry.object_kind() == INVOICE_OBJECT_KIND)?;
    let recorded = invoice
        .entry
        .fields()
        .iter()
        .find(|field| field.name() == "state")
        .and_then(FieldChange::after)
        .and_then(serde_json::Value::as_str)
        == Some("recorded");
    let number = names_shown(INVOICE_OBJECT_KIND, &invoice.object_names).name;
    let of_kind = |kind: &str, action: ChangeAction| -> Vec<&ListedEntry> {
        entries
            .iter()
            .filter(|listed| listed.entry.object_kind() == kind && listed.entry.action() == action)
            .collect()
    };
    // The undo of a recording deletes what it created; the undo of that undo brings back what that
    // undo deleted.
    let gone = if recorded {
        ChangeAction::Created
    } else {
        ChangeAction::Deleted
    };
    let mut said = vec![if recorded {
        format!("La facture {number} revient \u{E0} relire.")
    } else {
        format!("La facture {number} est enregistr\u{E9}e \u{E0} nouveau.")
    }];
    // Said in the order the recording wrote them: an undo takes them away the latest first.
    let in_the_order_written = |mut said: Vec<String>| {
        if !recorded {
            said.reverse();
        }
        said
    };
    let prices = in_the_order_written(
        of_kind(PURCHASE_PRICE_OBJECT_KIND, gone)
            .into_iter()
            .map(|listed| price_of_a_recording_said(listed, !recorded, today))
            .collect(),
    );
    if !prices.is_empty() {
        let (one, many) = if recorded {
            ("est retir\u{E9}", "sont retir\u{E9}s")
        } else {
            ("revient", "reviennent")
        };
        let verb = if prices.len() == 1 { one } else { many };
        said.push(closed(format!(
            "{} {verb} : {}",
            shown_count(
                u64::try_from(prices.len()).unwrap_or(u64::MAX),
                "prix",
                "prix"
            ),
            listed_in_a_sentence(&prices)
        )));
    }
    for corrected in of_kind(PURCHASE_PRICE_OBJECT_KIND, ChangeAction::Changed) {
        let back_to = price_of_a_recording_said(corrected, true, today);
        said.push(closed(format!("Le prix redevient {back_to}")));
    }
    let articles = in_the_order_written(
        of_kind(ARTICLE_OBJECT_KIND, gone)
            .into_iter()
            .map(|listed| names_shown(ARTICLE_OBJECT_KIND, &listed.object_names).name)
            .collect(),
    );
    match (articles.as_slice(), recorded) {
        ([], _) => {}
        ([one], true) => said.push(format!("L'article {one} est supprim\u{E9}.")),
        ([one], false) => said.push(format!("L'article {one} revient.")),
        (_, true) => said.push(format!(
            "Les articles {} sont supprim\u{E9}s.",
            listed_in_a_sentence(&articles)
        )),
        (_, false) => said.push(format!(
            "Les articles {} reviennent.",
            listed_in_a_sentence(&articles)
        )),
    }
    Some(said.join(" "))
}

/// What the undo of a write that is not one of prices brings back, said.
fn write_said(lead: &ListedEntry, others: usize) -> String {
    let kind = lead.entry.object_kind();
    let named = named_in_a_sentence(kind, &names_shown(kind, &lead.object_names));
    let with = if others > 0 {
        format!(
            ", avec {}",
            shown_count(
                u64::try_from(others).unwrap_or(u64::MAX),
                "autre objet",
                "autres objets"
            )
        )
    } else {
        String::new()
    };
    match lead.entry.action() {
        ChangeAction::Created => {
            format!("Ce qui a \u{E9}t\u{E9} cr\u{E9}\u{E9} est supprim\u{E9} : {named}{with}.")
        }
        ChangeAction::Deleted => {
            format!("Ce qui a \u{E9}t\u{E9} supprim\u{E9} revient : {named}{with}.")
        }
        ChangeAction::Changed => format!("{named} revient \u{E0} ce qu'il \u{E9}tait{with}."),
    }
}

/// A write of the journal read to undo, as the inspector and the sheet "Annuler ce changement ?"
/// show it: its objects with their values before and after, whether it undoes and else why, in
/// the words of `Activite-plus-annulable`, what its undo brings back, said whole, and the recipes
/// it changes. For a write of purchase prices, each recipe that reaches their articles at any
/// depth with its cost per unit now and once the prices come back (CPT-15.7, composed as
/// CPT-15.9 composes it); for a write that changed the preferred offer of an article, now and
/// with the offer preferred before; for any other, the recipes its objects reach, named without
/// a figure. Nothing is kept: whether it undoes is read by undoing it in a unit that keeps
/// nothing. An unknown write is refused `write_not_undone` with `nothing_to_undo`.
pub async fn read_write_to_undo_inner<J, P, R, I, A, V, E>(
    ports: &UndoReadPorts<'_, J, P, R, I, A, V, E>,
    write: Uuid,
) -> Result<ShownWriteToUndo, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
    P: ArticleReading<Error = E> + OfferReading<Error = E> + PurchasePriceReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let write = WriteId::new(write);
    let Some(listed) = listed_write(&ports.journal, write).await? else {
        let refusal = Refusal {
            outcome: UndoWriteOutcome::Undo(UndoOutcome::NothingToUndo),
            message: format!("no write has the identifier {write}"),
        };
        return Err(write_not_undone(&ports.journal, write, &refusal).await);
    };
    let undoes = whether_it_undoes(
        ports.unit,
        UndoWriteRequest {
            write,
            actor: ports.actor.clone(),
        },
    )
    .await
    .map_err(ErrorDto::database)?;
    let not_undone = match &undoes {
        Ok(()) => None,
        Err(refusal) => {
            let reason = reason_of_a_write(&refusal.outcome);
            let said = refusal_said(&ports.journal, write, refusal).await?;
            Some(WriteNotUndoneShown { reason, said })
        }
    };
    let costs = &ports.costs.costs;
    // The entry the title names: the write's own, else its first.
    let lead_icon = listed
        .entries
        .iter()
        .find(|entry| entry.entry == listed.entry)
        .or(listed.entries.first())
        .and_then(icon_of_the_title);
    let icons = icons_of(
        costs.purchasing,
        costs.recipes,
        lead_icon
            .into_iter()
            .chain(listed.entries.iter().filter_map(icon_of_a_component)),
    )
    .await?;
    let mut objects: Vec<ShownObjectOfAWrite> = listed
        .entries
        .iter()
        .map(|entry| object_shown(entry, icon_in(&icons, icon_of_a_component(entry))))
        .collect();
    let today = costs.station_time.today();
    let written: Vec<ChangeEntry> = listed
        .entries
        .iter()
        .map(|entry| entry.entry.clone())
        .collect();
    let prices = read_prices_undone(
        LastPriceChangePorts {
            articles: costs.purchasing,
            offers: costs.purchasing,
            prices: costs.purchasing,
            station_time: costs.station_time,
        },
        &written,
    )
    .await
    .map_err(ErrorDto::database)?;
    let mut said: Option<String> = None;
    let mut to_change: Option<PricesToChange> = None;
    if let Some(offers) = prices.as_ref().filter(|offers| !offers.is_empty()) {
        let at: Vec<OfferAtAnotherPrice> = offers
            .iter()
            .filter_map(|offer| {
                let priced = offer.unit_price_after_on(&today).ok()?;
                Some(OfferAtAnotherPrice {
                    offer_id: Uuid::from(offer.offer.id()).into(),
                    price: UnitPrice::of(&priced.amount, &priced.per).ok()?,
                })
            })
            .collect();
        if at.len() == offers.len() {
            to_change = Some(PricesToChange::OffersAtAnotherPrice {
                offers: at,
                side: SideOfThePricesGiven::After,
            });
        }
        if let [offer] = offers.as_slice()
            && let [entry] = written.as_slice()
            && entry.object_kind() == PURCHASE_PRICE_OBJECT_KIND
        {
            let (sentence, mut value) = price_said(entry, offer, &today);
            said = Some(sentence);
            if let Some(object) = objects.first_mut() {
                value.detail = Some(object.names_shown.supplier.clone());
                object.values = vec![value];
            }
        }
    } else if let Some((offer, of_the_article)) = preferred_again(&listed.entries) {
        to_change = Some(PricesToChange::OfferMadePreferred {
            offer_id: offer.into(),
            of_the_article,
        });
    }
    // Costed only when the prices after the undo can be said: an offer left without a unit price
    // (its only price taken away) names the recipes it reaches, without a figure.
    let is_costed = to_change.is_some();
    let recipes = match to_change {
        Some(prices) => recipes_costed(
            &costs_at_another_price(&ports.costs, prices, ports.counted_parts).await?,
        ),
        None => {
            let every = costs
                .recipes
                .list_recipes_with_components()
                .await
                .map_err(ErrorDto::database)?;
            recipes_reached(&listed.entries, &every)
        }
    };
    let lead = listed
        .entries
        .iter()
        .find(|entry| entry.entry == listed.entry)
        .unwrap_or(&listed.entries[0]);
    let others = listed
        .entries
        .iter()
        .map(|entry| (entry.entry.object_kind(), entry.entry.object_id()))
        .collect::<BTreeSet<_>>()
        .len()
        .saturating_sub(1);
    let said = said
        .or_else(|| recording_undo_said(&listed.entries, &today))
        .unwrap_or_else(|| write_said(lead, others));
    let count_said = if is_costed {
        Some(costs_said(recipes.len()))
    } else {
        reach_said(recipes.len())
    };
    let said = match count_said {
        Some(count) => format!("{said} {count}"),
        None => said,
    };
    let journal = &ports.journal;
    let actor = actor_of(&listed.actor, journal);
    let undoes = listed.entry.undoes();
    let lead_said = said_of(lead.entry.object_kind());
    let names = names_shown(lead.entry.object_kind(), &lead.object_names);
    let title = object_named(lead_said, &names);
    let subtitle = format!(
        "{} par {} {}",
        done_said(lead_said, lead.entry.action(), undoes.is_some(), &title),
        actor_in_a_sentence(&actor),
        when_said(journal.station_time, &listed.at_the_station)
    );
    Ok(ShownWriteToUndo {
        write: write.to_string(),
        undoes: undoes.map(|undone| undone.to_string()),
        icon: icon_in(&icons, icon_of_the_title(lead)),
        title,
        subtitle,
        undone_shown: format!("Changement de {} annul\u{E9}", actor_in_a_sentence(&actor)),
        objects,
        said: not_undone.is_none().then_some(said),
        not_undone,
        recipes_shown: recipes_counted(recipes.len()),
        recipes,
    })
}

/// Undoes a write from the change journal, whatever the contexts of its entries, in one unit
/// journaled as the undo of that write with the actor given (`undo_write`, CPT-16.18), and gives
/// the write of that undo, whose own undo brings the write back (CPT-16.13). A refusal is
/// `write_not_undone`, with its reason and the sentence the journal gives it.
pub async fn undo_write_inner<J>(
    journal: &JournalPorts<'_, J>,
    unit: &SqliteWriteUnit,
    actor: &Actor,
    write: Uuid,
) -> Result<WriteUndone, ErrorDto>
where
    J: ChangeJournalReading + WriteReading<Error = <J as ChangeJournalReading>::Error>,
    <J as ChangeJournalReading>::Error: Display,
{
    let write = WriteId::new(write);
    let undone = undo_write(
        unit,
        UndoWriteRequest {
            write,
            actor: actor.clone(),
        },
    )
    .await
    .map_err(ErrorDto::database)?;
    if let Err(refusal) = undone {
        return Err(write_not_undone(journal, write, &refusal).await);
    }
    let undos = read_undone_writes(journal.journal, &[write])
        .await
        .map_err(ErrorDto::database)?;
    let undo = undos
        .undone_by(write)
        .ok_or_else(|| ErrorDto::database("the undo of a write is not in the journal"))?;
    Ok(WriteUndone {
        write: undo.to_string(),
    })
}

/// The Tauri commands of the undo of a write, on the journal and the contexts of the application,
/// the actor of the undo the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use super::UndoReadPorts;
    use crate::commands::sidebar::ShownOn;
    use crate::contract::{ErrorDto, ShownWriteToUndo, WriteUndone};
    use crate::export::folder_of_the_data;
    use crate::journal::Journal;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// A write of the journal as the inspector shows it before it is undone: whether it undoes and
    /// else why, what its undo brings back and the recipes it changes. Nothing is kept.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_write_to_undo(
        database: State<'_, Database>,
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        write: Uuid,
    ) -> Result<ShownWriteToUndo, ErrorDto> {
        let journal = journal.ports().await?;
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let ports = UndoReadPorts {
            journal,
            costs,
            unit: purchasing.unit,
            actor: purchasing.actor,
            counted_parts: ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts,
        };
        super::read_write_to_undo_inner(&ports, write).await
    }

    /// Undoes a write of the journal, in one unit, journaled as its undo, and gives the write of
    /// that undo.
    #[tauri::command]
    #[specta::specta]
    pub async fn undo_write(
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        write: Uuid,
    ) -> Result<WriteUndone, ErrorDto> {
        let journal = journal.ports().await?;
        let purchasing = purchasing.ports().await;
        super::undo_write_inner(&journal, purchasing.unit, purchasing.actor, write).await
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use comptoir_journal::{
        Actor, ChangeAction, ChangeEntry, FieldChange, ListedEntry, ObjectChange, StationId,
    };
    use serde_json::json;
    use uuid::Uuid;

    use super::{done_said, preferred_again};
    use crate::contract::JournalSaid;

    /// An example entry of an offer whose preferences changed, each field before and after.
    fn changed(id: u128, fields: &[(&str, bool, bool)]) -> ListedEntry {
        let fields = fields
            .iter()
            .map(|(name, before, after)| FieldChange::changed(name, json!(before), json!(after)))
            .collect();
        let entry = ChangeEntry::of(
            Uuid::from_u128(0xe000 + id),
            &Actor::Person,
            StationId::new(Uuid::from_u128(0x5)),
            DateTime::UNIX_EPOCH,
            ObjectChange {
                object_kind: "offer".to_string(),
                object_id: Uuid::from_u128(id).to_string(),
                action: ChangeAction::Changed,
                fields,
            },
        )
        .expect("an example entry");
        ListedEntry {
            recording_number: i64::try_from(id).expect("a small number"),
            entry,
            object_names: Vec::new(),
        }
    }

    #[test]
    fn the_preferred_offer_of_an_article_comes_back_as_the_articles() {
        let entries = [
            changed(1, &[("isPreferred", true, false)]),
            changed(2, &[("isPreferred", false, true)]),
        ];

        assert_eq!(preferred_again(&entries), Some((Uuid::from_u128(1), true)));
    }

    #[test]
    fn the_preferred_offer_of_a_variant_alone_comes_back_as_the_variants() {
        let entries = [
            changed(3, &[("isPreferredInVariant", true, false)]),
            changed(4, &[("isPreferredInVariant", false, true)]),
        ];

        assert_eq!(preferred_again(&entries), Some((Uuid::from_u128(3), false)));
    }

    #[test]
    fn a_choice_of_the_article_and_of_its_variant_comes_back_as_the_articles() {
        let entries = [
            changed(
                5,
                &[
                    ("isPreferred", true, false),
                    ("isPreferredInVariant", true, false),
                ],
            ),
            changed(
                6,
                &[
                    ("isPreferred", false, true),
                    ("isPreferredInVariant", false, true),
                ],
            ),
        ];

        assert_eq!(preferred_again(&entries), Some((Uuid::from_u128(5), true)));
    }

    #[test]
    fn a_write_that_changed_more_than_preferences_is_not_a_choice() {
        let entries = [changed(
            7,
            &[("isPreferred", true, false), ("note", false, true)],
        )];

        assert_eq!(preferred_again(&entries), None);
    }

    /// The verb the line of the journal says, as the catalogue of the screen writes it
    /// (`apps/web/src/texts/catalog.ts`, `activity.said`); a request says its own (`verbShown`).
    fn verb_of_the_line(said: JournalSaid, action: ChangeAction) -> Option<&'static str> {
        let [created, changed, deleted] = match said {
            JournalSaid::Article
            | JournalSaid::Supplier
            | JournalSaid::Recipe
            | JournalSaid::Category
            | JournalSaid::Venue
            | JournalSaid::FixedCharge
            | JournalSaid::Appliance
            | JournalSaid::Channel
            | JournalSaid::Other => ["cr\u{E9}\u{E9}", "modifi\u{E9}", "supprim\u{E9}"],
            JournalSaid::Variant | JournalSaid::Offer | JournalSaid::Step => {
                ["ajout\u{E9}", "modifi\u{E9}", "supprim\u{E9}"]
            }
            JournalSaid::PurchasePrice => ["ajout\u{E9}", "corrig\u{E9}", "supprim\u{E9}"],
            JournalSaid::Component | JournalSaid::SalePackaging => {
                ["ajout\u{E9}", "modifi\u{E9}", "retir\u{E9}"]
            }
            JournalSaid::FixedChargeAmount => ["ajout\u{E9}", "corrig\u{E9}", "retir\u{E9}"],
            JournalSaid::TargetHourlyRate
            | JournalSaid::ProductionHours
            | JournalSaid::KwhPrice => ["fix\u{E9}", "corrig\u{E9}", "retir\u{E9}"],
            JournalSaid::Sale => ["mis en vente", "modifi\u{E9}", "arr\u{EA}t\u{E9}"],
            JournalSaid::Invoice => ["ajout\u{E9}", "enregistr\u{E9}", "supprim\u{E9}"],
            JournalSaid::Forecast => ["commenc\u{E9}", "modifi\u{E9}", "supprim\u{E9}"],
            JournalSaid::ForecastSale
            | JournalSaid::ForecastCharge
            | JournalSaid::ForecastStaffMember
            | JournalSaid::ForecastInvestment
            | JournalSaid::ForecastFinancing
            | JournalSaid::ForecastScenario => ["ajout\u{E9}", "modifi\u{E9}", "supprim\u{E9}"],
            JournalSaid::Request => return None,
        };
        Some(match action {
            ChangeAction::Created => created,
            ChangeAction::Changed => changed,
            ChangeAction::Deleted => deleted,
        })
    }

    #[test]
    fn the_participle_of_a_write_is_the_verb_of_its_line() {
        let every = [
            JournalSaid::Article,
            JournalSaid::Supplier,
            JournalSaid::Offer,
            JournalSaid::Variant,
            JournalSaid::PurchasePrice,
            JournalSaid::Recipe,
            JournalSaid::Component,
            JournalSaid::Step,
            JournalSaid::Category,
            JournalSaid::Venue,
            JournalSaid::FixedCharge,
            JournalSaid::FixedChargeAmount,
            JournalSaid::TargetHourlyRate,
            JournalSaid::ProductionHours,
            JournalSaid::Appliance,
            JournalSaid::KwhPrice,
            JournalSaid::Channel,
            JournalSaid::Sale,
            JournalSaid::SalePackaging,
            JournalSaid::Request,
            JournalSaid::Invoice,
            JournalSaid::Forecast,
            JournalSaid::ForecastSale,
            JournalSaid::ForecastCharge,
            JournalSaid::ForecastStaffMember,
            JournalSaid::ForecastInvestment,
            JournalSaid::ForecastFinancing,
            JournalSaid::ForecastScenario,
            JournalSaid::Other,
        ];
        for said in every {
            for action in [
                ChangeAction::Created,
                ChangeAction::Changed,
                ChangeAction::Deleted,
            ] {
                let Some(verb) = verb_of_the_line(said, action) else {
                    continue;
                };
                let done = done_said(said, action, false, "").to_lowercase();
                // The participle, masculine, or feminine with its `e`.
                let agrees = done == verb
                    || done == format!("{verb}e")
                    || (verb == "mis en vente" && done == "mise en vente");
                assert!(agrees, "{said:?} {action:?}: {done} for the line's {verb}");
            }
        }
    }

    #[test]
    fn a_setting_by_its_day_and_a_sale_by_its_channel_take_the_masculine() {
        assert_eq!(
            done_said(
                JournalSaid::ProductionHours,
                ChangeAction::Created,
                false,
                ""
            ),
            "Fix\u{E9}"
        );
        assert_eq!(
            done_said(JournalSaid::Sale, ChangeAction::Deleted, false, ""),
            "Arr\u{EA}t\u{E9}"
        );
        assert_eq!(
            done_said(JournalSaid::Component, ChangeAction::Changed, false, ""),
            "Modifi\u{E9}e"
        );
        assert_eq!(
            done_said(JournalSaid::Sale, ChangeAction::Created, true, ""),
            "Annul\u{E9}"
        );
    }

    #[test]
    fn an_investment_and_a_loan_take_the_masculine_and_an_aid_the_feminine() {
        assert_eq!(
            done_said(
                JournalSaid::ForecastInvestment,
                ChangeAction::Deleted,
                false,
                "Machine \u{E0} caf\u{E9}, d'occasion"
            ),
            "Supprim\u{E9}"
        );
        assert_eq!(
            done_said(
                JournalSaid::ForecastFinancing,
                ChangeAction::Changed,
                false,
                "Pr\u{EA}t d'honneur"
            ),
            "Modifi\u{E9}"
        );
        assert_eq!(
            done_said(
                JournalSaid::ForecastFinancing,
                ChangeAction::Deleted,
                false,
                "Aide \u{E0} la cr\u{E9}ation"
            ),
            "Supprim\u{E9}e"
        );
        assert_eq!(
            done_said(
                JournalSaid::ForecastFinancing,
                ChangeAction::Created,
                false,
                "aide exemple"
            ),
            "Ajout\u{E9}e"
        );
    }
}
