//! The sales of the forecast month by month over the first year, read outside any unit.

use super::ports::{ForecastReading, ProductsForTheForecast, SaleReading, VenueVat};
use super::sales::{unit_read, vat_on_the_channel};
use crate::domain::sales_of_the_year::SalesOfTheYear;

/// What the sales of the year are read through: the forecast and its sales, the products of the
/// forecast and the venue, whose VAT tells what the sales bring.
pub struct SalesOfTheYearPorts<'a, R, P, V> {
    pub forecast: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// Each sale of the forecast month by month over the first year, from its unit as the products
/// of its channel are now, under the calendar of the forecast, then the months together
/// (`SalesOfTheYear::of`), without their VAT at a venue subject to it, which each collects beside;
/// none before the forecast is started.
pub async fn read_sales_of_the_year<R, P, V, E>(
    ports: SalesOfTheYearPorts<'_, R, P, V>,
) -> Result<Option<SalesOfTheYear>, E>
where
    R: ForecastReading<Error = E> + SaleReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
{
    let Some(forecast) = ports.forecast.find_forecast().await? else {
        return Ok(None);
    };
    let mut sales = Vec::new();
    for sale in ports.forecast.list_sales().await? {
        let vat = vat_on_the_channel(ports.products, ports.venue, sale.channel_id()).await?;
        let unit = unit_read(ports.products, &sale, &vat).await?;
        sales.push((sale, unit));
    }
    Ok(Some(SalesOfTheYear::of(&forecast, &sales)))
}
