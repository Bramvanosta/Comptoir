//! A station holding the example data loaded by `load-example-data` into a data folder of its own,
//! as the options ask, and the forecast composed on it as the application composes it
//! (`comptoir_lib::forecast`): Purchasing, Recipes, the venue and the forecast written by the person
//! at the station at noon of the set's today, the forecast reading the products of its channels and
//! the venue from Profitability. Examples of a fictional tea room.

pub mod in_memory;

use std::path::Path;
use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_forecast::{
    CashPlan, ChannelId, ProductForTheForecast, ProductsForTheForecast, RecipeCost, RecipeId,
    ResultOfTheYears, ResultPorts, read_cash_plan, read_result_of_the_years,
};
use comptoir_journal::StationId;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::example_data::{LoadOptions, load_example_data_into};
use comptoir_lib::forecast::ForecastOfTheStation;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::VenueSettings;
use comptoir_sqlite::Database;
use tempfile::TempDir;
use uuid::Uuid;

pub struct ForecastStation {
    pub database: Database,
    pub station: StationId,
    pub purchasing: Purchasing,
    pub recipes: Recipes,
    pub venue: VenueSettings,
    pub forecast: ForecastOfTheStation,
    _folder: TempDir,
}

/// The forecast and the venue read through the ports the application composes: `$products`, the
/// products from Profitability, made for this read; `$venue`, the venue from Profitability's own
/// stores; `$unit`, the write unit of the forecast, which reads it too.
macro_rules! composed {
    ($station:expr, |$products:ident, $venue:ident, $unit:ident| $body:expr) => {{
        let (purchasing, recipes) = ($station.purchasing.ports().await, $station.recipes.ports());
        let venue_ports = $station.venue.ports().await;
        let costs = comptoir_lib::profitability::FullCostsPorts::of(
            comptoir_lib::profitability::CostsPorts::of(&purchasing, &recipes),
            &venue_ports,
        );
        let $products = comptoir_lib::forecast::ProductsOfProfitability::of(&costs);
        let $venue = comptoir_lib::forecast::VenueOfProfitability::of(
            venue_ports.unit,
            venue_ports.station_time,
        );
        let forecast_ports = $station.forecast.ports().await;
        let $unit = forecast_ports.unit;
        $body
    }};
}

#[allow(unused_imports, reason = "each test file uses a part of the support")]
pub(crate) use composed;

impl ForecastStation {
    /// An empty data folder into which `load-example-data` loads the set as `options` ask, then
    /// opened as the application opens it.
    pub async fn loaded(options: LoadOptions) -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let data = folder.path().join("data");
        load_example_data_into(&data, Path::new("/nowhere"), &example_data(), options)
            .await
            .expect("the set loaded");
        Self::opened(folder, &data).await
    }

    /// The data folder `data`, in `folder`, opened as the application opens it, at noon of the
    /// set's today.
    pub async fn opened(folder: TempDir, data: &Path) -> Self {
        let set = example_data();
        let database = Database::open(data).await.expect("the database");
        let station = database
            .kept_station()
            .await
            .expect("the station read")
            .expect("a station made");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, &database)
            .await
            .expect("a noon");
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
        );
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let forecast = ForecastOfTheStation::of_the_person_at_the_station(
            &database,
            station,
            clock,
            Arc::new(UuidV7Generator),
            station_time,
        );
        Self {
            database,
            station,
            purchasing,
            recipes,
            venue,
            forecast,
            _folder: folder,
        }
    }

    /// The result of the three years, read as the application reads it.
    pub async fn result(&self) -> ResultOfTheYears {
        composed!(self, |products, venue, unit| {
            let ports = ResultPorts {
                forecast: unit,
                products: &products,
                venue: &venue,
            };
            read_result_of_the_years(ports)
                .await
                .expect("the result read")
                .expect("a forecast started")
        })
    }

    /// The cash plan of the three years, read as the application reads it.
    pub async fn cash_plan(&self) -> CashPlan {
        composed!(self, |products, venue, unit| {
            let ports = ResultPorts {
                forecast: unit,
                products: &products,
                venue: &venue,
            };
            read_cash_plan(ports)
                .await
                .expect("the cash plan read")
                .expect("a forecast started")
        })
    }

    /// The products of a channel as the forecast reads them; none for a channel the venue does
    /// not have.
    pub async fn products_of(&self, channel: Uuid) -> Option<Vec<ProductForTheForecast>> {
        composed!(self, |products, _venue, _unit| {
            products
                .products_of_channel(ChannelId::from(channel))
                .await
                .expect("the products read")
        })
    }

    /// The cost of a recipe as the forecast reads it.
    pub async fn cost_of(&self, recipe: Uuid) -> Option<RecipeCost> {
        composed!(self, |products, _venue, _unit| {
            products
                .cost_of_a_recipe(RecipeId::from(recipe))
                .await
                .expect("the cost read")
        })
    }
}
