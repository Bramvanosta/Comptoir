//! The example data set, fictional from end to end: the pastry shop of the mockups, shared by the
//! mockups, the journeys and development (docs/decisions.md, Q-509), as plain data with the
//! kernel's values; and the reference cases of its costs, written by hand in `reference-cases.md`
//! beside this crate's sources, with their parser. No name, price or recipe in it is real.
//!
//! Test and development code: no production crate depends on it (tests/dependency_rules.rs).

mod identifiers;
mod purchases;
mod recipes;
mod reference_cases;
mod shapes;

use comptoir_kernel::CalendarDay;

pub use identifiers::{
    article_id, category_id, component_id, offer_id, purchase_price_id, recipe_id, step_id,
    supplier_id,
};
pub use reference_cases::{
    MalformedCase, PerUnit, REFERENCE_CASES_FILE, ReferenceCase, ReferenceLine,
    parse_reference_cases, reference_cases,
};
pub use shapes::{
    ExampleArticle, ExampleArticleType, ExampleCategory, ExampleCategoryColour,
    ExampleCategoryIcon, ExampleComponent, ExampleData, ExampleIngredient, ExampleNestedRecipe,
    ExampleOffer, ExamplePurchasePrice, ExampleRecipe, ExampleStep, ExampleSupplier, ExampleVenue,
    ExampleYield,
};

/// A day the set writes, which is one: a day of the calendar written by hand.
fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day of the example data is a day of the calendar")
}

/// The example data set.
pub fn example_data() -> ExampleData {
    ExampleData {
        venue: ExampleVenue {
            name: "Pâtisserie exemple",
            time_zone: "Europe/Paris",
        },
        // The day of the technical sheet of the mockups.
        today: day("2026-11-30"),
        suppliers: purchases::suppliers(),
        articles: purchases::articles(),
        offers: purchases::offers(),
        purchase_prices: purchases::purchase_prices(),
        categories: recipes::categories(),
        recipes: recipes::recipes(),
    }
}
