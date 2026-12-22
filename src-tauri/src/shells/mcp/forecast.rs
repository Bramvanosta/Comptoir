//! The reading tools of the forecast (CPT-27.17), each named after the command of its screen of
//! Prévisionnel and calling the same operation (CPT-27.21 to CPT-27.24, CPT-27.32), in its
//! `*_with_exact_inner` form where it writes figures Comptoir computes: every figure, tone and
//! sentence as the screen shows it, and under `exact` the exact value of each figure computed.
//! Each takes the scenario its command takes, the base when it is left out. The lists answer by
//! page, fifty or the size asked, with `after` and `next`. Comptoir computes every figure: the
//! assistant reads them and adds up none itself (decisions.md, "The forecast, redrawn from a
//! spreadsheet", 21). They write nothing; the writing tools are CPT-27.34's.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{
    IdInput, answer_of, input_of, input_schema_of, page_of_size, page_size_of, refused,
};
use super::server::{ComptoirMcp, NoInput};
use crate::commands::{
    list_forecast_charges_with_exact_inner, list_forecast_sales_with_exact_inner,
    list_investments_with_exact_inner, list_scenarios_inner, read_calendar_inner,
    read_financing_with_exact_inner, read_forecast_cash_with_exact_inner,
    read_forecast_charge_inner, read_forecast_inner, read_forecast_sale_with_exact_inner,
    read_forecast_summary_with_exact_inner, read_forecast_three_years_with_exact_inner,
    read_forecast_year_with_exact_inner, read_investment_with_exact_inner,
    read_loan_with_exact_inner, read_scenario_with_exact_inner, read_sensitivity_with_exact_inner,
    read_staff_member_with_exact_inner,
};
use crate::contract::{
    ExactListedInvestment, ExactListedSale, ForecastToolbar, InvestmentRow, ListedForecastSale,
    Ratio, ScenarioTab, WithExact, present,
};

/// The scenario a figure is read in, the base when it is left out.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ScenarioInput {
    /// The identifier of a scenario, as `list_scenarios` gives it; left out, the base scenario,
    /// the forecast as the person wrote it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub scenario: Option<Uuid>,
}

/// One object of the forecast, by its identifier, read in a scenario.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ObjectInAScenarioInput {
    /// The identifier, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The identifier of a scenario, as `list_scenarios` gives it; left out, the base scenario.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub scenario: Option<Uuid>,
}

/// A page of a list of the forecast, read in a scenario.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastPageInput {
    /// The identifier of a scenario, as `list_scenarios` gives it; left out, the base scenario.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub scenario: Option<Uuid>,
    /// The mark of the next page, as the previous page gave it in `next`; left out for the first
    /// page.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub after: Option<String>,
    /// How many objects a page holds, from 1 to 50; left out, 50.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "u32", range(min = 1, max = 50))]
    pub page_size: Option<u32>,
}

/// A page of the scenarios.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ScenariosPageInput {
    /// The mark of the next page, as the previous page gave it in `next`; left out for the first
    /// page.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub after: Option<String>,
    /// How many scenarios a page holds, from 1 to 50; left out, 50.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "u32", range(min = 1, max = 50))]
    pub page_size: Option<u32>,
}

/// The turnover of the first year, exact.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TurnoverExact {
    turnover: Ratio,
}

/// A page of the sales, the toolbar's subtitle and the turnover of the first year exact.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SalesPage {
    toolbar_subtitle: String,
    sales: Vec<WithExact<ListedForecastSale, ExactListedSale>>,
    next: Option<String>,
    exact: TurnoverExact,
}

/// The amounts of the investments added, exact.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InvestmentsExact {
    kept: Ratio,
    low: Ratio,
    high: Ratio,
}

/// A page of the investments, with what the list says of them all.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InvestmentsPage {
    toolbar_subtitle: String,
    title: String,
    subtitle: String,
    rows: Vec<WithExact<InvestmentRow, ExactListedInvestment>>,
    next: Option<String>,
    exact: InvestmentsExact,
}

/// A page of the scenarios, with the toolbar.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScenariosPage {
    toolbar: ForecastToolbar,
    scenarios: Vec<ScenarioTab>,
    next: Option<String>,
}

impl ComptoirMcp {
    /// The router of the reading tools of the forecast.
    pub(super) fn forecast_tools() -> ToolRouter<Self> {
        Self::forecast_router()
    }
}

/// The ports of the forecast composed on the contexts of the assistant, `$ports` bound to them
/// for `$body`, as the commands compose them on the states of the application.
macro_rules! assistant_forecast_ports {
    ($server:expr, |$ports:ident| $body:expr) => {{
        let writes = $server.forecast_contexts();
        crate::forecast_ports!(
            writes.purchasing,
            writes.recipes,
            writes.venue,
            writes.forecast,
            |$ports| $body
        )
    }};
}

#[tool_router(router = forecast_router)]
impl ComptoirMcp {
    /// `read_forecast_inner`.
    #[tool(
        name = "read_forecast",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "The forecast",
        description = "The forecast of the venue over three years, in the scenario asked (`scenario`, the base when left out). Before it is started, `state` is `not_started` and `needs` says what it needs, each need `ready` or not with what it says and what gives it, as Prévisionnel shows it: tell the person what is missing, and that they start the forecast in the application. Once started, `state` is `started` with its settings, each as its field holds it (exact) and written: its first month, the contribution rate and its base, the net pay aimed for, the person's hours of each month, the change of the sales of years 2 and 3, the own contribution, and what is still missing (`missing`). Read only.",
        annotations(
            title = "The forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_inner(&ports, input.scenario).await
        }))
    }

    /// `read_calendar_inner`.
    #[tool(
        name = "read_calendar",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "The calendar of the forecast",
        description = "The calendar of the first year of the forecast, in the scenario asked (`scenario`, the base when left out): each month (`2027-01`, an example) with its days open as typed, half days counted, and its season (`winter`, `summer`, `null` for a month closed), and what the year counts (`daysSaid`, `closedSaid`). The days open and the season set how much each sale sells in a month. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "The calendar of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_calendar(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_calendar_inner(&ports, input.scenario).await
        }))
    }

    /// `list_forecast_sales_with_exact_inner`, by page.
    #[tool(
        name = "list_forecast_sales",
        input_schema = input_schema_of::<ForecastPageInput>(),
        title = "Sales of the forecast",
        description = "The sales of the forecast in their order, in the scenario asked (`scenario`, the base when left out), fifty a page or `pageSize`: each with its name, its way (`visitors_and_basket`, `by_market`, `gathering`, `amount_over_the_year`), its subtitle, its tag (`Coût incomplet` in the `warn` tone when its cost leaves something out) and its turnover over the first year to the euro; `toolbarSubtitle` says the turnover of the first year. `exact` gives each turnover as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `read_forecast_sale` reads one. `next` is the mark of the next page, null on the last: give it as `after`. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Sales of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_forecast_sales(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ForecastPageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = assistant_forecast_ports!(self, |ports| {
            list_forecast_sales_with_exact_inner(&ports, input.scenario).await
        });
        answer_of(listed.and_then(|listed| {
            let size = page_size_of(input.page_size)?;
            let sales = (listed.shown.sales.into_iter())
                .zip(listed.exact.sales)
                .map(|(shown, exact)| WithExact { shown, exact })
                .collect();
            let (sales, next) = page_of_size(sales, input.after.as_deref(), size)?;
            Ok(SalesPage {
                toolbar_subtitle: listed.shown.toolbar_subtitle,
                sales,
                next,
                exact: TurnoverExact {
                    turnover: listed.exact.turnover,
                },
            })
        }))
    }

    /// `read_forecast_sale_with_exact_inner`.
    #[tool(
        name = "read_forecast_sale",
        input_schema = input_schema_of::<ObjectInAScenarioInput>(),
        title = "A sale of the forecast",
        description = "One sale of the forecast (`id`), in the scenario asked (`scenario`, the base when left out), as its inspector on Ventes shows it: its name, its channel, its source and its note, last year's figure, its turnover over the first year at the cent, its way (`way`) with each value as its field holds it (exact) and the lines Comptoir computes from the recipes and the prices of its channel (a basket or the pieces of a market, line by line, each with its cost; a gathering's formula; an amount's cost rate), and what its cost misses (`missing`). `exact` gives the turnover, the unit (what a basket, a market, a person of a gathering or an amount brings and costs, its working time in minutes, its cost rate in percent) and each line by its `id`, what it brings and costs for its quantity, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Read only.",
        annotations(
            title = "A sale of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_sale(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ObjectInAScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_sale_with_exact_inner(&ports, input.id, input.scenario).await
        }))
    }

    /// `list_forecast_charges_with_exact_inner`.
    #[tool(
        name = "list_forecast_charges",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "Charges of the forecast",
        description = "The charges of the forecast, in the scenario asked (`scenario`, the base when left out), whole, in the sections of Charges: those of each month (`eachMonth`) with their dated changes, those of each year paid in their month (`eachYear`), the person (`you`: the contribution rate, the net pay aimed for, their hours), the staff and the helpers of the gatherings (`staff`), the shares of sales (`sharesOfSales`) and the start (`start`); each row with its title, its source, its range and its amount kept to the euro, in the `warn` tone while it is to estimate. `toolbarSubtitle` says what the first year pays, start aside. `exact` gives that amount, each charge by its `id` (its amount kept, or its rate in percent for a share of sales), the person's hours of a month on average and each person of the staff (hourly cost, cost over the first year), as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `read_forecast_charge` and `read_staff_member` read one. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Charges of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_forecast_charges(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            list_forecast_charges_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `read_forecast_charge_inner`.
    #[tool(
        name = "read_forecast_charge",
        input_schema = input_schema_of::<ObjectInAScenarioInput>(),
        title = "A charge of the forecast",
        description = "One charge of the forecast (`id`, as `list_forecast_charges` gives it), in the scenario asked (`scenario`, the base when left out), as its inspector shows it: its kind (`kind`, of each month with its low, kept and high amounts and its dated changes from a month; of each year with its month and whether it is a tax; a share of sales with its rate and the sales it is taken on; of the start with whether it is a charge of the first year), its source and its note. Each value is as its field holds it, exact. Read only.",
        annotations(
            title = "A charge of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ObjectInAScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_charge_inner(&ports, input.id, input.scenario).await
        }))
    }

    /// `read_staff_member_with_exact_inner`.
    #[tool(
        name = "read_staff_member",
        input_schema = input_schema_of::<ObjectInAScenarioInput>(),
        title = "A person of the staff",
        description = "One person of the staff of the forecast paid by the hour (`id`, as `list_forecast_charges` gives it in `staff`), in the scenario asked (`scenario`, the base when left out): their hourly cost with its contributions and their hours of each month, as their fields hold them, and their year (`year`) to the euro. `exact` gives their hours over the year and what they cost as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Read only.",
        annotations(
            title = "A person of the staff",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_staff_member(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ObjectInAScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_staff_member_with_exact_inner(&ports, input.id, input.scenario).await
        }))
    }

    /// `list_investments_with_exact_inner`, by page.
    #[tool(
        name = "list_investments",
        input_schema = input_schema_of::<ForecastPageInput>(),
        title = "Investments of the forecast",
        description = "The investments of the forecast in their order, in the scenario asked (`scenario`, the base when left out), fifty a page or `pageSize`: each with its name, its category and its source, its range and its amount kept to the euro (`warn` while it is to estimate), and its depreciation; `toolbarSubtitle` says the amounts kept, low and high added. `exact` gives each amount kept, and those added, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `read_investment` reads one. `next` is the mark of the next page, null on the last: give it as `after`. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Investments of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_investments(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ForecastPageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = assistant_forecast_ports!(self, |ports| {
            list_investments_with_exact_inner(&ports, input.scenario).await
        });
        answer_of(listed.and_then(|listed| {
            let size = page_size_of(input.page_size)?;
            let rows = (listed.shown.rows.into_iter())
                .zip(listed.exact.investments)
                .map(|(shown, exact)| WithExact { shown, exact })
                .collect();
            let (rows, next) = page_of_size(rows, input.after.as_deref(), size)?;
            Ok(InvestmentsPage {
                toolbar_subtitle: listed.shown.toolbar_subtitle,
                title: listed.shown.title,
                subtitle: listed.shown.subtitle,
                rows,
                next,
                exact: InvestmentsExact {
                    kept: listed.exact.kept,
                    low: listed.exact.low,
                    high: listed.exact.high,
                },
            })
        }))
    }

    /// `read_investment_with_exact_inner`.
    #[tool(
        name = "read_investment",
        input_schema = input_schema_of::<ObjectInAScenarioInput>(),
        title = "An investment of the forecast",
        description = "One investment of the forecast (`id`, as `list_investments` gives it), in the scenario asked (`scenario`, the base when left out), as its inspector shows it: its name and its category, its low, kept and high amounts as their fields hold them, its source, its years of depreciation and what it depreciates a year to the euro (`perYear`, null when it is not depreciated), and its note. `exact` gives the depreciation a year as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Read only.",
        annotations(
            title = "An investment of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_investment(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ObjectInAScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_investment_with_exact_inner(&ports, input.id, input.scenario).await
        }))
    }

    /// `read_financing_with_exact_inner`.
    #[tool(
        name = "read_financing",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "Financing of the forecast",
        description = "The financing of the forecast, in the scenario asked (`scenario`, the base when left out), as Financement shows it: what pays the start (`whatPays`: the own contribution, each loan with its rate, its duration and its payment, each aid with its month), each aid's values as its fields hold them (`aids`), and the start (`start`: the own contribution and the loans, the investments and the start taken, what is left on the account at the start, and each aid paid in its month); `toolbarSubtitle` says the needs at the start. Amounts are to the euro. `exact` gives the needs, the own contribution, each loan and aid by its `id` with the payment of a month of a loan, each line of the start with its sign as written, what is left and each aid, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `read_loan` reads one loan. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Financing of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_financing(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_financing_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `read_loan_with_exact_inner`.
    #[tool(
        name = "read_loan",
        input_schema = input_schema_of::<ObjectInAScenarioInput>(),
        title = "A loan of the forecast",
        description = "One loan of the forecast (`id`, as `read_financing` gives it), in the scenario asked (`scenario`, the base when left out), as its inspector shows it: its amount and its yearly rate as their fields hold them, its months and its deferral, its payment of a month from its first month (`payment`) and its interest over its duration (`interest`), its source and its note. `exact` gives the payment and the interest as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. An aid is refused `unknown_financing`: `read_financing` gives it. Read only.",
        annotations(
            title = "A loan of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_loan(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ObjectInAScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_loan_with_exact_inner(&ports, input.id, input.scenario).await
        }))
    }

    /// `read_forecast_summary_with_exact_inner`.
    #[tool(
        name = "read_forecast_summary",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "Summary of the forecast",
        description = "The summary of the first year of the forecast, in the scenario asked (`scenario`, the base when left out), as Synthèse shows it: the first year as a statement from the turnover to what is left (`statement`), the break-even with its sentence (`breakEven`), each sale's turnover, variable costs and margin rate (`sales`), what is left a month against the net pay aimed for and the target hourly rate (`whatIsLeft`), the busiest month against the person's hours, what the forecast rests on (`restsOn`), and with a cost missing the callout that says what is missing and what to do (`incomplete`), every figure then said `au moins` or `au plus` in the `warn` tone. Amounts are to the euro. `exact` gives each line of the statement by its `label` with its sign as written, the turnover of the break-even without pay and with the pay aimed for, each sale by its `id`, and what is left a month and an hour, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Summary of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_summary(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_summary_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `read_forecast_year_with_exact_inner`.
    #[tool(
        name = "read_forecast_year",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "The first year month by month",
        description = "The first year of the forecast month by month, in the scenario asked (`scenario`, the base when left out), as L'année shows it: its calendar, and a table (`table`) whose columns are the twelve months and whose rows are each sale, the turnover, the variable costs, the staff, the charges and the depreciation, the contributions and what is left, each cell to the euro, `–` for nothing. `exact.rows` gives each row by its `label`, each of its cells in the order of the columns as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, a cost below zero as written. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "The first year month by month",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_year(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_year_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `read_forecast_cash_with_exact_inner`.
    #[tool(
        name = "read_forecast_cash",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "The cash plan of the first year",
        description = "The cash plan of the first year, in the scenario asked (`scenario`, the base when left out), as Trésorerie shows it: the account's lowest point said first (`callout`, in the `bad` tone when it falls under zero), and a table (`table`) whose columns are the twelve months and whose rows are the account at the beginning of the month, the start, the aids, the sales cashed, what goes out and the account at the end of the month, each cell to the euro. `exact` gives the lowest point (`lowest`: its month and the account at its end) and each row by its `label`, each cell in the order of the columns, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "The cash plan of the first year",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_cash(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_cash_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `read_forecast_three_years_with_exact_inner`.
    #[tool(
        name = "read_forecast_three_years",
        input_schema = input_schema_of::<ScenarioInput>(),
        title = "The forecast over three years",
        description = "The three years of the forecast, in the scenario asked (`scenario`, the base when left out), as Sur 3 ans shows them: what changes over them (`whatChanges`: the first month, the change of the sales of years 2 and 3 on the year before, the dated changes of the charges), and a table (`table`) whose columns are the three years and whose rows are the turnover, the costs, the charges, the depreciation, the interest, the contributions, what is left, a month against the pay aimed for, and the account at the end of each year, each cell to the euro. `exact.rows` gives each row by its `label`, each cell in the order of the columns, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "The forecast over three years",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_forecast_three_years(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_forecast_three_years_with_exact_inner(&ports, input.scenario).await
        }))
    }

    /// `list_scenarios_inner`, by page.
    #[tool(
        name = "list_scenarios",
        input_schema = input_schema_of::<ScenariosPageInput>(),
        title = "Scenarios of the forecast",
        description = "The scenarios of the forecast beside the base, in the order they were created, fifty a page or `pageSize`, each by its `id` and its name; `toolbar` says how many there are. A scenario is a copy of the forecast with what it changes: give its `id` as `scenario` to the other reading tools to read the forecast in it, or to `read_scenario` to compare it with the base. `next` is the mark of the next page, null on the last: give it as `after`. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "Scenarios of the forecast",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_scenarios(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenariosPageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = assistant_forecast_ports!(self, |ports| list_scenarios_inner(&ports).await);
        answer_of(listed.and_then(|listed| {
            let size = page_size_of(input.page_size)?;
            let (scenarios, next) = page_of_size(listed.scenarios, input.after.as_deref(), size)?;
            Ok(ScenariosPage {
                toolbar: listed.toolbar,
                scenarios,
                next,
            })
        }))
    }

    /// `read_scenario_with_exact_inner`.
    #[tool(
        name = "read_scenario",
        input_schema = input_schema_of::<IdInput>(),
        title = "A scenario compared with the base",
        description = "One scenario (`id`, as `list_scenarios` gives it), as Scénarios shows it: what it changes (`changes`, each change with the base's value and the one it sets, in the `good` tone when it is better for the person and `bad` when worse), its comparison with the base on the first year (`comparison`: the turnover, the variable costs, the contributions, what is left a month and the lowest cash, each for the base, the scenario and their difference), and its inspector, what it leaves a month against its pay aimed for and its lowest cash. Amounts are to the euro. `exact` gives each row of the comparison by its `label` (the base, the scenario and the difference), what is left a month and the lowest cash with its month, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Refused `unknown_scenario` for an identifier no scenario has. Read only.",
        annotations(
            title = "A scenario compared with the base",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_scenario(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_scenario_with_exact_inner(&ports, input.id).await
        }))
    }

    /// `read_sensitivity_with_exact_inner`.
    #[tool(
        name = "read_sensitivity",
        input_schema = input_schema_of::<NoInput>(),
        title = "What the forecast becomes if sales vary",
        description = "What the pay and the cash of the first year become when the sales of the base vary, as Scénarios shows it: a table (`table`) whose rows are the sales at − 20 %, − 10 %, the base, + 10 % and + 20 %, and whose columns are the turnover, the pay a month and the lowest cash, each to the euro, and what varies (`text`): visitors, volumes, participants and amounts together, the charges the same. `exact.rows` gives each row by its `label`, each cell in the order of the columns, as exact numbers, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Refused `no_forecast` before the forecast is started. Read only.",
        annotations(
            title = "What the forecast becomes if sales vary",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_sensitivity(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(refusal) = input_of::<NoInput>(arguments) {
            return refused(&refusal);
        }
        answer_of(assistant_forecast_ports!(self, |ports| {
            read_sensitivity_with_exact_inner(&ports).await
        }))
    }
}
