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

pub mod appliance;
pub mod category;
pub mod category_order;
pub mod channel;
pub mod component;
pub mod ingredient;
pub mod loss;
pub mod name_of_a_copy;
pub mod nesting;
pub mod recipe;
pub mod recipe_draft;
pub mod recipe_yield;
pub mod sheet_as_read;
pub mod step;
pub mod step_totals;
