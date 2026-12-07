//! The read of the sidebar: the name of the venue, and the counts under Recettes, under Achats and
//! under Rentabilité (its channels and its appliances), written, read together so the sidebar shows them whichever area is open. Recipes,
//! Profitability and Purchasing meet here.

use std::fmt::Display;

use comptoir_kernel::shown_number;
use comptoir_profitability::{
    ApplianceReading, ChannelReading, VenueReading, read_appliances, read_channels,
};
use comptoir_recipes::{CategoryReading, IngredientReading, RecipeReading};

use super::articles::list_shown_articles_inner;
use super::recipe_list::recipes_counted_inner;
use super::suppliers::list_shown_suppliers_inner;
use super::venue::venue_name_of;
use crate::contract::{
    ArticleFilter, ErrorDto, ProfitabilityInTheSidebar, PurchasingInTheSidebar, Sidebar,
};
use crate::profitability::CostsPorts;
use crate::purchasing::{PurchasingPorts, PurchasingUnit};
use crate::recipes::{AppliancesOfProfitability, RecipesPorts};

/// The name of the venue under the name of the product, none while it has none; under Recettes, "À compléter"
/// and each category with its count; under Achats, the number of the articles and of the
/// suppliers; under Rentabilité, the number of the channels and of the appliances; each count
/// written.
pub async fn read_sidebar_inner<'a, U, A, Q, B, R, J, I, S, L, D, V, E>(
    purchasing: &PurchasingPorts<'a, U, A, Q, B>,
    recipes: &'a RecipesPorts<'a, R, J, I, S, AppliancesOfProfitability<'a, L>, D>,
    venue: &V,
) -> Result<Sidebar, ErrorDto>
where
    U: PurchasingUnit<E>,
    V: VenueReading<Error = E> + ChannelReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    L: ApplianceReading<Error = E>,
    E: Display,
{
    let recipes_counted = recipes_counted_inner(&CostsPorts::of(purchasing, recipes)).await?;
    let every_article = ArticleFilter {
        search: String::new(),
        article_type: None,
    };
    let articles = list_shown_articles_inner(purchasing, every_article).await?;
    let suppliers = list_shown_suppliers_inner(purchasing).await?;
    let suppliers_count = u32::try_from(suppliers.suppliers.len())
        .expect("suppliers are created one by one: far fewer than 2^32");
    let appliances = read_appliances(recipes.appliances.reading())
        .await
        .map_err(ErrorDto::database)?;
    let appliances_count = u32::try_from(appliances.len())
        .expect("appliances are created one by one: far fewer than 2^32");
    let channels = read_channels(venue).await.map_err(ErrorDto::database)?;
    let channels_count = u32::try_from(channels.len())
        .expect("channels are created one by one: far fewer than 2^32");
    Ok(Sidebar {
        venue_name: venue_name_of(venue).await?,
        recipes: recipes_counted,
        purchasing: PurchasingInTheSidebar {
            articles_shown: shown_number(articles.count.into()),
            suppliers_shown: shown_number(suppliers_count.into()),
        },
        profitability: ProfitabilityInTheSidebar {
            channels_shown: shown_number(channels_count.into()),
            appliances_shown: shown_number(appliances_count.into()),
        },
    })
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;

    use crate::contract::{ErrorDto, Sidebar};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// The name of the venue and the counts of the sidebar, written: asked again after a write.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_sidebar(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, RecipesOfTheStation>,
    ) -> Result<Sidebar, ErrorDto> {
        let purchasing = purchasing.ports().await;
        super::read_sidebar_inner(&purchasing, &recipes.ports(), purchasing.unit).await
    }
}
