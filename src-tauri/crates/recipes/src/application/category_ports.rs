use std::future::Future;

use comptoir_kernel::Name;

use crate::domain::category::{Category, CategoryId};
use crate::domain::nesting::NamedRecipe;

/// What adding a category gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryAddition {
    Added,
    NameAlreadyUsed,
}

/// What replacing a category gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryReplacement {
    Replaced,
    NameAlreadyUsed,
    UnknownCategory,
}

/// The categories as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_recipes::{Category, CategoryReading};
/// async fn adds(categories: &impl CategoryReading, category: &Category) {
///     let _ = categories.add_category(category).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{Category, CategoryReading};
/// async fn replaces(categories: &impl CategoryReading, category: &Category) {
///     let _ = categories.replace_category(category).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_recipes::{Category, CategoryReading};
/// async fn repositions(categories: &impl CategoryReading, moved: &[Category]) {
///     let _ = categories.reposition_categories(moved).await;
/// }
/// ```
pub trait CategoryReading {
    type Error;

    /// Every category, in its order.
    fn list_categories(&self) -> impl Future<Output = Result<Vec<Category>, Self::Error>>;

    /// The category that has the name, whatever the case of its letters.
    fn find_category_by_name(
        &self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Category>, Self::Error>>;
}

/// The categories as a use case writes them, a port of the stores of a write unit, where a write
/// is kept with its entries in the change journal. A write unit holds the write lock of SQLite
/// from its start, so two writes of the order, two creations or two moves, follow each other and
/// the second reads the order the first kept: no lock of the order is asked. A use case that
/// renames a category, or sets its colour or its icon, reads it for a change; a write of a recipe
/// reads the category it is put in kept from deletion, after the recipe.
pub trait CategoryRepository {
    type Error;

    /// Every category, in its order, as the unit reads it before it writes the order.
    fn list_categories_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<Category>, Self::Error>>;

    /// The category as it is now, kept from any other change of its name, its colour or its icon
    /// until the unit ends.
    fn find_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> impl Future<Output = Result<Option<Category>, Self::Error>>;

    /// The category as it is now, kept from deletion and from a change until the unit ends, so
    /// that a recipe put in it never lacks it.
    fn find_category_kept_from_deletion(
        &mut self,
        id: CategoryId,
    ) -> impl Future<Output = Result<Option<Category>, Self::Error>>;

    /// Keeps the category, unless one has its name already, whatever the case of its letters. The
    /// repository itself holds that a name belongs to one category.
    fn add_category(
        &mut self,
        category: &Category,
    ) -> impl Future<Output = Result<CategoryAddition, Self::Error>>;

    /// Keeps the name, the colour and the icon of the category in the place of those of the one
    /// that has its identifier, unless another has its name already, and says so when none has
    /// the identifier. It writes no place.
    fn replace_category(
        &mut self,
        category: &Category,
    ) -> impl Future<Output = Result<CategoryReplacement, Self::Error>>;

    /// The recipes in the category, each once, in the order of their names whatever the case of
    /// their letters: none when no recipe is in it. Asked by the unit that deletes the category,
    /// after reading the order for a change.
    fn recipes_in_category_for_change(
        &mut self,
        id: CategoryId,
    ) -> impl Future<Output = Result<Vec<NamedRecipe>, Self::Error>>;

    /// Removes the category, which no recipe is in, read for a change before by the unit; it
    /// moves no other. It fails when no category has the identifier, and when a recipe is in it,
    /// as the foreign key of the recipes refuses it.
    fn remove_category(&mut self, id: CategoryId) -> impl Future<Output = Result<(), Self::Error>>;

    /// Keeps the place of each category given, and nothing else of it, all at once, so that two
    /// categories never hold one place once it is done. It fails when one of them is not kept: the
    /// unit read every category before, so only a fault meets it.
    fn reposition_categories(
        &mut self,
        categories: &[Category],
    ) -> impl Future<Output = Result<(), Self::Error>>;
}
