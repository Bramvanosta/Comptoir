//! The harness of the contract suites of Purchasing, and of the fixed charges, the settings of the
//! work, the appliances, the price of the kWh, the channels and the sales of Profitability, on
//! SQLite: each case on a migrated database of its own, the write unit of the product on its pool.

use std::sync::Arc;

use chrono::DateTime;
use comptoir_assistant::{AiReading, ReadingLedger};
use comptoir_journal::testing::IdsInOrder;
use comptoir_journal::{ChangeRecorder, RecordedEntry};
use comptoir_profitability::testing::contract::{
    AppliancesHarness, ChannelsHarness, FixedChargesHarness, KwhPricesHarness, SalesHarness,
    WorkSettingsHarness,
};
use comptoir_profitability::{ArticleTypeToSell, ProductToSell};
use comptoir_purchasing::testing::contract::invoices::InvoicesHarness;
use comptoir_purchasing::testing::contract::{PurchasingHarness, recorder};
use comptoir_purchasing::{
    ArticleId, ArticleUse, ArticleUses, OfferId, OfferRepository, ReadingByAi, VariantId,
};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteReadingLedger, SqliteStores, SqliteWriteUnit};

pub struct Sqlite {
    pub unit: Arc<SqliteWriteUnit>,
    pub database: TestDatabase,
}

/// A database of its own, its entries at the time of the contract, under identifiers in order.
pub async fn sqlite() -> Sqlite {
    <Sqlite as PurchasingHarness>::new(recorder(IdsInOrder::default())).await
}

/// What uses an article in the tests of Purchasing on SQLite: its offers, which the stores answer
/// (`offer_uses_of_article`). The recipes among its uses are the app crate's composition
/// (`WhatUsesAnArticle`), proven there.
pub struct OffersUseAnArticle;

impl ArticleUses<SqliteStores> for OffersUseAnArticle {
    type Error = sqlx::Error;

    async fn uses_of(
        &self,
        stores: &mut SqliteStores,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        stores.offer_uses_of_article(article_id).await
    }

    async fn uses_as_an_ingredient(
        &self,
        _: &mut SqliteStores,
        _: ArticleId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        Ok(Vec::new())
    }

    async fn uses_of_offer(
        &self,
        _: &mut SqliteStores,
        _: OfferId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        Ok(Vec::new())
    }

    async fn uses_of_variant(
        &self,
        _: &mut SqliteStores,
        _: VariantId,
    ) -> Result<Vec<ArticleUse>, sqlx::Error> {
        Ok(Vec::new())
    }
}

/// The harness of the contract of the invoices: the one of Purchasing, a reading by AI kept in the
/// ledger of the database as the assistant keeps it, its cost read from its row.
impl InvoicesHarness for Sqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        <Self as PurchasingHarness>::new(recorder).await
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Self as PurchasingHarness>::a_failure(self)
    }

    async fn keep_reading_by_ai(&self, reading: &ReadingByAi) {
        let kept = AiReading {
            id: reading.id,
            at: DateTime::from_timestamp(1_795_000_000, 0).expect("an example time"),
            model: "modele-exemple".to_string(),
            input_tokens: 1_200,
            output_tokens: 300,
            cost: reading.cost,
        };
        SqliteReadingLedger::on(self.database.database())
            .keep_reading(&kept)
            .await
            .unwrap_or_else(|e| panic!("the reading by AI {}: {e}", reading.id));
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl PurchasingHarness for Sqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;
    type Uses = OffersUseAnArticle;

    async fn new(recorder: ChangeRecorder) -> Self {
        let database = TestDatabase::new().await;
        let unit = Arc::new(SqliteWriteUnit::new(database.pool().clone(), recorder));
        Self { unit, database }
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn uses(&self) -> &OffersUseAnArticle {
        &OffersUseAnArticle
    }

    fn a_failure(&self) -> sqlx::Error {
        sqlx::Error::Protocol("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

/// The harness of Profitability's suites: the one of Purchasing, under a name of its own so that
/// the methods of the harnesses never meet on one type.
#[allow(dead_code, reason = "used by the files of Profitability alone")]
pub struct ProfitabilityOnSqlite(pub Sqlite);

impl std::ops::Deref for ProfitabilityOnSqlite {
    type Target = Sqlite;

    fn deref(&self) -> &Sqlite {
        &self.0
    }
}

/// A database of its own for the cases of Profitability, its entries at the time of their
/// contract.
#[allow(dead_code, reason = "used by the files of Profitability alone")]
pub async fn profitability_on_sqlite() -> ProfitabilityOnSqlite {
    let recorder = comptoir_profitability::testing::contract::recorder();
    ProfitabilityOnSqlite(<Sqlite as PurchasingHarness>::new(recorder).await)
}

impl FixedChargesHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl WorkSettingsHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl AppliancesHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl KwhPricesHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl ChannelsHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

impl SalesHarness for ProfitabilityOnSqlite {
    type Error = sqlx::Error;
    type Stores = SqliteStores;
    type Unit = SqliteWriteUnit;

    async fn new(recorder: ChangeRecorder) -> Self {
        Self(<Sqlite as PurchasingHarness>::new(recorder).await)
    }

    fn unit(&self) -> &SqliteWriteUnit {
        &self.unit
    }

    /// The row of the recipe, its yield one of its unit, or of the article, its name folded as
    /// Recipes and Purchasing fold it.
    async fn keep_product(&self, product: &ProductToSell) {
        keep_product(&self.database, product).await;
    }

    fn a_failure(&self) -> sqlx::Error {
        <Sqlite as PurchasingHarness>::a_failure(&self.0)
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

/// Keeps the row of a product as Recipes or Purchasing would: a recipe, its yield one of its
/// unit, a piece called `pièce`; an article of its type and its unit.
#[allow(dead_code, reason = "used by the files of Profitability alone")]
pub async fn keep_product(database: &TestDatabase, product: &ProductToSell) {
    let name = product.name();
    let folded = comptoir_kernel::folded_for_a_search(name);
    let kept = match product {
        ProductToSell::Recipe(recipe) => {
            let unit = recipe.yield_unit;
            let noun = (unit == comptoir_kernel::Unit::Piece).then_some("pièce");
            sqlx::query(
                "INSERT INTO recipe (id, name, folded_name, yield_numerator, yield_denominator, \
                 yield_unit, yield_noun) VALUES (?, ?, ?, '1', '1', ?, ?)",
            )
            .bind(recipe.id.to_string())
            .bind(name)
            .bind(folded)
            .bind(unit.name())
            .bind(noun)
            .execute(database.pool())
            .await
        }
        ProductToSell::Article(article) => {
            let r#type = match article.article_type {
                ArticleTypeToSell::Ingredient => "ingredient",
                ArticleTypeToSell::Packaging => "packaging",
                ArticleTypeToSell::ResoldAsItIs => "resold_as_it_is",
            };
            sqlx::query(
                "INSERT INTO article (id, name, folded_name, type, unit) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(article.id.to_string())
            .bind(name)
            .bind(folded)
            .bind(r#type)
            .bind(article.unit.name())
            .execute(database.pool())
            .await
        }
    };
    kept.unwrap_or_else(|e| panic!("the product {name}: {e}"));
}

/// Inserts a row past the application and past the CHECK constraints of the tables, on a
/// connection of its own, as a tool that ignores them would: a row the table would refuse.
pub async fn insert_past_the_checks(harness: &Sqlite, statement: &'static str, binds: &[&str]) {
    let mut connection = harness
        .database
        .pool()
        .acquire()
        .await
        .expect("a connection");
    sqlx::query("PRAGMA ignore_check_constraints = ON")
        .execute(&mut *connection)
        .await
        .expect("the checks ignored");
    let mut query = sqlx::query(statement);
    for bind in binds {
        query = query.bind(*bind);
    }
    query.execute(&mut *connection).await.expect("the row");
    sqlx::query("PRAGMA ignore_check_constraints = OFF")
        .execute(&mut *connection)
        .await
        .expect("the checks back");
}

/// The message of a refusal of SQLite, or a panic naming what was let through.
pub fn refused_with(result: Result<(), sqlx::Error>, what: &str) -> String {
    match result {
        Ok(()) => panic!("{what} was let through"),
        Err(e) => match e.as_database_error() {
            Some(e) => e.message().to_string(),
            None => panic!("{what} is answered otherwise: {e}"),
        },
    }
}
