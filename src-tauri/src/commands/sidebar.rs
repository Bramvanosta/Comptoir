//! The read of the sidebar: the name of the venue, and the counts under Recettes, under Achats,
//! under Rentabilité (its channels and its appliances) and under Prévisionnel, written, read together so the sidebar shows them whichever area is open. Recipes,
//! Profitability and Purchasing meet here.

use std::fmt::Display;
use std::path::Path;

use comptoir_forecast::{
    ForecastReading, InvestmentReading, SaleReading, ScenarioReading, list_investments, list_sales,
    list_scenarios, read_forecast,
};
use comptoir_kernel::shown_number;
use comptoir_profitability::{ApplianceReading, read_appliances, read_channels};
use comptoir_purchasing::{ArticleReading, InvoiceListing, OfferReading};
use comptoir_recipes::{CategoryReading, IngredientReading, RecipeReading};
use comptoir_requests::{RequestReading, list_waiting_requests};
use uuid::Uuid;

use super::articles::list_shown_articles_inner;
use super::recipe_list::recipes_counted_inner;
use super::suppliers::list_shown_suppliers_inner;
use super::venue::venue_name_of;
use crate::contract::{
    ActivityInTheSidebar, ArticleFilter, CountedParts, ErrorDto, ForecastInTheSidebar,
    ProfitabilityInTheSidebar, PurchasingInTheSidebar, Sidebar,
};
use crate::profitability::{FullCostsPorts, VenueReadings};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};
use crate::station_preferences::StationPreferencesFiles;

/// The name of the venue under the name of the product, none while it has none; under Recettes,
/// "À regarder" on the channel the station shows with the labour it keeps (CPT-14.4) and each
/// category with its count; under Achats, the number of the articles and of the suppliers; under
/// Rentabilité, the number of the channels and of the appliances; beside Activité, the number of
/// the requests waiting for the person (CPT-16.11); beside Factures, the number of the invoices to
/// read or to review (CPT-29.13, decisions.md, "The choices of the tickets of M5", 12); each count
/// written; under Prévisionnel once it is started, the number of its sales beside Ventes
/// (CPT-27.21) and of its investments beside Investissements (CPT-27.32).
pub async fn read_sidebar_inner<U, A, Q, B, P, R, I, L, V, E, F>(
    purchasing: &PurchasingPorts<'_, U, A, Q, B>,
    full_costs: &FullCostsPorts<'_, P, R, I, L, V, E>,
    forecast: &F,
    shown_on: ShownOn,
) -> Result<Sidebar, ErrorDto>
where
    F: ForecastReading
        + SaleReading<Error = <F as ForecastReading>::Error>
        + InvestmentReading<Error = <F as ForecastReading>::Error>
        + ScenarioReading<Error = <F as ForecastReading>::Error>,
    <F as ForecastReading>::Error: Display,
    U: PurchasingUnit<E> + RequestReading<Error = E> + InvoiceListing<Error = E>,
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    L: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let recipes_counted =
        recipes_counted_inner(full_costs, shown_on.channel_id, shown_on.counted_parts).await?;
    let every_article = ArticleFilter {
        search: String::new(),
        article_type: None,
        without: None,
    };
    let articles = list_shown_articles_inner(purchasing, every_article).await?;
    let suppliers = list_shown_suppliers_inner(purchasing).await?;
    let suppliers_count = u32::try_from(suppliers.suppliers.len())
        .expect("suppliers are created one by one: far fewer than 2^32");
    let appliances = read_appliances(full_costs.costs.appliances)
        .await
        .map_err(ErrorDto::database)?;
    let appliances_count = u32::try_from(appliances.len())
        .expect("appliances are created one by one: far fewer than 2^32");
    let venue = full_costs.venue;
    let channels = read_channels(venue).await.map_err(ErrorDto::database)?;
    let channels_count = u32::try_from(channels.len())
        .expect("channels are created one by one: far fewer than 2^32");
    let waiting = list_waiting_requests(purchasing.unit)
        .await
        .map_err(ErrorDto::database)?;
    let waiting_count =
        u32::try_from(waiting.len()).expect("requests are asked one by one: far fewer than 2^32");
    let invoices = purchasing
        .unit
        .list_invoices()
        .await
        .map_err(ErrorDto::database)?;
    let invoices_count = invoices
        .iter()
        .filter(|invoice| !invoice.state.is_recorded())
        .count();
    let invoices_count =
        u64::try_from(invoices_count).expect("invoices are added one by one: far fewer than 2^64");
    let forecast = match read_forecast(forecast).await.map_err(ErrorDto::database)? {
        Some(_) => {
            let sales = list_sales(forecast).await.map_err(ErrorDto::database)?;
            let sales = u64::try_from(sales.len()).expect("sales are added one by one");
            let investments = list_investments(forecast)
                .await
                .map_err(ErrorDto::database)?;
            let investments =
                u64::try_from(investments.len()).expect("investments are added one by one");
            let scenarios = list_scenarios(forecast).await.map_err(ErrorDto::database)?;
            let scenarios =
                u64::try_from(scenarios.len()).expect("scenarios are created one by one");
            Some(ForecastInTheSidebar {
                sales_shown: shown_number(sales),
                investments_shown: shown_number(investments),
                scenarios_shown: shown_number(scenarios),
            })
        }
        None => None,
    };
    Ok(Sidebar {
        venue_name: venue_name_of(venue).await?,
        recipes: recipes_counted,
        purchasing: PurchasingInTheSidebar {
            articles_shown: shown_number(articles.count.into()),
            suppliers_shown: shown_number(suppliers_count.into()),
            invoices_shown: shown_number(invoices_count),
        },
        profitability: ProfitabilityInTheSidebar {
            channels_shown: shown_number(channels_count.into()),
            appliances_shown: shown_number(appliances_count.into()),
        },
        activity: ActivityInTheSidebar {
            requests_shown: shown_number(waiting_count.into()),
        },
        forecast,
    })
}

/// What the recipes to look at are counted on: the channel the station keeps, `None` before one is
/// chosen, and the parts the figures count, as the shell keeps them (CPT-14.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownOn {
    pub channel_id: Option<Uuid>,
    pub counted_parts: CountedParts,
}

impl ShownOn {
    /// The channel and the parts the station counts in the folder of the data.
    pub fn kept_in(folder: &Path) -> Self {
        let files = StationPreferencesFiles::in_folder(folder);
        Self {
            channel_id: files.channel(),
            counted_parts: files.counted_parts(),
        }
    }
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;

    use super::ShownOn;
    use crate::contract::{ErrorDto, Sidebar};
    use crate::export::folder_of_the_data;
    use crate::forecast::ForecastOfTheStation;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes as RecipesOfTheStation;
    use crate::venue::VenueSettings;

    /// The name of the venue and the counts of the sidebar, written, "À regarder" on the channel
    /// and the parts the station counts: asked again after a write and after a choice of them.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_sidebar(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, RecipesOfTheStation>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
    ) -> Result<Sidebar, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let full_costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(folder_of_the_data(database.inner()));
        let forecast = forecast.ports().await;
        super::read_sidebar_inner(&purchasing, &full_costs, forecast.unit, shown_on).await
    }
}
