//! The forecast computed on a scenario: every read of the forecast, its sales of the year, its
//! charges of the years, its depreciation, its start, its result and its cash plan, takes the base
//! scenario or a scenario through `InTheScenario`, which reads the forecast as the scenario changes
//! it and never writes; the comparison of a scenario with the base, and the sensitivity.

use comptoir_kernel::{Ratio, Refusal};

use super::forecast::NO_FORECAST_MESSAGE;
use super::ports::{
    ChargeReading, FinancingReading, ForecastReading, InvestmentReading, ProductsForTheForecast,
    SaleReading, ScenarioReading, StaffReading, TargetHourlyRateOfTheVenue, VenueVat,
};
use super::result::{ResultPorts, read_the_result_and_the_cash_plan};
use super::scenarios::UNKNOWN_SCENARIO_MESSAGE;
use crate::domain::charge::Charge;
use crate::domain::financing::Financing;
use crate::domain::forecast::Forecast;
use crate::domain::investment::Investment;
use crate::domain::sale::Sale;
use crate::domain::scenario::{ScenarioChanges, ScenarioId, ScenarioOutcome};
use crate::domain::scenario_figures::{
    FiguresOfTheFirstYear, SENSITIVITY_PERCENTAGES, SalesAt, ScenarioComparison, Sensitivity,
};
use crate::domain::staff::StaffMember;

type Read<T> = Result<T, Refusal<ScenarioOutcome>>;

fn refusal(outcome: ScenarioOutcome, message: &str) -> Refusal<ScenarioOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

/// The forecast as a scenario changes it, read outside any unit: its forecast, its sales, its
/// charges, its investments and its loans and aids each with what the changes set, the sales at
/// the percentage of every sale on top; its staff as it is. The base scenario changes nothing.
/// It reads through the reads of the forecast and writes nothing, so a scenario never changes the
/// base. Every read of the forecast takes it in the place of the forecast.
pub struct InTheScenario<'a, R> {
    forecast: &'a R,
    changes: ScenarioChanges,
}

impl<'a, R> InTheScenario<'a, R> {
    /// The forecast as it is, the base scenario.
    pub fn base(forecast: &'a R) -> Self {
        Self {
            forecast,
            changes: ScenarioChanges::default(),
        }
    }

    /// The forecast as these changes make it.
    pub fn changed_by(forecast: &'a R, changes: ScenarioChanges) -> Self {
        Self { forecast, changes }
    }
}

/// The base scenario for none, or the scenario that has the identifier, as the forecast reads it
/// outside any unit; refused `unknown_scenario` when no scenario has it.
pub async fn in_the_scenario<R: ScenarioReading>(
    forecast: &R,
    scenario: Option<ScenarioId>,
) -> Result<Read<InTheScenario<'_, R>>, R::Error> {
    let Some(id) = scenario else {
        return Ok(Ok(InTheScenario::base(forecast)));
    };
    let scenarios = forecast.list_scenarios().await?;
    let Some(found) = scenarios.iter().find(|scenario| scenario.id() == id) else {
        let unknown = refusal(ScenarioOutcome::UnknownScenario, UNKNOWN_SCENARIO_MESSAGE);
        return Ok(Err(unknown));
    };
    let changes = ScenarioChanges::of(found);
    Ok(Ok(InTheScenario::changed_by(forecast, changes)))
}

impl<R: ForecastReading> ForecastReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn find_forecast(&self) -> Result<Option<Forecast>, R::Error> {
        let forecast = self.forecast.find_forecast().await?;
        Ok(forecast.map(|forecast| self.changes.applied_to_the_forecast(forecast)))
    }
}

impl<R: SaleReading> SaleReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn list_sales(&self) -> Result<Vec<Sale>, R::Error> {
        let sales = self.forecast.list_sales().await?;
        Ok(self.changes.applied_to_the_sales(sales))
    }
}

impl<R: ChargeReading> ChargeReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn list_charges(&self) -> Result<Vec<Charge>, R::Error> {
        let charges = self.forecast.list_charges().await?;
        Ok(self.changes.applied_to_the_charges(charges))
    }
}

impl<R: StaffReading> StaffReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn list_staff(&self) -> Result<Vec<StaffMember>, R::Error> {
        self.forecast.list_staff().await
    }
}

impl<R: InvestmentReading> InvestmentReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn list_investments(&self) -> Result<Vec<Investment>, R::Error> {
        let investments = self.forecast.list_investments().await?;
        Ok(self.changes.applied_to_the_investments(investments))
    }
}

impl<R: FinancingReading> FinancingReading for InTheScenario<'_, R> {
    type Error = R::Error;

    async fn list_financing(&self) -> Result<Vec<Financing>, R::Error> {
        let financing = self.forecast.list_financing().await?;
        Ok(self.changes.applied_to_the_financing(financing))
    }
}

/// The figures of the first year of the forecast as the changes make it; none before the forecast
/// is started.
async fn figures_changed_by<R, P, V, E>(
    ports: &ResultPorts<'_, R, P, V>,
    changes: ScenarioChanges,
) -> Result<Option<FiguresOfTheFirstYear>, E>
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
    let changed = InTheScenario::changed_by(ports.forecast, changes);
    let read = read_the_result_and_the_cash_plan(ResultPorts {
        forecast: &changed,
        products: ports.products,
        venue: ports.venue,
    });
    Ok(read
        .await?
        .and_then(|(result, cash_plan)| FiguresOfTheFirstYear::of(&result, &cash_plan)))
}

/// The figures of the first year of the base scenario, as `Previsionnel-scenario` shows the base
/// chosen (CPT-27.14): its turnover, its variable costs, its contributions, what it leaves a month
/// and its lowest cash; none before the forecast is started.
pub async fn read_base_figures<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<FiguresOfTheFirstYear>, E>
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
    figures_changed_by(&ports, ScenarioChanges::default()).await
}

/// A scenario compared with the base scenario on the first year (`ScenarioComparison::of`): its
/// turnover, its variable costs, its contributions, what it leaves a month and its lowest cash,
/// each the base's, the scenario's and their difference. Refused `unknown_scenario`, and
/// `no_forecast` before the forecast is started.
pub async fn read_scenario_comparison<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
    scenario: ScenarioId,
) -> Result<Read<ScenarioComparison>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>
        + InvestmentReading<Error = E>
        + FinancingReading<Error = E>
        + ScenarioReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: TargetHourlyRateOfTheVenue<Error = E> + VenueVat<Error = E>,
{
    let scenarios = ports.forecast.list_scenarios().await?;
    let Some(found) = scenarios.iter().find(|one| one.id() == scenario) else {
        let unknown = refusal(ScenarioOutcome::UnknownScenario, UNKNOWN_SCENARIO_MESSAGE);
        return Ok(Err(unknown));
    };
    let base = figures_changed_by(&ports, ScenarioChanges::default()).await?;
    let changed = figures_changed_by(&ports, ScenarioChanges::of(found)).await?;
    let (Some(base), Some(changed)) = (base, changed) else {
        return Ok(Err(refusal(
            ScenarioOutcome::NoForecast,
            NO_FORECAST_MESSAGE,
        )));
    };
    Ok(Ok(ScenarioComparison::of(base, changed)))
}

/// What the pay and the cash become when the sales vary (`Sensitivity`): the first year of the
/// base scenario, then with every sale at 80, 90, 110 and 120 %; none before the forecast is
/// started.
pub async fn read_sensitivity<R, P, V, E>(
    ports: ResultPorts<'_, R, P, V>,
) -> Result<Option<Sensitivity>, E>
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
    let Some(base) = figures_changed_by(&ports, ScenarioChanges::default()).await? else {
        return Ok(None);
    };
    let mut sales_at = Vec::new();
    for percentage in SENSITIVITY_PERCENTAGES.map(Ratio::from) {
        let changes = ScenarioChanges::every_sale_at(percentage.clone());
        let Some(figures) = figures_changed_by(&ports, changes).await? else {
            return Ok(None);
        };
        sales_at.push(SalesAt {
            percentage,
            figures,
        });
    }
    Ok(Some(Sensitivity { base, sales_at }))
}
