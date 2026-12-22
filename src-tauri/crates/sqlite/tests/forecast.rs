//! The forecast on SQLite (CPT-27.20 AC1): the contract suite of the forecast
//! (`comptoir_forecast::testing::contract`), each case on a database of its own, as it runs on the
//! store in memory (`crates/forecast/tests/forecast_in_memory.rs`); then what holds on SQLite alone:
//! the rows the tables refuse, and a row the domain refuses, whose read fails naming its object
//! and none of its values. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_forecast::testing::contract::{ForecastHarness, recorder};
use comptoir_forecast::testing::{InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    ChannelId, FixedChargesOfTheVenue, ProductForTheForecast, ProductsForTheForecast, RecipeCost,
    RecipeId, SaleReading, TargetHourlyRateOfTheVenue, VenueFixedCharge,
};
use comptoir_journal::testing::InMemoryFailure;
use comptoir_journal::{ChangeRecorder, RecordedEntry};
use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};

pub struct Sqlite {
    unit: Arc<SqliteWriteUnit>,
    database: TestDatabase,
}

/// A failure of what a case gives in memory, as the database fails.
fn failed(failure: InMemoryFailure) -> sqlx::Error {
    sqlx::Error::Protocol(failure.to_string())
}

/// The products and the venue a case gives, answered with the failure of the database: the
/// application reads them from Profitability, composed in the app crate.
pub struct Given<T>(T);

impl ProductsForTheForecast for Given<InMemoryProducts> {
    type Error = sqlx::Error;

    async fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Vec<ProductForTheForecast>>, sqlx::Error> {
        self.0.products_of_channel(channel_id).await.map_err(failed)
    }

    async fn cost_of_a_recipe(
        &self,
        recipe_id: RecipeId,
    ) -> Result<Option<RecipeCost>, sqlx::Error> {
        self.0.cost_of_a_recipe(recipe_id).await.map_err(failed)
    }

    async fn default_vat_rate_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Ratio>, sqlx::Error> {
        let read = self.0.default_vat_rate_of_channel(channel_id).await;
        read.map_err(failed)
    }
}

impl FixedChargesOfTheVenue for Given<InMemoryVenue> {
    type Error = sqlx::Error;

    async fn fixed_charges_on(
        &self,
        day: CalendarDay,
    ) -> Result<Vec<VenueFixedCharge>, sqlx::Error> {
        self.0.fixed_charges_on(day).await.map_err(failed)
    }
}

impl TargetHourlyRateOfTheVenue for Given<InMemoryVenue> {
    type Error = sqlx::Error;

    async fn target_hourly_rate_on(&self, day: CalendarDay) -> Result<Option<Amount>, sqlx::Error> {
        self.0.target_hourly_rate_on(day).await.map_err(failed)
    }
}

impl ForecastHarness for Sqlite {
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

    fn a_failure(&self) -> sqlx::Error {
        sqlx::Error::Protocol("an example of a failure after the two writes".to_string())
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }

    fn products(
        &self,
        given: InMemoryProducts,
    ) -> impl ProductsForTheForecast<Error = sqlx::Error> {
        Given(given)
    }

    fn venue(
        &self,
        given: InMemoryVenue,
    ) -> impl FixedChargesOfTheVenue<Error = sqlx::Error> + TargetHourlyRateOfTheVenue<Error = sqlx::Error>
    {
        Given(given)
    }
}

mod contract {
    use super::Sqlite;

    comptoir_forecast::forecast_contract!(Sqlite, #[tokio::test] async);
}

const A_FORECAST: &str = "00000000-0000-4000-8000-000000000f01";
const A_SALE: &str = "00000000-0000-4000-8000-000000000f02";
const A_CHANNEL: &str = "00000000-0000-4000-8000-000000000f03";

/// Inserts a row of a statement written for the test, its values bound in order.
async fn inserted(
    harness: &Sqlite,
    statement: &'static str,
    values: &[&str],
) -> Result<(), sqlx::Error> {
    values
        .iter()
        .fold(sqlx::query(statement), |query, value| query.bind(*value))
        .execute(harness.database.pool())
        .await
        .map(|_| ())
}

fn refused_by(result: Result<(), sqlx::Error>, constraint: &str) {
    match result {
        Ok(()) => panic!("{constraint} let the row through"),
        Err(e) => {
            let message = e
                .as_database_error()
                .map(|e| e.message().to_string())
                .unwrap_or_else(|| panic!("{constraint}: {e}"));
            assert!(message.contains(constraint), "{constraint}: {message}");
        }
    }
}

/// The row of a forecast written for the test, its first month and its change of year 2 given.
const FORECAST_ROW: &str = "INSERT INTO forecast (id, first_month, contribution_base, \
     change_of_the_second_year_numerator, change_of_the_second_year_denominator, \
     change_of_the_third_year_numerator, change_of_the_third_year_denominator, \
     own_contribution_numerator, own_contribution_denominator, purchases_vat_rate_numerator, \
     purchases_vat_rate_denominator, vat_period) VALUES (?, ?, 'turnover', ?, '1', '0', '1', \
     '0', '1', '11', '2', 'month')";

/// The row of a sale by visitors and a basket written for the test, its name, its channel, its way
/// and its position given.
const SALE_ROW: &str = "INSERT INTO forecast_sale (id, forecast_id, name, folded_name, channel_id, \
     way, position, source, visitors_in_winter_numerator, visitors_in_winter_denominator, \
     visitors_in_summer_numerator, visitors_in_summer_denominator) \
     VALUES (?, ?, ?, ?, ?, ?, ?, 'estimated', '12', '1', '20', '1')";

#[tokio::test]
async fn the_tables_refuse_a_second_forecast_a_month_that_is_none_and_a_change_that_is_no_number() {
    let harness = Sqlite::new(recorder()).await;

    refused_by(
        inserted(&harness, FORECAST_ROW, &[A_FORECAST, "2027-13", "5"]).await,
        "forecast_first_month_a_month",
    );
    refused_by(
        inserted(&harness, FORECAST_ROW, &[A_FORECAST, "2027-01", "5 %"]).await,
        "forecast_change_of_the_second_year_numerator_a_number",
    );
    inserted(&harness, FORECAST_ROW, &[A_FORECAST, "2027-01", "-5"])
        .await
        .expect("a change below zero, which the domain takes");
    refused_by(
        inserted(&harness, FORECAST_ROW, &[A_SALE, "2027-01", "8"]).await,
        "forecast.only_row",
    );
}

#[tokio::test]
async fn the_tables_refuse_a_sale_without_the_values_of_its_way_a_way_unknown_and_a_name_taken() {
    let harness = Sqlite::new(recorder()).await;
    let sale = |id: &'static str, name: &'static str, way: &'static str| {
        [id, A_FORECAST, name, name, A_CHANNEL, way, "1"]
    };

    refused_by(
        inserted(&harness, SALE_ROW, &sale(A_SALE, "salon", "by_market")).await,
        "forecast_sale_visitors_in_winter_of_its_way",
    );
    refused_by(
        inserted(&harness, SALE_ROW, &sale(A_SALE, "salon", "by_visitors")).await,
        "forecast_sale_way_known",
    );
    inserted(
        &harness,
        SALE_ROW,
        &sale(A_SALE, "salon", "visitors_and_basket"),
    )
    .await
    .expect("a sale by visitors and a basket");
    refused_by(
        inserted(
            &harness,
            SALE_ROW,
            &[
                A_FORECAST,
                A_FORECAST,
                "salon",
                "salon",
                A_CHANNEL,
                "visitors_and_basket",
                "2",
            ],
        )
        .await,
        "forecast_sale.folded_name",
    );
}

#[tokio::test]
async fn a_sale_kept_in_a_row_the_domain_refuses_fails_its_read_naming_the_sale_alone() {
    let harness = Sqlite::new(recorder()).await;
    // An empty name is refused by the domain, not by the table.
    let row = [
        A_SALE,
        A_FORECAST,
        " ",
        " ",
        A_CHANNEL,
        "visitors_and_basket",
        "1",
    ];
    inserted(&harness, SALE_ROW, &row)
        .await
        .expect("a row the table takes");

    let failure = harness
        .unit()
        .list_sales()
        .await
        .expect_err("a row the domain refuses");

    let said = failure.to_string();
    assert!(
        said.contains(&format!("sale of the forecast {A_SALE}")),
        "{said}"
    );
    assert!(!said.contains("salon"), "{said}");
}
