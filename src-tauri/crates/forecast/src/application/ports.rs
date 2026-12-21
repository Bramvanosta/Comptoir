use std::future::Future;

use crate::domain::forecast::{Forecast, ForecastId};
use crate::domain::product::{ProductForTheForecast, RecipeCost};
use crate::domain::sale::{ChannelId, RecipeId, Sale, SaleId};

/// What starting the forecast gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForecastAddition {
    Added,
    /// The station has a forecast already: there is one.
    AlreadyStarted,
}

/// The forecast as a use case reads it outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_forecast::{Forecast, ForecastReading};
/// async fn replaces(forecast: &impl ForecastReading, changed: &Forecast) {
///     let _ = forecast.replace_forecast(changed).await;
/// }
/// ```
pub trait ForecastReading {
    type Error;

    /// The forecast of the station: none before it is started.
    fn find_forecast(&self) -> impl Future<Output = Result<Option<Forecast>, Self::Error>>;
}

/// The forecast as a use case writes it, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the forecast, so that one type of
/// stores implements the ports of every object.
pub trait ForecastRepository {
    type Error;

    /// The forecast as it is now, kept from any other change until the unit ends. A change reads
    /// the value before through it, so that it journals the true value before.
    fn find_forecast_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Option<Forecast>, Self::Error>>;

    /// Keeps the forecast, unless the station has one already: a station keeps one forecast. The
    /// repository itself holds it.
    fn add_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> impl Future<Output = Result<ForecastAddition, Self::Error>>;

    /// Keeps the forecast in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, so that nothing is journaled for a change that did not happen.
    fn replace_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the forecast that has the identifier, and says whether it did: `false` when none
    /// has it.
    fn remove_forecast(
        &mut self,
        id: ForecastId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// What adding a sale gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleAddition {
    Added,
    /// Another sale of the forecast has its name, whatever the case of its letters.
    NameTaken,
}

/// The sales of the forecast as a use case reads them outside any write unit.
pub trait SaleReading {
    type Error;

    /// The sales of the forecast, in the order they were added; a sale brought back by an undo
    /// comes after those kept.
    fn list_sales(&self) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;
}

/// The sales of the forecast as a use case writes them, a port of the stores of a write unit.
pub trait SaleRepository {
    type Error;

    /// The sales as they are now, in the order they were added, kept from any other change until
    /// the unit ends.
    fn find_sales_for_change(&mut self) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;

    /// Keeps the sale after the others, unless another has its name, whatever the case of its
    /// letters.
    fn add_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<SaleAddition, Self::Error>>;

    /// Keeps the sale in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it.
    fn replace_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the sale that has the identifier, and says whether it did: `false` when none has it.
    fn remove_sale(&mut self, id: SaleId) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The products the sales of the forecast sell, read from Profitability (the app crate fulfils it,
/// CPT-27.20): the products of a channel, each with its price as typed, its VAT rate and what a
/// piece costs in the forecast with its working time, or what lacks a price; and what one piece of
/// a recipe of the station costs, the formula of a gathering.
pub trait ProductsForTheForecast {
    type Error;

    /// The products sold on the channel; none when no channel has the identifier.
    fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Option<Vec<ProductForTheForecast>>, Self::Error>>;

    /// What one piece of the recipe costs; none when no recipe of the station has the identifier.
    fn cost_of_a_recipe(
        &self,
        recipe_id: RecipeId,
    ) -> impl Future<Output = Result<Option<RecipeCost>, Self::Error>>;
}
