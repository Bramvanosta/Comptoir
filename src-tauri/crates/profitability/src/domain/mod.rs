/// An identifier type of its own for an object, a newtype over `Uuid`, so that two identifiers
/// held side by side cannot be swapped.
macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(uuid::Uuid);

        impl From<uuid::Uuid> for $name {
            fn from(id: uuid::Uuid) -> Self {
                Self(id)
            }
        }

        impl From<$name> for uuid::Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

identifier!(
    /// The identifier of a recipe, as Recipes gives it.
    RecipeId
);

identifier!(
    /// The identifier of a component in its recipe, as Recipes gives it.
    ComponentId
);

identifier!(
    /// The identifier of an article, as Purchasing gives it.
    ArticleId
);

identifier!(
    /// The identifier of an offer of an article, as Purchasing gives it.
    OfferId
);

identifier!(
    /// The identifier of a variant of an article, as Purchasing gives it.
    VariantId
);

pub mod appliance;
pub mod channel;
pub mod channel_costs;
pub mod channel_full_cost;
pub mod costs_at_another_price;
pub mod counted_parts;
pub mod energy_cost;
pub mod fixed_charge;
pub mod full_cost;
pub mod incomplete_cost;
pub mod ingredients_weight;
pub mod kwh_price;
pub mod labour_cost;
pub mod margin;
pub mod material_cost;
pub mod sale;
pub mod step_costs;
pub mod vat_rate;
pub mod venue;
pub mod venue_colour;
pub mod work_settings;
pub mod workshop_hourly_cost;
