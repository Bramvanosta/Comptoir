use std::fmt;

use uuid::Uuid;

/// The identifier of a recipe, as Recipes gives it: Purchasing knows a recipe that uses an article
/// by it, and the app crate converts the one of Recipes into it where it composes the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecipeId(Uuid);

impl From<Uuid> for RecipeId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<RecipeId> for Uuid {
    fn from(id: RecipeId) -> Self {
        id.0
    }
}

impl fmt::Display for RecipeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The identifier of a component of a recipe, a line that holds an article, as Recipes gives it:
/// Purchasing knows a line a change of the dose of an article rewrites by it, and the app crate
/// converts the one of Recipes into it where it composes the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComponentId(Uuid);

impl From<Uuid> for ComponentId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ComponentId> for Uuid {
    fn from(id: ComponentId) -> Self {
        id.0
    }
}

impl fmt::Display for ComponentId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
