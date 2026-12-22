//! The result of the forecast over its three years, read outside any unit.

use super::charges::{list_charges, list_staff};
use super::financing::list_financing;
use super::investments::list_investments;
use super::ports::{
    ChargeReading, FinancingReading, ForecastReading, InvestmentReading, ProductsForTheForecast,
    SaleReading, StaffReading, TargetHourlyRateOfTheVenue,
};
use super::sales_of_the_year::{SalesOfTheYearPorts, read_sales_of_the_year};
use crate::domain::result::ResultOfTheYears;

/// What the result is read through: the forecast and what it holds, the products of the forecast,
/// and the venue's target hourly rate.
pub struct ResultPorts<'a, R, P, V> {
    pub forecast: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// The result of the forecast over its three years (`ResultOfTheYears::of`), from its sales as the
/// products of their channels are now, beside the target hourly rate of the venue on the first day
/// of the forecast; none before the forecast is started.
pub async fn read_result_of_the_years<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<ResultOfTheYears>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: TargetHourlyRateOfTheVenue<Error = E>,
{
    let Some(forecast) = ports.forecast.find_forecast().await? else {
        return Ok(None);
    };
    let sales_ports = SalesOfTheYearPorts {
        forecast: ports.forecast,
        products: ports.products,
    };
    let Some(sales) = read_sales_of_the_year(sales_ports).await? else {
        return Ok(None);
    };
    let charges = list_charges(ports.forecast).await?;
    let staff = list_staff(ports.forecast).await?;
    let investments = list_investments(ports.forecast).await?;
    let financing = list_financing(ports.forecast).await?;
    let target_hourly_rate = match forecast.first_month().first_day() {
        Some(day) => ports.venue.target_hourly_rate_on(day).await?,
        None => None,
    };
    Ok(Some(ResultOfTheYears::of(
        &forecast,
        &sales,
        &charges,
        &staff,
        &investments,
        &financing,
        target_hourly_rate,
    )))
}
