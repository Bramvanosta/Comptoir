//! The reading tools of M2 (CPT-14.5): the venue and its dated settings with their history, the
//! fixed charges, the appliances and the names without an appliance, the channels, the products
//! of a channel with their margins, and the full cost and the margins of a recipe on every
//! channel, each on the parts counted the call asks. Each tool calls the same operation as
//! the command of the application, in its form that answers the exact values of its figures
//! beside them (`*_with_exact_inner`): the figures as the core writes them for the screens, and
//! under `exact` each amount, rate and number of hours as an exact ratio, which the server gives
//! with its decimal text rounded to the hundredth. They write nothing; the writing tools of M2 are
//! in `profitability_writes` (CPT-14.11).

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{PageInput, answer_of, input_of, input_schema_of, page_of, refused};
use super::server::{ComptoirMcp, NoInput};
use crate::commands::{
    list_channels_with_exact_inner, list_fixed_charges_with_exact_inner,
    read_appliances_page_with_exact_inner, read_full_cost_with_exact_inner,
    read_kwh_price_with_exact_inner, read_margins_of_product_with_exact_inner,
    read_products_sold_on_channel_with_exact_inner, read_venue_inner,
    read_work_settings_with_exact_inner,
};
use crate::contract::{
    CountedParts, ExactChannel, ExactChannelOfAProduct, ExactFullCost, ExactKwhPrice,
    ExactWorkSettings, ProductKind, ShownChannel, ShownChannelOfAProduct, ShownFullCost,
    ShownKwhPrice, ShownVenue, ShownWorkSettings, SoldProduct, WithExact, present,
};
use crate::profitability::{CostsPorts, FullCostsPorts};

/// The parts of a cost the figures count beside the material, as Réglages of the application
/// chooses them: each counted unless the call says `false`.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct CountedPartsInput {
    /// The working time of the steps at the target hourly rate; `true` when left out.
    #[serde(default = "counted")]
    pub labour: bool,
    /// The energy of the appliances of the steps at the price of the kWh; `true` when left out.
    #[serde(default = "counted")]
    pub energy: bool,
    /// The share of the workshop, the working time at the hourly cost of the workshop; `true` when
    /// left out.
    #[serde(default = "counted")]
    pub workshop: bool,
}

/// A part left out of the call is counted.
const fn counted() -> bool {
    true
}

/// The parts asked, every part counted when they are left out of the call.
pub(super) fn counted_parts_of(asked: Option<CountedPartsInput>) -> CountedParts {
    asked.map_or(CountedParts::ALL, |asked| CountedParts {
        labour: asked.labour,
        energy: asked.energy,
        workshop: asked.workshop,
    })
}

/// A recipe, by its identifier, read on the parts counted asked.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct RecipeFiguresInput {
    /// The identifier of the recipe, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// A channel, by its identifier, its products read on the parts counted asked.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChannelFiguresInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// The venue with its dated settings: the settings of the work and the price of the kWh, each with
/// its history.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VenueWithItsSettings {
    venue: ShownVenue,
    work_settings: WithExact<ShownWorkSettings, ExactWorkSettings>,
    kwh_price: WithExact<ShownKwhPrice, ExactKwhPrice>,
}

/// A page of the channels, and their count written.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChannelsPage {
    channels: Vec<WithExact<ShownChannel, ExactChannel>>,
    count_shown: String,
    next: Option<String>,
}

/// The full cost of a recipe and its margin on every channel.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FullCostAndMargins {
    full_cost: WithExact<ShownFullCost, ExactFullCost>,
    channels: Vec<WithExact<ShownChannelOfAProduct, ExactChannelOfAProduct>>,
}

impl ComptoirMcp {
    /// The router of the reading tools of M2.
    pub(super) fn profitability_tools() -> ToolRouter<Self> {
        Self::profitability_router()
    }
}

#[tool_router(router = profitability_router)]
impl ComptoirMcp {
    /// `read_venue_inner`, `read_work_settings_with_exact_inner` and
    /// `read_kwh_price_with_exact_inner`.
    #[tool(
        name = "read_venue",
        input_schema = input_schema_of::<NoInput>(),
        title = "The venue and its settings",
        description = "The venue (`venue`: its name, its time zone, whether it is subject to VAT), and its dated settings today at the venue, each value with the days it holds and its `standing` (`past`, `current`, `waiting`): the target hourly rate and the production hours with their history and the hourly cost of the workshop they give with its parts, the fixed charges of a month and the production hours of a month (`workSettings`), and the price of the kWh with its history (`kwhPrice`). Every figure is written as the application shows it (`20,00 €`, `115 h`), and `exact` gives each amount and number of hours as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, each value of a history by its `id`. Read only.",
        annotations(
            title = "The venue and its settings",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_venue(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(refusal) = input_of::<NoInput>(arguments) {
            return refused(&refusal);
        }
        let ports = self.venue().ports().await;
        let read = async {
            Ok(VenueWithItsSettings {
                venue: read_venue_inner(&ports).await?,
                work_settings: read_work_settings_with_exact_inner(&ports).await?,
                kwh_price: read_kwh_price_with_exact_inner(&ports).await?,
            })
        };
        answer_of(read.await)
    }

    /// `list_fixed_charges_with_exact_inner`.
    #[tool(
        name = "read_fixed_charges",
        input_schema = input_schema_of::<NoInput>(),
        title = "Fixed charges",
        description = "The fixed charges of the venue in the order of their names, today at the venue: each charge with what it counts for a month today and its amounts, each typed for a month or a year from a day, with the days it holds; their total for a month (`totalPerMonth`); and the hourly cost of the workshop they give with the production hours (`workshopHourlyCost`). Every figure is written as the application shows it, and `exact` gives each amount as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, each charge and each amount by its `id`. Read only.",
        annotations(
            title = "Fixed charges",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_fixed_charges(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(refusal) = input_of::<NoInput>(arguments) {
            return refused(&refusal);
        }
        answer_of(list_fixed_charges_with_exact_inner(&self.venue().ports().await).await)
    }

    /// `read_appliances_page_with_exact_inner`.
    #[tool(
        name = "read_appliances",
        input_schema = input_schema_of::<NoInput>(),
        title = "Appliances",
        description = "The appliances of the venue in the order of their names, each with its rated power, its utilisation and how many recipes use it (`appliances`); the names a step holds without an appliance, each with the steps that hold it, their recipe and their time (`namesWithoutAnAppliance`): the energy of such a step is not counted until an appliance of that name is created; the price of the kWh of today and the step whose energy is highest, computed (`kwhPrice`, `exampleStep`). Every figure is written as the application shows it, and `exact` gives each power in kilowatts, each utilisation in percent and the price of the kWh in euros as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, each appliance by its `id`. Read only.",
        annotations(
            title = "Appliances",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_appliances(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(refusal) = input_of::<NoInput>(arguments) {
            return refused(&refusal);
        }
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer_of(read_appliances_page_with_exact_inner(&ports).await)
    }

    /// `list_channels_with_exact_inner`, by page.
    #[tool(
        name = "list_channels",
        input_schema = input_schema_of::<PageInput>(),
        title = "Channels",
        description = "The channels the venue sells on, in the order they were created, fifty a page, each with its name, its default VAT rate, its flat amount per piece and its target margin rate, each `null` until typed; `countShown` says how many there are. Every figure is written as the application shows it (`10 %`, `0,15 €`), and `exact` gives it as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `read_products_of_channel` reads what a channel sells. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Channels",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_channels(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = list_channels_with_exact_inner(&self.venue().ports().await).await;
        answer_of(listed.and_then(|listed| {
            let channels = listed
                .shown
                .channels
                .into_iter()
                .zip(listed.exact)
                .map(|(shown, exact)| WithExact { shown, exact })
                .collect();
            let (channels, next) = page_of(channels, input.after.as_deref())?;
            Ok(ChannelsPage {
                channels,
                count_shown: listed.shown.count_shown,
                next,
            })
        }))
    }

    /// `read_products_sold_on_channel_with_exact_inner`.
    #[tool(
        name = "read_products_of_channel",
        input_schema = input_schema_of::<ChannelFiguresInput>(),
        title = "Products of a channel and their margins",
        description = "What a channel sells (`channelId`), today at the venue, on the parts counted (`countedParts`): those to look at first (under the target of the channel, their cost incomplete, or without a VAT rate, `isToLookAt`), then the others, each product with its name, its packaging, and its margin on one piece (`margin`): its price including tax, its VAT rate, its price excluding tax, its cost before the channel, its packaging, the flat amount of the channel, its full cost on the channel, its margin and its rate (`au plus` when the cost is incomplete), its `state` (`reached`, `under`, `incomplete`, `no_target`, `no_vat_rate`), the note of its minimum price and what its cost misses. Every figure is written as the application shows it, and `exact` gives each amount in euros and each rate in percent as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, with the minimum price including tax that reaches the target (`minimumPrice`). Read only.",
        annotations(
            title = "Products of a channel and their margins",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_products_of_channel(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChannelFiguresInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer_of(
            read_products_sold_on_channel_with_exact_inner(
                &ports,
                input.channel_id,
                counted_parts_of(input.counted_parts),
            )
            .await,
        )
    }

    /// `read_full_cost_with_exact_inner` and `read_margins_of_product_with_exact_inner`.
    #[tool(
        name = "read_full_cost",
        input_schema = input_schema_of::<RecipeFiguresInput>(),
        title = "Full cost and margins of a recipe",
        description = "The full cost of one recipe (`id`) today at the venue, on the parts counted (`countedParts`), and its margin on every channel. `fullCost`: the cost of the reference quantity of its yield (a piece, a kilogram or a litre) and of its batch, `au moins` when it misses something, its four parts (`material`, `labour`, `energy`, `workshop`) each with what it is made of, its value, whether it is counted (a part left out of `countedParts` is not, `hors du coût` in its detail) and its share, and what it misses with why. `channels`: every channel in the order they were created, its target, and the margin of one piece of the recipe on it, `null` where it is not sold, as `read_products_of_channel` gives a margin. Every figure is written as the application shows it, and `exact` gives each amount in euros and each rate in percent as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Read only.",
        annotations(
            title = "Full cost and margins of a recipe",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_full_cost(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RecipeFiguresInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let counted_parts = counted_parts_of(input.counted_parts);
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let read = async {
            let full_cost =
                read_full_cost_with_exact_inner(&ports, input.id, counted_parts).await?;
            let recipe = SoldProduct {
                kind: ProductKind::Recipe,
                id: input.id,
            };
            let channels =
                read_margins_of_product_with_exact_inner(&ports, recipe, counted_parts).await?;
            Ok(FullCostAndMargins {
                full_cost,
                channels,
            })
        };
        answer_of(read.await)
    }
}
