use std::future::Future;

use crate::domain::channel::NamedChannel;
use crate::domain::recipe::RecipeId;

/// Where a recipe is sold, read through the stores `S` of the write unit that deletes the recipe
/// or changes its yield, under the lock the unit holds on the recipe. A port beside the stores,
/// not one of them, as the port of the appliances is: Profitability keeps the sales and the app
/// crate composes the two (CPT-13.9), so that Recipes never names Profitability. A sale reads its
/// recipe kept from deletion and from any change, so a sale made meanwhile is either kept first,
/// and met here, or meets the recipe as this unit leaves it.
pub trait RecipeSales<S> {
    type Error;

    /// The channels the recipe has a price on, in no order that is promised: none when it is
    /// sold nowhere.
    fn channels_selling_recipe(
        &self,
        stores: &mut S,
        id: RecipeId,
    ) -> impl Future<Output = Result<Vec<NamedChannel>, Self::Error>>;
}
