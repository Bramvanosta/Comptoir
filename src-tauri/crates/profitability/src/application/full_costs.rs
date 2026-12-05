//! The full costs of the recipes, today at the venue: the recipes and the articles read from
//! Recipes and Purchasing through the ports of the costs, the settings of the venue through the
//! ports of the fixed charges, of the settings of the work and of the price of the kWh.

use comptoir_kernel::{CalendarDay, Refusal, StationTime};

use super::fixed_charge_ports::FixedChargeReading;
use super::kwh_price_ports::KwhPriceReading;
use super::recipe_costs::{
    ArticlesToCost, CostReadFailure, ReadRecipeCostOutcome, RecipesToCost,
    unknown_recipe_to_cost_message,
};
use super::work_setting_ports::WorkSettingReading;
use crate::domain::RecipeId;
use crate::domain::full_cost::{FullCost, SettingsToCost, full_costs_of};
use crate::domain::material_cost::RecipeToCost;

/// What the full costs are read through: the recipes and the articles to cost, the fixed charges,
/// the settings of the work, the price of the kWh, and the time at the venue, which today is read
/// from, the day the articles are priced on.
pub struct FullCostPorts<'a, R, A, C, S, K> {
    pub recipes: &'a R,
    pub articles: &'a A,
    pub charges: &'a C,
    pub settings: &'a S,
    pub kwh_prices: &'a K,
    pub station_time: &'a dyn StationTime,
}

/// The settings of the venue the full cost needs, each with its history.
pub(super) async fn settings_to_cost<R, A, C, S, K>(
    ports: &FullCostPorts<'_, R, A, C, S, K>,
) -> Result<SettingsToCost, CostReadFailure<C::Error>>
where
    C: FixedChargeReading,
    S: WorkSettingReading<Error = C::Error>,
    K: KwhPriceReading<Error = C::Error>,
{
    let target_hourly_rate = ports.settings.target_hourly_rate_history();
    let target_hourly_rate = target_hourly_rate.await.map_err(CostReadFailure::Reading)?;
    let production_hours = ports.settings.production_hours_history();
    let production_hours = production_hours.await.map_err(CostReadFailure::Reading)?;
    let fixed_charges = ports.charges.list_fixed_charges();
    let fixed_charges = fixed_charges.await.map_err(CostReadFailure::Reading)?;
    let kwh_price = ports.kwh_prices.kwh_price_history();
    let kwh_price = kwh_price.await.map_err(CostReadFailure::Reading)?;
    Ok(SettingsToCost {
        target_hourly_rate,
        production_hours,
        fixed_charges,
        kwh_price,
    })
}

/// The full costs of the recipes given, today at the venue.
async fn full_costs_today<R, A, C, S, K>(
    ports: &FullCostPorts<'_, R, A, C, S, K>,
    day: CalendarDay,
    recipes: &[RecipeToCost],
) -> Result<Vec<FullCost>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
{
    let articles = ports.articles.every_article_to_cost();
    let articles = articles.await.map_err(CostReadFailure::Reading)?;
    let settings = settings_to_cost(ports).await?;
    full_costs_of(recipes, &articles, &settings, &day).map_err(CostReadFailure::Fault)
}

/// The full cost of the recipe that has an identifier, today at the venue, with what it misses
/// and where, or the refusal of an identifier no recipe has. A missing price or setting is a cost
/// too, incomplete. Neither the articles nor the settings are read for a recipe no recipe has.
pub async fn read_full_cost<R, A, C, S, K>(
    ports: FullCostPorts<'_, R, A, C, S, K>,
    id: RecipeId,
) -> Result<Result<FullCost, Refusal<ReadRecipeCostOutcome>>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
{
    let day = ports.station_time.today();
    let read = ports.recipes.recipe_to_cost_with_every_recipe_below(id);
    let cost = match read.await.map_err(CostReadFailure::Reading)? {
        None => None,
        Some(recipes) => full_costs_today(&ports, day, &recipes)
            .await?
            .into_iter()
            .find(|cost| cost.recipe_id == id),
    };
    Ok(cost.ok_or_else(|| Refusal {
        outcome: ReadRecipeCostOutcome::UnknownRecipe,
        message: unknown_recipe_to_cost_message(id),
    }))
}

/// The full cost of every recipe, today at the venue, each with what it misses and where, each
/// recipe computed once however many recipes hold it, in the order Recipes gives them.
pub async fn list_full_costs<R, A, C, S, K>(
    ports: FullCostPorts<'_, R, A, C, S, K>,
) -> Result<Vec<FullCost>, CostReadFailure<R::Error>>
where
    R: RecipesToCost,
    A: ArticlesToCost<Error = R::Error>,
    C: FixedChargeReading<Error = R::Error>,
    S: WorkSettingReading<Error = R::Error>,
    K: KwhPriceReading<Error = R::Error>,
{
    let day = ports.station_time.today();
    let recipes = ports.recipes.every_recipe_to_cost();
    let recipes = recipes.await.map_err(CostReadFailure::Reading)?;
    full_costs_today(&ports, day, &recipes).await
}
