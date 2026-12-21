//! For tests only (feature `test-support`): the builder of a forecast, valid by default and
//! changed by one call, its store in memory, written through the in-memory write unit of the
//! journal, which it reads inside a unit, and the contract suite every adapter of its ports passes.

pub mod contract;

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{ChangeRecorder, OwnedBy, WriteId, WriteToUndo, WriteToUndoReading};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::{
    ContributionBase, Forecast, ForecastAddition, ForecastDescription, ForecastId, ForecastReading,
    ForecastRepository, HoursOfTheMonths, Month,
};

/// The identifier of the example forecast.
pub fn a_forecast_id() -> ForecastId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f01).into()
}

/// An example forecast, valid as it is, as it starts from January 2027: no contribution rate, on
/// the turnover, no pay aimed for, no hours, no change of the sales of years 2 and 3.
/// `a_forecast().from(month).contributing(rate, base).aiming_for(pay).build()`.
pub fn a_forecast() -> ForecastBuilder {
    ForecastBuilder(ForecastDescription {
        id: a_forecast_id(),
        first_month: Month::of(2027, 1).unwrap_or_else(|| panic!("January 2027 is a month")),
        contribution_rate: None,
        contribution_base: ContributionBase::Turnover,
        net_pay_aimed_for: None,
        hours: None,
        change_of_the_second_year: Ratio::zero(),
        change_of_the_third_year: Ratio::zero(),
    })
}

pub struct ForecastBuilder(ForecastDescription);

impl ForecastBuilder {
    pub fn with_id(mut self, id: ForecastId) -> Self {
        self.0.id = id;
        self
    }

    /// From its first month.
    pub fn from(mut self, first_month: Month) -> Self {
        self.0.first_month = first_month;
        self
    }

    /// With a contribution rate in percent, on its base.
    pub fn contributing(mut self, rate: Ratio, base: ContributionBase) -> Self {
        self.0.contribution_rate = Some(rate);
        self.0.contribution_base = base;
        self
    }

    pub fn aiming_for(mut self, pay: Amount) -> Self {
        self.0.net_pay_aimed_for = Some(pay);
        self
    }

    pub fn working(mut self, hours: HoursOfTheMonths) -> Self {
        self.0.hours = Some(hours);
        self
    }

    /// With the changes of the sales of years 2 and 3, in percent.
    pub fn changing_the_years_by(mut self, second: Ratio, third: Ratio) -> Self {
        self.0.change_of_the_second_year = second;
        self.0.change_of_the_third_year = third;
        self
    }

    /// The forecast, or a panic: a builder builds no forecast the domain refuses.
    pub fn build(self) -> Forecast {
        Forecast::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The forecast kept in memory, as the units committed it: none until one is started; and the
/// journal of the unit, read inside a unit by the undo of a write, empty unless the store reads the
/// journal of its unit (`unit`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryForecast {
    forecast: Option<Forecast>,
    journal: InMemoryJournal,
}

impl InMemoryForecast {
    /// The store holding a forecast, as if a unit had started it.
    pub fn holding(forecast: Forecast) -> Self {
        Self {
            forecast: Some(forecast),
            ..Self::default()
        }
    }

    /// The unit that writes into this store, which reads the journal the unit records into, and
    /// makes its entries with `recorder`.
    pub fn unit(self, recorder: ChangeRecorder) -> InMemoryWriteUnit<Self> {
        let journal = InMemoryJournal::default();
        let stores = Self {
            journal: journal.clone(),
            ..self
        };
        InMemoryWriteUnit::on(journal, stores, recorder)
    }
}

impl ForecastRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_forecast_for_change(&mut self) -> Result<Option<Forecast>, InMemoryFailure> {
        Ok(self.forecast.clone())
    }

    async fn add_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> Result<ForecastAddition, InMemoryFailure> {
        if self.forecast.is_some() {
            return Ok(ForecastAddition::AlreadyStarted);
        }
        self.forecast = Some(forecast.clone());
        Ok(ForecastAddition::Added)
    }

    async fn replace_forecast(&mut self, forecast: &Forecast) -> Result<bool, InMemoryFailure> {
        match &mut self.forecast {
            Some(kept) if kept.id() == forecast.id() => {
                *kept = forecast.clone();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    async fn remove_forecast(&mut self, id: ForecastId) -> Result<bool, InMemoryFailure> {
        if self.forecast.as_ref().is_some_and(|kept| kept.id() == id) {
            self.forecast = None;
            return Ok(true);
        }
        Ok(false)
    }
}

/// The journal of the unit, read inside it.
impl WriteToUndoReading for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        self.journal.write_to_undo(write, owned).await
    }
}

/// The forecast as the units committed it, read outside any unit.
impl ForecastReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn find_forecast(&self) -> Result<Option<Forecast>, InMemoryFailure> {
        Ok(self.stores().forecast)
    }
}
