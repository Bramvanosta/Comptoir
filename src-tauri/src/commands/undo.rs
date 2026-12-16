//! The operations of the undo of a write from the change journal (CPT-16.9): a write read to undo,
//! as the inspector of Activité and the sheet "Annuler ce changement ?" show it, and its undo.
//! Whether it undoes is read by undoing it in a unit that keeps nothing (`whether_it_undoes`), so
//! that the answer is the one the undo gives, the rules of each context included; what an undo of
//! purchase prices or of a preferred offer changes is costed at another price (CPT-15.7) as the
//! last change of a price is (CPT-15.9). Every sentence is written here; the interface computes
//! nothing.

use std::collections::{BTreeSet, HashSet};
use std::fmt::Display;

use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeJournalReading, FieldChange, LaterChange,
    ListChangesPorts, ListedChange, ListedEntry, UndoOutcome, WriteId, WriteReading,
    read_listed_write, read_undone_writes,
};
use comptoir_kernel::{Refusal, UnitPrice, said_day_beside, shown_amount, shown_count};
use comptoir_profitability::{
    ApplianceReading, CostsAtAnotherPrice, OfferAtAnotherPrice, PricesToChange,
    SideOfThePricesGiven,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, ArticleReading, LastPriceChangePorts, OFFER_OBJECT_KIND,
    OfferPricesNowAndAfter, OfferReading, PURCHASE_PRICE_OBJECT_KIND, PurchasePriceReading,
    read_prices_undone,
};
use comptoir_recipes::{
    COMPONENT_OBJECT_KIND, IngredientReading, RECIPE_OBJECT_KIND, Recipe, RecipeReading,
    STEP_OBJECT_KIND,
};
use comptoir_sqlite::SqliteWriteUnit;
use uuid::Uuid;

use super::full_costs::costs_at_another_price;
use super::journal::action_of;
use super::journal_said::{named_in_a_sentence, names_shown, said_of, values_shown};
use super::offer_comparison::{changed, detail_of, per_unit_shown, recipes_counted};
use crate::contract::{
    CountedParts, ErrorDto, RecipeOfAnUndo, ShownObjectOfAWrite, ShownValueOfAWrite,
    ShownWriteToUndo, UndoReason, WriteNotUndone, WriteNotUndoneShown, sentence_of,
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
        | UndoWriteOutcome::Profitability(_) => UndoReason::RefusedSince,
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

/// An object of the write as the inspector shows it, its values written as the detail writes them.
fn object_shown(listed: &ListedEntry) -> ShownObjectOfAWrite {
    let entry = &listed.entry;
    let kind = entry.object_kind();
    ShownObjectOfAWrite {
        said: said_of(kind),
        action: action_of(entry.action()),
        names_shown: names_shown(kind, &listed.object_names),
        values: values_shown(kind, entry.action(), entry.fields(), &listed.object_names)
            .into_iter()
            .map(|(label, before, after)| ShownValueOfAWrite {
                label,
                before,
                after,
            })
            .collect(),
    }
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
        before: after.map(|price| shown_amount(price.amount())),
        after: now.map(|price| shown_amount(price.amount())),
    };
    (said, value)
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
    let mut objects: Vec<ShownObjectOfAWrite> = listed.entries.iter().map(object_shown).collect();
    let costs = &ports.costs.costs;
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
            let (sentence, value) = price_said(entry, offer, &today);
            said = Some(sentence);
            if let Some(object) = objects.first_mut() {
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
    let said = said.unwrap_or_else(|| write_said(lead, others));
    let count_said = if is_costed {
        Some(costs_said(recipes.len()))
    } else {
        reach_said(recipes.len())
    };
    let said = match count_said {
        Some(count) => format!("{said} {count}"),
        None => said,
    };
    Ok(ShownWriteToUndo {
        write: write.to_string(),
        objects,
        said: not_undone.is_none().then_some(said),
        not_undone,
        recipes_shown: recipes_counted(recipes.len()),
        recipes,
    })
}

/// Undoes a write from the change journal, whatever the contexts of its entries, in one unit
/// journaled as the undo of that write with the actor given (`undo_write`, CPT-16.18). A refusal
/// is `write_not_undone`, with its reason and the sentence the journal gives it.
pub async fn undo_write_inner<J>(
    journal: &JournalPorts<'_, J>,
    unit: &SqliteWriteUnit,
    actor: &Actor,
    write: Uuid,
) -> Result<(), ErrorDto>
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
    match undone {
        Ok(()) => Ok(()),
        Err(refusal) => Err(write_not_undone(journal, write, &refusal).await),
    }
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
    use crate::contract::{ErrorDto, ShownWriteToUndo};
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

    /// Undoes a write of the journal, in one unit, journaled as its undo.
    #[tauri::command]
    #[specta::specta]
    pub async fn undo_write(
        journal: State<'_, Journal>,
        purchasing: State<'_, Purchasing>,
        write: Uuid,
    ) -> Result<(), ErrorDto> {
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

    use super::preferred_again;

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
}
