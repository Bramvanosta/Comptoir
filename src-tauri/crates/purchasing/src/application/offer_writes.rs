use comptoir_journal::{Entries, Journaled, journaled_quantity};
use comptoir_kernel::Refusal;
use serde_json::{Value, json};

use super::article_ports::ArticleRepository;
use super::offer_ports::{OfferFault, OfferRepository};
use crate::domain::article::{Article, ArticleId};
use crate::domain::offer::{
    ArticleOffers, Offer, OfferDefinitionOutcome, OfferField, OfferId, OfferReplacement,
    OffersToWrite,
};
use crate::domain::variant::Variant;

/// The kind of object an offer is in the change journal.
pub const OFFER_OBJECT_KIND: &str = "offer";

fn name_of(field: OfferField) -> &'static str {
    match field {
        OfferField::ArticleId => "articleId",
        OfferField::SupplierId => "supplierId",
        OfferField::PackSize => "packSize",
        OfferField::PackName => "packName",
        OfferField::IsPreferred => "isPreferred",
        OfferField::Brand => "brand",
        OfferField::Range => "range",
        OfferField::Label => "label",
        OfferField::Link => "link",
        OfferField::Note => "note",
        OfferField::VariantId => "variantId",
        OfferField::IsPreferredInVariant => "isPreferredInVariant",
    }
}

/// The value of a field of an offer as the change journal keeps it: its article and its supplier
/// by their identifiers, the pack size in the exact wire form of a quantity, the name of the pack
/// as it is written or `null` when it has none, whether it is the preferred offer, each of its
/// details as it is written or `null`, its variant by its identifier or `null`, and whether it is
/// the preferred offer of its variant.
fn value_of(offer: &Offer, field: OfferField) -> Value {
    match field {
        OfferField::ArticleId => json!(offer.article_id().to_string()),
        OfferField::SupplierId => json!(offer.supplier_id().to_string()),
        OfferField::PackSize => journaled_quantity(Some(offer.pack().size())),
        OfferField::PackName => offer.pack().name().map_or(Value::Null, |name| json!(name)),
        OfferField::IsPreferred => json!(offer.is_preferred()),
        OfferField::VariantId => json!(offer.variant_id().map(|id| id.to_string())),
        OfferField::IsPreferredInVariant => json!(offer.is_preferred_in_variant()),
        OfferField::Brand
        | OfferField::Range
        | OfferField::Label
        | OfferField::Link
        | OfferField::Note => detail_of(offer, field),
    }
}

/// A detail of an offer as the change journal keeps it: as it is written, `null` when it has none.
fn detail_of(offer: &Offer, field: OfferField) -> Value {
    let details = offer.details();
    let detail = match field {
        OfferField::Brand => details.brand.as_deref(),
        OfferField::Range => details.range.as_deref(),
        OfferField::Label => details.label.as_deref(),
        OfferField::Link => details.link.as_deref(),
        _ => details.note.as_deref(),
    };
    detail.map_or(Value::Null, |detail| json!(detail))
}

/// How the change journal tells the changes of an offer.
pub const JOURNALED_OFFER: Journaled<Offer, OfferField> = Journaled {
    object_kind: OFFER_OBJECT_KIND,
    name_of,
    value_of,
};

/// The refusal of a definition, as the outcome of a use case that refuses it.
pub fn refused<O: From<OfferDefinitionOutcome>>(
    refusal: Refusal<OfferDefinitionOutcome>,
) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_offer_message(id: OfferId) -> String {
    format!("no offer has the identifier {id}")
}

/// The message of an offer that is not one of the article it is chosen for.
pub fn unknown_offer_of_the_article_message(id: OfferId) -> String {
    format!("the article has no offer with the identifier {id}")
}

/// The offers of an article, the article read for a change first: until the unit ends, no other
/// unit writes one of them. The one place where a write of an offer reads them. Nothing when no
/// article has the identifier.
pub async fn offers_for_change_of<S, E>(
    stores: &mut S,
    article_id: ArticleId,
) -> Result<Option<ArticleOffers>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    if stores.find_article_for_change(article_id).await?.is_none() {
        return Ok(None);
    }
    let offers = stores.list_offers_of_article(article_id).await?;
    Ok(Some(ArticleOffers::of(offers)))
}

/// The offers of an article with its variants, the article read for a change first, as
/// `offers_for_change_of` reads them: what a change that decides which offer is preferred, or that
/// changes the variants, reads. Nothing when no article has the identifier.
pub async fn offers_and_variants_for_change_of<S, E>(
    stores: &mut S,
    article_id: ArticleId,
) -> Result<Option<ArticleOffers>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let found = article_for_change_with_its_offers(stores, article_id).await?;
    Ok(found.map(|(_, offers, variants)| ArticleOffers::with_variants(offers, variants)))
}

/// An article read for a change first, then its offers and its variants: what a change of its
/// offers or of its variants reads, and what a move and a merge read of each article they are
/// about. Nothing when no article has the identifier.
pub async fn article_for_change_with_its_offers<S, E>(
    stores: &mut S,
    article_id: ArticleId,
) -> Result<Option<(Article, Vec<Offer>, Vec<Variant>)>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let Some(article) = stores.find_article_for_change(article_id).await? else {
        return Ok(None);
    };
    let offers = stores.list_offers_of_article(article_id).await?;
    let variants = stores.list_variants_of_article(article_id).await?;
    Ok(Some((article, offers, variants)))
}

/// The offers of the article an offer belongs to, read as `offers_for_change_of` reads them: the
/// offer is read to learn its article, then again among the offers of that article once the article
/// is read for a change. Nothing when no offer has the identifier.
pub async fn offers_for_change_of_the_article_of<S, E>(
    stores: &mut S,
    offer_id: OfferId,
) -> Result<Option<ArticleOffers>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let Some(found) = stores.find_offer_for_change(offer_id).await? else {
        return Ok(None);
    };
    offers_for_change_of(stores, found.article_id()).await
}

/// The offers and the variants of the article an offer belongs to, read as
/// `offers_and_variants_for_change_of` reads them. Nothing when no offer has the identifier.
pub async fn offers_and_variants_for_change_of_the_article_of<S, E>(
    stores: &mut S,
    offer_id: OfferId,
) -> Result<Option<ArticleOffers>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
{
    let Some(found) = stores.find_offer_for_change(offer_id).await? else {
        return Ok(None);
    };
    offers_and_variants_for_change_of(stores, found.article_id()).await
}

/// Writes what was decided of the offers of an article, each write with its entry in the change
/// journal: the replacements in the order given, with the fields that changed and their value
/// before and after; the additions, with the value of every field; the removals, with the value
/// every field had, each the lead of the write (CPT-16.16): the deletion of an offer is told by
/// it, not by the offers it changed. Fails with the error the stores make of an `OfferFault` when
/// the store answers that it replaced or removed nothing: the offers were read in the unit, so the
/// unit keeps nothing.
pub async fn write_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    to_write: &OffersToWrite,
) -> Result<(), E>
where
    S: OfferRepository<Error = E>,
{
    for OfferReplacement {
        before,
        after,
        changed_fields,
    } in &to_write.to_replace
    {
        if !stores.replace_offer(after).await? {
            return Err(stores.offer_fault(OfferFault::NotReplaced(after.id())));
        }
        let id = after.id().to_string();
        entries.record(JOURNALED_OFFER.changed(id, changed_fields, before, after));
    }
    for added in &to_write.to_add {
        stores.add_offer(added).await?;
        let id = added.id().to_string();
        entries.record(JOURNALED_OFFER.created(id, &OfferField::all_of(added), added));
    }
    for removed in &to_write.to_remove {
        if !stores.remove_offer(removed.id()).await? {
            return Err(stores.offer_fault(OfferFault::NotRemoved(removed.id())));
        }
        let id = removed.id().to_string();
        entries.record_lead(JOURNALED_OFFER.deleted(id, &OfferField::all_of(removed), removed));
    }
    Ok(())
}
