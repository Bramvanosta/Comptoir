//! The variants of the articles on SQLite, in the table `article_variant` (migration 0018), read
//! and written through the port of the offers, which belong to them.

use comptoir_purchasing::{ArticleId, Variant, VariantDescription, VariantId};
use sqlx::{Executor, Sqlite};

use super::articles::{columns_of, quantity_of};
use super::{corrupted, id_of};

/// The statement that reads variants, its columns in the order of `VariantRow`, followed by what it
/// is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_variants {
    ($rest:literal) => {
        concat!(
            "SELECT id, article_id, name, piece_weight_numerator, piece_weight_denominator, ",
            "piece_weight_unit, litre_weight_numerator, litre_weight_denominator, ",
            "litre_weight_unit FROM article_variant ",
            $rest
        )
    };
}

type VariantRow = (
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The variant a row holds, through the domain.
fn variant_of(row: VariantRow) -> Result<Variant, sqlx::Error> {
    let (id, article_id, name, pn, pd, pu, ln, ld, lu) = row;
    let of = "article_variant";
    let description = VariantDescription {
        id: id_of(of, &id)?.into(),
        article_id: id_of(of, &article_id)?.into(),
        name,
        piece_weight: quantity_of(of, &id, "its weight of a piece", (pn, pd, pu))?,
        litre_weight: quantity_of(of, &id, "its weight of a litre", (ln, ld, lu))?,
    };
    Variant::define(description).map_err(|refusal| corrupted(of, &id, &refusal.message))
}

fn variants_of(rows: Vec<VariantRow>) -> Result<Vec<Variant>, sqlx::Error> {
    rows.into_iter().map(variant_of).collect()
}

pub(super) async fn find<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: VariantId,
) -> Result<Option<Variant>, sqlx::Error> {
    let row: Option<VariantRow> = sqlx::query_as(select_variants!("WHERE id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    row.map(variant_of).transpose()
}

pub(super) async fn of_article<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    article_id: ArticleId,
) -> Result<Vec<Variant>, sqlx::Error> {
    let rows = sqlx::query_as(select_variants!("WHERE article_id = ?"))
        .bind(article_id.to_string())
        .fetch_all(executor)
        .await?;
    variants_of(rows)
}

pub(super) async fn every<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Variant>, sqlx::Error> {
    let rows = sqlx::query_as(select_variants!(""))
        .fetch_all(executor)
        .await?;
    variants_of(rows)
}

/// The variants of the articles the identifiers name, in one statement: the identifiers travel as
/// one JSON list.
pub(super) async fn of_articles<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    ids: &[ArticleId],
) -> Result<Vec<Variant>, sqlx::Error> {
    let ids = serde_json::Value::from(ids.iter().map(ToString::to_string).collect::<Vec<_>>());
    let rows = sqlx::query_as(select_variants!(
        "WHERE article_id IN (SELECT value FROM json_each(?))"
    ))
    .bind(ids.to_string())
    .fetch_all(executor)
    .await?;
    variants_of(rows)
}

/// The unit read the article and its variants before: the unique name, the foreign key of the
/// article or the primary key refusing it is a fault, an error.
pub(super) async fn add<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    variant: &Variant,
) -> Result<(), sqlx::Error> {
    let (pn, pd, pu) = columns_of(variant.piece_weight());
    let (ln, ld, lu) = columns_of(variant.litre_weight());
    sqlx::query(
        "INSERT INTO article_variant (id, article_id, name, folded_name, piece_weight_numerator, \
         piece_weight_denominator, piece_weight_unit, litre_weight_numerator, \
         litre_weight_denominator, litre_weight_unit) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(variant.id().to_string())
    .bind(variant.article_id().to_string())
    .bind(variant.name().value())
    .bind(variant.name().folded())
    .bind(pn)
    .bind(pd)
    .bind(pu)
    .bind(ln)
    .bind(ld)
    .bind(lu)
    .execute(executor)
    .await
    .map(|_| ())
}

/// The article of a variant never changes: a replacement writes its name and its weights.
pub(super) async fn replace<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    variant: &Variant,
) -> Result<bool, sqlx::Error> {
    let (pn, pd, pu) = columns_of(variant.piece_weight());
    let (ln, ld, lu) = columns_of(variant.litre_weight());
    let done = sqlx::query(
        "UPDATE article_variant SET name = ?, folded_name = ?, piece_weight_numerator = ?, \
         piece_weight_denominator = ?, piece_weight_unit = ?, litre_weight_numerator = ?, \
         litre_weight_denominator = ?, litre_weight_unit = ? WHERE id = ?",
    )
    .bind(variant.name().value())
    .bind(variant.name().folded())
    .bind(pn)
    .bind(pd)
    .bind(pu)
    .bind(ln)
    .bind(ld)
    .bind(lu)
    .bind(variant.id().to_string())
    .execute(executor)
    .await?;
    Ok(done.rows_affected() == 1)
}

pub(super) async fn remove<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: VariantId,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("DELETE FROM article_variant WHERE id = ?")
        .bind(id.to_string())
        .execute(executor)
        .await?;
    Ok(done.rows_affected() == 1)
}
