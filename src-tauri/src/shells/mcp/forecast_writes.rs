//! The writing tools of the forecast (CPT-27.34), one per operation of the screens of Prévisionnel
//! that writes, each named after its command and calling the same operation (CPT-27.21, CPT-27.22,
//! CPT-27.32, CPT-27.24, and the spread of last year of CPT-27.11) on the forecast the assistant
//! writes (`ComptoirMcp::forecast_contexts`): every write is applied at once, journaled with the
//! name the client declared, undone from Activité, and answered as the command answers it. What a
//! person types is taken as the text the field takes, which the operation reads as it reads what
//! the window sends. A deletion or a removal is asked as a request to validate, by the tools of
//! `forecast_requests.rs`.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::Deserialize;
use uuid::Uuid;

use super::answers::{IdInput, answer_of, input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::commands::{
    add_aid_inner, add_charge_change_inner, add_forecast_charge_inner, add_forecast_sale_inner,
    add_investment_inner, add_loan_inner, add_scenario_change_inner, add_staff_member_inner,
    change_aid_inner, change_calendar_month_inner, change_forecast_charge_inner,
    change_forecast_inner, change_forecast_sale_inner, change_investment_inner, change_loan_inner,
    change_own_contribution_inner, change_staff_member_inner, create_scenario_inner,
    rename_scenario_inner, start_forecast_inner, switch_forecast_market_inner,
    take_last_year_spread_inner,
};
use crate::contract::{
    AidAddition, AidChangeGiven, CalendarMonthChange, DatedChangeGiven, ForecastChangeGiven,
    ForecastChargeAddition, ForecastChargeChange, ForecastSaleAddition, ForecastSaleChange,
    InvestmentAddition, InvestmentChangeGiven, LoanAddition, LoanChangeGiven, MarketForecastKey,
    ScenarioChangeGiven, SeasonKey, StaffMemberAddition, StaffMemberChangeGiven, present,
};

/// The month the forecast starts from.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct StartInput {
    /// The first month of the forecast, such as `2027-01`; left out, January after today at the
    /// venue.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub first_month: Option<String>,
}

/// One object of the forecast and what changes it: only the fields given in `change` change.
macro_rules! change_input {
    ($name:ident, $change:ty, $of:literal) => {
        #[doc = concat!("The ", $of, " and what changes it: only the fields given in `change` change.")]
        #[derive(Debug, Deserialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        #[schemars(crate = "rmcp::schemars")]
        pub struct $name {
            #[doc = concat!("The identifier of the ", $of, ", as a reading tool gave it.")]
            #[schemars(with = "String", extend("format" = "uuid"))]
            pub id: Uuid,
            pub change: $change,
        }
    };
}

change_input!(SaleChangeInput, ForecastSaleChange, "sale");
change_input!(ChargeChangeInput, ForecastChargeChange, "charge");
change_input!(
    StaffMemberChangeInput,
    StaffMemberChangeGiven,
    "person of the staff"
);
change_input!(InvestmentChangeInput, InvestmentChangeGiven, "investment");
change_input!(LoanChangeInput, LoanChangeGiven, "loan");
change_input!(AidChangeInput, AidChangeGiven, "aid");

/// A sale by market switched between its pieces and one amount a market.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct MarketSwitchInput {
    /// The identifier of the sale by market, as `list_forecast_sales` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// `product_by_product`, its pieces one product at a time, or `one_amount`, one amount a
    /// market.
    pub to: MarketForecastKey,
}

/// A month of the calendar of the first year changed.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct CalendarMonthInput {
    /// The month, as `read_calendar` gives it, such as `2027-08`.
    pub month: String,
    /// Its days open, half days counted, as a decimal text such as `21` or `20,5`; `0` closes it.
    pub days: String,
    /// Its season, `winter` or `summer`, which sets how many visitors and people a sale counts;
    /// `null` for a month closed.
    pub season: Option<SeasonKey>,
}

/// A dated change added to a charge of each month.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChargeChangeAdditionInput {
    /// The identifier of the charge of each month, as `list_forecast_charges` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub charge_id: Uuid,
    /// The month the new amount counts from, such as `2029-01`, within the three years.
    pub from: String,
    /// The amount a month from then, in euros, as a decimal text such as `1300`.
    pub amount: String,
}

/// The own contribution changed.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OwnContributionInput {
    /// What the person puts in at the start, in euros, as a decimal text such as `8000`.
    pub amount: String,
}

/// A scenario created.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ScenarioCreationInput {
    /// Its name, such as `Prudent`, unique among the scenarios.
    pub name: String,
}

/// A scenario renamed.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ScenarioRenamingInput {
    /// The identifier of the scenario, as `list_scenarios` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its new name, unique among the scenarios.
    pub name: String,
}

/// A change added to a scenario.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ScenarioChangeInput {
    /// The identifier of the scenario, as `list_scenarios` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub scenario_id: Uuid,
    pub change: ScenarioChangeGiven,
}

/// What the description of every writing tool says at its end, the same for each.
macro_rules! journaled {
    () => {
        " Applied at once and kept in the change journal with your name: the person sees it on Pr\u{E9}visionnel and undoes it from Activit\u{E9}. Each value is the text its field takes, as the topic `forecast` of the guide says; a value the rules refuse writes nothing and is refused with its kind and its field."
    };
}

impl ComptoirMcp {
    /// The router of the writing tools of the forecast.
    pub(super) fn forecast_writing_tools() -> ToolRouter<Self> {
        Self::forecast_writing_router()
    }
}

#[tool_router(router = forecast_writing_router)]
impl ComptoirMcp {
    /// `start_forecast_inner`.
    #[tool(
        name = "start_forecast",
        input_schema = input_schema_of::<StartInput>(),
        title = "Start the forecast",
        description = concat!("Starts the forecast of the venue from its first month (`firstMonth`, such as `2027-01`), January after today at the venue when it is left out, with the days of each month proposed Monday to Friday and the fixed charges of the venue proposed as its charges. A station keeps one forecast: refused `forecast_already_started` once it is. Answers the forecast as `read_forecast` gives it.", journaled!()),
        annotations(
            title = "Start the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn start_forecast(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: StartInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            start_forecast_inner(&ports, input.first_month).await
        }))
    }

    /// `change_forecast_inner`.
    #[tool(
        name = "change_forecast",
        input_schema = input_schema_of::<ForecastChangeGiven>(),
        title = "Change the settings of the forecast",
        description = concat!("Changes the settings given of the forecast, the others kept: its first month (`2027-01`), the contribution rate in percent and its base (`turnover` or `result`), the net pay aimed for a month, the person's hours of each month (twelve texts from the first month), the change of the sales of years 2 and 3 in percent (`-5`, `8`), the own contribution, at a venue subject to VAT the rate of VAT of the purchases and how often it is paid (`month` or `quarter`), and the presentation and the four facts of the project the dossier writes (`activity`, `place`, `opening`, `status`), an empty text taking one away. A rate, the pay or the hours given `null` are taken away. Answers the forecast as `read_forecast` gives it.", journaled!()),
        annotations(
            title = "Change the settings of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_forecast(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let change: ForecastChangeGiven = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_forecast_inner(&ports, change).await
        }))
    }

    /// `add_forecast_sale_inner`.
    #[tool(
        name = "add_forecast_sale",
        input_schema = input_schema_of::<ForecastSaleAddition>(),
        title = "Add a sale to the forecast",
        description = concat!("Adds a sale to the forecast after the others: its name, unique among the sales, its channel (`channelId`, as `list_channels` gives it), its way (`way`, told apart by `kind`: `visitors_and_basket`, visitors a day in winter and in summer and the products of the basket with their quantity a visitor; `by_market`, the pieces of each product a market or one amount a market with its cost rate, the placement and the markets of each month; `gathering`, the price a person, the people in winter and in summer, the formula, a recipe, the dates of each month, the hours a date and a helper; `amount_over_the_year`, the amount, its share of each month in percent and the hours for 100 euros), its source (`measured`, `contract`, `quote`, `survey`, `estimated`, `to_estimate`), its note and what it sold last year. The values of the months are twelve texts from the first month. Answers the sales listed again and its inspector, as `read_forecast_sale` gives it without `exact`.", journaled!()),
        annotations(
            title = "Add a sale to the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_forecast_sale(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: ForecastSaleAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_forecast_sale_inner(&ports, addition).await
        }))
    }

    /// `change_forecast_sale_inner`.
    #[tool(
        name = "change_forecast_sale",
        input_schema = input_schema_of::<SaleChangeInput>(),
        title = "Change a sale of the forecast",
        description = concat!("Changes the fields given in `change` of a sale of the forecast (`id`), the others kept: its name, its channel, its way given whole, as `add_forecast_sale` takes it, its source, its note and what it sold last year, `null` taking the note or last year away. A line of a basket or the pieces of a product keep their `id` when it is given again. Answers the sales listed again and its inspector.", journaled!()),
        annotations(
            title = "Change a sale of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_forecast_sale(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SaleChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_forecast_sale_inner(&ports, input.id, input.change).await
        }))
    }

    /// `switch_forecast_market_inner`.
    #[tool(
        name = "switch_forecast_market",
        input_schema = input_schema_of::<MarketSwitchInput>(),
        title = "Switch a market between its pieces and one amount",
        description = concat!("Switches a sale by market (`id`) to its pieces one product at a time (`product_by_product`) or to one amount a market (`one_amount`), as Ventes does: one amount takes the turnover and the cost rate of its pieces, its pieces come back as they were. Answers the sales listed again and its inspector.", journaled!()),
        annotations(
            title = "Switch a market between its pieces and one amount",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn switch_forecast_market(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: MarketSwitchInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            switch_forecast_market_inner(&ports, input.id, input.to).await
        }))
    }

    /// `take_last_year_spread_inner`.
    #[tool(
        name = "take_last_year_spread",
        input_schema = input_schema_of::<IdInput>(),
        title = "Spread an amount as last year",
        description = concat!("Gives a sale of an amount over the year (`id`) the shares of each month of last year, which it keeps, as \"Reprendre\" does on Ventes; refused when it keeps none. Answers the sales listed again and its inspector.", journaled!()),
        annotations(
            title = "Spread an amount as last year",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn take_last_year_spread(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            take_last_year_spread_inner(&ports, input.id).await
        }))
    }

    /// `change_calendar_month_inner`.
    #[tool(
        name = "change_calendar_month",
        input_schema = input_schema_of::<CalendarMonthInput>(),
        title = "Change a month of the calendar",
        description = concat!("Changes the days open (`days`, half days counted, `0` to close it) and the season (`winter`, `summer`, `null` for a month closed) of one month of the first year (`month`, such as `2027-08`). Answers the calendar as `read_calendar` gives it.", journaled!()),
        annotations(
            title = "Change a month of the calendar",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_calendar_month(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: CalendarMonthInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = CalendarMonthChange {
            days: input.days,
            season: input.season,
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_calendar_month_inner(&ports, input.month, change).await
        }))
    }

    /// `add_forecast_charge_inner`.
    #[tool(
        name = "add_forecast_charge",
        input_schema = input_schema_of::<ForecastChargeAddition>(),
        title = "Add a charge to the forecast",
        description = concat!("Adds a charge to the forecast: its name, its kind (`kind`, told apart by `kind`: `each_month`, its low, kept and high amounts a month; `each_year`, its amounts, its month from 1 and whether it is a tax; `share_of_sales`, its rate in percent and the sales it is taken on, `every` or those `named`; `start`, its amount and whether it is a charge of the first year), its source, its note and its rate of VAT in percent, 20 when `null`. Answers the charges listed again and its inspector, as `read_forecast_charge` gives it.", journaled!()),
        annotations(
            title = "Add a charge to the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_forecast_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: ForecastChargeAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_forecast_charge_inner(&ports, addition).await
        }))
    }

    /// `change_forecast_charge_inner`.
    #[tool(
        name = "change_forecast_charge",
        input_schema = input_schema_of::<ChargeChangeInput>(),
        title = "Change a charge of the forecast",
        description = concat!("Changes the fields given in `change` of a charge of the forecast (`id`), the others kept: its name, its kind given whole as `add_forecast_charge` takes it (a charge of each month keeps its dated changes), its source, its note (`null` takes it away) and its rate of VAT. Answers the charges listed again and its inspector.", journaled!()),
        annotations(
            title = "Change a charge of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_forecast_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChargeChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_forecast_charge_inner(&ports, input.id, input.change).await
        }))
    }

    /// `add_charge_change_inner`.
    #[tool(
        name = "add_charge_change",
        input_schema = input_schema_of::<ChargeChangeAdditionInput>(),
        title = "Add a dated change to a charge",
        description = concat!("Adds to a charge of each month (`chargeId`) a new amount a month from a month of the three years (`from`, such as `2029-01`), as \"Ajouter une évolution\" does on Charges. Answers the charges listed again and its inspector.", journaled!()),
        annotations(
            title = "Add a dated change to a charge",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_charge_change(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChargeChangeAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = DatedChangeGiven {
            from: input.from,
            amount: input.amount,
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_charge_change_inner(&ports, input.charge_id, change).await
        }))
    }

    /// `add_staff_member_inner`.
    #[tool(
        name = "add_staff_member",
        input_schema = input_schema_of::<StaffMemberAddition>(),
        title = "Add a person to the staff",
        description = concat!("Adds a person of the staff paid by the hour: their name, their description, their hourly cost with its contributions in euros, their hours of each month (twelve texts from the first month), their source and their note. Answers the charges listed again and the person, as `read_staff_member` gives them without `exact`.", journaled!()),
        annotations(
            title = "Add a person to the staff",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_staff_member(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: StaffMemberAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_staff_member_inner(&ports, addition).await
        }))
    }

    /// `change_staff_member_inner`.
    #[tool(
        name = "change_staff_member",
        input_schema = input_schema_of::<StaffMemberChangeInput>(),
        title = "Change a person of the staff",
        description = concat!("Changes the fields given in `change` of a person of the staff (`id`), the others kept: their name, their description and their note (`null` takes either away), their hourly cost, their hours of each month given whole, and their source. Answers the charges listed again and the person.", journaled!()),
        annotations(
            title = "Change a person of the staff",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_staff_member(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: StaffMemberChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_staff_member_inner(&ports, input.id, input.change).await
        }))
    }

    /// `add_investment_inner`.
    #[tool(
        name = "add_investment",
        input_schema = input_schema_of::<InvestmentAddition>(),
        title = "Add an investment to the forecast",
        description = concat!("Adds an investment: its name, its category, its low, kept and high amounts in euros, its source, its note, the years it is depreciated over (`null` for none) and its rate of VAT in percent, 20 when `null`. Answers the investments listed again and its inspector, as `read_investment` gives it without `exact`.", journaled!()),
        annotations(
            title = "Add an investment to the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_investment(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: InvestmentAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_investment_inner(&ports, addition).await
        }))
    }

    /// `change_investment_inner`.
    #[tool(
        name = "change_investment",
        input_schema = input_schema_of::<InvestmentChangeInput>(),
        title = "Change an investment of the forecast",
        description = concat!("Changes the fields given in `change` of an investment (`id`), the others kept: its name, its category, its amounts, its source, its note (`null` takes it away), its years of depreciation (`null` for none) and its rate of VAT. Answers the investments listed again and its inspector.", journaled!()),
        annotations(
            title = "Change an investment of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_investment(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: InvestmentChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_investment_inner(&ports, input.id, input.change).await
        }))
    }

    /// `change_own_contribution_inner`.
    #[tool(
        name = "change_own_contribution",
        input_schema = input_schema_of::<OwnContributionInput>(),
        title = "Change the own contribution",
        description = concat!("Changes what the person puts in at the start (`amount`, in euros). Answers the financing as `read_financing` gives it without `exact`.", journaled!()),
        annotations(
            title = "Change the own contribution",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_own_contribution(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OwnContributionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_own_contribution_inner(&ports, input.amount).await
        }))
    }

    /// `add_loan_inner`.
    #[tool(
        name = "add_loan",
        input_schema = input_schema_of::<LoanAddition>(),
        title = "Add a loan to the forecast",
        description = concat!("Adds a loan: its name, its amount in euros, its yearly rate in percent (`4`, `0` for none), its duration and its deferral in months (no interest during a deferral), its source and its note. Answers the financing and the loan, as `read_loan` gives it without `exact`.", journaled!()),
        annotations(
            title = "Add a loan to the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_loan(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: LoanAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_loan_inner(&ports, addition).await
        }))
    }

    /// `change_loan_inner`.
    #[tool(
        name = "change_loan",
        input_schema = input_schema_of::<LoanChangeInput>(),
        title = "Change a loan of the forecast",
        description = concat!("Changes the fields given in `change` of a loan (`id`, as `read_financing` gives it), the others kept: its name, its amount, its yearly rate, its months, its deferral in months, its source and its note (`null` takes it away). An aid is refused `unknown_financing`: `change_aid` changes it. Answers the financing and the loan.", journaled!()),
        annotations(
            title = "Change a loan of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_loan(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: LoanChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_loan_inner(&ports, input.id, input.change).await
        }))
    }

    /// `add_aid_inner`.
    #[tool(
        name = "add_aid",
        input_schema = input_schema_of::<AidAddition>(),
        title = "Add an aid to the forecast",
        description = concat!("Adds an aid: its name, its amount in euros, the month it is paid in (`2027-04`), its source and its note. Answers the financing as `read_financing` gives it without `exact`.", journaled!()),
        annotations(
            title = "Add an aid to the forecast",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_aid(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let addition: AidAddition = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_aid_inner(&ports, addition).await
        }))
    }

    /// `change_aid_inner`.
    #[tool(
        name = "change_aid",
        input_schema = input_schema_of::<AidChangeInput>(),
        title = "Change an aid of the forecast",
        description = concat!("Changes the fields given in `change` of an aid (`id`, as `read_financing` gives it), the others kept: its name, its amount, its month, its source and its note (`null` takes it away). A loan is refused `unknown_financing`: `change_loan` changes it. Answers the financing.", journaled!()),
        annotations(
            title = "Change an aid of the forecast",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_aid(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: AidChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            change_aid_inner(&ports, input.id, input.change).await
        }))
    }

    /// `create_scenario_inner`.
    #[tool(
        name = "create_scenario",
        input_schema = input_schema_of::<ScenarioCreationInput>(),
        title = "Create a scenario",
        description = concat!("Creates a scenario of the forecast (`name`, unique among the scenarios), a copy of the base that changes nothing yet: `add_scenario_change` gives it what it changes. Answers the scenario as `read_scenario` gives it without `exact`.", journaled!()),
        annotations(
            title = "Create a scenario",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_scenario(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            create_scenario_inner(&ports, input.name).await
        }))
    }

    /// `rename_scenario_inner`.
    #[tool(
        name = "rename_scenario",
        input_schema = input_schema_of::<ScenarioRenamingInput>(),
        title = "Rename a scenario",
        description = concat!("Renames a scenario (`id`) to `name`, unique among the scenarios. Answers the scenario as `read_scenario` gives it without `exact`.", journaled!()),
        annotations(
            title = "Rename a scenario",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn rename_scenario(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioRenamingInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            rename_scenario_inner(&ports, input.id, input.name).await
        }))
    }

    /// `add_scenario_change_inner`.
    #[tool(
        name = "add_scenario_change",
        input_schema = input_schema_of::<ScenarioChangeInput>(),
        title = "Add a change to a scenario",
        description = concat!("Adds to a scenario (`scenarioId`) what it changes of the base (`change`, told apart by `of`): `every_sale`, a percentage of every sale (`80` for 80 %); `sale`, one value of one sale (`saleId`, and `value` told apart by `of`: `visitors_in_winter`, `visitors_in_summer`, `people_in_winter`, `people_in_summer` with a `number`, `basket_line` or `market_pieces` with the `lineId` of the line and a `number`, `markets` or `dates` with the twelve `months`, `amount` with an `amount`); `charge`, `investment` or `loan`, the amount kept of the object of `id`; `net_pay_aimed_for`, the pay aimed for. A value a change sets applies first, a percentage of every sale on top of it. Answers the scenario as `read_scenario` gives it without `exact`.", journaled!()),
        annotations(
            title = "Add a change to a scenario",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_scenario_change(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ScenarioChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(assistant_forecast_ports!(self, |ports| {
            add_scenario_change_inner(&ports, input.scenario_id, input.change).await
        }))
    }
}
