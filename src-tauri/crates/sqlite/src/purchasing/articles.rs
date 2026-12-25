//! The articles on SQLite, in the table `article` (migration 0003), with what they hold for their
//! label beside it (migration 0046, `article_facts`).

use comptoir_kernel::{Name, Quantity, QuantityWireForm, RatioWireForm, Unit};
use comptoir_purchasing::{
    Article, ArticleAddition, ArticleDescription, ArticleId, ArticleReading, ArticleReplacement,
    ArticleRepository, ArticleType, ArticlesByIdentifier, ArticlesKeptFromDeletion, OfferId,
    Variant, VariantId,
};
use serde_json::Value;
use sqlx::{Executor, Sqlite};

use super::article_facts::{
    FactsColumns, facts_columns, facts_of_the_row, remove_the_facts, with_its_facts,
    write_the_facts,
};
use super::{corrupted, id_of};
use crate::{SqliteStores, SqliteWriteUnit};

/// The statement that reads articles, the article `a`, its columns in the order of `ArticleRow`
/// with its facts, followed by what it is given: a literal, so that sqlx takes it as a statement
/// written in the code. One statement, so one snapshot, whatever the number of articles read.
macro_rules! select_articles {
    ($rest:literal) => {
        concat!(
            "SELECT a.id, a.name, a.type, a.unit, a.piece_weight_numerator, ",
            "a.piece_weight_denominator, a.piece_weight_unit, a.litre_weight_numerator, ",
            "a.litre_weight_denominator, a.litre_weight_unit, a.icon, ",
            facts_columns!(),
            " FROM article AS a ",
            $rest
        )
    };
}

type ArticleRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    i64,
    Option<String>,
    String,
    String,
    Option<String>,
);

/// The columns of an optional quantity: its numerator, its denominator and its unit.
pub(super) type QuantityColumns = (Option<String>, Option<String>, Option<String>);

pub(super) fn columns_of(quantity: Option<&Quantity>) -> QuantityColumns {
    match quantity {
        Some(quantity) => {
            let RatioWireForm {
                numerator,
                denominator,
            } = RatioWireForm::of(quantity.value());
            (
                Some(numerator),
                Some(denominator),
                Some(quantity.unit().name().to_string()),
            )
        }
        None => (None, None, None),
    }
}

/// The quantity its three columns hold, none when they are null together.
pub(super) fn quantity_of(
    of_what: &str,
    id: &str,
    what: &str,
    columns: QuantityColumns,
) -> Result<Option<Quantity>, sqlx::Error> {
    match columns {
        (None, None, None) => Ok(None),
        (Some(numerator), Some(denominator), Some(unit)) => QuantityWireForm {
            value: RatioWireForm {
                numerator,
                denominator,
            },
            unit,
        }
        .read()
        .map(Some)
        .map_err(|refusal| corrupted(of_what, id, &format!("{what}: {}", refusal.message))),
        _ => Err(corrupted(of_what, id, &format!("{what} is half kept"))),
    }
}

fn type_of(id: &str, word: &str) -> Result<ArticleType, sqlx::Error> {
    let known = ArticleType::ALL.into_iter().find(|t| t.word() == word);
    known.ok_or_else(|| corrupted("article", id, "its type is none of the product"))
}

fn unit_of(id: &str, name: &str) -> Result<Unit, sqlx::Error> {
    let known = Unit::ALL.into_iter().find(|u| u.name() == name);
    known.ok_or_else(|| corrupted("article", id, "its unit is none of the product"))
}

/// The article a row holds with its facts, through the domain.
fn article_of(row: ArticleRow) -> Result<Article, sqlx::Error> {
    let (
        id,
        name,
        word,
        unit,
        pn,
        pd,
        pu,
        ln,
        ld,
        lu,
        icon,
        typed,
        label,
        allergens,
        kinds,
        values,
    ) = row;
    let facts: FactsColumns = (typed, label, allergens, kinds, values);
    let description = ArticleDescription {
        id: id_of("article", &id)?.into(),
        name,
        article_type: type_of(&id, &word)?,
        unit: unit_of(&id, &unit)?,
        piece_weight: quantity_of("article", &id, "its weight of a piece", (pn, pd, pu))?,
        litre_weight: quantity_of("article", &id, "its weight of a litre", (ln, ld, lu))?,
        // Null only between the migration that made the column and the icons given after it: the
        // domain then gives the one the name suggests, as they are given.
        icon,
    };
    let article = Article::define(description)
        .map_err(|refusal| corrupted("article", &id, &refusal.message))?;
    with_its_facts(article, &id, facts)
}

fn articles_of(rows: Vec<ArticleRow>) -> Result<Vec<Article>, sqlx::Error> {
    rows.into_iter().map(article_of).collect()
}

async fn find_by_id<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: ArticleId,
) -> Result<Option<Article>, sqlx::Error> {
    let row: Option<ArticleRow> = sqlx::query_as(select_articles!("WHERE a.id = ?"))
        .bind(id.to_string())
        .fetch_optional(executor)
        .await?;
    row.map(article_of).transpose()
}

/// The article whose name is this one, whatever the case of its letters.
pub(super) async fn find_by_name<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    name: &Name,
) -> Result<Option<Article>, sqlx::Error> {
    let row: Option<ArticleRow> = sqlx::query_as(select_articles!("WHERE a.folded_name = ?"))
        .bind(name.folded())
        .fetch_optional(executor)
        .await?;
    row.map(article_of).transpose()
}

impl ArticleReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn find_article(&self, id: ArticleId) -> Result<Option<Article>, sqlx::Error> {
        find_by_id(self.pool(), id).await
    }

    async fn find_article_by_name(&self, name: &Name) -> Result<Option<Article>, sqlx::Error> {
        find_by_name(self.pool(), name).await
    }

    async fn list_articles(&self) -> Result<Vec<Article>, sqlx::Error> {
        let rows = sqlx::query_as(select_articles!(""))
            .fetch_all(self.pool())
            .await?;
        articles_of(rows)
    }
}

/// The articles the identifiers name, each once, in one statement, so one snapshot: the
/// identifiers travel as one JSON list; none for an identifier no article has.
async fn articles_by_ids<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    ids: &[ArticleId],
) -> Result<Vec<Article>, sqlx::Error> {
    let ids = Value::from(ids.iter().map(ToString::to_string).collect::<Vec<_>>());
    let rows = sqlx::query_as(select_articles!(
        "WHERE a.id IN (SELECT value FROM json_each(?))"
    ))
    .bind(ids.to_string())
    .fetch_all(executor)
    .await?;
    articles_of(rows)
}

impl ArticlesByIdentifier for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One statement, so one snapshot: the identifiers travel as one JSON list.
    async fn find_articles_by_ids(&self, ids: &[ArticleId]) -> Result<Vec<Article>, sqlx::Error> {
        articles_by_ids(self.pool(), ids).await
    }

    async fn find_variants_of_articles(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Variant>, sqlx::Error> {
        super::variants::of_articles(self.pool(), ids).await
    }
}

/// The write lock of the unit keeps the article from any other change.
impl ArticleRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_article_for_change(
        &mut self,
        id: ArticleId,
    ) -> Result<Option<Article>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    /// A name already used is answered by the unique constraint as a value, the statement doing
    /// nothing (`ON CONFLICT DO NOTHING`), so the unit goes on. Its facts are written beside it
    /// once it is added.
    async fn add_article(&mut self, article: &Article) -> Result<ArticleAddition, sqlx::Error> {
        let (pn, pd, pu) = columns_of(article.piece_weight());
        let (ln, ld, lu) = columns_of(article.litre_weight());
        let (typed, label_name) = facts_of_the_row(article);
        let done = sqlx::query(
            "INSERT INTO article (id, name, folded_name, type, unit, piece_weight_numerator, \
             piece_weight_denominator, piece_weight_unit, litre_weight_numerator, \
             litre_weight_denominator, litre_weight_unit, icon, allergens_typed, label_name) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(article.id().to_string())
        .bind(article.name().value())
        .bind(article.name().folded())
        .bind(article.article_type().word())
        .bind(article.unit().name())
        .bind(pn)
        .bind(pd)
        .bind(pu)
        .bind(ln)
        .bind(ld)
        .bind(lu)
        .bind(article.icon().as_str())
        .bind(typed)
        .bind(label_name)
        .execute(self.connection())
        .await?;
        if done.rows_affected() != 1 {
            return Ok(ArticleAddition::NameAlreadyUsed);
        }
        write_the_facts(self.connection(), article).await?;
        Ok(ArticleAddition::Added)
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends, so a name used is answered as a value. The unique constraint stays the
    /// last word, as an error: it fails the unit only when the guard is at fault. Once replaced,
    /// its facts beside it are written again whole, the foreign keys of its allergens checked as
    /// the unit ends.
    async fn replace_article(
        &mut self,
        article: &Article,
    ) -> Result<ArticleReplacement, sqlx::Error> {
        let id = article.id().to_string();
        let (pn, pd, pu) = columns_of(article.piece_weight());
        let (ln, ld, lu) = columns_of(article.litre_weight());
        let (typed, label_name) = facts_of_the_row(article);
        let done = sqlx::query(
            "UPDATE article SET name = ?, folded_name = ?, type = ?, unit = ?, \
             piece_weight_numerator = ?, piece_weight_denominator = ?, piece_weight_unit = ?, \
             litre_weight_numerator = ?, litre_weight_denominator = ?, litre_weight_unit = ?, \
             icon = ?, allergens_typed = ?, label_name = ? WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM article AS other WHERE other.folded_name = ? AND other.id <> ?)",
        )
        .bind(article.name().value())
        .bind(article.name().folded())
        .bind(article.article_type().word())
        .bind(article.unit().name())
        .bind(pn)
        .bind(pd)
        .bind(pu)
        .bind(ln)
        .bind(ld)
        .bind(lu)
        .bind(article.icon().as_str())
        .bind(typed)
        .bind(label_name)
        .bind(&id)
        .bind(article.name().folded())
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            remove_the_facts(self.connection(), &id).await?;
            write_the_facts(self.connection(), article).await?;
            return Ok(ArticleReplacement::Replaced);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM article WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            ArticleReplacement::NameAlreadyUsed
        } else {
            ArticleReplacement::UnknownArticle
        })
    }

    /// Its facts beside it go first.
    async fn remove_article(&mut self, id: ArticleId) -> Result<bool, sqlx::Error> {
        let id = id.to_string();
        remove_the_facts(self.connection(), &id).await?;
        let done = sqlx::query("DELETE FROM article WHERE id = ?")
            .bind(&id)
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// The write lock of the unit keeps the article from deletion.
impl ArticlesKeptFromDeletion for SqliteStores {
    type Error = sqlx::Error;

    async fn find_article_kept_from_deletion(
        &mut self,
        id: ArticleId,
    ) -> Result<Option<Article>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    /// One statement, read through the transaction of the unit.
    async fn find_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> Result<Vec<Article>, sqlx::Error> {
        articles_by_ids(self.connection(), ids).await
    }

    async fn find_variants_of_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> Result<Vec<Variant>, sqlx::Error> {
        super::variants::of_articles(self.connection(), ids).await
    }

    async fn is_offer_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM offer WHERE id = ? AND article_id = ?)")
            .bind(offer_id.to_string())
            .bind(article_id.to_string())
            .fetch_one(self.connection())
            .await
    }

    async fn is_variant_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM article_variant WHERE id = ? AND article_id = ?)",
        )
        .bind(variant_id.to_string())
        .bind(article_id.to_string())
        .fetch_one(self.connection())
        .await
    }
}

/// Gives each article kept without an icon, one kept before its column (migration 13), the icon its
/// name suggests, or its type's, in one unit: run as the database opens after its migrations and
/// as an import brings an export to the current schema. Changes nothing of an article that has one,
/// and journals nothing: no person changed the article. Does nothing when the table has no such
/// column, as under the migrations of a test.
pub(crate) async fn give_each_article_its_icon(
    connection: &mut sqlx::SqliteConnection,
) -> Result<(), sqlx::Error> {
    use sqlx::Connection;

    let mut unit = connection.begin().await?;
    let has_the_column: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('article') WHERE name = 'icon')",
    )
    .fetch_one(&mut *unit)
    .await?;
    if !has_the_column {
        return Ok(());
    }
    let without: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, name, type FROM article WHERE icon IS NULL")
            .fetch_all(&mut *unit)
            .await?;
    for (id, name, word) in without {
        let icon = match comptoir_icons::suggested_for(&name) {
            Some(icon) => icon,
            None => type_of(&id, &word)?.icon(),
        };
        sqlx::query("UPDATE article SET icon = ? WHERE id = ?")
            .bind(icon.as_str())
            .bind(&id)
            .execute(&mut *unit)
            .await?;
    }
    unit.commit().await
}
