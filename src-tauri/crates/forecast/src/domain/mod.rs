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

pub mod assumption;
pub mod calendar;
pub mod cash_plan;
pub mod charge;
pub mod charges_of_the_years;
pub mod financing;
pub mod forecast;
pub mod incomplete_cost;
pub mod investment;
pub mod month;
pub mod product;
pub mod result;
pub mod sale;
pub mod sale_unit;
pub mod sales_of_the_year;
pub mod scenario;
pub mod scenario_figures;
pub mod staff;
pub mod vat;
