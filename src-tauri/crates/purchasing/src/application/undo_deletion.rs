use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, DeletionReading, Entries, Outcome, UndoOutcome,
    UnitOfADeletion, ValuesBefore, WriteFailure, WriteUnit, nothing_to_undo, undo_refused,
};
use comptoir_kernel::{Amount, CalendarDay, Ratio, RatioWireForm, Refusal, Unit};
use serde_json::Value;

use super::article_ports::{ArticleAddition, ArticleRepository};
use super::article_writes::{ARTICLE_OBJECT_KIND, JOURNALED_ARTICLE};
use super::offer_ports::OfferRepository;
use super::offer_writes::{
    OFFER_OBJECT_KIND, offers_and_variants_for_change_of, write_with_their_entries,
};
use super::purchase_price_ports::{PurchasePriceAddition, PurchasePriceRepository};
use super::purchase_price_writes::{
    JOURNALED_PURCHASE_PRICE, PURCHASE_PRICE_OBJECT_KIND, fields_of, offer_for_change_of_its_prices,
};
use super::supplier_ports::{SupplierAddition, SupplierRepository};
use super::supplier_writes::{JOURNALED_SUPPLIER, SUPPLIER_OBJECT_KIND};
use super::variant_writes::{VARIANT_OBJECT_KIND, write_variants_with_their_entries};
use crate::domain::allergen::{Allergens, AllergensChange};
use crate::domain::article::{Article, ArticleDescription, ArticleId, ArticleType};
use crate::domain::label_name::LabelName;
use crate::domain::nutrition::{
    NutritionChange, NutritionValues, SourcedValues, ValuesField, ValuesSource,
};
use crate::domain::offer::{
    Offer, OfferDescription, OfferId, OfferVariant, VariantsOutcome, VariantsToWrite,
};
use crate::domain::offer_details::OfferDetails;
use crate::domain::purchase_price::{PurchasePrice, PurchasePriceDescription, PurchasePriceId};
use crate::domain::supplier::{Supplier, SupplierDescription, SupplierField, SupplierId};
use crate::domain::variant::{Variant, VariantDescription, VariantId};

/// What of Purchasing a person deleted and wants back, by its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeletedPurchasingObject {
    Article(ArticleId),
    Variant(VariantId),
    Offer(OfferId),
    PurchasePrice(PurchasePriceId),
    Supplier(SupplierId),
}

impl DeletedPurchasingObject {
    /// Whether an entry of the write that deleted it is about it, or about what its deletion
    /// removes with it: a variant of the article, a price of the offer. A write that holds any
    /// other entry did more than delete it (a merge, a variant deleted beside a change of the
    /// others): its banner undoes the whole write (CPT-16.9), as Profitability's does.
    pub fn holds(self, entry: &ChangeEntry) -> bool {
        let (kind, id) = self.journaled();
        let removed_with_it = |owned_kind: &str, field: &str| {
            entry.object_kind() == owned_kind
                && entry.action() == ChangeAction::Deleted
                && ValuesBefore::of_the_entry(entry)
                    .text(field)
                    .is_ok_and(|owner| owner == id)
        };
        (entry.object_kind() == kind && entry.object_id() == id)
            || match self {
                Self::Article(_) => removed_with_it(VARIANT_OBJECT_KIND, "articleId"),
                Self::Offer(_) => removed_with_it(PURCHASE_PRICE_OBJECT_KIND, "offerId"),
                _ => false,
            }
    }

    /// The kind and the identifier the change journal names it by.
    pub fn journaled(self) -> (&'static str, String) {
        match self {
            Self::Article(id) => (ARTICLE_OBJECT_KIND, id.to_string()),
            Self::Variant(id) => (VARIANT_OBJECT_KIND, id.to_string()),
            Self::Offer(id) => (OFFER_OBJECT_KIND, id.to_string()),
            Self::PurchasePrice(id) => (PURCHASE_PRICE_OBJECT_KIND, id.to_string()),
            Self::Supplier(id) => (SUPPLIER_OBJECT_KIND, id.to_string()),
        }
    }
}

/// What undoing a deletion of Purchasing goes through: the write unit.
pub struct UndoPurchasingDeletionPorts<'a, U> {
    pub writes: &'a U,
}

/// The deletion a person undoes, and who undoes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoPurchasingDeletionRequest {
    pub object: DeletedPurchasingObject,
    pub actor: Actor,
}

type Undoing = Result<(), Refusal<UndoOutcome>>;

/// Undoes the deletion of an article, a variant, an offer, a purchase price or a supplier from the
/// change journal (decisions.md, "A deletion written at once, undone from the journal"): what the
/// unit that deleted it removed comes back under its identifiers with the value every field had,
/// an article with its variants and an offer with its prices, and the creation of each is recorded
/// in the change journal with the value of every field, all as one unit. The deletion is read
/// inside the unit: it must be the latest entry of the object, or there is nothing to undo. What
/// it belongs to must still be there (`gone`), its name free (`name_taken`), and its place free
/// (`place_taken`): a price on its day, the preferred offer of a variant. An offer that was the
/// preferred one of its article comes back as an added offer does, preferred only when its article
/// has no offer since.
pub async fn undo_purchasing_deletion<U>(
    ports: UndoPurchasingDeletionPorts<'_, U>,
    request: UndoPurchasingDeletionRequest,
) -> Result<Undoing, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + DeletionReading<Error = U::Error>,
{
    let UndoPurchasingDeletionRequest { object, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        undo_with_its_entries(stores, entries, object).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the undo of a deletion of Purchasing inside a unit its caller runs: what the
/// unit that deleted the object removed comes back, as `undo_purchasing_deletion` brings it back.
/// The app crate runs it in the unit where it first reads whether the write that deleted it did
/// more, and undoes that whole write instead (CPT-16.9).
pub async fn undo_with_its_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    object: DeletedPurchasingObject,
) -> Result<Outcome<Undoing>, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>
        + DeletionReading<Error = E>,
{
    let (kind, id) = object.journaled();
    let Some(unit) = stores.unit_of_the_deletion_of(kind, &id).await? else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    let Some(before) = unit.deletion_of(kind, &id) else {
        return Ok(Outcome::Undo(Err(nothing_to_undo(kind, &id))));
    };
    // The restore is journaled as the undo of the deletion's write (CPT-16.6).
    entries.undoing(unit.write());
    let restored = match object {
        DeletedPurchasingObject::Article(_) => {
            restore_article(stores, entries, &unit, before).await?
        }
        DeletedPurchasingObject::Variant(_) => restore_variant(stores, entries, before).await?,
        DeletedPurchasingObject::Offer(_) => restore_offer(stores, entries, &unit, before).await?,
        DeletedPurchasingObject::PurchasePrice(_) => restore_price(stores, entries, before).await?,
        DeletedPurchasingObject::Supplier(_) => restore_supplier(stores, entries, before).await?,
    };
    Ok(match restored {
        Ok(()) => Outcome::Commit(Ok(())),
        Err(refusal) => Outcome::Undo(Err(refusal)),
    })
}

/// The refusal of what an entry holds that the domain no longer accepts as it.
fn unreadable<O>(refusal: Refusal<O>) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Unreadable, refusal.message)
}

fn said_unreadable(message: impl Into<String>) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Unreadable, message)
}

pub(super) fn gone(what: &str) -> Refusal<UndoOutcome> {
    undo_refused(UndoOutcome::Gone, format!("{what} is gone since"))
}

pub(super) fn name_taken(what: &str) -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::NameTaken,
        format!("another {what} has its name since"),
    )
}

fn unit_of(before: &ValuesBefore<'_>, field: &str) -> Result<Unit, Refusal<UndoOutcome>> {
    let name = before.text(field)?;
    Unit::ALL
        .into_iter()
        .find(|unit| unit.name() == name)
        .ok_or_else(|| said_unreadable(format!("the unit of {field} is none")))
}

pub(super) fn article_of(before: &ValuesBefore<'_>) -> Result<Article, Refusal<UndoOutcome>> {
    let word = before.text("type")?;
    let article_type = ArticleType::ALL
        .into_iter()
        .find(|kind| kind.word() == word)
        .ok_or_else(|| said_unreadable("the type of the article is none"))?;
    let article = Article::define(ArticleDescription {
        id: before.id()?.into(),
        name: before.text("name")?.to_string(),
        article_type,
        unit: unit_of(before, "unit")?,
        piece_weight: before.optional_quantity("pieceWeight")?,
        litre_weight: before.optional_quantity("litreWeight")?,
        icon: before.optional_text("icon")?.map(str::to_string),
    })
    .map_err(unreadable)?;
    article
        .with_allergens(allergens_of(before)?)
        .map_err(unreadable)?
        .with_values(values_of(before)?)
        .map_err(unreadable)?
        .with_label_name(label_name_of(before)?)
        .map_err(unreadable)
}

/// The values of an article as an entry holds them, with their source, its day and its offer:
/// none when it holds neither, as an entry written before CPT-26.2 does.
fn values_of(before: &ValuesBefore<'_>) -> Result<Option<SourcedValues>, Refusal<UndoOutcome>> {
    let (nutrition, source) = (
        before.optional_value("nutrition"),
        before.optional_value("valuesSource"),
    );
    if nutrition.is_none() && source.is_none() {
        return Ok(None);
    }
    let unreadable_field = |field: &str| {
        said_unreadable(format!(
            "the {field} of the article {} are not as they are journaled",
            before.object_id()
        ))
    };
    let ratio = |field: ValuesField| -> Option<Ratio> {
        let value = nutrition?.get(field.key())?;
        RatioWireForm {
            numerator: value.get("numerator")?.as_str()?.to_string(),
            denominator: value.get("denominator")?.as_str()?.to_string(),
        }
        .read()
        .ok()
    };
    let change = NutritionChange {
        energy: ratio(ValuesField::Energy),
        fat: ratio(ValuesField::Fat),
        saturates: ratio(ValuesField::Saturates),
        carbohydrate: ratio(ValuesField::Carbohydrate),
        sugars: ratio(ValuesField::Sugars),
        protein: ratio(ValuesField::Protein),
        salt: ratio(ValuesField::Salt),
    };
    let values = NutritionValues::typed(&change)
        .ok()
        .flatten()
        .ok_or_else(|| unreadable_field("values"))?;
    let text = |name: &str| source.and_then(|s| s.get(name)).and_then(Value::as_str);
    let read_source = || -> Option<(ValuesSource, CalendarDay)> {
        let key = ValuesSource::of_key(text("source")?)?;
        Some((key, CalendarDay::parse(text("day")?).ok()?))
    };
    let (key, day) = read_source().ok_or_else(|| unreadable_field("source of the values"))?;
    let offer = match source.and_then(|s| s.get("offerId")) {
        None | Some(Value::Null) => None,
        Some(id) => Some(
            id.as_str()
                .and_then(|id| uuid::Uuid::parse_str(id).ok())
                .ok_or_else(|| unreadable_field("source of the values"))?
                .into(),
        ),
    };
    Ok(Some(SourcedValues::of(values, key, day, offer)))
}

/// The name on the label of an article as an entry holds it: none when it holds none.
fn label_name_of(before: &ValuesBefore<'_>) -> Result<Option<LabelName>, Refusal<UndoOutcome>> {
    match before.optional_text("labelName")? {
        Some(text) => LabelName::parse(text).map_err(unreadable),
        None => Ok(None),
    }
}

/// The allergens of an article as an entry holds them: not typed when it holds neither its
/// allergens nor its traces, as an entry written before CPT-26.1 does.
fn allergens_of(before: &ValuesBefore<'_>) -> Result<Allergens, Refusal<UndoOutcome>> {
    let (allergens, traces) = (
        before.optional_value("allergens"),
        before.optional_value("traces"),
    );
    if allergens.is_none() && traces.is_none() {
        return Ok(Allergens::NotTyped);
    }
    let unreadable_field = |field: &str| {
        said_unreadable(format!(
            "the {field} of the article {} are not as they are journaled",
            before.object_id()
        ))
    };
    let keys = |value: Option<&Value>, field: &str| -> Result<Vec<String>, Refusal<UndoOutcome>> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        value
            .as_array()
            .and_then(|keys| {
                keys.iter()
                    .map(|key| key.as_str().map(str::to_string))
                    .collect::<Option<Vec<String>>>()
            })
            .ok_or_else(|| unreadable_field(field))
    };
    let part = |name: &str| allergens.map(|value| value.get(name).unwrap_or(&Value::Null));
    let change = AllergensChange {
        allergens: Some(keys(part("contained"), "allergens")?),
        cereals: Some(keys(part("cereals"), "allergens")?),
        nut_kinds: Some(keys(part("nuts"), "allergens")?),
        traces: Some(keys(traces, "traces")?),
    };
    Allergens::NotTyped.changed_by(&change).map_err(unreadable)
}

pub(super) fn variant_of(before: &ValuesBefore<'_>) -> Result<Variant, Refusal<UndoOutcome>> {
    Variant::define(VariantDescription {
        id: before.id()?.into(),
        article_id: before.uuid("articleId")?.into(),
        name: before.text("name")?.to_string(),
        piece_weight: before.optional_quantity("pieceWeight")?,
        litre_weight: before.optional_quantity("litreWeight")?,
    })
    .map_err(unreadable)
}

pub(super) fn offer_of(before: &ValuesBefore<'_>) -> Result<Offer, Refusal<UndoOutcome>> {
    let text = |field| {
        before
            .optional_text(field)
            .map(|text| text.map(str::to_string))
    };
    let variant = before
        .optional_uuid("variantId")?
        .map(|id| -> Result<OfferVariant, Refusal<UndoOutcome>> {
            Ok(OfferVariant {
                id: id.into(),
                is_preferred: before.flag("isPreferredInVariant")?,
            })
        })
        .transpose()?;
    Offer::define(OfferDescription {
        id: before.id()?.into(),
        article_id: before.uuid("articleId")?.into(),
        supplier_id: before.uuid("supplierId")?.into(),
        pack_size: before.quantity("packSize")?,
        pack_name: text("packName")?,
        is_preferred: before.flag("isPreferred")?,
        details: OfferDetails {
            brand: text("brand")?,
            range: text("range")?,
            label: text("label")?,
            link: text("link")?,
            note: text("note")?,
        },
        variant,
    })
    .map_err(unreadable)
}

pub(super) fn price_of(before: &ValuesBefore<'_>) -> Result<PurchasePrice, Refusal<UndoOutcome>> {
    PurchasePrice::define(PurchasePriceDescription {
        id: before.id()?.into(),
        offer_id: before.uuid("offerId")?.into(),
        date: before.day("date")?,
        amount: Amount::of_euros(before.ratio("amount")?),
        invoice_id: before.optional_uuid("invoiceId")?.map(Into::into),
    })
    .map_err(unreadable)
}

pub(super) fn supplier_of(before: &ValuesBefore<'_>) -> Result<Supplier, Refusal<UndoOutcome>> {
    Supplier::define(SupplierDescription {
        id: before.id()?.into(),
        name: before.text("name")?.to_string(),
        note: before.optional_text("note")?.map(str::to_string),
    })
    .map_err(unreadable)
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(Err(refusal)),
        }
    };
}

/// An article comes back under its name, with the variants its deletion removed.
async fn restore_article<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    unit: &UnitOfADeletion,
    before: ValuesBefore<'_>,
) -> Result<Undoing, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let article = read_or_refuse!(article_of(&before));
    let variants = read_or_refuse!(
        unit.deletions_of(VARIANT_OBJECT_KIND)
            .map(|deleted| variant_of(&deleted))
            .collect::<Result<Vec<_>, _>>()
    );
    if stores.add_article(&article).await? == ArticleAddition::NameAlreadyUsed {
        return Ok(Err(name_taken("article")));
    }
    let id = article.id().to_string();
    let fields = &article.journaled_fields();
    entries.record(JOURNALED_ARTICLE.created(id, fields, &article));
    let to_write = VariantsToWrite {
        to_add: variants
            .into_iter()
            .filter(|variant| variant.article_id() == article.id())
            .collect(),
        ..VariantsToWrite::default()
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Ok(()))
}

/// A variant comes back among the variants of its article, under its name.
async fn restore_variant<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Undoing, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let variant = read_or_refuse!(variant_of(&before));
    let Some(of_the_article) =
        offers_and_variants_for_change_of(stores, variant.article_id()).await?
    else {
        return Ok(Err(gone("its article")));
    };
    let to_write = match of_the_article.add_variant(&variant) {
        Ok(to_write) => to_write,
        Err(refusal) if refusal.outcome == VariantsOutcome::NameAlreadyUsed => {
            return Ok(Err(name_taken("variant of the article")));
        }
        Err(_) => return Ok(Err(gone("the other variants of its article"))),
    };
    write_variants_with_their_entries(stores, entries, &to_write).await?;
    Ok(Ok(()))
}

/// An offer comes back to its article, with the prices its deletion removed.
async fn restore_offer<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    unit: &UnitOfADeletion,
    before: ValuesBefore<'_>,
) -> Result<Undoing, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
        + SupplierRepository<Error = E>,
{
    let offer = read_or_refuse!(offer_of(&before));
    let prices = read_or_refuse!(
        unit.deletions_of(PURCHASE_PRICE_OBJECT_KIND)
            .map(|deleted| price_of(&deleted))
            .collect::<Result<Vec<_>, _>>()
    );
    let Some(of_the_article) =
        offers_and_variants_for_change_of(stores, offer.article_id()).await?
    else {
        return Ok(Err(gone("its article")));
    };
    if stores
        .find_supplier_for_change(offer.supplier_id())
        .await?
        .is_none()
    {
        return Ok(Err(gone("its supplier")));
    }
    let adding = match of_the_article.add(&offer) {
        Ok(adding) => adding,
        Err(_) => return Ok(Err(gone("its variant"))),
    };
    if offer.is_preferred_in_variant() && !adding.offer.is_preferred_in_variant() {
        return Ok(Err(undo_refused(
            UndoOutcome::PlaceTaken,
            "its variant has another preferred offer since",
        )));
    }
    write_with_their_entries(stores, entries, &adding.to_write).await?;
    // The prices were deleted from the latest: they come back from the earliest.
    for price in prices
        .iter()
        .rev()
        .filter(|price| price.offer_id() == offer.id())
    {
        if stores.add_purchase_price(price).await? != PurchasePriceAddition::Added {
            return Ok(Err(price_day_taken()));
        }
        let id = price.id().to_string();
        entries.record(JOURNALED_PURCHASE_PRICE.created(id, fields_of(price), price));
    }
    Ok(Ok(()))
}

fn price_day_taken() -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::PlaceTaken,
        "its offer has another price on its day since",
    )
}

/// A price comes back to its offer, on its day.
async fn restore_price<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Undoing, E>
where
    S: ArticleRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    let price = read_or_refuse!(price_of(&before));
    if offer_for_change_of_its_prices(stores, price.offer_id())
        .await?
        .is_none()
    {
        return Ok(Err(gone("its offer")));
    }
    if stores.add_purchase_price(&price).await? != PurchasePriceAddition::Added {
        return Ok(Err(price_day_taken()));
    }
    let id = price.id().to_string();
    entries.record(JOURNALED_PURCHASE_PRICE.created(id, fields_of(&price), &price));
    Ok(Ok(()))
}

/// A supplier comes back under its name.
async fn restore_supplier<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Undoing, E>
where
    S: SupplierRepository<Error = E>,
{
    let supplier = read_or_refuse!(supplier_of(&before));
    if stores.add_supplier(&supplier).await? == SupplierAddition::NameAlreadyUsed {
        return Ok(Err(name_taken("supplier")));
    }
    let id = supplier.id().to_string();
    entries.record(JOURNALED_SUPPLIER.created(id, &SupplierField::ALL, &supplier));
    Ok(Ok(()))
}
