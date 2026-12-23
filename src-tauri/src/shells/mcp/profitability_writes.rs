//! The writing tools of M2 (CPT-14.11): the venue changed; the target hourly rate, the production
//! hours and the price of the kWh set from a day, and a value of their history corrected, its day
//! kept (CPT-16.15); a fixed charge created and renamed, an amount added to it from a day and an
//! amount corrected; an appliance created and renamed, its power and its utilisation changed, and
//! a name without an appliance linked to one; a channel created and changed; a product sold on a
//! channel, its price and its VAT rate changed, and a packaging added to it or its quantity
//! changed. Each tool converts its input and calls the same `*_inner` operation as the command of
//! the application, on the venue or the Recipes the assistant writes (`ComptoirMcp::venue`,
//! `ComptoirMcp::recipes`), so every write is journaled with the name its client declared, and a
//! value a rule refuses writes nothing and is answered as the refusal of the operation. An amount,
//! a rate, a power or a number of hours is taken as the text a person types, which the operation
//! reads as it reads what the window sends. A deletion or a removal is asked as a request to
//! validate, by the tools of `deletions.rs` (CPT-16.3, Q-209).

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::Deserialize;
use uuid::Uuid;

use super::answers::{answer_of, input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::commands::{
    add_fixed_charge_amount_inner, add_packaging_inner, change_appliance_inner,
    change_channel_inner, change_packaging_quantity_inner, change_product_vat_rate_inner,
    change_selling_price_inner, change_venue_inner, correct_fixed_charge_amount_inner,
    correct_kwh_price_inner, correct_production_hours_inner, correct_target_hourly_rate_inner,
    create_appliance_inner, create_channel_inner, create_fixed_charge_inner,
    link_name_to_appliance_inner, rename_appliance_inner, rename_fixed_charge_inner,
    sell_product_inner, set_kwh_price_inner, set_production_hours_inner,
    set_target_hourly_rate_inner,
};
use crate::contract::{
    ApplianceChange, ApplianceCreation, ApplianceRenaming, ChannelChange, ChannelCreation,
    ChargePeriod, FixedChargeAmountAddition, FixedChargeCreation, FixedChargeRenaming,
    HoursCorrection, HoursSetting, KwhPriceCorrection, KwhPriceSetting, NameLinking,
    PackagingQuantityChange, ProductKind, ProductVatRateChange, RateCorrection, RateSetting,
    SaleCreation, SellingPriceChange, SoldProduct, TypedChargeAmount, TypedPackaging, VenueChange,
    present,
};

/// A change of the venue: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct VenueChangeInput {
    /// Its name, such as `Pâtisserie exemple`, one line; a name once given is never emptied.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    /// The IANA name of its time zone, such as `Europe/Paris`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub time_zone: Option<String>,
    /// Whether it is subject to VAT.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "bool")]
    pub subject_to_vat: Option<bool>,
}

/// An amount in euros set from a day: the target hourly rate, or the price of the kWh.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct DatedAmountInput {
    /// The day it applies from, `2026-12-01` for example, or as typed in French (`1er déc. 2026`);
    /// one value per day.
    pub date: String,
    /// The amount in euros, excluding tax, above zero, as a decimal text such as `21,00`.
    pub amount: String,
}

/// The production hours set from a day.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ProductionHoursInput {
    /// The day they apply from, `2026-12-01` for example, or as typed in French; one value per day.
    pub date: String,
    /// The hours worked in the workshop a week, above zero and 168 at most, as a decimal text such
    /// as `37,5`.
    pub hours_per_week: String,
    /// The weeks worked a year, a whole number from 1 to 52, as a text such as `46`.
    pub weeks_per_year: String,
}

/// The amount in euros of a value of a history corrected, its day kept: a target hourly rate, or a
/// price of the kWh.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct AmountCorrectionInput {
    /// The identifier of the value of the history, as `read_venue` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The amount in euros, excluding tax, above zero, as a decimal text such as `21,00`.
    pub amount: String,
}

/// Production hours of the history corrected, their day kept.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ProductionHoursCorrectionInput {
    /// The identifier of the value of the history, as `read_venue` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The hours worked in the workshop a week, above zero and 168 at most, as a decimal text such
    /// as `37,5`.
    pub hours_per_week: String,
    /// The weeks worked a year, a whole number from 1 to 52, as a text such as `46`.
    pub weeks_per_year: String,
}

/// A fixed charge or an appliance renamed.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct RenamingInput {
    /// The identifier, as `read_fixed_charges` or `read_appliances` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its new name, unique among the objects of its kind, as a creation takes it.
    pub name: String,
}

/// An amount of a fixed charge corrected, its day kept.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct FixedChargeAmountCorrectionInput {
    /// The identifier of the fixed charge, as `read_fixed_charges` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub charge_id: Uuid,
    /// The identifier of the amount, as `read_fixed_charges` gave it among the amounts of the
    /// charge.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The amount in euros, excluding tax, zero or more, as a decimal text such as `100,00`.
    pub amount: String,
    pub period: ChargePeriod,
}

/// A new fixed charge with its first amount.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct FixedChargeCreationInput {
    /// Its name, such as `Loyer`, unique among the fixed charges whatever the case of its letters.
    pub name: String,
    /// Its first amount in euros, excluding tax, zero or more, as a decimal text such as `680,00`.
    pub amount: String,
    pub period: ChargePeriod,
    /// The day the amount counts from, `2026-12-01` for example, or as typed in French.
    pub date: String,
}

/// A new amount of a fixed charge from a day.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct FixedChargeAmountInput {
    /// The identifier of the fixed charge, as `read_fixed_charges` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub charge_id: Uuid,
    /// The amount in euros, excluding tax, zero or more, as a decimal text such as `100,00`.
    pub amount: String,
    pub period: ChargePeriod,
    /// The day the amount counts from, `2026-12-01` for example, or as typed in French; one amount
    /// per day.
    pub date: String,
}

/// A new appliance.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ApplianceCreationInput {
    /// Its name, such as `Four ventilé`, unique among the appliances whatever its accents and the
    /// case of its letters.
    pub name: String,
    /// Its rated power in kilowatts, above zero, as a decimal text such as `3,5`.
    pub power: String,
    /// Its utilisation in percent, above zero and 100 at most, as a decimal text such as `60`;
    /// left out for 100 %.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub utilisation: Option<String>,
}

/// A change of the power or the utilisation of an appliance: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ApplianceChangeInput {
    /// The identifier of the appliance, as `read_appliances` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its rated power in kilowatts, above zero, as a decimal text such as `6`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub power: Option<String>,
    /// Its utilisation in percent, above zero and 100 at most, as a decimal text such as `60`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub utilisation: Option<String>,
}

/// A name without an appliance linked to an appliance of the venue.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct NameLinkingInput {
    /// The name as the steps hold it, as `read_appliances` gave it in `namesWithoutAnAppliance`,
    /// whatever its accents and case.
    pub name: String,
    /// The identifier of the appliance, as `read_appliances` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub appliance_id: Uuid,
}

/// A new channel.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChannelCreationInput {
    /// Its name, such as `Commande`, unique among the channels whatever the case of its letters.
    pub name: String,
}

/// A change of a channel: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChannelChangeInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// Its name, never emptied.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    /// The VAT rate of its products in percent, 0 or more and below 100, as a decimal text such as
    /// `5,5`; an empty text empties it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub default_vat_rate: Option<String>,
    /// What the channel costs for each piece sold on it, in euros excluding tax, zero or more, as
    /// a decimal text such as `0,15`; an empty text empties it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub flat_amount_per_piece: Option<String>,
    /// The margin rate aimed at on the channel in percent, 0 or more and below 100, as a decimal
    /// text such as `35`; an empty text empties it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub target_margin_rate: Option<String>,
}

/// A product: a recipe, or an article resold as it is.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ProductInput {
    pub kind: ProductKind,
    /// The identifier of the recipe or of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
}

impl From<ProductInput> for SoldProduct {
    fn from(product: ProductInput) -> Self {
        Self {
            kind: product.kind,
            id: product.id,
        }
    }
}

/// An article given as packaging of a product, and the quantity of it a piece takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PackagingInput {
    /// The identifier of an article of the type `packaging`, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The quantity of it a piece takes, in the unit the article is counted in, above zero, as a
    /// decimal text such as `1`.
    pub quantity_per_piece: String,
}

/// A product sold on a channel.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SaleInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product, counted in pieces, not yet sold on the channel.
    pub product: ProductInput,
    /// Its selling price in euros including tax, above zero, as a decimal text such as `6,60`.
    pub price: String,
    /// Its VAT rate of its own in percent, 0 or more and below 100, as a decimal text such as
    /// `10`; left out, it takes the default VAT rate of the channel.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub vat_rate: Option<String>,
    /// Its packaging, in its order; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<PackagingInput>")]
    pub packaging: Option<Vec<PackagingInput>>,
}

/// A change of the selling price of a product on a channel.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SellingPriceInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product sold on the channel.
    pub product: ProductInput,
    /// Its selling price in euros including tax, above zero, as a decimal text such as `6,60`.
    pub price: String,
}

/// A change of the VAT rate of its own of a product on a channel.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ProductVatRateInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product sold on the channel.
    pub product: ProductInput,
    /// Its VAT rate of its own in percent, 0 or more and below 100, as a decimal text such as
    /// `10`; an empty text makes it take the default VAT rate of the channel again.
    pub vat_rate: String,
}

/// A packaging of a product on a channel: its article and the quantity of it a piece takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PackagingOfASaleInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product sold on the channel.
    pub product: ProductInput,
    /// The identifier of an article of the type `packaging`, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The quantity of it a piece takes, in the unit the article is counted in, above zero, as a
    /// decimal text such as `1`.
    pub quantity_per_piece: String,
}

impl ComptoirMcp {
    /// The router of the writing tools of M2.
    pub(super) fn profitability_writing_tools() -> ToolRouter<Self> {
        Self::profitability_writing_router()
    }
}

#[tool_router(router = profitability_writing_router)]
impl ComptoirMcp {
    /// `change_venue_inner`.
    #[tool(
        name = "change_venue",
        input_schema = input_schema_of::<VenueChangeInput>(),
        title = "Change the venue",
        description = "Changes the fields given of the venue: its name (never emptied), its time zone by its IANA name, whether it is subject to VAT. Answers the venue as `read_venue` gives it in `venue`. Kept in the change journal with your name.",
        annotations(
            title = "Change the venue",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_venue(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: VenueChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = VenueChange {
            name: input.name,
            time_zone: input.time_zone,
            subject_to_vat: input.subject_to_vat,
            logo: None,
            colour: None,
        };
        answer_of(change_venue_inner(&self.venue().ports().await, change).await)
    }

    /// `set_target_hourly_rate_inner`.
    #[tool(
        name = "set_target_hourly_rate",
        input_schema = input_schema_of::<DatedAmountInput>(),
        title = "Set the target hourly rate from a day",
        description = "Sets the target hourly rate, what an hour of work is paid in euros, from a day, the days before keeping theirs: a new value in its history, one per day. Labour counts the working time of the steps at the rate of the day. Answers the settings of the work as `read_venue` gives them in `workSettings`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Set the target hourly rate from a day",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn set_target_hourly_rate(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: DatedAmountInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let setting = RateSetting {
            date: input.date,
            amount: input.amount,
        };
        answer_of(set_target_hourly_rate_inner(&self.venue().ports().await, setting).await)
    }

    /// `set_production_hours_inner`.
    #[tool(
        name = "set_production_hours",
        input_schema = input_schema_of::<ProductionHoursInput>(),
        title = "Set the production hours from a day",
        description = "Sets the production hours of the workshop from a day, the days before keeping theirs: the hours a week and the weeks worked a year, a new value in their history, one per day. The hourly cost of the workshop is the fixed charges of a month over the production hours of a month. Answers the settings of the work as `read_venue` gives them in `workSettings`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Set the production hours from a day",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn set_production_hours(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ProductionHoursInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let setting = HoursSetting {
            date: input.date,
            hours_per_week: input.hours_per_week,
            weeks_per_year: input.weeks_per_year,
        };
        answer_of(set_production_hours_inner(&self.venue().ports().await, setting).await)
    }

    /// `create_fixed_charge_inner`.
    #[tool(
        name = "create_fixed_charge",
        input_schema = input_schema_of::<FixedChargeCreationInput>(),
        title = "Create a fixed charge",
        description = "Creates a fixed charge of the venue with its first amount, in euros excluding tax for a month or a year (`period`) from a day. Answers the fixed charges as `read_fixed_charges` gives them, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Create a fixed charge",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_fixed_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: FixedChargeCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = FixedChargeCreation {
            name: input.name,
            amount: input.amount,
            period: input.period,
            date: input.date,
        };
        answer_of(create_fixed_charge_inner(&self.venue().ports().await, creation).await)
    }

    /// `add_fixed_charge_amount_inner`.
    #[tool(
        name = "add_fixed_charge_amount",
        input_schema = input_schema_of::<FixedChargeAmountInput>(),
        title = "Add an amount to a fixed charge",
        description = "Adds an amount to a fixed charge (`chargeId`), in euros excluding tax for a month or a year (`period`) from a day, the days before keeping theirs: one amount per day. Answers the fixed charges as `read_fixed_charges` gives them, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Add an amount to a fixed charge",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_fixed_charge_amount(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: FixedChargeAmountInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = FixedChargeAmountAddition {
            amount: input.amount,
            period: input.period,
            date: input.date,
        };
        let ports = self.venue().ports().await;
        answer_of(add_fixed_charge_amount_inner(&ports, input.charge_id, addition).await)
    }

    /// `create_appliance_inner`.
    #[tool(
        name = "create_appliance",
        input_schema = input_schema_of::<ApplianceCreationInput>(),
        title = "Create an appliance",
        description = "Creates an appliance of the venue with its rated power in kilowatts and its utilisation in percent, 100 % when left out; every step that holds its name without an appliance, whatever its accents and case, uses it from then on, in the same write. Answers the appliance. Kept in the change journal with your name.",
        annotations(
            title = "Create an appliance",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_appliance(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ApplianceCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = ApplianceCreation {
            name: input.name,
            power: input.power,
            utilisation: input.utilisation.unwrap_or_default(),
        };
        answer_of(create_appliance_inner(&self.venue().ports().await, creation).await)
    }

    /// `change_appliance_inner`.
    #[tool(
        name = "change_appliance",
        input_schema = input_schema_of::<ApplianceChangeInput>(),
        title = "Change an appliance",
        description = "Changes the fields given of an appliance: its rated power in kilowatts, its utilisation in percent. Answers the appliance. Kept in the change journal with your name.",
        annotations(
            title = "Change an appliance",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_appliance(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ApplianceChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = ApplianceChange {
            power: input.power,
            utilisation: input.utilisation,
            icon: None,
        };
        answer_of(change_appliance_inner(&self.venue().ports().await, input.id, change).await)
    }

    /// `set_kwh_price_inner`.
    #[tool(
        name = "set_kwh_price",
        input_schema = input_schema_of::<DatedAmountInput>(),
        title = "Set the price of the kWh from a day",
        description = "Sets the price of the kWh in euros, excluding tax, from a day, the days before keeping theirs: a new value in its history, one per day. Answers the price of the kWh as `read_venue` gives it in `kwhPrice`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Set the price of the kWh from a day",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn set_kwh_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: DatedAmountInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let setting = KwhPriceSetting {
            date: input.date,
            amount: input.amount,
        };
        answer_of(set_kwh_price_inner(&self.venue().ports().await, setting).await)
    }

    /// `link_name_to_appliance_inner`.
    #[tool(
        name = "link_name_to_appliance",
        input_schema = input_schema_of::<NameLinkingInput>(),
        title = "Link a name without an appliance",
        description = "Links a name that steps hold without an appliance, whatever its accents and case, to an appliance of the venue (`applianceId`): every step of that name uses the appliance from then on, its energy counted. Answers the appliance by its name and the steps linked, each with its recipe and its number. Kept in the change journal with your name.",
        annotations(
            title = "Link a name without an appliance",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn link_name_to_appliance(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: NameLinkingInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let linking = NameLinking {
            name: input.name,
            appliance_id: input.appliance_id,
        };
        answer_of(link_name_to_appliance_inner(&self.recipes().ports(), linking).await)
    }

    /// `create_channel_inner`.
    #[tool(
        name = "create_channel",
        input_schema = input_schema_of::<ChannelCreationInput>(),
        title = "Create a channel",
        description = "Creates a channel the venue sells on, by its name, after every channel there is; its settings are given afterwards with `change_channel`. Answers the channel. Kept in the change journal with your name.",
        annotations(
            title = "Create a channel",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_channel(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChannelCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = ChannelCreation { name: input.name };
        answer_of(create_channel_inner(&self.venue().ports().await, creation).await)
    }

    /// `change_channel_inner`.
    #[tool(
        name = "change_channel",
        input_schema = input_schema_of::<ChannelChangeInput>(),
        title = "Change a channel",
        description = "Changes the fields given of a channel: its name, its default VAT rate in percent, its flat amount per piece in euros excluding tax, its target margin rate in percent, each as a decimal text, a setting given as an empty text emptied. Answers the channel. Kept in the change journal with your name.",
        annotations(
            title = "Change a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_channel(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChannelChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = ChannelChange {
            name: input.name,
            default_vat_rate: input.default_vat_rate,
            flat_amount_per_piece: input.flat_amount_per_piece,
            target_margin_rate: input.target_margin_rate,
        };
        answer_of(change_channel_inner(&self.venue().ports().await, input.id, change).await)
    }

    /// `sell_product_inner`.
    #[tool(
        name = "sell_product",
        input_schema = input_schema_of::<SaleInput>(),
        title = "Sell a product on a channel",
        description = "Sells a product, a recipe or an article resold as it is, counted in pieces, on a channel it is not sold on yet: its selling price including tax, its VAT rate of its own if it has one, else the default of the channel, and its packaging, all in one write. Answers the sale. Kept in the change journal with your name.",
        annotations(
            title = "Sell a product on a channel",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn sell_product(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SaleInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let sale = SaleCreation {
            product: input.product.into(),
            price: input.price,
            vat_rate: input.vat_rate.unwrap_or_default(),
            packaging: input
                .packaging
                .unwrap_or_default()
                .into_iter()
                .map(|packaging| TypedPackaging {
                    article_id: packaging.article_id,
                    quantity_per_piece: packaging.quantity_per_piece,
                })
                .collect(),
        };
        answer_of(sell_product_inner(&self.venue().ports().await, input.channel_id, sale).await)
    }

    /// `change_selling_price_inner`.
    #[tool(
        name = "change_selling_price",
        input_schema = input_schema_of::<SellingPriceInput>(),
        title = "Change the selling price on a channel",
        description = "Changes the selling price including tax of a product on a channel it is sold on. Its margin there follows: `read_full_cost` or `read_products_of_channel` reads it. Answers the sale. Kept in the change journal with your name.",
        annotations(
            title = "Change the selling price on a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_selling_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SellingPriceInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = SellingPriceChange { price: input.price };
        let ports = self.venue().ports().await;
        let product = input.product.into();
        answer_of(change_selling_price_inner(&ports, input.channel_id, product, change).await)
    }

    /// `change_product_vat_rate_inner`.
    #[tool(
        name = "change_product_vat_rate",
        input_schema = input_schema_of::<ProductVatRateInput>(),
        title = "Change the VAT rate of a product on a channel",
        description = "Gives a product sold on a channel a VAT rate of its own, in percent as a decimal text, or, given as an empty text, makes it take the default VAT rate of the channel again. Answers the sale. Kept in the change journal with your name.",
        annotations(
            title = "Change the VAT rate of a product on a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_product_vat_rate(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ProductVatRateInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = ProductVatRateChange {
            vat_rate: input.vat_rate,
        };
        let ports = self.venue().ports().await;
        let product = input.product.into();
        answer_of(change_product_vat_rate_inner(&ports, input.channel_id, product, change).await)
    }

    /// `add_packaging_inner`.
    #[tool(
        name = "add_packaging",
        input_schema = input_schema_of::<PackagingOfASaleInput>(),
        title = "Add a packaging to a product on a channel",
        description = "Adds an article of the type `packaging` as packaging of a product on a channel it is sold on, after the packaging it has, with the quantity of it a piece takes. Its cost on the channel counts it at the unit price of the article. Answers the sale. Kept in the change journal with your name.",
        annotations(
            title = "Add a packaging to a product on a channel",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_packaging(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PackagingOfASaleInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let packaging = TypedPackaging {
            article_id: input.article_id,
            quantity_per_piece: input.quantity_per_piece,
        };
        let ports = self.venue().ports().await;
        let product = input.product.into();
        answer_of(add_packaging_inner(&ports, input.channel_id, product, packaging).await)
    }

    /// `change_packaging_quantity_inner`.
    #[tool(
        name = "change_packaging_quantity",
        input_schema = input_schema_of::<PackagingOfASaleInput>(),
        title = "Change the quantity of a packaging on a channel",
        description = "Changes the quantity a piece takes of a packaging (`articleId`) of a product on a channel. Answers the sale. Kept in the change journal with your name.",
        annotations(
            title = "Change the quantity of a packaging on a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_packaging_quantity(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PackagingOfASaleInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = PackagingQuantityChange {
            quantity_per_piece: input.quantity_per_piece,
        };
        let ports = self.venue().ports().await;
        let (channel, product, article) =
            (input.channel_id, input.product.into(), input.article_id);
        answer_of(change_packaging_quantity_inner(&ports, channel, product, article, change).await)
    }

    /// `correct_target_hourly_rate_inner`.
    #[tool(
        name = "correct_target_hourly_rate",
        input_schema = input_schema_of::<AmountCorrectionInput>(),
        title = "Correct a target hourly rate",
        description = "Corrects the amount of a value of the history of the target hourly rate (`id`, as `read_venue` gives it), typed wrong: its day is kept, and labour from that day until the next value follows. To change the rate from a new day, use `set_target_hourly_rate`. Answers the settings of the work as `read_venue` gives them in `workSettings`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Correct a target hourly rate",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn correct_target_hourly_rate(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: AmountCorrectionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let correction = RateCorrection {
            amount: input.amount,
        };
        let ports = self.venue().ports().await;
        answer_of(correct_target_hourly_rate_inner(&ports, input.id, correction).await)
    }

    /// `correct_production_hours_inner`.
    #[tool(
        name = "correct_production_hours",
        input_schema = input_schema_of::<ProductionHoursCorrectionInput>(),
        title = "Correct production hours",
        description = "Corrects a value of the history of the production hours (`id`, as `read_venue` gives it), typed wrong: the hours a week and the weeks worked a year, its day kept. To change them from a new day, use `set_production_hours`. Answers the settings of the work as `read_venue` gives them in `workSettings`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Correct production hours",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn correct_production_hours(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ProductionHoursCorrectionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let correction = HoursCorrection {
            hours_per_week: input.hours_per_week,
            weeks_per_year: input.weeks_per_year,
        };
        let ports = self.venue().ports().await;
        answer_of(correct_production_hours_inner(&ports, input.id, correction).await)
    }

    /// `correct_kwh_price_inner`.
    #[tool(
        name = "correct_kwh_price",
        input_schema = input_schema_of::<AmountCorrectionInput>(),
        title = "Correct a price of the kWh",
        description = "Corrects the amount of a value of the history of the price of the kWh (`id`, as `read_venue` gives it), typed wrong: its day is kept. To change the price from a new day, use `set_kwh_price`. Answers the price of the kWh as `read_venue` gives it in `kwhPrice`, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Correct a price of the kWh",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn correct_kwh_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: AmountCorrectionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let correction = KwhPriceCorrection {
            amount: input.amount,
        };
        answer_of(correct_kwh_price_inner(&self.venue().ports().await, input.id, correction).await)
    }

    /// `correct_fixed_charge_amount_inner`.
    #[tool(
        name = "correct_fixed_charge_amount",
        input_schema = input_schema_of::<FixedChargeAmountCorrectionInput>(),
        title = "Correct an amount of a fixed charge",
        description = "Corrects an amount of a fixed charge (`id` among the amounts of `chargeId`, as `read_fixed_charges` gives them), typed wrong: its amount in euros excluding tax and its period, a month or a year (`period`), its day kept. To change the charge from a new day, use `add_fixed_charge_amount`. Answers the fixed charges as `read_fixed_charges` gives them, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Correct an amount of a fixed charge",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn correct_fixed_charge_amount(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: FixedChargeAmountCorrectionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let correction = TypedChargeAmount {
            amount: input.amount,
            period: input.period,
        };
        let ports = self.venue().ports().await;
        answer_of(
            correct_fixed_charge_amount_inner(&ports, input.charge_id, input.id, correction).await,
        )
    }

    /// `rename_fixed_charge_inner`.
    #[tool(
        name = "rename_fixed_charge",
        input_schema = input_schema_of::<RenamingInput>(),
        title = "Rename a fixed charge",
        description = "Renames a fixed charge (`id`, as `read_fixed_charges` gives it), its new name unique among the fixed charges whatever its accents and the case of its letters; its amounts are kept. Answers the fixed charges as `read_fixed_charges` gives them, without `exact`. Kept in the change journal with your name.",
        annotations(
            title = "Rename a fixed charge",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn rename_fixed_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RenamingInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let renaming = FixedChargeRenaming { name: input.name };
        answer_of(rename_fixed_charge_inner(&self.venue().ports().await, input.id, renaming).await)
    }

    /// `rename_appliance_inner`.
    #[tool(
        name = "rename_appliance",
        input_schema = input_schema_of::<RenamingInput>(),
        title = "Rename an appliance",
        description = "Renames an appliance (`id`, as `read_appliances` gives it), its new name unique among the appliances whatever its accents and the case of its letters; the steps that use it keep it, and every step that holds the new name without an appliance, whatever its accents and case, uses it from then on, in the same write. Answers the appliance. Kept in the change journal with your name.",
        annotations(
            title = "Rename an appliance",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn rename_appliance(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RenamingInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let renaming = ApplianceRenaming { name: input.name };
        answer_of(rename_appliance_inner(&self.venue().ports().await, input.id, renaming).await)
    }
}
