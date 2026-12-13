use comptoir_journal::{Entries, Journaled, journaled_quantity};
use serde_json::{Value, json};

use super::offer_ports::{OfferFault, OfferRepository};
use super::offer_writes::write_with_their_entries;
use crate::domain::offer::{VariantReplacement, VariantsToWrite};
use crate::domain::variant::{Variant, VariantField, VariantId};

/// The kind of object a variant of an article is in the change journal.
pub const VARIANT_OBJECT_KIND: &str = "variant";

fn name_of(field: VariantField) -> &'static str {
    match field {
        VariantField::ArticleId => "articleId",
        VariantField::Name => "name",
        VariantField::PieceWeight => "pieceWeight",
        VariantField::LitreWeight => "litreWeight",
    }
}

/// The value of a field of a variant as the change journal keeps it: its article by its
/// identifier, its name as it is written, a weight in the exact wire form of a quantity, or `null`
/// when the variant has none.
fn value_of(variant: &Variant, field: VariantField) -> Value {
    match field {
        VariantField::ArticleId => json!(variant.article_id().to_string()),
        VariantField::Name => json!(variant.name().value()),
        VariantField::PieceWeight => journaled_quantity(variant.piece_weight()),
        VariantField::LitreWeight => journaled_quantity(variant.litre_weight()),
    }
}

/// How the change journal tells the changes of a variant.
pub const JOURNALED_VARIANT: Journaled<Variant, VariantField> = Journaled {
    object_kind: VARIANT_OBJECT_KIND,
    name_of,
    value_of,
};

pub fn unknown_variant_message(id: VariantId) -> String {
    format!("no variant has the identifier {id}")
}

/// Writes what was decided of the variants of an article and of its offers, each write with its
/// entry in the change journal: the variants added, with the value of every field; the variants
/// replaced, with the fields that changed and their value before and after; the offers, as
/// `write_with_their_entries` writes them; the variants removed, with the value every field had,
/// each the lead of the write (CPT-16.16).
/// Fails with the error the stores make of an `OfferFault` when the store answers that it replaced
/// or removed nothing: the variants were read in the unit, so the unit keeps nothing.
pub async fn write_variants_with_their_entries<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    to_write: &VariantsToWrite,
) -> Result<(), E>
where
    S: OfferRepository<Error = E>,
{
    for added in &to_write.to_add {
        stores.add_variant(added).await?;
        let id = added.id().to_string();
        entries.record(JOURNALED_VARIANT.created(id, &VariantField::ALL, added));
    }
    for VariantReplacement {
        before,
        after,
        changed_fields,
    } in &to_write.to_replace
    {
        if !stores.replace_variant(after).await? {
            return Err(stores.offer_fault(OfferFault::VariantNotReplaced(after.id())));
        }
        let id = after.id().to_string();
        entries.record(JOURNALED_VARIANT.changed(id, changed_fields, before, after));
    }
    write_with_their_entries(stores, entries, &to_write.offers).await?;
    for removed in &to_write.to_remove {
        if !stores.remove_variant(removed.id()).await? {
            return Err(stores.offer_fault(OfferFault::VariantNotRemoved(removed.id())));
        }
        let id = removed.id().to_string();
        entries.record_lead(JOURNALED_VARIANT.deleted(id, &VariantField::ALL, removed));
    }
    Ok(())
}
