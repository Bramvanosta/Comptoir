//! The offers on SQLite, in the table `offer` (migrations 0005, 0017 and 0018), read with their
//! variant, the name of their supplier, the name of their article and their current price, each read in one statement.

use std::collections::HashMap;

use comptoir_kernel::{CalendarDay, Name, QuantityWireForm, RatioWireForm};
use comptoir_purchasing::{
    ArticleId, ArticleUse, Offer, OfferCounts, OfferDescription, OfferDetails, OfferFault, OfferId,
    OfferOfArticle, OfferOfSupplier, OfferReading, OfferRepository, OfferVariant,
    PreferredOfferOfArticle, PurchasePrice, SupplierId, SupplierUses, Variant, VariantId,
    in_the_order_named, in_the_order_of_their_names, named,
};
use sqlx::{Executor, Sqlite};

use super::purchase_prices::price_of;
use super::variants;
use super::{corrupted, id_of};
use crate::{SqliteStores, SqliteWriteUnit};

/// The statement that reads offers, its columns in the order of `OfferRow`, then the columns it
/// is given, if any, then what follows `FROM`: a literal, so that sqlx takes it as a statement
/// written in the code.
macro_rules! select_offers {
    ($rest:literal) => {
        select_offers!("", $rest)
    };
    ($more:literal, $rest:literal) => {
        concat!(
            "SELECT o.id, o.article_id, o.supplier_id, o.pack_size_numerator, ",
            "o.pack_size_denominator, o.pack_size_unit, o.pack_name, o.is_preferred, ",
            "json_array(o.brand, o.product_range, o.label, o.link, o.note, o.variant_id, ",
            "o.is_preferred_in_variant)",
            $more,
            " FROM offer AS o ",
            $rest
        )
    };
}

/// The statement that reads offers with the name of their supplier and their current price: the
/// price with the latest date up to the day it is given first (`?1`), a correlated subquery, since
/// SQLite has no lateral join. Its columns are those of `OfferOfArticleRow`, then those it is given,
/// then what follows `FROM`.
macro_rules! select_offers_with_their_current_price {
    ($more:literal, $rest:literal) => {
        concat!(
            "SELECT o.id, o.article_id, o.supplier_id, o.pack_size_numerator, ",
            "o.pack_size_denominator, o.pack_size_unit, o.pack_name, o.is_preferred, ",
            "json_array(o.brand, o.product_range, o.label, o.link, o.note, o.variant_id, ",
            "o.is_preferred_in_variant), s.name, ",
            "p.id, p.offer_id, p.date, p.amount_numerator, p.amount_denominator",
            $more,
            " FROM offer AS o LEFT JOIN supplier AS s ON s.id = o.supplier_id ",
            "LEFT JOIN purchase_price AS p ON p.id = (SELECT latest.id FROM purchase_price AS latest ",
            "WHERE latest.offer_id = o.id AND latest.date <= ?1 ORDER BY latest.date DESC LIMIT 1) ",
            $rest
        )
    };
}

/// An offer: its columns, then its details and its variant as a JSON array (brand, range, label,
/// link, note, each a text or null, the identifier of its variant or null, and whether it is the
/// preferred offer of that variant, 1 or 0), so that a row stays within the columns a tuple reads.
type OfferRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    String,
);

/// An offer, the name of its supplier, and the columns of its current price, null together when
/// it has none.
type OfferOfArticleRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// A preferred offer as `OfferOfArticleRow` reads it, then the count of the offers of its article.
type PreferredOfferRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    i64,
);

/// An offer and the name of what it is read with: its supplier, or its article.
type OfferNamedRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    String,
    Option<String>,
);

/// The offer a row holds, through the domain.
fn offer_of(row: OfferRow) -> Result<Offer, sqlx::Error> {
    let (
        id,
        article_id,
        supplier_id,
        numerator,
        denominator,
        unit,
        pack_name,
        is_preferred,
        details,
    ) = row;
    // The identifiers first: a failure that names the offer names an identifier the domain takes,
    // never the text of a row kept past the checks.
    let id: OfferId = id_of("offer", &id)?.into();
    let article_id = id_of("offer", &article_id)?.into();
    let supplier_id = id_of("offer", &supplier_id)?.into();
    let said = |why: &str| corrupted("offer", &id.to_string(), why);
    let pack_size = QuantityWireForm {
        value: RatioWireForm {
            numerator,
            denominator,
        },
        unit,
    }
    .read()
    .map_err(|refusal| said(&format!("its pack size: {}", refusal.message)))?;
    let is_preferred = match is_preferred {
        0 => false,
        1 => true,
        _ => return Err(said("whether it is preferred is neither 1 nor 0")),
    };
    let (details, variant) = details_of(&details).map_err(|why| said(&why))?;
    let description = OfferDescription {
        id,
        article_id,
        supplier_id,
        pack_size,
        pack_name,
        is_preferred,
        details,
        variant,
    };
    Offer::define(description).map_err(|refusal| said(&refusal.message))
}

/// The JSON array of an offer: its brand, its range, its label, its link and its note, the
/// identifier of its variant, and whether it is the preferred offer of that variant, 1 or 0.
type DetailsArray = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    i64,
);

/// The details of an offer and its variant its JSON array holds, checked by the domain when the
/// offer is defined.
fn details_of(array: &str) -> Result<(OfferDetails, Option<OfferVariant>), String> {
    let (brand, range, label, link, note, variant_id, is_preferred_in_variant): DetailsArray =
        serde_json::from_str(array)
            .map_err(|error| format!("its details are not five texts and a variant: {error}"))?;
    let is_preferred = match is_preferred_in_variant {
        0 => false,
        1 => true,
        _ => return Err("whether it is preferred in its variant is neither 1 nor 0".to_string()),
    };
    let variant = match variant_id {
        None if is_preferred => {
            return Err("it is preferred in a variant it does not belong to".to_string());
        }
        None => None,
        Some(id) => Some(OfferVariant {
            id: uuid::Uuid::parse_str(&id)
                .map_err(|_| "the identifier of its variant is not one".to_string())?
                .into(),
            is_preferred,
        }),
    };
    let details = OfferDetails {
        brand,
        range,
        label,
        link,
        note,
    };
    Ok((details, variant))
}

/// The name of what an offer is read with, through the domain; a name missing is a referent the
/// foreign key should have kept.
fn name_with(
    offer: &Offer,
    name: Option<String>,
    of_what: &str,
    said_of_the_name: &str,
) -> Result<Name, sqlx::Error> {
    let id = offer.id().to_string();
    let Some(name) = name else {
        return Err(corrupted(
            "offer",
            &id,
            &format!("its {of_what} is not kept"),
        ));
    };
    Name::parse(&name, said_of_the_name)
        .map_err(|refusal| corrupted("offer", &id, &refusal.message))
}

/// The current price its five columns hold, none when they are null together.
fn current_price_of(
    offer: &Offer,
    columns: [Option<String>; 5],
) -> Result<Option<PurchasePrice>, sqlx::Error> {
    match columns {
        [None, None, None, None, None] => Ok(None),
        [
            Some(id),
            Some(offer_id),
            Some(date),
            Some(numerator),
            Some(denominator),
        ] => price_of((id, offer_id, date, numerator, denominator)).map(Some),
        _ => Err(corrupted(
            "offer",
            &offer.id().to_string(),
            "its current price is half read",
        )),
    }
}

fn offer_of_article(row: OfferOfArticleRow) -> Result<OfferOfArticle, sqlx::Error> {
    let offer = offer_of((
        row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8,
    ))?;
    let supplier_name = name_with(&offer, row.9, "supplier", named::OF_A_SUPPLIER)?;
    let current_price = current_price_of(&offer, [row.10, row.11, row.12, row.13, row.14])?;
    Ok(OfferOfArticle {
        offer,
        supplier_name,
        current_price,
    })
}

fn preferred_offer_of(row: PreferredOfferRow) -> Result<PreferredOfferOfArticle, sqlx::Error> {
    let count = row.15;
    let preferred = offer_of_article((
        row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10, row.11,
        row.12, row.13, row.14,
    ))?;
    let offer_count = usize::try_from(count).map_err(|_| {
        let id = preferred.offer.id().to_string();
        corrupted(
            "offer",
            &id,
            "the count of the offers of its article is below zero",
        )
    })?;
    Ok(PreferredOfferOfArticle {
        preferred,
        offer_count,
    })
}

/// An offer and the name it is read with.
fn named_offer_of(row: OfferNamedRow) -> Result<(Offer, Option<String>), sqlx::Error> {
    let (id, article, supplier, numerator, denominator, unit, pack, preferred, details, name) = row;
    let offer = offer_of((
        id,
        article,
        supplier,
        numerator,
        denominator,
        unit,
        pack,
        preferred,
        details,
    ))?;
    Ok((offer, name))
}

async fn find_by_id<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: OfferId,
) -> Result<Option<Offer>, sqlx::Error> {
    let row: Option<OfferRow> = sqlx::query_as(select_offers!("WHERE o.id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    row.map(offer_of).transpose()
}

impl OfferCounts for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn offer_count_of_each_supplier(
        &self,
    ) -> Result<HashMap<SupplierId, usize>, sqlx::Error> {
        let rows: Vec<(String, i64)> =
            sqlx::query_as("SELECT supplier_id, count(*) FROM offer GROUP BY supplier_id")
                .fetch_all(self.pool())
                .await?;
        rows.into_iter()
            .map(|(id, count)| {
                let supplier: SupplierId = id_of("offer", &id)?.into();
                let count = usize::try_from(count).map_err(|_| {
                    corrupted("supplier", &id, "the count of its offers is below zero")
                })?;
                Ok((supplier, count))
            })
            .collect()
    }
}

impl OfferReading for SqliteWriteUnit {
    async fn find_offer(&self, id: OfferId) -> Result<Option<Offer>, sqlx::Error> {
        find_by_id(self.pool(), id).await
    }

    /// One statement, so one snapshot: the offers, the names of their suppliers and their current
    /// prices, today given to the query.
    async fn offers_of_article(
        &self,
        article_id: ArticleId,
        today: &CalendarDay,
    ) -> Result<Vec<OfferOfArticle>, sqlx::Error> {
        let rows: Vec<OfferOfArticleRow> = sqlx::query_as(select_offers_with_their_current_price!(
            "",
            "WHERE o.article_id = ?2"
        ))
        .bind(today.to_string())
        .bind(article_id.to_string())
        .fetch_all(self.pool())
        .await?;
        rows.into_iter().map(offer_of_article).collect()
    }

    /// One statement whatever the number of articles: the preferred offers, read as the offers of
    /// an article are, with a correlated count of the offers of their article.
    async fn preferred_offers(
        &self,
        today: &CalendarDay,
    ) -> Result<Vec<PreferredOfferOfArticle>, sqlx::Error> {
        let rows: Vec<PreferredOfferRow> = sqlx::query_as(select_offers_with_their_current_price!(
            ", (SELECT count(*) FROM offer AS other WHERE other.article_id = o.article_id)",
            "WHERE o.is_preferred = 1"
        ))
        .bind(today.to_string())
        .fetch_all(self.pool())
        .await?;
        rows.into_iter().map(preferred_offer_of).collect()
    }

    async fn every_offer(&self, today: &CalendarDay) -> Result<Vec<OfferOfArticle>, sqlx::Error> {
        let rows: Vec<OfferOfArticleRow> =
            sqlx::query_as(select_offers_with_their_current_price!("", ""))
                .bind(today.to_string())
                .fetch_all(self.pool())
                .await?;
        rows.into_iter().map(offer_of_article).collect()
    }

    async fn variants_of_article(
        &self,
        article_id: ArticleId,
    ) -> Result<Vec<Variant>, sqlx::Error> {
        variants::of_article(self.pool(), article_id).await
    }

    async fn every_variant(&self) -> Result<Vec<Variant>, sqlx::Error> {
        variants::every(self.pool()).await
    }
}

/// Every write of an offer reads its article for a change first: the write lock of the unit keeps
/// the offers of that article from any other change.
impl OfferRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_offer_for_change(&mut self, id: OfferId) -> Result<Option<Offer>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    async fn list_offers_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Offer>, sqlx::Error> {
        let rows: Vec<OfferRow> = sqlx::query_as(select_offers!("WHERE o.article_id = ?"))
            .bind(article_id.to_string())
            .fetch_all(self.connection())
            .await?;
        rows.into_iter().map(offer_of).collect()
    }

    /// The unit read the article and the supplier before: a foreign key or the index of the
    /// preferred offer refusing it is a fault, an error.
    async fn add_offer(&mut self, offer: &Offer) -> Result<(), sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(offer.pack().size().value());
        sqlx::query(
            "INSERT INTO offer (id, article_id, supplier_id, pack_size_numerator, \
             pack_size_denominator, pack_size_unit, pack_name, is_preferred, brand, \
             product_range, label, link, note, variant_id, is_preferred_in_variant) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(offer.id().to_string())
        .bind(offer.article_id().to_string())
        .bind(offer.supplier_id().to_string())
        .bind(numerator)
        .bind(denominator)
        .bind(offer.pack().size().unit().name())
        .bind(offer.pack().name())
        .bind(offer.is_preferred())
        .bind(offer.details().brand.as_deref())
        .bind(offer.details().range.as_deref())
        .bind(offer.details().label.as_deref())
        .bind(offer.details().link.as_deref())
        .bind(offer.details().note.as_deref())
        .bind(offer.variant_id().map(|id| id.to_string()))
        .bind(offer.is_preferred_in_variant())
        .execute(self.connection())
        .await
        .map(|_| ())
    }

    /// A replacement writes its article, its pack, whether it is preferred, its details, and its
    /// variant and whether it is preferred in it, so that an offer moved to another article
    /// (`move_offer`, `merge_articles`) is kept there, its prices following it since they name the
    /// offer; the supplier of an offer never changes. The partial unique indexes refuse a second
    /// preferred offer of the article or of the variant it is kept on.
    async fn replace_offer(&mut self, offer: &Offer) -> Result<bool, sqlx::Error> {
        let RatioWireForm {
            numerator,
            denominator,
        } = RatioWireForm::of(offer.pack().size().value());
        let done = sqlx::query(
            "UPDATE offer SET article_id = ?, pack_size_numerator = ?, pack_size_denominator = ?, \
             pack_size_unit = ?, pack_name = ?, is_preferred = ?, brand = ?, product_range = ?, \
             label = ?, link = ?, note = ?, variant_id = ?, is_preferred_in_variant = ? \
             WHERE id = ?",
        )
        .bind(offer.article_id().to_string())
        .bind(numerator)
        .bind(denominator)
        .bind(offer.pack().size().unit().name())
        .bind(offer.pack().name())
        .bind(offer.is_preferred())
        .bind(offer.details().brand.as_deref())
        .bind(offer.details().range.as_deref())
        .bind(offer.details().label.as_deref())
        .bind(offer.details().link.as_deref())
        .bind(offer.details().note.as_deref())
        .bind(offer.variant_id().map(|id| id.to_string()))
        .bind(offer.is_preferred_in_variant())
        .bind(offer.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn remove_offer(&mut self, id: OfferId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM offer WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }

    /// A fault of the code, not of the driver: a `Decode` error, so that it is never taken for a
    /// broken connection.
    fn offer_fault(&self, fault: OfferFault) -> sqlx::Error {
        sqlx::Error::Decode(Box::new(fault))
    }

    /// One statement: the offers of the article with the names of their suppliers.
    async fn offer_uses_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        let rows: Vec<OfferNamedRow> = sqlx::query_as(select_offers!(
            ", s.name",
            "LEFT JOIN supplier AS s ON s.id = o.supplier_id WHERE o.article_id = ?"
        ))
        .bind(article_id.to_string())
        .fetch_all(self.connection())
        .await?;
        let uses = rows
            .into_iter()
            .map(|row| {
                let (offer, name) = named_offer_of(row)?;
                let supplier = name_with(&offer, name, "supplier", named::OF_A_SUPPLIER)?;
                Ok(ArticleUse::Offer {
                    id: offer.id(),
                    name: format!("{}, {}", supplier.value(), offer.pack().said()),
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        Ok(in_the_order_of_their_names(uses))
    }

    async fn find_variant_for_change(
        &mut self,
        id: VariantId,
    ) -> Result<Option<Variant>, sqlx::Error> {
        variants::find(self.connection(), id).await
    }

    async fn list_variants_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Variant>, sqlx::Error> {
        variants::of_article(self.connection(), article_id).await
    }

    async fn add_variant(&mut self, variant: &Variant) -> Result<(), sqlx::Error> {
        variants::add(self.connection(), variant).await
    }

    async fn replace_variant(&mut self, variant: &Variant) -> Result<bool, sqlx::Error> {
        variants::replace(self.connection(), variant).await
    }

    async fn remove_variant(&mut self, id: VariantId) -> Result<bool, sqlx::Error> {
        variants::remove(self.connection(), id).await
    }
}

/// The unit read the supplier for a change: its write lock keeps any offer from being added to it.
impl SupplierUses for SqliteStores {
    type Error = sqlx::Error;

    /// One statement: the offers of the supplier with the names of their articles.
    async fn offers_of_supplier(
        &mut self,
        supplier_id: SupplierId,
    ) -> Result<Vec<OfferOfSupplier>, sqlx::Error> {
        let rows: Vec<OfferNamedRow> = sqlx::query_as(select_offers!(
            ", a.name",
            "LEFT JOIN article AS a ON a.id = o.article_id WHERE o.supplier_id = ?"
        ))
        .bind(supplier_id.to_string())
        .fetch_all(self.connection())
        .await?;
        let offers = rows
            .into_iter()
            .map(|row| {
                let (offer, name) = named_offer_of(row)?;
                let article = name_with(&offer, name, "article", named::OF_AN_ARTICLE)?;
                Ok(OfferOfSupplier {
                    offer_id: offer.id(),
                    article_id: offer.article_id(),
                    article_name: article.value().to_string(),
                    pack: offer.pack().clone(),
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        Ok(in_the_order_named(offers))
    }
}
