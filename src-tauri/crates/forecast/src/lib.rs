//! Forecast: the forecast of a venue over three years, built on the costs of M1 to M3, one per
//! station, its variants being scenarios. Its settings: its first month, January after today at
//! the venue unless the person chooses another; the contribution rate the person gives, on the
//! turnover or on the result as their status says, the tool deciding none; the net pay they aim
//! for each month; their hours of each month of the first year; and the change of the sales of
//! years 2 and 3, each on the year before; at a venue subject to VAT, the rate of VAT of its
//! purchases and whether the VAT due is paid each month or each quarter. Every assumption carries its source, measured,
//! contract, quote, survey, estimated or to estimate, and may carry a note of several lines. Its
//! sales, each the way it is sold: visitors and a basket, by market, a gathering or an amount over
//! the year, on a channel, and the value and the cost of one unit of each, from the products
//! Profitability gives. Its calendar, the days open and the season of each month of the first
//! year, proposed when it starts; and each sale month by month over the first year under it, the
//! months together, their hours and the busiest month. Its charges, of each month with their dated
//! changes, of each year, in a share of sales and of the start, and its staff paid by the hour,
//! each over the three years. Its investments, by category, each depreciated month by month over
//! its years; its financing, the own contribution, the loans, each with its schedule, and the
//! aids; and its start, what it needs and what is left on the account. Its result over the three
//! years, the first month by month: the margin on variable costs, the result before contributions,
//! the contributions and what is left, beside the net pay aimed for and the target hourly rate of
//! the venue, the income statement of each year and the break-even of the first. Its cash plan, the
//! account month by month over the three years from the start, with the VAT collected, deductible
//! and paid at a venue subject to it, each charge and each investment carrying its rate, and the
//! financing plan of each year. Its scenarios, each a name and its changes, every sale's units at a
//! percentage applied on top of the values set on a sale, a charge, an investment, a loan or the
//! pay, each change beside what the base scenario holds. A cost that leaves something out does not
//! stop it: each figure computed from it says its bound, at least or at most, and what is missing
//! is gathered with the sales it reaches. Its application:
//! the use cases that start the forecast, proposing the venue's fixed charges, read and change it
//! and a month of its calendar, each write journaled as `forecast`, those of its sales, journaled
//! as `forecast-sale`, of its charges and its staff, journaled as `forecast-charge` and
//! `forecast-staff-member`, of its investments, journaled as `forecast-investment`, of its loans
//! and aids, journaled as `forecast-financing`, of its scenarios and their changes, journaled as
//! `forecast-scenario`, the start read, the sales of the year, the charges
//! of the years, the result and the cash plan read, and the undo of a write of the forecast,
//! through its ports, the forecast written in a unit and read outside one, the venue telling
//! whether it is subject to VAT.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::charge_journal::{
    CHARGE_OBJECT_KIND, JOURNALED_CHARGE, JOURNALED_STAFF_MEMBER, STAFF_MEMBER_OBJECT_KIND,
};
pub use application::charges::{
    AddChargeChangeRequest, AddChargeRequest, AddStaffMemberRequest, ChangeChargeRequest,
    ChangeStaffMemberRequest, ChargeChange, ChargeChanging, ChargeRequest, ChargeWritePorts,
    ChargesOfTheYearsPorts, RemoveChargeChangeRequest, StaffMemberChange, StaffMemberChanging,
    StaffMemberRequest, UNKNOWN_CHARGE_MESSAGE, UNKNOWN_STAFF_MEMBER_MESSAGE, add_charge,
    add_charge_change, add_staff_member, change_charge, change_staff_member, delete_charge,
    delete_staff_member, list_charges, list_staff, read_charges_of_the_years, remove_charge_change,
};
pub use application::financing::{
    AddFinancingRequest, ChangeFinancingRequest, FinancingChange, FinancingChanging,
    FinancingRequest, UNKNOWN_FINANCING_MESSAGE, add_financing, change_financing, delete_financing,
    list_financing, read_the_start,
};
pub use application::forecast::{
    ALREADY_STARTED_MESSAGE, ChangeForecastOutcome, ChangeForecastPorts, ChangeForecastRequest,
    ChangeMonthRequest, FORECAST_OBJECT_KIND, JOURNALED_FORECAST, MONTH_NOT_IN_THE_YEAR_MESSAGE,
    NO_FORECAST_MESSAGE, StartForecastOutcome, StartForecastPorts, StartForecastRequest,
    change_forecast, change_month, read_forecast, start_forecast,
};
pub use application::investment_journal::{
    FINANCING_OBJECT_KIND, INVESTMENT_OBJECT_KIND, JOURNALED_FINANCING, JOURNALED_INVESTMENT,
};
pub use application::investments::{
    AddInvestmentRequest, ChangeInvestmentRequest, InvestmentChange, InvestmentChanging,
    InvestmentRequest, InvestmentWritePorts, UNKNOWN_INVESTMENT_MESSAGE, add_investment,
    change_investment, delete_investment, list_investments, read_depreciation_of_the_years,
};
pub use application::ports::{
    ChargeReading, ChargeRepository, FinancingReading, FinancingRepository, FixedChargesOfTheVenue,
    ForecastAddition, ForecastReading, ForecastRepository, InvestmentReading, InvestmentRepository,
    NamedAddition, ProductsForTheForecast, SaleAddition, SaleReading, SaleRepository,
    ScenarioReading, ScenarioRepository, StaffReading, StaffRepository, TargetHourlyRateOfTheVenue,
    VenueVat,
};
pub use application::result::{ResultPorts, read_cash_plan, read_result_of_the_years};
pub use application::sale_journal::{JOURNALED_SALE, SALE_OBJECT_KIND};
pub use application::sales::{
    AddSalePorts, AddSaleRequest, ChangeSalePorts, ChangeSaleRequest, MarketForecast,
    NO_LAST_YEAR_SPREAD_MESSAGE, NOT_A_MARKET_MESSAGE, NOT_ON_THE_CHANNEL_MESSAGE, SaleChange,
    SaleChanging, SaleRequest, SaleUnitPorts, SaleWritePorts, SwitchMarketPorts,
    SwitchMarketRequest, UNKNOWN_CHANNEL_MESSAGE, UNKNOWN_FORMULA_MESSAGE, UNKNOWN_SALE_MESSAGE,
    add_sale, change_sale, delete_sale, list_sales, read_sale_unit, switch_market,
    take_last_year_spread,
};
pub use application::sales_of_the_year::{SalesOfTheYearPorts, read_sales_of_the_year};
pub use application::scenario_figures::{
    InTheScenario, in_the_scenario, read_base_figures, read_scenario_comparison, read_sensitivity,
};
pub use application::scenario_journal::{JOURNALED_SCENARIO, SCENARIO_OBJECT_KIND};
pub use application::scenarios::{
    AddScenarioChangeRequest, CreateScenarioRequest, RemoveScenarioChangeRequest,
    RenameScenarioRequest, ScenarioBesideTheBase, ScenarioRequest, ScenarioWritePorts,
    UNKNOWN_SCENARIO_MESSAGE, add_scenario_change, create_scenario, delete_scenario,
    list_scenarios, read_scenario, remove_scenario_change, rename_scenario,
};
pub use application::undo_write::{
    DeletedForecastObject, FORECAST_KINDS, FORECAST_OWNED, UndoForecastDeletionRequest,
    UndoForecastWriteOutcome, UndoForecastWritePorts, UndoForecastWriteRequest,
    undo_forecast_deletion, undo_forecast_entries, undo_forecast_write,
};
pub use domain::assumption::{AssumptionSource, Note, NoteOutcome};
pub use domain::calendar::{DAYS_MESSAGE, DaysOfTheMonths, Season, SeasonsOfTheMonths};
pub use domain::cash_plan::{CashFlows, CashMonth, CashPlan, CashPlanOf, FinancingPlanYear};
pub use domain::charge::{
    CHARGE_AMOUNT_MESSAGE, CHARGE_NAME_TAKEN_MESSAGE, Charge, ChargeChangeId, ChargeDescription,
    ChargeField, ChargeId, ChargeKind, ChargeKindKey, ChargeOutcome, DatedChange, Estimate,
    MONTH_ALREADY_CHANGED_MESSAGE, MONTH_OF_THE_YEAR_MESSAGE, NOT_OF_EACH_MONTH_MESSAGE,
    RANGE_MESSAGE, SALE_TWICE_MESSAGE, SHARE_RATE_MESSAGE, SharedSales, UNKNOWN_CHANGE_MESSAGE,
    VenueFixedCharge,
};
pub use domain::charges_of_the_years::{
    ChargeFigures, ChargeOfTheYears, ChargesOfTheYears, MONTHS_IN_THE_YEARS, StaffMonth,
    StaffOfTheYears, YEARS,
};
pub use domain::financing::{
    AID_MONTH_MESSAGE, FINANCING_AMOUNT_MESSAGE, FINANCING_NAME_TAKEN_MESSAGE, Financing,
    FinancingDescription, FinancingField, FinancingId, FinancingKind, FinancingKindKey,
    FinancingOutcome, LOAN_MESSAGE, LONGEST_DEFERRAL_MONTHS, LONGEST_LOAN_MONTHS, LoanSchedule,
    ScheduleMonth, TheStart, by_kind,
};
pub use domain::forecast::{
    CHANGE_MESSAGE, ContributionBase, Forecast, ForecastChange, ForecastChanging,
    ForecastDescription, ForecastField, ForecastId, ForecastOutcome, HOURS_MESSAGE,
    HoursOfTheMonths, OWN_CONTRIBUTION_MESSAGE, PAY_MESSAGE, ProjectOfTheDossier, RATE_MESSAGE,
};
pub use domain::incomplete_cost::{Bound, Bounds, MissingInTheForecast};
pub use domain::investment::{
    DEPRECIATION_MESSAGE, DepreciationOfTheYears, INVESTMENT_AMOUNT_MESSAGE,
    INVESTMENT_NAME_TAKEN_MESSAGE, INVESTMENT_RANGE_MESSAGE, Investment, InvestmentDescription,
    InvestmentField, InvestmentId, InvestmentOutcome, by_category,
};
pub use domain::month::{MONTHS_IN_A_YEAR, Month};
pub use domain::product::{
    MissingItem, MissingReason, NamedRecipe, PieceCost, ProductForTheForecast, RecipeCost,
};
pub use domain::result::{
    BreakEven, IncomeStatement, IncomeStatementLine, ResultFigures, ResultOfTheYears,
};
pub use domain::sale::{
    AMOUNT_MESSAGE, ArticleId, BasketLine, BasketLineId, ChannelId, Helper, MarketAmount,
    MarketPieces, MarketPiecesId, NAME_TAKEN_MESSAGE, OfTheMonths, PRODUCT_TWICE_MESSAGE, Product,
    RecipeId, SHARES_MESSAGE, Sale, SaleDescription, SaleField, SaleId, SaleOutcome, SaleWay,
    WayKind,
};
pub use domain::sale_unit::{
    MissingInAUnit, SaleUnit, SaleUnitKind, UnitLine, VatOnTheChannel, mean_cost_rate, unit_of,
    unit_on,
};
pub use domain::sales_of_the_year::{MonthOfTheSales, SaleFigures, SaleOfTheYear, SalesOfTheYear};
pub use domain::scenario::{
    ALREADY_CHANGED_MESSAGE, BaseScenario, ChangeBesideTheBase, ChangeOfAScenario,
    INVALID_CHANGE_MESSAGE, NOTHING_TO_CHANGE_MESSAGE, SCENARIO_NAME_TAKEN_MESSAGE, SaleValue,
    Scenario, ScenarioChange, ScenarioChangeId, ScenarioChanges, ScenarioDescription,
    ScenarioField, ScenarioId, ScenarioOutcome, ScenarioValue, UNKNOWN_SCENARIO_CHANGE_MESSAGE,
};
pub use domain::scenario_figures::{
    Compared, FiguresOfTheFirstYear, LowestCash, SENSITIVITY_PERCENTAGES, SalesAt,
    ScenarioComparison, Sensitivity,
};
pub use domain::staff::{
    STAFF_AMOUNT_MESSAGE, STAFF_NAME_TAKEN_MESSAGE, StaffField, StaffMember,
    StaffMemberDescription, StaffMemberId, StaffOutcome,
};
pub use domain::vat::{
    VAT_RATE_MESSAGE, VatOfTheMonth, VatPeriod, default_purchases_vat_rate, default_vat_rate,
    is_a_vat_rate, vat_of_the_months, vat_on,
};
