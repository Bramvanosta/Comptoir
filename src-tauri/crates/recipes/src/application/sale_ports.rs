use std::future::Future;

use comptoir_journal::Entries;
use comptoir_kernel::IdGenerator;

use crate::domain::channel::NamedChannel;
use crate::domain::recipe::RecipeId;

/// Why the sales of a recipe were not copied onto its copy: the refusal of the context that keeps
/// them, in its words. The stores keep a sale of a recipe that may be sold, on a channel kept, with
/// packaging that may pack it, so only a store kept corrupted meets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesNotCopied {
    pub message: String,
}

/// Where a recipe is sold, read through the stores `S` of the write unit that deletes the recipe
/// or changes its yield, under the lock the unit holds on the recipe, and its sales copied onto its
/// copy in the unit that duplicates it (CPT-13.6). A port beside the stores,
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

    /// Sells the copy on each channel the original is sold on, at the same price, with the same
    /// VAT rate of its own and the same packaging (Q-1107), through the stores of the unit that
    /// duplicates the original, each sale journaled in its entries; identifiers are taken from
    /// `ids`. A recipe sold nowhere gives a copy sold nowhere and journals nothing. A refusal
    /// leaves the unit to be undone.
    fn copy_sales(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        ids: &dyn IdGenerator,
        original: RecipeId,
        copy: RecipeId,
    ) -> impl Future<Output = Result<Result<(), SalesNotCopied>, Self::Error>>;
}
