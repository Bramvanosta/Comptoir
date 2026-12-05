//! Profitability: the material cost of recipes, computed by one pure function over inputs in its
//! own words, as Recipes and Purchasing read them: a line per component, priced or missing with its
//! reason, the total of the batch, its cost per unit of the yield, exact and never rounded, and
//! what the cost misses, one item per article and reason with every path of nested recipes that
//! leads to it. Its application: the use cases that read the cost of one recipe and of every
//! recipe, through the ports of the recipes and the articles to cost, which the app crate composes
//! from Recipes and Purchasing. The venue: its name, its time zone, which tells today there, and
//! whether it is subject to VAT, made by the core for a station that has none, read and changed
//! through its use cases, each write journaled as `venue`.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::recipe_costs::{
    ArticlesToCost, CostReadFailure, ReadRecipeCostOutcome, RecipeCostPorts, RecipesToCost,
    list_recipe_costs, read_recipe_cost, unknown_recipe_to_cost_message,
};

pub use application::venue::{
    ChangeVenueOutcome, ChangeVenuePorts, ChangeVenueRequest, JOURNALED_VENUE, MakeVenuePorts,
    MakeVenueRequest, NO_VENUE_MESSAGE, VENUE_OBJECT_KIND, VenueMaking, change_the_venue,
    make_the_venue, read_the_venue,
};
pub use application::venue_ports::{VenueAddition, VenueReading, VenueRepository};
pub use domain::incomplete_cost::{MissingItem, MissingItemReason, NamedToCost, PathToCost};
pub use domain::material_cost::{
    ArticlePrice, ArticleToCost, ComponentToCost, CostFault, CostLine, DatedPrice, IngredientLine,
    IngredientToCost, LineCost, MaterialCost, MissingCost, NestedRecipeLine, NestedRecipeToCost,
    NoUnitPriceReason, OfferToCost, PricedCost, RecipeToCost, VariantToCost, material_costs_of,
};
pub use domain::venue::{
    SAID_OF_AN_UNKNOWN_TIME_ZONE, Venue, VenueChange, VenueChanging, VenueDefinitionOutcome,
    VenueDescription, VenueField, VenueId,
};
pub use domain::{ArticleId, ComponentId, OfferId, RecipeId, VariantId};
