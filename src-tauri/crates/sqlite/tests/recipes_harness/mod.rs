//! The harness of the contract suites of Recipes on SQLite: each case on a database of its own,
//! its entries at the time of the contract; Purchasing keeps an article in its table, as the
//! foreign key of a component asks.

use std::sync::Arc;

use comptoir_journal::{ChangeRecorder, RecordedEntry};
use comptoir_recipes::testing::contract::RecipesHarness;
use comptoir_recipes::{Article, ArticleType};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};

use crate::support::Sqlite;

/// The word the table of the articles keeps for a type.
fn word_of(r#type: ArticleType) -> &'static str {
    match r#type {
        ArticleType::Ingredient => "ingredient",
        ArticleType::Packaging => "packaging",
        ArticleType::ResoldAsItIs => "resold_as_it_is",
    }
}

/// The recipes of a database of its own, its entries at the time of the contract; Purchasing keeps
/// an article in its table, as the foreign key of a component asks.
impl RecipesHarness for Sqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        let database = TestDatabase::new().await;
        let unit = Arc::new(SqliteWriteUnit::new(database.pool().clone(), recorder));
        Self { unit, database }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    async fn keep_article(&self, article: &Article) {
        let name = comptoir_kernel::Name::parse(&article.name, "the name of an article")
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        sqlx::query(
            "INSERT INTO article (id, name, folded_name, type, unit) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(article.id.to_string())
        .bind(name.value())
        .bind(name.folded())
        .bind(word_of(article.r#type))
        .bind(article.unit.name())
        .execute(self.database.pool())
        .await
        .unwrap_or_else(|e| panic!("the article {}: {e}", article.name));
    }

    fn failure(message: String) -> sqlx::Error {
        sqlx::Error::Protocol(message)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}
