use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, FieldChange, Journaled,
    LaterChange, Outcome, OwnedBy, UndoOutcome, ValuesBefore, WriteFailure, WriteId,
    WriteToUndoReading, WriteUnit, undo_refused, unless_it_wrote_nothing,
};
use comptoir_kernel::Refusal;
use uuid::Uuid;

use super::article_ports::{ArticleRepository, ArticleUses};
use super::article_writes::{ARTICLE_OBJECT_KIND, JOURNALED_ARTICLE};
use super::change_article::{self, ChangeArticleOutcome};
use super::change_supplier::{self, ChangeSupplierOutcome};
use super::correct_purchase_price::{self, CorrectPurchasePriceOutcome};
use super::delete_article::{self, DeleteArticleOutcome, ItsOffers};
use super::delete_offer::{self, DeleteOfferOutcome};
use super::delete_supplier::{self, DeleteSupplierOutcome};
use super::delete_variant::{self, DeleteVariantOutcome};
use super::invoice_lines::InvoiceLineMatching;
use super::invoice_ports::InvoiceRepository;
use super::invoice_writes::{
    INVOICE_KINDS, INVOICE_OBJECT_KIND, JOURNALED_LABEL, LABEL_CONFIRMED_OBJECT_KIND, LABEL_FIELDS,
    LabelField, invoice_changed, is_as_journaled, label_of, linked_as_journaled,
};
use super::move_offer::MoveOfferOutcome;
use super::offer_ports::{OfferFault, OfferRepository};
use super::offer_writes::{
    JOURNALED_OFFER, OFFER_OBJECT_KIND, article_for_change_with_its_offers,
    offers_and_variants_for_change_of, write_with_their_entries,
};
use super::purchase_price_ports::{PurchasePriceFault, PurchasePriceRepository};
use super::purchase_price_writes::{
    EVERY_PURCHASE_PRICE_FIELD, JOURNALED_PURCHASE_PRICE, PURCHASE_PRICE_OBJECT_KIND,
    price_for_change,
};
use super::remove_purchase_price;
use super::sale_ports::ArticleSales;
use super::supplier_ports::{SupplierRepository, SupplierUses};
use super::supplier_writes::{JOURNALED_SUPPLIER, SUPPLIER_OBJECT_KIND};
use super::undo_deletion::{
    DeletedPurchasingObject, article_of, gone, name_taken, offer_of, price_of, supplier_of,
    undo_with_its_entries, variant_of,
};
use super::variant_writes::{
    JOURNALED_VARIANT, VARIANT_OBJECT_KIND, write_variants_with_their_entries,
};
use crate::domain::article::{Article, ArticleChange, ArticleField, ArticleId};
use crate::domain::invoice::{InvoiceId, InvoiceState};
use crate::domain::invoice_line_link::{LabelConfirmed, LabelLink};
use crate::domain::offer::{
    ArticleOffers, Offer, OfferField, OfferMoveOutcome, OfferVariantOutcome, VariantsOutcome,
};
use crate::domain::supplier::{SupplierChange, SupplierField};
use crate::domain::variant::{VariantChanging, VariantField};

/// Why the undo of a write of Purchasing is refused: a refusal of the undo, or the refusal of the
/// deletion of what the write created, or of the change back of what it changed, by the rules of
/// Purchasing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoPurchasingWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, `across_contexts`
    /// and the refusals of the undo of a deletion.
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
    /// The supplier the write changed is refused its change back.
    SupplierNotChanged(ChangeSupplierOutcome),
    /// The price the write corrected is refused its amount before.
    PriceNotCorrected(CorrectPurchasePriceOutcome),
    /// The variant the write changed is refused its change back.
    VariantNotChanged(VariantsOutcome),
    /// Once undone, the offers of an article would not follow its variants, as an offer added
    /// would be refused: an article given variants since, whose offers the write had put in them.
    OffersOfTheArticle(OfferVariantOutcome),
    /// The offers a move or a merge moved are refused their way back to the article they were
    /// on, by the rules of a move (CPT-16.18): an article left with offers and no preferred one,
    /// or with two, a pack that no longer converts.
    OfferNotMoved(MoveOfferOutcome),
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

/// What the deletion of an object of Purchasing deletes with it: the prices of an offer, the
/// variants of an article. A later entry of one of them naming an object the write created is about
/// that object (`WriteToUndo::concerns`).
pub const PURCHASING_OWNED: [OwnedBy; 2] = [
    OwnedBy {
        object_kind: PURCHASE_PRICE_OBJECT_KIND,
        field: "offerId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: VARIANT_OBJECT_KIND,
        field: "articleId",
        or_changing: None,
    },
];

/// Undoes a write of Purchasing from the change journal (CPT-16.1), in one unit journaled as the
/// undo of that write, so that undoing the undo brings it back. The write is read inside the unit:
/// it undoes until a later write still in effect, other than its own undo, changed one of its
/// objects or added a price or a variant to one it created (`changed_since`), and a write of the
/// system does not undo (`not_undoable`). A write that deleted an article, a variant, an offer, a
/// purchase price or a supplier is undone as the undo of that deletion (`undo_purchasing_deletion`)
/// brings it back. Otherwise each of its entries is undone, the latest first: what it created is
/// deleted by the rules of its deletion, refused with the refusal of that deletion (an article an
/// offer or a recipe uses); what it changed takes the value each field had before, an article, a
/// supplier, a price and a variant by the rules of their change, refused with the refusal of that
/// change or `name_taken`. The offers of each article the write was about must then follow its
/// variants, as an offer added must.
///
/// A write of another context, or one that moved offers between articles (a move, a merge), is
/// not undone here (`across_contexts`): its undo goes back through the rules of the move and
/// across the contexts (CPT-16.18).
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
        + WriteToUndoReading<Error = U::Error>
        + InvoiceRepository<Error = U::Error>
        + InvoiceLineMatching<Error = U::Error>,
    A: ArticleUses<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let UndoPurchasingWriteRequest { write, actor } = request;
    let (uses, sales) = (ports.uses, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let done = undo_with_their_entries(stores, entries, (uses, sales), write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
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

fn undone_with(refusal: Refusal<UndoOutcome>) -> Outcome<Undoing> {
    Outcome::Undo(Err(refused(refusal)))
}

fn across_contexts(message: &str) -> Outcome<Undoing> {
    undone_with(undo_refused(UndoOutcome::AcrossContexts, message))
}

/// The kinds of the objects of Purchasing. A write that holds an object of another kind is a
/// write across contexts.
pub const PURCHASING_KINDS: [&str; 5] = [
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
        + WriteToUndoReading<Error = E>
        + InvoiceRepository<Error = E>
        + InvoiceLineMatching<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let Some(to_undo) = stores.write_to_undo(write, &PURCHASING_OWNED).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(undone_with(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )));
    };
    let undone = match to_undo.undoable() {
        Ok(undone) => undone,
        Err(refusal) => return Ok(undone_with(refusal)),
    };
    let written: Vec<ChangeEntry> = undone
        .into_entries()
        .into_iter()
        .map(|recorded| recorded.entry)
        .collect();
    if written
        .iter()
        .any(|entry| INVOICE_KINDS.contains(&entry.object_kind()))
    {
        entries.undoing(write);
        return undo_a_recording(stores, entries, ports, write, &written).await;
    }
    if written
        .iter()
        .any(|entry| !PURCHASING_KINDS.contains(&entry.object_kind()))
    {
        return Ok(across_contexts(
            "the write holds an object of another context: it is undone across the contexts",
        ));
    }
    if written.iter().any(moves_an_offer) {
        return Ok(across_contexts(
            "the write moves an offer to another article: it is undone through the rules of the move",
        ));
    }
    entries.undoing(write);
    undo_purchasing_entries(stores, entries, ports, &written).await
}

/// Undoes entries of Purchasing of a write, in the unit that undoes it, whose entries are
/// recorded as the undo of it already (`Entries::undoing`): those of a write of Purchasing, or
/// those of Purchasing in a write across contexts, which the app crate undoes context by context
/// (CPT-16.18). Entries that deleted objects are undone as `undo_purchasing_deletion` brings them
/// back, first: the article a merge deleted comes back before its offers go back to it. Entries
/// that moved offers between articles, a move or a merge, take the offers back as they were
/// (`ArticleOffers::taken_back`), with every other change of an offer among them, before what the
/// write created is deleted: an article a merge undone brought back is deleted once the offers
/// moved again. Every other entry is undone, the latest first, as `undo_purchasing_write` says.
/// Whether the write undoes is not read here: the caller read it.
pub async fn undo_purchasing_entries<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    ports: (&A, &C),
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>
        + DeletionReading<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let moves = written.iter().any(moves_an_offer);
    let changes_an_offer = |entry: &ChangeEntry| {
        entry.object_kind() == OFFER_OBJECT_KIND && entry.action() == ChangeAction::Changed
    };
    let (deleted, others): (Vec<ChangeEntry>, Vec<ChangeEntry>) = written
        .iter()
        .cloned()
        .partition(|entry| entry.action() == ChangeAction::Deleted);
    if !deleted.is_empty() {
        if !others.is_empty() && !(moves && others.iter().all(changes_an_offer)) {
            return Ok(across_contexts(
                "the write deletes an object and changes others: it is undone through the rules of a merge",
            ));
        }
        let restored = undo_the_deletion(stores, entries, &deleted).await?;
        if others.is_empty() || matches!(restored, Outcome::Undo(_)) {
            return Ok(restored);
        }
    }
    let written = if moves {
        let (offers, others): (Vec<ChangeEntry>, Vec<ChangeEntry>) =
            others.into_iter().partition(changes_an_offer);
        let taken = take_the_offers_back(stores, entries, &offers).await?;
        if matches!(taken, Outcome::Undo(_)) {
            return Ok(taken);
        }
        others
    } else {
        others
    };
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
    for article in articles_of(&written) {
        let Some(of_the_article) = offers_and_variants_for_change_of(stores, article).await? else {
            continue;
        };
        if let Some(refusal) = of_the_article.refusal_of_their_variants() {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: UndoPurchasingWriteOutcome::OffersOfTheArticle(refusal.outcome),
                message: refusal.message,
            })));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// The articles the entries are about: an article, the article of an offer or of a variant, before
/// and after.
fn articles_of(written: &[ChangeEntry]) -> Vec<ArticleId> {
    let mut articles: Vec<ArticleId> = Vec::new();
    for entry in written {
        let named = entry
            .fields()
            .iter()
            .filter(|field| field.name() == "articleId")
            .flat_map(|field| [field.before(), field.after()])
            .flatten()
            .filter_map(|value| value.as_str());
        let own = (entry.object_kind() == ARTICLE_OBJECT_KIND).then(|| entry.object_id());
        for id in named.chain(own) {
            if let Ok(id) = Uuid::parse_str(id) {
                let id = ArticleId::from(id);
                if !articles.contains(&id) {
                    articles.push(id);
                }
            }
        }
    }
    articles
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

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(undone_with(refusal)),
        }
    };
}

/// Entries that moved offers between articles, a move or a merge, are undone by taking every offer
/// they changed back as it was, its article, its preferences and its variant, by the rules of a
/// move (`ArticleOffers::taken_back`): each article an offer leaves or goes back to is read for a
/// change with its offers and its variants, and none is left with offers and no preferred one.
/// The prices of an offer name it, and follow it. Such entries are changes of offers alone.
async fn take_the_offers_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let fields: Vec<OfferField> = OfferField::ALL
        .into_iter()
        .chain(OfferField::OF_A_VARIANT)
        .collect();
    // Each offer as it was before the earliest entry of it, the latest entry taken back first.
    let mut back: Vec<Offer> = Vec::new();
    for entry in written.iter().rev() {
        let (kind, object_id) = (entry.object_kind(), entry.object_id());
        if kind != OFFER_OBJECT_KIND || entry.action() != ChangeAction::Changed {
            return Ok(undone_with(undo_refused(
                UndoOutcome::Unreadable,
                "the write moves offers and writes other objects of Purchasing: no write of Purchasing does",
            )));
        }
        let id = read_or_refuse!(ValuesBefore::of_the_entry(entry).id());
        let taken = back.iter().position(|offer| Uuid::from(offer.id()) == id);
        let now = match taken {
            Some(position) => back.remove(position),
            None => match stores.find_offer_for_change(id.into()).await? {
                Some(now) => now,
                None => return Ok(undone_with(gone("the offer"))),
            },
        };
        let (values, _) = as_it_was(&JOURNALED_OFFER, &now, &fields, entry);
        back.push(read_or_refuse!(offer_of(&ValuesBefore::of(
            kind, object_id, &values
        ))));
    }
    let mut ids: Vec<ArticleId> = Vec::new();
    for offer in &back {
        let now = stores.find_offer_for_change(offer.id()).await?;
        for id in now
            .map(|now| now.article_id())
            .into_iter()
            .chain([offer.article_id()])
        {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids.sort_by_key(|id| Uuid::from(*id));
    let mut articles: Vec<(Article, ArticleOffers)> = Vec::new();
    for id in ids {
        let Some((article, offers, variants)) =
            article_for_change_with_its_offers(stores, id).await?
        else {
            return Ok(undone_with(gone("the article the offer was on")));
        };
        articles.push((article, ArticleOffers::with_variants(offers, variants)));
    }
    let to_write = match ArticleOffers::taken_back(&articles, &back) {
        Ok(to_write) => to_write,
        Err(refusal) => {
            let outcome = match refusal.outcome {
                OfferMoveOutcome::NotAnOfferOfTheArticle => {
                    return Ok(undone_with(gone("the offer")));
                }
                outcome => MoveOfferOutcome::from(outcome),
            };
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: UndoPurchasingWriteOutcome::OfferNotMoved(outcome),
                message: refusal.message,
            })));
        }
    };
    write_with_their_entries(stores, entries, &to_write).await?;
    Ok(Outcome::Commit(Ok(())))
}

/// The identifier of the object of an entry, or the refusal of an entry that holds none.
fn id_of(entry: &ChangeEntry) -> Result<Uuid, Refusal<UndoPurchasingWriteOutcome>> {
    ValuesBefore::of_the_entry(entry).id().map_err(refused)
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

/// A write that deleted objects of Purchasing is undone as the undo of a deletion brings each
/// back, with what was deleted with it, so that every object it deleted comes back: the undo of a
/// draft that created two articles deletes both in one write (CPT-16.18). Suppliers come back
/// first, then articles with their variants, then offers with their prices, as an offer needs its
/// article and its supplier; then a variant not deleted with its article and a price not deleted
/// with its offer. Of one kind, the latest deleted comes back first: the order they were created
/// in.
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
        return Ok(across_contexts(
            "the write deletes an object and changes others: it is undone through the rules of a merge",
        ));
    }
    let of_kind = |kind: &'static str| {
        written
            .iter()
            .rev()
            .filter(move |entry| entry.object_kind() == kind)
            .map(ValuesBefore::of_the_entry)
    };
    let mut objects = Vec::new();
    for before in of_kind(SUPPLIER_OBJECT_KIND) {
        objects.push(DeletedPurchasingObject::Supplier(
            read_or_refuse!(before.id()).into(),
        ));
    }
    let mut articles = Vec::new();
    for before in of_kind(ARTICLE_OBJECT_KIND) {
        let id = read_or_refuse!(before.id());
        articles.push(id);
        objects.push(DeletedPurchasingObject::Article(id.into()));
    }
    let mut offers = Vec::new();
    for before in of_kind(OFFER_OBJECT_KIND) {
        let id = read_or_refuse!(before.id());
        offers.push(id);
        objects.push(DeletedPurchasingObject::Offer(id.into()));
    }
    for before in of_kind(VARIANT_OBJECT_KIND) {
        if !articles.contains(&read_or_refuse!(before.uuid("articleId"))) {
            objects.push(DeletedPurchasingObject::Variant(
                read_or_refuse!(before.id()).into(),
            ));
        }
    }
    for before in of_kind(PURCHASE_PRICE_OBJECT_KIND) {
        if !offers.contains(&read_or_refuse!(before.uuid("offerId"))) {
            objects.push(DeletedPurchasingObject::PurchasePrice(
                read_or_refuse!(before.id()).into(),
            ));
        }
    }
    for object in objects {
        let undone = undo_with_its_entries(stores, entries, object).await?;
        if !matches!(undone, Outcome::Commit(Ok(()))) {
            return Ok(kept(undone, UndoPurchasingWriteOutcome::Undo));
        }
    }
    Ok(Outcome::Commit(Ok(())))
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
            delete_article::delete_with_its_entry(
                stores,
                entries,
                (uses, sales),
                id.into(),
                ItsOffers::KeepIt,
            )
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

/// What an entry changed takes the value each field had before, by the rules of its change.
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
                return Ok(undone_with(gone("the article")));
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
            let ports = (uses, sales);
            let units = change_article::UnitChange::Undone;
            let changing = change_article::change_with_its_entry(
                stores,
                entries,
                ports,
                (id.into(), units),
                change,
            )
            .await?;
            let (Outcome::Commit(changing) | Outcome::Undo(changing)) = changing;
            Ok(match changing {
                change_article::Changing::Changed(_) => Outcome::Commit(Ok(())),
                change_article::Changing::Refused(refusal) => Outcome::Undo(Err(Refusal {
                    outcome: UndoPurchasingWriteOutcome::ArticleNotChanged(refusal.outcome),
                    message: refusal.message,
                })),
                change_article::Changing::NameTaken(_) => undone_with(name_taken("article")),
            })
        }
        SUPPLIER_OBJECT_KIND => {
            let Some(now) = stores.find_supplier_for_change(id.into()).await? else {
                return Ok(undone_with(gone("the supplier")));
            };
            let (values, _) = as_it_was(&JOURNALED_SUPPLIER, &now, &SupplierField::ALL, entry);
            let was = read_or_refuse!(supplier_of(&ValuesBefore::of(kind, object_id, &values)));
            let change = SupplierChange {
                name: Some(was.name().value().to_string()),
                note: Some(was.note().map(str::to_string)),
            };
            let changing =
                change_supplier::change_with_its_entry(stores, entries, id.into(), change).await?;
            let (Outcome::Commit(changing) | Outcome::Undo(changing)) = changing;
            Ok(match changing {
                change_supplier::Changing::Changed(_) => Outcome::Commit(Ok(())),
                change_supplier::Changing::Refused(refusal) => Outcome::Undo(Err(Refusal {
                    outcome: UndoPurchasingWriteOutcome::SupplierNotChanged(refusal.outcome),
                    message: refusal.message,
                })),
                change_supplier::Changing::NameTaken(_) => undone_with(name_taken("supplier")),
            })
        }
        OFFER_OBJECT_KIND => {
            // No change of an offer changes every field it may have changed (its details, its
            // pack, its preferences, its variant): it is written back as it was.
            let Some(now) = stores.find_offer_for_change(id.into()).await? else {
                return Ok(undone_with(gone("the offer")));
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
                return Ok(undone_with(gone("the variant")));
            };
            let (values, changed) = as_it_was(&JOURNALED_VARIANT, &now, &VariantField::ALL, entry);
            let was = read_or_refuse!(variant_of(&ValuesBefore::of(kind, object_id, &values)));
            let Some(of_the_article) =
                offers_and_variants_for_change_of(stores, now.article_id()).await?
            else {
                return Ok(undone_with(gone("its article")));
            };
            let changing = VariantChanging {
                variant: was,
                changed_fields: changed,
            };
            let to_write = match of_the_article.change_variant(&now, changing) {
                Ok(to_write) => to_write,
                Err(refusal) => {
                    return Ok(match refusal.outcome {
                        VariantsOutcome::NameAlreadyUsed => {
                            undone_with(name_taken("variant of the article"))
                        }
                        VariantsOutcome::ArticleHasVariants
                        | VariantsOutcome::ArticleWithoutVariants
                        | VariantsOutcome::UnknownVariant
                        | VariantsOutcome::VariantWithoutOffer
                        | VariantsOutcome::VariantHasOffers => Outcome::Undo(Err(Refusal {
                            outcome: UndoPurchasingWriteOutcome::VariantNotChanged(refusal.outcome),
                            message: refusal.message,
                        })),
                    });
                }
            };
            write_variants_with_their_entries(stores, entries, &to_write).await?;
            Ok(Outcome::Commit(Ok(())))
        }
        _ => {
            // A correction by hand changes the amount of a price alone: its amount before comes
            // back. One by the recording of an invoice changes its source too, which comes back
            // with it.
            let Some(now) = stores.find_purchase_price_for_change(id.into()).await? else {
                return Ok(undone_with(gone("the price")));
            };
            let (values, changed) = as_it_was(
                &JOURNALED_PURCHASE_PRICE,
                &now,
                &EVERY_PURCHASE_PRICE_FIELD,
                entry,
            );
            let was = read_or_refuse!(price_of(&ValuesBefore::of(kind, object_id, &values)));
            if was.invoice_id() != now.invoice_id() {
                if price_for_change(stores, now.id()).await?.is_none() {
                    return Ok(undone_with(gone("the price")));
                }
                if !stores.replace_purchase_price(&was).await? {
                    let fault = PurchasePriceFault::NotReplaced(was.id());
                    return Err(stores.purchase_price_fault(fault));
                }
                let id = id.to_string();
                entries.record(JOURNALED_PURCHASE_PRICE.changed(id, &changed, &now, &was));
                return Ok(Outcome::Commit(Ok(())));
            }
            let amount = was.amount().clone();
            let correcting =
                correct_purchase_price::correct_with_its_entry(stores, entries, id.into(), amount)
                    .await?;
            Ok(kept(
                correcting,
                UndoPurchasingWriteOutcome::PriceNotCorrected,
            ))
        }
    }
}

/// Undoes the entries of a write that holds an invoice, a recording or the undo of one, in the
/// unit that undoes it, whose entries are recorded as the undo of it already
/// (`Entries::undoing`), as `undo_purchasing_write` undoes it: the app crate, which undoes every
/// write of the journal across the contexts (CPT-16.18), gives it the recordings (CPT-29.17).
/// Whether the write undoes is not read here: the caller read it.
pub async fn undo_recording_entries<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    ports: (&A, &C),
    write: WriteId,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>
        + DeletionReading<Error = E>
        + InvoiceRepository<Error = E>
        + InvoiceLineMatching<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    undo_a_recording(stores, entries, ports, write, written).await
}

/// The undo of a write that holds an invoice (CPT-29.4): a recording, or the undo of one.
///
/// A recording, its invoice gone to recorded, is taken back: the invoice back to review as it was
/// confirmed, each label it confirmed as it was before, and every other entry undone as
/// `undo_purchasing_entries` undoes it, the latest first, a price it corrected taking back its
/// amount and its source.
///
/// The undo of a recording, its invoice gone back to review, is undone so that the invoice is
/// recorded again with what its recording wrote: only while the invoice is as that undo left it,
/// the corrections and the discarding of an invoice being written outside the journal, which
/// `changed_since` would not see otherwise; it is refused `changed_since` naming the undo then.
/// What the undo deleted comes back as `undo_purchasing_deletion` brings it back, what it changed
/// takes the value it had before, and each label as it was.
async fn undo_a_recording<S, A, C, E>(
    stores: &mut S,
    entries: &mut Entries,
    ports: (&A, &C),
    write: WriteId,
    written: &[ChangeEntry],
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>
        + DeletionReading<Error = E>
        + InvoiceRepository<Error = E>
        + InvoiceLineMatching<Error = E>,
    A: ArticleUses<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let unreadable = |what: &str| {
        undone_with(undo_refused(
            UndoOutcome::Unreadable,
            format!("the write records an invoice and {what}: no recording does"),
        ))
    };
    let of_the_invoice: Vec<&ChangeEntry> = written
        .iter()
        .filter(|entry| entry.object_kind() == INVOICE_OBJECT_KIND)
        .collect();
    let [invoice_entry] = of_the_invoice.as_slice() else {
        return Ok(unreadable("holds another invoice"));
    };
    if invoice_entry.action() != ChangeAction::Changed {
        return Ok(unreadable("creates or deletes it"));
    }
    let labels: Vec<&ChangeEntry> = written
        .iter()
        .filter(|entry| entry.object_kind() == LABEL_CONFIRMED_OBJECT_KIND)
        .collect();
    let purchasing: Vec<ChangeEntry> = written
        .iter()
        .filter(|entry| !INVOICE_KINDS.contains(&entry.object_kind()))
        .cloned()
        .collect();
    if purchasing
        .iter()
        .any(|entry| !PURCHASING_KINDS.contains(&entry.object_kind()))
    {
        return Ok(across_contexts(
            "the write holds an object of another context: it is undone across the contexts",
        ));
    }
    let id: InvoiceId = read_or_refuse!(ValuesBefore::of_the_entry(invoice_entry).id()).into();
    let state_after = invoice_entry
        .fields()
        .iter()
        .find(|field| field.name() == "state")
        .and_then(FieldChange::after)
        .and_then(|value| value.as_str());
    let fields = invoice_entry.fields();
    match state_after {
        Some("recorded") => {
            let Some(now) = stores.find_invoice_for_change(id).await? else {
                return Ok(undone_with(gone("the invoice")));
            };
            let was = read_or_refuse!(linked_as_journaled(
                &now,
                fields,
                false,
                InvoiceState::ToReview
            ));
            if !stores.replace_invoice(&was).await? {
                return Ok(undone_with(gone("the invoice")));
            }
            entries.record_lead(invoice_changed(&now, &was));
            for label in labels.iter().rev() {
                let undone = label_back(stores, entries, label).await?;
                if !matches!(undone, Outcome::Commit(Ok(()))) {
                    return Ok(undone);
                }
            }
            undo_purchasing_entries(stores, entries, ports, &purchasing).await
        }
        Some("to_review") => {
            let changed_since = || {
                let later = LaterChange {
                    write,
                    object_kind: INVOICE_OBJECT_KIND.to_string(),
                    object_id: id.to_string(),
                    happened_at: invoice_entry.happened_at(),
                };
                undone_with(undo_refused(
                    UndoOutcome::ChangedSince(later),
                    format!(
                        "the invoice {id} was corrected or discarded since the undo of its \
                         recording: it is recorded again from its screen"
                    ),
                ))
            };
            let Some(now) = stores.find_invoice_for_change(id).await? else {
                return Ok(changed_since());
            };
            if !is_as_journaled(&now, fields, true) {
                return Ok(changed_since());
            }
            let (deleted, others): (Vec<ChangeEntry>, Vec<ChangeEntry>) = purchasing
                .into_iter()
                .partition(|entry| entry.action() == ChangeAction::Deleted);
            if !deleted.is_empty() {
                let restored = undo_the_deletion(stores, entries, &deleted).await?;
                if !matches!(restored, Outcome::Commit(Ok(()))) {
                    return Ok(restored);
                }
            }
            for entry in others.iter().rev() {
                let undone = match entry.action() {
                    ChangeAction::Created => {
                        delete_what_it_created(stores, entries, ports, entry).await?
                    }
                    _ => change_back(stores, entries, ports, entry).await?,
                };
                if !matches!(undone, Outcome::Commit(Ok(()))) {
                    return Ok(undone);
                }
            }
            for label in labels.iter().rev() {
                let undone = label_back(stores, entries, label).await?;
                if !matches!(undone, Outcome::Commit(Ok(()))) {
                    return Ok(undone);
                }
            }
            let at = entries.time();
            // The state is journaled by its word: the write that records it again is its lead,
            // whose identifier the unit gives once the lead is recorded.
            let recorded_again = InvoiceState::Recorded { write, at };
            let again = read_or_refuse!(linked_as_journaled(&now, fields, false, recorded_again));
            entries.record_lead(invoice_changed(&now, &again));
            let write = entries
                .write()
                .unwrap_or_else(|| panic!("A write without its lead."));
            let again = again.in_the_state(InvoiceState::Recorded { write, at });
            if !stores.replace_invoice(&again).await? {
                return Ok(changed_since());
            }
            Ok(Outcome::Commit(Ok(())))
        }
        _ => Ok(unreadable("does not record it nor put it back to review")),
    }
}

/// What an entry of a label confirmed did, taken back: a label confirmed first is removed, one
/// whose link changed links what it linked before, one removed comes back, unless the supplier
/// has that label confirmed again since (`place_taken`).
async fn label_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undoing>, E>
where
    S: InvoiceLineMatching<Error = E>,
{
    let before = ValuesBefore::of_the_entry(entry);
    let id = read_or_refuse!(before.id()).into();
    let object_id = entry.object_id().to_string();
    match entry.action() {
        ChangeAction::Created => {
            let Some(now) = stores.find_label_confirmed_for_change(id).await? else {
                return Ok(undone_with(gone("the label")));
            };
            if !stores.remove_label_confirmed(id).await? {
                return Ok(undone_with(gone("the label")));
            }
            entries.record(JOURNALED_LABEL.deleted(object_id, &LABEL_FIELDS, &now));
        }
        ChangeAction::Changed => {
            let Some(now) = stores.find_label_confirmed_for_change(id).await? else {
                return Ok(undone_with(gone("the label")));
            };
            let link = match read_or_refuse!(before.optional_uuid("offerId")) {
                Some(offer_id) => LabelLink::Offer(offer_id.into()),
                None => LabelLink::Left,
            };
            let was = LabelConfirmed {
                link,
                ..now.clone()
            };
            stores.keep_label_confirmed(&was).await?;
            entries.record(JOURNALED_LABEL.changed(object_id, &[LabelField::Offer], &now, &was));
        }
        ChangeAction::Deleted => {
            let was = read_or_refuse!(label_of(&before));
            let of_the_supplier = stores.labels_confirmed_for(was.supplier_id).await?;
            if of_the_supplier.iter().any(|kept| kept.label == was.label) {
                return Ok(undone_with(undo_refused(
                    UndoOutcome::PlaceTaken,
                    "the supplier has that label confirmed again since",
                )));
            }
            stores.keep_label_confirmed(&was).await?;
            entries.record(JOURNALED_LABEL.created(object_id, &LABEL_FIELDS, &was));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}
