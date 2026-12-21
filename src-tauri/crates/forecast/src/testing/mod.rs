//! For tests only (feature `test-support`): the builders of a forecast and of a sale, valid by
//! default and changed by one call, their store in memory, written through the in-memory write
//! unit of the journal, which it reads inside a unit, the products of the forecast in memory, and
//! the contract suite every adapter of its ports passes.

pub mod contract;

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{ChangeRecorder, OwnedBy, WriteId, WriteToUndo, WriteToUndoReading};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::domain::calendar::{proposed_days, proposed_seasons};
use crate::{
    AssumptionSource, ChannelId, ContributionBase, DaysOfTheMonths, Forecast, ForecastAddition,
    ForecastDescription, ForecastId, ForecastReading, ForecastRepository, HoursOfTheMonths, Month,
    ProductForTheForecast, ProductsForTheForecast, RecipeCost, RecipeId, Sale, SaleAddition,
    SaleDescription, SaleId, SaleReading, SaleRepository, SaleWay, SeasonsOfTheMonths,
};

/// The identifier of the example forecast.
pub fn a_forecast_id() -> ForecastId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f01).into()
}

/// An example forecast, valid as it is, as it starts from January 2027: no contribution rate, on
/// the turnover, no pay aimed for, no hours, no change of the sales of years 2 and 3, and the
/// calendar a forecast started proposes, Monday to Friday of each month, winter from October to
/// April and summer from May to September.
/// `a_forecast().from(month).contributing(rate, base).aiming_for(pay).build()`.
pub fn a_forecast() -> ForecastBuilder {
    let first_month = Month::of(2027, 1).unwrap_or_else(|| panic!("January 2027 is a month"));
    ForecastBuilder(ForecastDescription {
        id: a_forecast_id(),
        first_month,
        contribution_rate: None,
        contribution_base: ContributionBase::Turnover,
        net_pay_aimed_for: None,
        hours: None,
        change_of_the_second_year: Ratio::zero(),
        change_of_the_third_year: Ratio::zero(),
        days_open: proposed_days(first_month),
        seasons: proposed_seasons(first_month),
    })
}

pub struct ForecastBuilder(ForecastDescription);

impl ForecastBuilder {
    pub fn with_id(mut self, id: ForecastId) -> Self {
        self.0.id = id;
        self
    }

    /// From its first month, with the calendar a forecast started from it proposes.
    pub fn from(mut self, first_month: Month) -> Self {
        self.0.first_month = first_month;
        self.0.days_open = proposed_days(first_month);
        self.0.seasons = proposed_seasons(first_month);
        self
    }

    /// With the days open and the season of each month of its first year.
    pub fn open(mut self, days_open: DaysOfTheMonths, seasons: SeasonsOfTheMonths) -> Self {
        self.0.days_open = days_open;
        self.0.seasons = seasons;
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

/// The identifier of the example sale.
pub fn a_sale_id() -> SaleId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d21).into()
}

/// The identifier of the example channel.
pub fn a_channel_id() -> ChannelId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c01).into()
}

/// The same value each month of the first year.
pub fn each_month(value: Ratio) -> [Ratio; 12] {
    std::array::from_fn(|_| value.clone())
}

/// An example sale, valid as it is, of the example forecast: "Privatisations exemple", an amount
/// over the year of 1 200 € on the example channel, a twelfth of it each month, 1 h for each 100 €, estimated, without a note nor last year's figure.
/// `a_sale().named("…").on(channel).sold(way).build()`.
pub fn a_sale() -> SaleBuilder {
    let shares = each_month(Ratio::of(25, 3));
    SaleBuilder(SaleDescription {
        id: a_sale_id(),
        forecast_id: a_forecast_id(),
        name: "Privatisations exemple".to_string(),
        channel_id: a_channel_id(),
        way: SaleWay::AmountOverTheYear {
            amount: Amount::of_euros(Ratio::from(1_200)),
            shares,
            hours_per_100_euros: Ratio::one(),
            last_year_shares: None,
        },
        source: AssumptionSource::Estimated,
        note: None,
        last_year: None,
    })
}

pub struct SaleBuilder(SaleDescription);

impl SaleBuilder {
    pub fn with_id(mut self, id: SaleId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn on(mut self, channel_id: ChannelId) -> Self {
        self.0.channel_id = channel_id;
        self
    }

    pub fn sold(mut self, way: SaleWay) -> Self {
        self.0.way = way;
        self
    }

    pub fn from(mut self, source: AssumptionSource) -> Self {
        self.0.source = source;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    pub fn last_year(mut self, amount: Amount) -> Self {
        self.0.last_year = Some(amount);
        self
    }

    /// The sale, or a panic: a builder builds no sale the domain refuses.
    pub fn build(self) -> Sale {
        Sale::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The forecast kept in memory, as the units committed it: none until one is started, and its
/// sales in the order they were added; and the journal of the unit, read inside a unit by the undo
/// of a write, empty unless the store reads the journal of its unit (`unit`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryForecast {
    forecast: Option<Forecast>,
    sales: Vec<Sale>,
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

    /// The store with these sales too, in their order, as if units had added them.
    pub fn with_sales(self, sales: Vec<Sale>) -> Self {
        Self { sales, ..self }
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

impl SaleRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_sales_for_change(&mut self) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self.sales.clone())
    }

    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, InMemoryFailure> {
        if self.sales.iter().any(|kept| kept.name() == sale.name()) {
            return Ok(SaleAddition::NameTaken);
        }
        self.sales.push(sale.clone());
        Ok(SaleAddition::Added)
    }

    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, InMemoryFailure> {
        match self.sales.iter_mut().find(|kept| kept.id() == sale.id()) {
            Some(kept) => {
                *kept = sale.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, InMemoryFailure> {
        let before = self.sales.len();
        self.sales.retain(|kept| kept.id() != id);
        Ok(self.sales.len() < before)
    }
}

/// The sales as the units committed them, read outside any unit.
impl SaleReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_sales(&self) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self.stores().sales)
    }
}

/// The products of the forecast in memory: the products of each channel given, and the cost of
/// each recipe given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryProducts {
    channels: Vec<(ChannelId, Vec<ProductForTheForecast>)>,
    recipes: Vec<RecipeCost>,
}

impl InMemoryProducts {
    /// These products too, on the channel, after those it sells already.
    pub fn selling(mut self, channel_id: ChannelId, products: Vec<ProductForTheForecast>) -> Self {
        match self.channels.iter_mut().find(|(id, _)| *id == channel_id) {
            Some((_, sold)) => sold.extend(products),
            None => self.channels.push((channel_id, products)),
        }
        self
    }

    /// The cost of a piece of a recipe too.
    pub fn costing(mut self, recipe: RecipeCost) -> Self {
        self.recipes.push(recipe);
        self
    }
}

impl ProductsForTheForecast for InMemoryProducts {
    type Error = InMemoryFailure;

    async fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Vec<ProductForTheForecast>>, InMemoryFailure> {
        let found = self.channels.iter().find(|(id, _)| *id == channel_id);
        Ok(found.map(|(_, products)| products.clone()))
    }

    async fn cost_of_a_recipe(
        &self,
        recipe_id: RecipeId,
    ) -> Result<Option<RecipeCost>, InMemoryFailure> {
        let found = self.recipes.iter().find(|cost| cost.recipe == recipe_id);
        Ok(found.cloned())
    }
}
