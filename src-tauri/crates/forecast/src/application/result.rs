//! The result and the cash plan of the forecast over its three years, read outside any unit.

use super::charges::{list_charges, list_staff};
use super::financing::list_financing;
use super::investments::list_investments;
use super::ports::{
    ChargeReading, FinancingReading, ForecastReading, InvestmentReading, ProductsForTheForecast,
    SaleReading, StaffReading, TargetHourlyRateOfTheVenue, VenueVat,
};
use super::sales_of_the_year::{SalesOfTheYearPorts, read_sales_of_the_year};
use crate::domain::cash_plan::{CashPlan, CashPlanOf};
use crate::domain::charge::Charge;
use crate::domain::charges_of_the_years::ChargesOfTheYears;
use crate::domain::financing::Financing;
use crate::domain::forecast::Forecast;
use crate::domain::investment::Investment;
use crate::domain::result::ResultOfTheYears;
use crate::domain::sales_of_the_year::SalesOfTheYear;
use crate::domain::staff::StaffMember;

/// What the result and the cash plan are read through: the forecast and what it holds, the
/// products of the forecast, and the venue.
pub struct ResultPorts<'a, R, P, V> {
    pub forecast: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// The forecast whole as the result and the cash plan read it.
struct TheForecastRead {
    forecast: Forecast,
    sales: SalesOfTheYear,
    charges: Vec<Charge>,
    staff: Vec<StaffMember>,
    investments: Vec<Investment>,
    financing: Vec<Financing>,
    result: ResultOfTheYears,
    subject_to_vat: bool,
}

async fn the_forecast_read<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<TheForecastRead>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: TargetHourlyRateOfTheVenue<Error = E> + VenueVat<Error = E>,
{
    let Some(forecast) = ports.forecast.find_forecast().await? else {
        return Ok(None);
    };
    let sales_ports = SalesOfTheYearPorts {
        forecast: ports.forecast,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(sales) = read_sales_of_the_year(sales_ports).await? else {
        return Ok(None);
    };
    let subject_to_vat = ports.venue.venue_is_subject_to_vat().await?;
    let charges = list_charges(ports.forecast).await?;
    let staff = list_staff(ports.forecast).await?;
    let investments = list_investments(ports.forecast).await?;
    let financing = list_financing(ports.forecast).await?;
    let target_hourly_rate = match forecast.first_month().first_day() {
        Some(day) => ports.venue.target_hourly_rate_on(day).await?,
        None => None,
    };
    let result = ResultOfTheYears::of(
        &forecast,
        &sales,
        &charges,
        &staff,
        &investments,
        &financing,
        target_hourly_rate,
    );
    Ok(Some(TheForecastRead {
        forecast,
        sales,
        charges,
        staff,
        investments,
        financing,
        result,
        subject_to_vat,
    }))
}

/// The result of the forecast over its three years (`ResultOfTheYears::of`), from its sales as the
/// products of their channels are now, without their VAT at a venue subject to it, beside the target hourly rate of the venue on the first day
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
    V: TargetHourlyRateOfTheVenue<Error = E> + VenueVat<Error = E>,
{
    Ok(the_forecast_read(ports).await?.map(|read| read.result))
}

/// The cash plan and the financing plan of the forecast over its three years (`CashPlan::of`),
/// from its result, its charges in their months, its loans and aids and its start; none before
/// the forecast is started.
pub async fn read_cash_plan<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<CashPlan>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: TargetHourlyRateOfTheVenue<Error = E> + VenueVat<Error = E>,
{
    let read = read_the_result_and_the_cash_plan(ports).await?;
    Ok(read.map(|(_, cash_plan)| cash_plan))
}

/// The result and the cash plan of the forecast over its three years, read once; none before the
/// forecast is started.
pub(super) async fn read_the_result_and_the_cash_plan<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<(ResultOfTheYears, CashPlan)>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: TargetHourlyRateOfTheVenue<Error = E> + VenueVat<Error = E>,
{
    let Some(read) = the_forecast_read(ports).await? else {
        return Ok(None);
    };
    let of_the_years =
        ChargesOfTheYears::of(&read.forecast, &read.charges, &read.staff, &read.sales);
    let cash_plan = CashPlan::of(CashPlanOf {
        forecast: &read.forecast,
        result: &read.result,
        of_the_years: &of_the_years,
        charges: &read.charges,
        investments: &read.investments,
        financing: &read.financing,
        subject_to_vat: read.subject_to_vat,
    });
    Ok(Some((read.result, cash_plan)))
}
