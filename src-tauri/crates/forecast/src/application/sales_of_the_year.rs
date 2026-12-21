//! The sales of the forecast month by month over the first year, read outside any unit.

use super::ports::{ForecastReading, ProductsForTheForecast, SaleReading};
use super::sales::unit_read;
use crate::domain::sales_of_the_year::SalesOfTheYear;

/// What the sales of the year are read through: the forecast and its sales, and the products of
/// the forecast.
pub struct SalesOfTheYearPorts<'a, R, P> {
    pub forecast: &'a R,
    pub products: &'a P,
}

/// Each sale of the forecast month by month over the first year, from its unit as the products
/// of its channel are now, under the calendar of the forecast, then the months together
/// (`SalesOfTheYear::of`); none before the forecast is started.
pub async fn read_sales_of_the_year<R, P, E>(
    ports: SalesOfTheYearPorts<'_, R, P>,
) -> Result<Option<SalesOfTheYear>, E>
where
    R: ForecastReading<Error = E> + SaleReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
{
    let Some(forecast) = ports.forecast.find_forecast().await? else {
        return Ok(None);
    };
    let mut sales = Vec::new();
    for sale in ports.forecast.list_sales().await? {
        let unit = unit_read(ports.products, &sale).await?;
        sales.push((sale, unit));
    }
    Ok(Some(SalesOfTheYear::of(&forecast, &sales)))
}
