//! The example data set, fictional from end to end: the pastry shop of the mockups, shared by the
//! mockups, the journeys and development (docs/decisions.md, Q-509), as plain data with the
//! kernel's values: its purchases, its recipes, the settings of its venue, its appliances, its
//! channels and its sales; its supplier invoices, ten recorded and one to read, with their files
//! (M5); its forecast over three years (M4); and the reference cases of its costs, written by hand
//! in `reference-cases.md` beside this crate's sources, the material cost of each recipe then the
//! full cost and the margin of the products of M2, then the costs and the margins a price that changes
//! changes (M3), then the forecast worked out line by line (M4), then the allergens, the values
//! and the label of each recipe (AL), with their parser. No name, price, recipe or label in it is
//! real.
//!
//! Test and development code: no production crate depends on it (tests/dependency_rules.rs).

mod forecast;
mod forecast_cases;
mod full_cost_cases;
mod identifiers;
mod invoice_files;
mod invoices;
mod label_cases;
mod price_change_cases;
mod profitability;
mod purchases;
mod recipes;
mod reference_cases;
mod shapes;

use comptoir_kernel::CalendarDay;

pub use forecast_cases::{
    FigureUnit, ForecastCase, ForecastFigure, ForecastTable, ForecastValue, WrittenFigure, rounded,
};
pub use full_cost_cases::{
    AmountPer, Bound, Bounded, ChannelCase, ChannelCostLine, CostPart, EnergyLine, FullCostCase,
    Measure, MissingLine, MissingReason, PartLine, ProductKind, TargetState, WorkingTimeLine,
};
pub use identifiers::{
    appliance_id, article_id, category_id, channel_id, component_id, fixed_charge_amount_id,
    fixed_charge_id, forecast_id, invoice_id, invoice_line_id, kwh_price_id, label_confirmed_id,
    offer_id, packaging_id, production_hours_id, purchase_price_id, recipe_id, sale_id, step_id,
    supplier_id, target_hourly_rate_id,
};
pub use invoice_files::{ExampleInvoiceFile, INVOICES_FOLDER, invoice_files};
pub use label_cases::{
    BatchValues, BroughtBy, Counted, LabelCase, ListPart, Nutrients, Per, ValuesLine, WrittenValues,
};
pub use price_change_cases::{MarginChangeLine, PriceChangeCase, RecipeChangeLine, SidePrice};
pub use reference_cases::{
    FORECAST_PART, FULL_COST_PART, LABEL_PART, MalformedCase, PRICE_CHANGE_PART, PerUnit,
    REFERENCE_CASES_FILE, ReferenceCase, ReferenceFile, ReferenceLine, forecast_cases,
    full_cost_cases, label_cases, parse_reference_cases, parse_reference_file, price_change_cases,
    reference_cases,
};
pub use shapes::{
    ExampleAid, ExampleAllergen, ExampleAllergens, ExampleAppliance, ExampleArticle,
    ExampleArticleType, ExampleBasketLine, ExampleCalendarMonth, ExampleCategory,
    ExampleCategoryColour, ExampleCategoryIcon, ExampleCereal, ExampleChangeOfAScenario,
    ExampleChannel, ExampleChargeChange, ExampleChargeKind, ExampleChargePeriod, ExampleComponent,
    ExampleContributionBase, ExampleData, ExampleEstimate, ExampleFinancing, ExampleFixedCharge,
    ExampleFixedChargeAmount, ExampleForecast, ExampleForecastCharge, ExampleForecastSale,
    ExampleForecastSettings, ExampleHelper, ExampleIngredient, ExampleInvestment, ExampleInvoice,
    ExampleInvoiceAsRead, ExampleInvoiceLine, ExampleInvoiceLineLink, ExampleInvoiceToRead,
    ExampleKwhPrice, ExampleLabelConfirmed, ExampleLineAsRead, ExampleLoan, ExampleMarketPieces,
    ExampleMonth, ExampleNestedRecipe, ExampleNut, ExampleNutrition, ExampleOffer,
    ExamplePackaging, ExampleProduct, ExampleProductionHours, ExampleProposal,
    ExamplePurchasePrice, ExampleRecipe, ExampleSale, ExampleSaleWay, ExampleScenario,
    ExampleScenarioChange, ExampleSeason, ExampleSharedSales, ExampleSource, ExampleStaff,
    ExampleStep, ExampleSupplier, ExampleTargetHourlyRate, ExampleValuesSource, ExampleVatAtRate,
    ExampleVenue, ExampleYield,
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
            // The cupcake on plum of the mockups (`Previsionnel-pdf-couverture`, CPT-27.25).
            logo: "cupcake",
            colour: "plum",
        },
        // The day of the technical sheet of the mockups.
        today: day("2026-11-30"),
        suppliers: purchases::suppliers(),
        articles: purchases::articles(),
        offers: purchases::offers(),
        purchase_prices: purchases::purchase_prices(),
        categories: recipes::categories(),
        recipes: recipes::recipes(),
        fixed_charges: profitability::fixed_charges(),
        target_hourly_rates: profitability::target_hourly_rates(),
        production_hours: profitability::production_hours(),
        appliances: profitability::appliances(),
        kwh_prices: profitability::kwh_prices(),
        channels: profitability::channels(),
        sales: profitability::sales(),
        invoices: invoices::invoices(),
        invoice_to_read: invoices::invoice_to_read(),
        forecast: forecast::forecast(),
    }
}
