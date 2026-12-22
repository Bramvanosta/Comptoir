//! The undo of a write from the change journal, composed across the contexts at the root of the
//! application (CPT-16.18): a write whose entries belong to several contexts, a recipe created
//! from a draft with the articles it needs, a recipe duplicated with its sales, an appliance
//! created with the steps of its name, and a write of one context that another must follow, an
//! offer moved to another article and two articles merged. Each context undoes its own entries
//! through its own rules (`undo_purchasing_entries`, `undo_recipes_entries`,
//! `undo_profitability_entries`, `undo_forecast_entries`), in one write unit of the one database whose stores are those of
//! the contexts, journaled as the undo of the write, so that its undo brings it back. No
//! context reads the store of another: they meet here, through the ports the app crate gives them.
//! A write that holds an invoice, its recording or the undo of one, is Purchasing's whole: undone
//! through the rules of a recording (CPT-29.17).

use comptoir_forecast::{
    FORECAST_KINDS, FORECAST_OWNED, UndoForecastWriteOutcome, undo_forecast_entries,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, Outcome, OwnedBy, UndoOutcome,
    UnitOfADeletion, WriteFailure, WriteId, WriteToUndoReading, WriteUnit, nothing_to_undo,
    undo_refused, unless_it_wrote_nothing,
};
use comptoir_kernel::Refusal;
use comptoir_profitability::{
    PROFITABILITY_KINDS, PROFITABILITY_OWNED, UndoProfitabilityWriteOutcome,
    undo_profitability_entries,
};
use comptoir_purchasing::{
    DeletedPurchasingObject, INVOICE_KINDS, PURCHASING_KINDS, PURCHASING_OWNED,
    UndoPurchasingWriteOutcome, undo_purchasing_deletion_entries, undo_purchasing_entries,
    undo_recording_entries,
};
use comptoir_recipes::{
    COMPONENT_OBJECT_KIND, RECIPES_KINDS, RECIPES_OWNED, UndoRecipesWriteOutcome,
    undo_recipes_entries,
};
use comptoir_requests::REQUEST_OBJECT_KIND;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};

use crate::purchasing::{SqliteFailure, WhatUsesAnArticle};
use crate::recipes::{AppliancesOfProfitability, IngredientsOfPurchasing, RecipesAndPurchasing};
use crate::sales::SalesOfProfitability;

/// Why the undo of a write is refused: a refusal of the undo, or the refusal of a context, by its
/// own rules, of the part of the write it undoes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, and the refusals
    /// of the undo of a deletion (`name_taken`, `gone`, `place_taken`, `unreadable`).
    Undo(UndoOutcome),
    /// Purchasing refuses its part: an article in use, an offer that would not go back.
    Purchasing(UndoPurchasingWriteOutcome),
    /// Recipes refuses its part: a recipe another holds, a recipe sold, a change refused.
    Recipes(UndoRecipesWriteOutcome),
    /// Profitability refuses its part: a channel that sells, a charge left without an amount.
    Profitability(UndoProfitabilityWriteOutcome),
    /// The forecast refuses its part: a sale whose name another has taken since (CPT-27.21).
    Forecast(UndoForecastWriteOutcome),
    /// The write holds a request alone, its asking or, `refusal`, its refusal: a request is
    /// decided, never undone (CPT-16.11).
    Request { refusal: bool },
}

/// The write a person undoes, by its identifier, and who undoes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoWriteRequest {
    pub write: WriteId,
    pub actor: Actor,
}

type Undone = Result<(), Refusal<UndoWriteOutcome>>;

/// A component pinned on an offer whose article the write changed, a move or a merge, is a later
/// change of that write: undoing it would leave the pin on an offer of another article.
const PINNED_ON_AN_OFFER_MOVED: OwnedBy = OwnedBy {
    object_kind: COMPONENT_OBJECT_KIND,
    field: "offerId",
    or_changing: Some("articleId"),
};

/// What the deletion of an object deletes with it, in every context, and the pins of the offers
/// moved: the later entries that are about the objects of a write (`WriteToUndo::concerns`).
pub(crate) fn owned() -> Vec<OwnedBy> {
    let of_each = PURCHASING_OWNED
        .iter()
        .chain(&RECIPES_OWNED)
        .chain(&PROFITABILITY_OWNED)
        .chain(&FORECAST_OWNED);
    of_each.copied().chain([PINNED_ON_AN_OFFER_MOVED]).collect()
}

/// The context an entry belongs to, by the kind of its object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Context {
    Purchasing,
    Recipes,
    Profitability,
    Forecast,
}

fn context_of(entry: &ChangeEntry) -> Option<Context> {
    let kind = entry.object_kind();
    if PURCHASING_KINDS.contains(&kind) {
        Some(Context::Purchasing)
    } else if RECIPES_KINDS.contains(&kind) {
        Some(Context::Recipes)
    } else if PROFITABILITY_KINDS.contains(&kind) {
        Some(Context::Profitability)
    } else if FORECAST_KINDS.contains(&kind) {
        Some(Context::Forecast)
    } else {
        None
    }
}

/// Undoes a write from the change journal, whatever the contexts its entries belong to, in one
/// unit journaled as the undo of that write, so that undoing the undo brings it back
/// (CPT-16.18). The write is read inside the unit with what every context deletes with its
/// objects, and the pins of an offer it moved: it undoes until a later write still in effect,
/// other than its own undo, changed one of its objects, named one it created as its owner, or
/// pinned a component on an offer it moved (`changed_since`), and a write of the system does not
/// undo (`not_undoable`).
///
/// Its entries are taken in runs of one context, in the order of their recording, and the runs
/// are undone the latest first, each by its context through the rules of that context, so that
/// what was created last is deleted first and what holds another comes back after it: the recipe
/// of a draft before the articles it created, the sales of a copy before the copy. A merge, whose
/// deletion of the article merged is its last entry, brings that article back first under its
/// identifier, then every component it pointed at the article kept names it again, then its
/// offers go back to it, its preferred offer and the kept article's as they were. The first
/// refusal of a context refuses the whole, which writes nothing; an
/// undo that would record no entry is refused `nothing_to_undo`.
pub async fn undo_write(
    unit: &SqliteWriteUnit,
    request: UndoWriteRequest,
) -> Result<Undone, WriteFailure<<SqliteWriteUnit as WriteUnit>::Error>> {
    let UndoWriteRequest { write, actor } = request;
    let work = async |stores: &mut SqliteStores, entries: &mut Entries| {
        let done = undone_across(stores, entries, &actor, write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
    };
    unit.run(&actor, work).await
}

/// Whether a write undoes, and else why, read by undoing it in a unit that keeps nothing
/// (CPT-16.9): what `undo_write` would answer, the refusal of each context by its own rules
/// included, the journal and the stores left as they were.
pub async fn whether_it_undoes(
    unit: &SqliteWriteUnit,
    request: UndoWriteRequest,
) -> Result<Undone, WriteFailure<<SqliteWriteUnit as WriteUnit>::Error>> {
    let UndoWriteRequest { write, actor } = request;
    let work = async |stores: &mut SqliteStores, entries: &mut Entries| {
        let done = undone_across(stores, entries, &actor, write).await?;
        let (Outcome::Commit(done) | Outcome::Undo(done)) =
            unless_it_wrote_nothing(entries, done, refused);
        Ok(Outcome::Undo(done))
    };
    unit.run(&actor, work).await
}

/// Undoes the deletion of an object of Purchasing from its banner, in one unit: what its deletion
/// removed comes back (`undo_purchasing_deletion`), unless the write that deleted it did more than
/// delete it with what it carries, a merge, a variant deleted beside a change of the others, an
/// offer removed beside a change of another; that whole write is then undone, as `undo_write`
/// undoes it, across the contexts it holds, so that the journal never tells a write undone that
/// is undone in part (CPT-16.9).
pub async fn undo_purchasing_deletion(
    unit: &SqliteWriteUnit,
    object: DeletedPurchasingObject,
    actor: Actor,
) -> Result<Undone, WriteFailure<<SqliteWriteUnit as WriteUnit>::Error>> {
    let work = async |stores: &mut SqliteStores, entries: &mut Entries| {
        let (kind, id) = object.journaled();
        let Some(deletion) = stores.unit_of_the_deletion_of(kind, &id).await? else {
            return Ok(undone_with(nothing_to_undo(kind, &id)));
        };
        let holds_more = !deletion.entries().iter().all(|entry| object.holds(entry));
        if deletion.deletion_of(kind, &id).is_some() && holds_more {
            let done = undone_across(stores, entries, &actor, deletion.write()).await?;
            return Ok(unless_it_wrote_nothing(entries, done, refused));
        }
        Ok(
            match undo_purchasing_deletion_entries(stores, entries, object).await? {
                Outcome::Commit(done) => Outcome::Commit(done.map_err(refused)),
                Outcome::Undo(done) => Outcome::Undo(done.map_err(refused)),
            },
        )
    };
    unit.run(&actor, work).await
}

fn refused(refusal: Refusal<UndoOutcome>) -> Refusal<UndoWriteOutcome> {
    Refusal {
        outcome: UndoWriteOutcome::Undo(refusal.outcome),
        message: refusal.message,
    }
}

fn undone_with(refusal: Refusal<UndoOutcome>) -> Outcome<Undone> {
    Outcome::Undo(Err(refused(refusal)))
}

/// The part of a context, as the outcome of this use case: its refusal of the undo as one of the
/// undo, any other as the refusal of that context.
fn part<O>(
    done: Outcome<Result<(), Refusal<O>>>,
    of_the_undo: impl FnOnce(&O) -> Option<UndoOutcome>,
    of_the_context: impl FnOnce(O) -> UndoWriteOutcome,
) -> Outcome<Undone> {
    match done {
        Outcome::Commit(Ok(())) => Outcome::Commit(Ok(())),
        Outcome::Undo(Ok(())) => Outcome::Undo(Ok(())),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            let outcome = match of_the_undo(&refusal.outcome) {
                Some(undo) => UndoWriteOutcome::Undo(undo),
                None => of_the_context(refusal.outcome),
            };
            Outcome::Undo(Err(Refusal {
                outcome,
                message: refusal.message,
            }))
        }
    }
}

/// The work of the unit: reads the write and whether it undoes, then has each context undo its
/// runs of entries, the latest first.
async fn undone_across(
    stores: &mut SqliteStores,
    entries: &mut Entries,
    actor: &Actor,
    write: WriteId,
) -> Result<Outcome<Undone>, SqliteFailure> {
    let Some(to_undo) = stores.write_to_undo(write, &owned()).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(undone_with(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )));
    };
    // A request is decided, never undone: a write of a request alone, its asking or its refusal,
    // is refused, before what changed since is read, so that the asking of a request decided
    // since never points at its decision, which does not undo either; an acceptance, which also
    // holds the entries of its operation, undoes the operation alone and leaves the request
    // decided (CPT-16.11, decisions.md, "The requests to validate in the core").
    let held = to_undo.write().entries();
    if held
        .iter()
        .all(|recorded| recorded.entry.object_kind() == REQUEST_OBJECT_KIND)
    {
        let refusal = held
            .iter()
            .any(|recorded| recorded.entry.action() == ChangeAction::Changed);
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: UndoWriteOutcome::Request { refusal },
            message: format!("the write {write} holds a request alone, which is not undone"),
        })));
    }
    let undone = match to_undo.undoable() {
        Ok(undone) => undone,
        Err(refusal) => return Ok(undone_with(refusal)),
    };
    let written: Vec<ChangeEntry> = undone
        .entries()
        .iter()
        .map(|recorded| recorded.entry.clone())
        .collect();
    // A recording, or the undo of one, puts its invoice back to review or records it again, as
    // Purchasing undoes it, its labels and its prices with it (CPT-29.4).
    if written
        .iter()
        .any(|entry| INVOICE_KINDS.contains(&entry.object_kind()))
    {
        entries.undoing(write);
        let ports = (&WhatUsesAnArticle, &SalesOfProfitability);
        return Ok(part(
            undo_recording_entries(stores, entries, ports, write, &written).await?,
            |outcome| match outcome {
                UndoPurchasingWriteOutcome::Undo(undo) => Some(undo.clone()),
                _ => None,
            },
            UndoWriteOutcome::Purchasing,
        ));
    }
    // What a deletion of the write removed with what it deletes is read back from the whole write,
    // as the undo of a deletion reads it.
    let unit = UnitOfADeletion::of(undone);
    let mut runs: Vec<(Context, Vec<ChangeEntry>)> = Vec::new();
    for entry in &written {
        // The request an acceptance decided stays decided: its entries are left as they are.
        if entry.object_kind() == REQUEST_OBJECT_KIND {
            continue;
        }
        let Some(context) = context_of(entry) else {
            let message = format!(
                "no context keeps an object of the kind {}",
                entry.object_kind()
            );
            return Ok(undone_with(undo_refused(UndoOutcome::Unreadable, message)));
        };
        match runs.last_mut() {
            Some((of_the_run, run)) if *of_the_run == context => run.push(entry.clone()),
            _ => runs.push((context, vec![entry.clone()])),
        }
    }
    entries.undoing(write);
    for (context, run) in runs.iter().rev() {
        let done = match context {
            Context::Purchasing => {
                let ports = (&WhatUsesAnArticle, &SalesOfProfitability);
                part(
                    undo_purchasing_entries(stores, entries, ports, run).await?,
                    |outcome| match outcome {
                        UndoPurchasingWriteOutcome::Undo(undo) => Some(undo.clone()),
                        _ => None,
                    },
                    UndoWriteOutcome::Purchasing,
                )
            }
            Context::Recipes => {
                let appliances = AppliancesOfProfitability::new(&());
                let ports = (&IngredientsOfPurchasing, &SalesOfProfitability, &appliances);
                part(
                    undo_recipes_entries(stores, entries, ports, actor, run).await?,
                    |outcome| match outcome {
                        UndoRecipesWriteOutcome::Undo(undo) => Some(undo.clone()),
                        _ => None,
                    },
                    UndoWriteOutcome::Recipes,
                )
            }
            Context::Profitability => part(
                undo_profitability_entries(stores, entries, &RecipesAndPurchasing, &unit, run)
                    .await?,
                |outcome| match outcome {
                    UndoProfitabilityWriteOutcome::Undo(undo) => Some(undo.clone()),
                    _ => None,
                },
                UndoWriteOutcome::Profitability,
            ),
            Context::Forecast => part(
                undo_forecast_entries(stores, entries, run).await?,
                |outcome| match outcome {
                    UndoForecastWriteOutcome::Undo(undo) => Some(undo.clone()),
                    _ => None,
                },
                UndoWriteOutcome::Forecast,
            ),
        };
        if let Outcome::Undo(refusal) = done {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}
