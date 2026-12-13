use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, FieldChange, Journaled, Outcome,
    UndoOutcome, ValuesBefore, WriteFailure, WriteId, WriteToUndoReading, WriteUnit, undo_refused,
};
use comptoir_kernel::Refusal;
use uuid::Uuid;

use super::article_ports::{ArticleRepository, ArticleUses};
use super::article_writes::{ARTICLE_OBJECT_KIND, JOURNALED_ARTICLE};
use super::change_article::{self, ChangeArticleOutcome, Changing};
use super::delete_article::{self, DeleteArticleOutcome};
use super::delete_offer::{self, DeleteOfferOutcome};
use super::delete_supplier::{self, DeleteSupplierOutcome};
use super::delete_variant::{self, DeleteVariantOutcome};
use super::offer_ports::{OfferFault, OfferRepository};
use super::offer_writes::{JOURNALED_OFFER, OFFER_OBJECT_KIND, offers_and_variants_for_change_of};
use super::purchase_price_ports::{PurchasePriceFault, PurchasePriceRepository};
use super::purchase_price_writes::{
    JOURNALED_PURCHASE_PRICE, PURCHASE_PRICE_FIELDS, PURCHASE_PRICE_OBJECT_KIND,
};
use super::remove_purchase_price;
use super::sale_ports::ArticleSales;
use super::supplier_ports::{SupplierReplacement, SupplierRepository, SupplierUses};
use super::supplier_writes::{JOURNALED_SUPPLIER, SUPPLIER_OBJECT_KIND};
use super::undo_deletion::{
    DeletedPurchasingObject, article_of, gone, name_taken, offer_of, price_of, supplier_of,
    undo_with_its_entries, variant_of,
};
use super::variant_writes::{JOURNALED_VARIANT, VARIANT_OBJECT_KIND};
use crate::domain::article::{ArticleChange, ArticleField};
use crate::domain::offer::{OfferField, VariantsOutcome};
use crate::domain::supplier::SupplierField;
use crate::domain::variant::{VariantChanging, VariantField};

/// Why the undo of a write of Purchasing is refused: a refusal of the undo, or the refusal of the
/// deletion of what the write created, or of the change back of what it changed, by the rules of
/// Purchasing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoPurchasingWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, and the refusals of
    /// the undo of a deletion.
    Undo(UndoOutcome),
    /// The article the write created is refused its deletion: something uses it.
    ArticleNotDeleted(DeleteArticleOutcome),
    /// The offer the write added is refused its deletion.
    OfferNotDeleted(DeleteOfferOutcome),
    /// The variant the write added is refused its deletion.
    VariantNotDeleted(DeleteVariantOutcome),
    /// The supplier the write created is refused its deletion: it has offers.
    SupplierNotDeleted(DeleteSupplierOutcome),
    /// The article the write changed is refused its change back.
    ArticleNotChanged(ChangeArticleOutcome),
}

/// What undoing a write of Purchasing goes through: the write unit, what tells what uses an
/// article and where it is sold, both asked through the stores of the unit.
pub struct UndoPurchasingWritePorts<'a, U, A, C> {
    pub writes: &'a U,
    pub uses: &'a A,
    pub sales: &'a C,
}

/// The write a person undoes, by its identifier, and who undoes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoPurchasingWriteRequest {
    pub write: WriteId,
    pub actor: Actor,
}

type Undoing = Result<(), Refusal<UndoPurchasingWriteOutcome>>;

/// Undoes a write of Purchasing from the change journal (CPT-16.1), in one unit journaled as the
/// undo of that write, so that undoing the undo brings it back. The write is read inside the unit:
/// it undoes until a later write, other than its own undo, changed one of its objects
/// (`changed_since`), and a write of the system does not undo (`not_undoable`). A write that
/// deleted an article, a variant, an offer, a purchase price or a supplier is undone as the undo
/// of that deletion (`undo_purchasing_deletion`) brings it back. Otherwise each of its entries is
/// undone, the latest first: what it created is deleted by the rules of Purchasing, refused with
/// the refusal of that deletion (an article an offer or a recipe uses); what it changed takes the
/// value each field had before, an article by the rules of its change, an article, a supplier or
/// a variant refused when another has its name since (`name_taken`).
///
/// A write of another context, or one that moved offers between articles (a move, a merge), is
/// not undone here (`not_undoable`): its undo goes back through the rules of the move (CPT-16.18).
pub async fn undo_purchasing_write<U, A, C>(
    ports: UndoPurchasingWritePorts<'_, U, A, C>,
    request: UndoPurchasingWriteRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + SupplierUses<Error = U::Error>
        + DeletionReading<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let UndoPurchasingWriteRequest { write, actor } = request;
    let (uses, sales) = (ports.uses, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        undo_with_their_entries(stores, entries, (uses, sales), write).await
    };
    ports.writes.run(&actor, work).await
}

/// The refusal of an undo, as the outcome of this use case.
fn refused(refusal: Refusal<UndoOutcome>) -> Refusal<UndoPurchasingWriteOutcome> {
    Refusal {
        outcome: UndoPurchasingWriteOutcome::Undo(refusal.outcome),
        message: refusal.message,
    }
}

fn not_undoable(message: String) -> Outcome<Undoing> {
    Outcome::Undo(Err(refused(undo_refused(
        UndoOutcome::NotUndoable,
        message,
    ))))
}

/// The kinds of the objects of Purchasing, the deletion of the first a write deleted of them is
/// the one the undo of a deletion brings back with what it deleted with it: an article with its
/// variants, an offer with its prices.
const DELETED_FIRST: [&str; 5] = [
    ARTICLE_OBJECT_KIND,
    OFFER_OBJECT_KIND,
    VARIANT_OBJECT_KIND,
    SUPPLIER_OBJECT_KIND,
    PURCHASE_PRICE_OBJECT_KIND,
];

/// The work of the unit: reads the write and whether it undoes, then undoes it, its entries
/// recorded as the undo of it.
async fn undo_with_their_entries<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    ports: (&A, &C),
    write: WriteId,
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>
        + DeletionReading<Error = E>
        + WriteToUndoReading<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let Some(to_undo) = stores.write_to_undo(write, &[]).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(Outcome::Undo(Err(refused(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )))));
    };
    let undone = match to_undo.undoable() {
        Ok(undone) => undone,
        Err(refusal) => return Ok(Outcome::Undo(Err(refused(refusal)))),
    };
    let written: Vec<ChangeEntry> = undone
        .into_entries()
        .into_iter()
        .map(|recorded| recorded.entry)
        .collect();
    if let Some(other) = written
        .iter()
        .find(|entry| !DELETED_FIRST.contains(&entry.object_kind()))
    {
        return Ok(not_undoable(format!(
            "the write holds a change of the {} {}, which Purchasing does not keep",
            other.object_kind(),
            other.object_id()
        )));
    }
    if written.iter().any(moves_an_offer) {
        return Ok(not_undoable(
            "the write moves an offer to another article, which is undone through the rules of the move"
                .to_string(),
        ));
    }
    entries.undoing(write);
    if written
        .iter()
        .any(|entry| entry.action() == ChangeAction::Deleted)
    {
        return undo_the_deletion(stores, entries, &written).await;
    }
    for entry in written.iter().rev() {
        let undone = match entry.action() {
            ChangeAction::Created => delete_what_it_created(stores, entries, ports, entry).await?,
            ChangeAction::Changed => change_back(stores, entries, ports, entry).await?,
            ChangeAction::Deleted => Outcome::Commit(Ok(())),
        };
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// Whether the entry moves an offer to another article.
fn moves_an_offer(entry: &ChangeEntry) -> bool {
    entry.object_kind() == OFFER_OBJECT_KIND
        && entry.action() == ChangeAction::Changed
        && entry
            .fields()
            .iter()
            .any(|field| field.name() == "articleId")
}

/// The identifier of the object of an entry, or the refusal of an entry that holds none.
fn id_of(entry: &ChangeEntry) -> Result<Uuid, Refusal<UndoPurchasingWriteOutcome>> {
    ValuesBefore::of_the_entry(entry).id().map_err(refused)
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(Outcome::Undo(Err(refused(refusal)))),
        }
    };
}

/// A refusal of a use case of Purchasing, as a refusal of the undo, or its going on.
fn kept<T, O>(
    done: Outcome<Result<T, Refusal<O>>>,
    outcome: impl FnOnce(O) -> UndoPurchasingWriteOutcome,
) -> Outcome<Undoing> {
    match done {
        Outcome::Commit(Ok(_)) => Outcome::Commit(Ok(())),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            Outcome::Undo(Err(Refusal {
                outcome: outcome(refusal.outcome),
                message: refusal.message,
            }))
        }
        Outcome::Undo(Ok(_)) => Outcome::Undo(Ok(())),
    }
}

/// A write that deleted objects of Purchasing is undone as the undo of its deletion brings back
/// the first it deleted of `DELETED_FIRST`, with what was deleted with it.
async fn undo_the_deletion<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + DeletionReading<Error = E>,
{
    if written
        .iter()
        .any(|entry| entry.action() != ChangeAction::Deleted)
    {
        return Ok(not_undoable(
            "the write deletes an object and changes others, which is undone through the rules of a merge"
                .to_string(),
        ));
    }
    let Some(root) = DELETED_FIRST
        .iter()
        .find_map(|kind| written.iter().find(|entry| entry.object_kind() == *kind))
    else {
        return Ok(Outcome::Commit(Ok(())));
    };
    let id = read_or_refuse!(ValuesBefore::of_the_entry(root).id());
    let object = match root.object_kind() {
        ARTICLE_OBJECT_KIND => DeletedPurchasingObject::Article(id.into()),
        OFFER_OBJECT_KIND => DeletedPurchasingObject::Offer(id.into()),
        VARIANT_OBJECT_KIND => DeletedPurchasingObject::Variant(id.into()),
        SUPPLIER_OBJECT_KIND => DeletedPurchasingObject::Supplier(id.into()),
        _ => DeletedPurchasingObject::PurchasePrice(id.into()),
    };
    let undone = undo_with_its_entries(stores, entries, object).await?;
    Ok(kept(undone, UndoPurchasingWriteOutcome::Undo))
}

/// What an entry created is deleted, by the rules of its deletion.
async fn delete_what_it_created<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    (uses, sales): (&A, &C),
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let id = match id_of(entry) {
        Ok(id) => id,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    Ok(match entry.object_kind() {
        ARTICLE_OBJECT_KIND => kept(
            delete_article::delete_with_its_entry(stores, entries, (uses, sales), id.into())
                .await?,
            UndoPurchasingWriteOutcome::ArticleNotDeleted,
        ),
        OFFER_OBJECT_KIND => kept(
            delete_offer::delete_with_its_entry(stores, entries, uses, id.into()).await?,
            UndoPurchasingWriteOutcome::OfferNotDeleted,
        ),
        VARIANT_OBJECT_KIND => kept(
            delete_variant::delete_with_its_entry(stores, entries, uses, id.into()).await?,
            UndoPurchasingWriteOutcome::VariantNotDeleted,
        ),
        SUPPLIER_OBJECT_KIND => kept(
            delete_supplier::delete_with_its_entry(stores, entries, id.into()).await?,
            UndoPurchasingWriteOutcome::SupplierNotDeleted,
        ),
        _ => kept(
            remove_purchase_price::remove_with_its_entry(stores, entries, id.into()).await?,
            |_| UndoPurchasingWriteOutcome::Undo(UndoOutcome::Gone),
        ),
    })
}

/// The fields of an object as they were before the entry, among `fields`: the value before of
/// each field the entry changed, the value now of every other; and the fields the entry changed,
/// in the order of `fields`.
fn as_it_was<O, F: Copy>(
    journaled: &Journaled<O, F>,
    now: &O,
    fields: &[F],
    entry: &ChangeEntry,
) -> (Vec<FieldChange>, Vec<F>) {
    let mut values = Vec::new();
    let mut changed = Vec::new();
    for &field in fields {
        let name = (journaled.name_of)(field);
        match entry.fields().iter().find(|told| told.name() == name) {
            Some(told) => {
                values.push(FieldChange::with_values(name, told.before().cloned(), None));
                changed.push(field);
            }
            None => values.push(FieldChange::deleted(name, (journaled.value_of)(now, field))),
        }
    }
    (values, changed)
}

/// What an entry changed takes the value each field had before.
async fn change_back<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    (uses, sales): (&A, &C),
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let id = match id_of(entry) {
        Ok(id) => id,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    let (kind, object_id) = (entry.object_kind(), entry.object_id());
    match kind {
        ARTICLE_OBJECT_KIND => {
            let Some(now) = stores.find_article_for_change(id.into()).await? else {
                return Ok(Outcome::Undo(Err(refused(gone("the article")))));
            };
            let (values, _) = as_it_was(&JOURNALED_ARTICLE, &now, &ArticleField::ALL, entry);
            let was = read_or_refuse!(article_of(&ValuesBefore::of(kind, object_id, &values)));
            let change = ArticleChange {
                name: Some(was.name().value().to_string()),
                article_type: Some(was.article_type()),
                unit: Some(was.unit()),
                piece_weight: Some(was.piece_weight().cloned()),
                litre_weight: Some(was.litre_weight().cloned()),
                icon: Some(was.icon().as_str().to_string()),
            };
            let changing = change_article::change_with_its_entry(
                stores,
                entries,
                (uses, sales),
                id.into(),
                change,
            )
            .await?;
            Ok(match changing {
                Outcome::Commit(Changing::Changed(_)) | Outcome::Undo(Changing::Changed(_)) => {
                    Outcome::Commit(Ok(()))
                }
                Outcome::Commit(Changing::Refused(refusal))
                | Outcome::Undo(Changing::Refused(refusal)) => Outcome::Undo(Err(Refusal {
                    outcome: UndoPurchasingWriteOutcome::ArticleNotChanged(refusal.outcome),
                    message: refusal.message,
                })),
                Outcome::Commit(Changing::NameTaken(_)) | Outcome::Undo(Changing::NameTaken(_)) => {
                    Outcome::Undo(Err(refused(name_taken("article"))))
                }
            })
        }
        SUPPLIER_OBJECT_KIND => {
            let Some(now) = stores.find_supplier_for_change(id.into()).await? else {
                return Ok(Outcome::Undo(Err(refused(gone("the supplier")))));
            };
            let (values, changed) =
                as_it_was(&JOURNALED_SUPPLIER, &now, &SupplierField::ALL, entry);
            let was = read_or_refuse!(supplier_of(&ValuesBefore::of(kind, object_id, &values)));
            match stores.replace_supplier(&was).await? {
                SupplierReplacement::Replaced => {}
                SupplierReplacement::NameAlreadyUsed => {
                    return Ok(Outcome::Undo(Err(refused(name_taken("supplier")))));
                }
                SupplierReplacement::UnknownSupplier => {
                    return Ok(Outcome::Undo(Err(refused(gone("the supplier")))));
                }
            }
            let id = id.to_string();
            entries.record(JOURNALED_SUPPLIER.changed(id, &changed, &now, &was));
            Ok(Outcome::Commit(Ok(())))
        }
        OFFER_OBJECT_KIND => {
            let Some(now) = stores.find_offer_for_change(id.into()).await? else {
                return Ok(Outcome::Undo(Err(refused(gone("the offer")))));
            };
            let fields: Vec<OfferField> = OfferField::ALL
                .into_iter()
                .chain(OfferField::OF_A_VARIANT)
                .collect();
            let (values, changed) = as_it_was(&JOURNALED_OFFER, &now, &fields, entry);
            let was = read_or_refuse!(offer_of(&ValuesBefore::of(kind, object_id, &values)));
            if !stores.replace_offer(&was).await? {
                return Err(stores.offer_fault(OfferFault::NotReplaced(was.id())));
            }
            let id = id.to_string();
            entries.record(JOURNALED_OFFER.changed(id, &changed, &now, &was));
            Ok(Outcome::Commit(Ok(())))
        }
        VARIANT_OBJECT_KIND => {
            let Some(now) = stores.find_variant_for_change(id.into()).await? else {
                return Ok(Outcome::Undo(Err(refused(gone("the variant")))));
            };
            let (values, changed) = as_it_was(&JOURNALED_VARIANT, &now, &VariantField::ALL, entry);
            let was = read_or_refuse!(variant_of(&ValuesBefore::of(kind, object_id, &values)));
            let Some(of_the_article) =
                offers_and_variants_for_change_of(stores, now.article_id()).await?
            else {
                return Ok(Outcome::Undo(Err(refused(gone("its article")))));
            };
            let changing = VariantChanging {
                variant: was.clone(),
                changed_fields: changed.clone(),
            };
            match of_the_article.change_variant(&now, changing) {
                Ok(_) => {}
                Err(refusal) if refusal.outcome == VariantsOutcome::NameAlreadyUsed => {
                    return Ok(Outcome::Undo(Err(refused(name_taken(
                        "variant of the article",
                    )))));
                }
                Err(refusal) => {
                    return Ok(Outcome::Undo(Err(refused(undo_refused(
                        UndoOutcome::Unreadable,
                        refusal.message,
                    )))));
                }
            }
            if !stores.replace_variant(&was).await? {
                return Err(stores.offer_fault(OfferFault::VariantNotReplaced(was.id())));
            }
            let id = id.to_string();
            entries.record(JOURNALED_VARIANT.changed(id, &changed, &now, &was));
            Ok(Outcome::Commit(Ok(())))
        }
        _ => {
            let Some(now) = stores.find_purchase_price_for_change(id.into()).await? else {
                return Ok(Outcome::Undo(Err(refused(gone("the price")))));
            };
            let (values, changed) = as_it_was(
                &JOURNALED_PURCHASE_PRICE,
                &now,
                &PURCHASE_PRICE_FIELDS,
                entry,
            );
            let was = read_or_refuse!(price_of(&ValuesBefore::of(kind, object_id, &values)));
            if !stores.replace_purchase_price(&was).await? {
                return Err(stores.purchase_price_fault(PurchasePriceFault::NotReplaced(was.id())));
            }
            let id = id.to_string();
            entries.record(JOURNALED_PURCHASE_PRICE.changed(id, &changed, &now, &was));
            Ok(Outcome::Commit(Ok(())))
        }
    }
}
