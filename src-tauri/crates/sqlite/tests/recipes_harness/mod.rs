//! The harness of the contract suites of Recipes on SQLite: each case on a database of its own,
//! its entries at the time of the contract; Purchasing keeps an article in its table, as the
//! foreign key of a component asks, and Profitability an appliance, as the foreign key of a step
//! asks.

use std::sync::Arc;

use comptoir_journal::{ChangeRecorder, RecordedEntry};
use comptoir_recipes::testing::contract::RecipesHarness;
use comptoir_recipes::{Appliance, Article, ArticleType};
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

    /// An appliance of 1 kW at 100 %, its name folded as Profitability folds it.
    async fn keep_appliance(&self, appliance: &Appliance) {
        sqlx::query(
            "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
             utilisation_numerator, utilisation_denominator) VALUES (?, ?, ?, '1', '1', '100', '1')",
        )
        .bind(appliance.id.to_string())
        .bind(appliance.name.value())
        .bind(comptoir_kernel::folded_for_a_search(appliance.name.value()))
        .execute(self.database.pool())
        .await
        .unwrap_or_else(|e| panic!("the appliance {}: {e}", appliance.name.value()));
    }

    fn failure(message: String) -> sqlx::Error {
        sqlx::Error::Protocol(message)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}
