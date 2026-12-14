//! For tests only (feature `test-support`): the recipes and the articles to cost kept in memory, as
//! Recipes and Purchasing would read them; the builders of the venue, of a fixed charge, of the
//! dated settings of the work, of an appliance, of a dated price of the kWh, of a channel and of a
//! sale, their stores in memory, the products to sell as Recipes and Purchasing would give them and the contract suites every adapter of their ports passes; the venue,
//! the fixed charges, the settings of the work, the appliances, the price of the kWh and the
//! channels with their sales kept behind one unit, as one database keeps them.

mod appliances;
mod channels;
pub mod contract;
mod fixed_charges;
mod kwh_prices;
mod sales;
mod venue;
mod venue_settings;
mod work_settings;

pub use appliances::{
    ApplianceBuilder, InMemoryAppliances, InMemoryRecipesUsingAppliances, an_appliance,
    an_appliance_id,
};
pub use channels::{ChannelBuilder, InMemoryChannels, a_channel, a_channel_id};
pub use fixed_charges::{FixedChargeBuilder, InMemoryFixedCharges, a_fixed_charge, an_amount_id};
pub use kwh_prices::{InMemoryKwhPrices, a_kwh_price_id, kwh_price_from, kwh_price_of};
pub use sales::{InMemoryProductsToSell, SaleBuilder, a_packaging_id, a_sale, a_sale_id};
pub use venue::{InMemoryVenue, VenueBuilder, a_venue};
pub use venue_settings::InMemoryVenueSettings;
pub use work_settings::{
    InMemoryWorkSettings, a_production_hours_id, a_target_hourly_rate_id, production_hours_from,
    target_hourly_rate_from,
};

use std::collections::HashMap;

use comptoir_journal::testing::InMemoryFailure;
use comptoir_kernel::StationTime;

use crate::application::channel_full_costs::ChannelFullCostPorts;
use crate::application::full_costs::FullCostPorts;
use crate::application::margins::MarginPorts;
use crate::application::recipe_costs::{ArticlesToCost, RecipeCostPorts, RecipesToCost};
use crate::domain::RecipeId;
use crate::domain::material_cost::{ArticleToCost, ComponentToCost, RecipeToCost};

/// What the costs of the recipes read, kept in memory: the recipes and the articles given, the
/// latter with their prices of one day. Never fails, its error that of the other stores in memory,
/// so that it is read beside them (`FullCostPorts`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryCostsToRead {
    recipes: Vec<RecipeToCost>,
    articles: Vec<ArticleToCost>,
}

impl InMemoryCostsToRead {
    pub fn holding(recipes: Vec<RecipeToCost>, articles: Vec<ArticleToCost>) -> Self {
        Self { recipes, articles }
    }

    /// The ports of the costs on what is kept.
    pub fn ports(&self) -> RecipeCostPorts<'_, Self, Self> {
        RecipeCostPorts {
            recipes: self,
            articles: self,
        }
    }

    /// The ports of the full costs on what is kept and on the settings of a venue, the stores in
    /// memory of the venue settings for example, today read from the time given.
    pub fn full_cost_ports<'a, V>(
        &'a self,
        venue: &'a V,
        station_time: &'a dyn StationTime,
    ) -> FullCostPorts<'a, Self, Self, V, V, V> {
        FullCostPorts {
            recipes: self,
            articles: self,
            charges: venue,
            settings: venue,
            kwh_prices: venue,
            station_time,
        }
    }

    /// The ports of the full costs on the channels on what is kept, on a venue that keeps the
    /// settings, the channels and the sales, the stores in memory of the venue settings for
    /// example, and on the products to sell given, today read from the time given.
    pub fn channel_full_cost_ports<'a, V, P>(
        &'a self,
        venue: &'a V,
        products: &'a P,
        station_time: &'a dyn StationTime,
    ) -> ChannelFullCostPorts<'a, Self, Self, V, V, V, V, V, P> {
        ChannelFullCostPorts {
            costs: self.full_cost_ports(venue, station_time),
            channels: venue,
            sales: venue,
            products,
        }
    }

    /// The ports of the margins on what is kept, on a venue that keeps the settings, the channels,
    /// the sales and the venue itself, the stores in memory of the venue settings for example, and
    /// on the products to sell given, today read from the time given.
    pub fn margin_ports<'a, V, P>(
        &'a self,
        venue: &'a V,
        products: &'a P,
        station_time: &'a dyn StationTime,
    ) -> MarginPorts<'a, Self, Self, V, V, V, V, V, P, V> {
        MarginPorts {
            full_costs: self.channel_full_cost_ports(venue, products, station_time),
            venue,
        }
    }

    /// The recipe that has the identifier and every recipe it contains, each once, the deepest
    /// first, so that the recipe asked is not the first given; none for no recipe.
    fn with_every_recipe_below(&self, id: RecipeId) -> Option<Vec<RecipeToCost>> {
        let by_id: HashMap<RecipeId, &RecipeToCost> = self
            .recipes
            .iter()
            .map(|recipe| (recipe.id, recipe))
            .collect();
        let mut reached: Vec<&RecipeToCost> = Vec::new();
        let mut to_read = vec![id];
        let mut index = 0;
        while let Some(&next) = to_read.get(index) {
            index += 1;
            let Some(&recipe) = by_id.get(&next) else {
                continue;
            };
            if reached.iter().any(|kept| kept.id == next) {
                continue;
            }
            reached.push(recipe);
            to_read.extend(
                recipe
                    .components
                    .iter()
                    .filter_map(|component| match component {
                        ComponentToCost::Recipe(nested) => Some(nested.recipe_id),
                        ComponentToCost::Ingredient(_) => None,
                    }),
            );
        }
        if reached.is_empty() {
            return None;
        }
        Some(reached.into_iter().rev().cloned().collect())
    }
}

impl RecipesToCost for InMemoryCostsToRead {
    type Error = InMemoryFailure;

    async fn every_recipe_to_cost(&self) -> Result<Vec<RecipeToCost>, InMemoryFailure> {
        Ok(self.recipes.clone())
    }

    async fn recipe_to_cost_with_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Option<Vec<RecipeToCost>>, InMemoryFailure> {
        Ok(self.with_every_recipe_below(id))
    }
}

impl ArticlesToCost for InMemoryCostsToRead {
    type Error = InMemoryFailure;

    async fn every_article_to_cost(&self) -> Result<Vec<ArticleToCost>, InMemoryFailure> {
        Ok(self.articles.clone())
    }
}
