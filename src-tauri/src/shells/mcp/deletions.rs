//! The tools of the deletions and the removals (CPT-16.3), one per deletion and removal of the
//! core, each named after its command. None deletes: each asks the deletion as a request to
//! validate (`ask_request_inner`, CPT-16.11), which checks it by the rules of its operation in a
//! unit that keeps nothing, refuses it now as its command refuses it, or keeps the request waiting
//! in Activité, where a person accepts it, which runs it, or refuses it (Q-209). Every tool goes
//! through one path, `deletion_asked`, with the kind of the object as the journal names it; a tool
//! is its declaration alone. A product is taken off a channel, and a packaging removed, by the
//! channel and the product, as their commands take them: the sale, or the packaging, is read first
//! outside any unit and asked by its identifier.

use comptoir_profitability::{
    APPLIANCE_OBJECT_KIND, CHANNEL_OBJECT_KIND, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, KWH_PRICE_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND,
    SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, TARGET_HOURLY_RATE_OBJECT_KIND,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND, SUPPLIER_OBJECT_KIND,
    VARIANT_OBJECT_KIND,
};
use comptoir_recipes::{COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{IdInput, answer_of, input_of, input_schema_of, refused};
use super::profitability_writes::ProductInput;
use super::server::ComptoirMcp;
use crate::commands::{
    ask_request_inner, packaging_to_remove_inner, request_line_inner, request_waiting_said,
    sale_to_stop_inner,
};
use crate::contract::{ErrorDto, RequestAsked, RequestStateShown, ShownRequest, SoldProduct};
use crate::profitability::{CostsPorts, FullCostsPorts};

/// What every tool that asks a request answers: the request, waiting for a person, the sentence
/// of the core saying a person validates it in Activité, and what the person will be asked, its
/// line as Activité lists it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestWaiting {
    request_id: String,
    state: RequestStateShown,
    said: String,
    request: ShownRequest,
}

/// A product sold on a channel.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SaleOfAProductInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product sold on the channel.
    pub product: ProductInput,
}

/// A packaging of a product on a channel, by its article.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PackagingOfAProductInput {
    /// The identifier of the channel, as `list_channels` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    /// The product sold on the channel.
    pub product: ProductInput,
    /// The identifier of the article that packs it, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
}

/// The object of a deletion as a tool takes it: by its identifier, or a sale, or a packaging, by
/// the channel and the product as their commands take them.
#[derive(Debug, Clone, Copy)]
enum Object {
    Id(Uuid),
    Sale {
        channel: Uuid,
        product: SoldProduct,
    },
    Packaging {
        channel: Uuid,
        product: SoldProduct,
        article: Uuid,
    },
}

/// What the description of every tool of a deletion says after what it would delete, the same for
/// each.
macro_rules! asked_not_done {
    () => {
        " Changes nothing now: it leaves a request to validate, which waits in Activit\u{E9} until a person accepts it, which deletes it, or refuses it. A deletion the rules refuse is refused now, with the kind and the data its command gives, and nothing is asked. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activit\u{E9}, and `request`, what the person will be asked: the request as Activit\u{E9} lists it, who asked it, `verbShown`, `objectShown` and `detailShown`. The request is kept in the change journal with your name."
    };
}

impl ComptoirMcp {
    /// The router of the tools of the deletions and the removals.
    pub(super) fn deletion_tools() -> ToolRouter<Self> {
        Self::deletion_router()
    }

    /// The deletion of the object of the kind asked as a request to validate, the object by the
    /// identifier the arguments give.
    pub(super) async fn deletion_asked(
        &self,
        arguments: JsonObject,
        object_kind: &str,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(self.deletion_of(object_kind, Object::Id(input.id)).await)
    }

    /// The deletion of the object of the kind asked as a request, the object by the identifier
    /// `read` gives. An object `read` found but gone by the time it is asked, which the operation
    /// refuses on `id`, is refused as `read` refuses it now: a sale or a packaging, taken by the
    /// channel and the product, is then refused as its command refuses it.
    async fn deletion_of(
        &self,
        object_kind: &str,
        object: Object,
    ) -> Result<RequestWaiting, ErrorDto> {
        let asked = RequestAsked::Deletion {
            object_kind: object_kind.to_string(),
            object_id: self.identifier_of(object).await?,
        };
        match self.request_asked(asked).await {
            Err(ErrorDto::InvalidInput { message, data }) if data.field == "id" => Err(self
                .identifier_of(object)
                .await
                .err()
                .unwrap_or(ErrorDto::InvalidInput { message, data })),
            asked => asked,
        }
    }

    /// The identifier of the object as it is now, or the refusal of its command when it has none.
    async fn identifier_of(&self, object: Object) -> Result<Uuid, ErrorDto> {
        let unit = self.purchasing().ports().await.unit;
        match object {
            Object::Id(id) => Ok(id),
            Object::Sale { channel, product } => sale_to_stop_inner(unit, channel, product).await,
            Object::Packaging {
                channel,
                product,
                article,
            } => packaging_to_remove_inner(unit, channel, product, article).await,
        }
    }

    /// The request asked, kept waiting, with its line as Activité lists it.
    pub(super) async fn request_asked(
        &self,
        asked: RequestAsked,
    ) -> Result<RequestWaiting, ErrorDto> {
        let purchasing = self.purchasing().ports().await;
        let request_id = ask_request_inner(&purchasing, asked).await?;
        let recipes = self.recipes().ports();
        let venue = self.venue().ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let journal = self.journal();
        let journal = journal.ports().await?;
        let request = request_line_inner(purchasing.unit, &journal, &costs, &request_id).await?;
        Ok(RequestWaiting {
            request_id,
            state: RequestStateShown::Waiting,
            said: request_waiting_said(),
            request,
        })
    }
}

#[tool_router(router = deletion_router)]
impl ComptoirMcp {
    /// `ask_request_inner` of the deletion of an article.
    #[tool(
        name = "delete_article",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an article",
        description = concat!("Asks a person to delete an article (`id`, as `list_articles` gives it), with its variants, and its offers with their prices. An article that a recipe holds is refused (`article_in_use`), one sold on a channel (`article_sold`) or packing a product on one (`article_used_as_packaging`) too, each naming them.", asked_not_done!()),
        annotations(
            title = "Ask to delete an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, ARTICLE_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of a variant.
    #[tool(
        name = "delete_variant",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a variant of an article",
        description = concat!("Asks a person to delete a variant of an article (`id`, as `read_article` gives it). A variant that holds offers is refused (`variant_has_offers`), and one a recipe asks for (`variant_in_use`), naming the recipes.", asked_not_done!()),
        annotations(
            title = "Ask to delete a variant of an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_variant(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, VARIANT_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of an offer.
    #[tool(
        name = "delete_offer",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an offer",
        description = concat!("Asks a person to delete an offer (`id`, as `read_article` gives it), with its purchase prices. The preferred offer of an article or a variant that has other offers is refused (`offer_is_preferred`), and an offer a recipe is pinned on (`offer_in_use`), naming the recipes.", asked_not_done!()),
        annotations(
            title = "Ask to delete an offer",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, OFFER_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of a supplier.
    #[tool(
        name = "delete_supplier",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a supplier",
        description = concat!("Asks a person to delete a supplier (`id`, as `list_suppliers` gives it). A supplier that has offers is refused (`supplier_in_use`), naming them.", asked_not_done!()),
        annotations(
            title = "Ask to delete a supplier",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_supplier(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, SUPPLIER_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a purchase price.
    #[tool(
        name = "remove_purchase_price",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a purchase price",
        description = concat!("Asks a person to remove a purchase price of an offer (`id`, as `list_purchase_prices_of_offer` gives it): the offer is then priced at the price before it, if any.", asked_not_done!()),
        annotations(
            title = "Ask to remove a purchase price",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_purchase_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, PURCHASE_PRICE_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the deletion of a recipe.
    #[tool(
        name = "delete_recipe",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a recipe",
        description = concat!("Asks a person to delete a recipe (`id`, as `list_recipes` gives it), with its components and its steps. A recipe another recipe holds is refused (`recipe_in_use`), and one sold on a channel (`recipe_sold`), each naming them.", asked_not_done!()),
        annotations(
            title = "Ask to delete a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, RECIPE_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a component.
    #[tool(
        name = "remove_component",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a component of a recipe",
        description = concat!("Asks a person to remove a component from its recipe (`id`, as `read_recipe` gives it).", asked_not_done!()),
        annotations(
            title = "Ask to remove a component of a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_component(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, COMPONENT_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a step.
    #[tool(
        name = "remove_step",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a step of a recipe",
        description = concat!("Asks a person to remove a step from its recipe (`id`, as `read_recipe` gives it); the steps after it move up.", asked_not_done!()),
        annotations(
            title = "Ask to remove a step of a recipe",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_step(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, STEP_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of a fixed charge.
    #[tool(
        name = "delete_fixed_charge",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a fixed charge",
        description = concat!("Asks a person to delete a fixed charge (`id`, as `read_fixed_charges` gives it), with its amounts: the hourly cost of the workshop no longer counts it.", asked_not_done!()),
        annotations(
            title = "Ask to delete a fixed charge",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_fixed_charge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, FIXED_CHARGE_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the removal of an amount of a fixed charge.
    #[tool(
        name = "remove_fixed_charge_amount",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove an amount of a fixed charge",
        description = concat!("Asks a person to remove an amount of a fixed charge (`id`, the identifier of the amount, as `read_fixed_charges` gives it): the amount before it holds again from its day. The only amount of a charge is refused (`charge_without_amount`): a charge keeps one at least, and is deleted instead (`delete_fixed_charge`).", asked_not_done!()),
        annotations(
            title = "Ask to remove an amount of a fixed charge",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_fixed_charge_amount(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, FIXED_CHARGE_AMOUNT_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the deletion of a channel.
    #[tool(
        name = "delete_channel",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete a channel",
        description = concat!("Asks a person to delete a channel (`id`, as `list_channels` gives it). A channel that still sells a product is refused (`channel_sells`), naming the products.", asked_not_done!()),
        annotations(
            title = "Ask to delete a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_channel(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, CHANNEL_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the deletion of an appliance.
    #[tool(
        name = "delete_appliance",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an appliance",
        description = concat!("Asks a person to delete an appliance (`id`, as `read_appliances` gives it). An appliance a step uses is refused (`appliance_in_use`), naming the recipes.", asked_not_done!()),
        annotations(
            title = "Ask to delete an appliance",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn delete_appliance(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, APPLIANCE_OBJECT_KIND).await
    }

    /// `ask_request_inner` of the removal of a target hourly rate.
    #[tool(
        name = "remove_target_hourly_rate",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a target hourly rate",
        description = concat!("Asks a person to remove a target hourly rate of the history (`id`, the identifier of the value, as `read_venue` gives it): the value before it holds again from its day.", asked_not_done!()),
        annotations(
            title = "Ask to remove a target hourly rate",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_target_hourly_rate(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, TARGET_HOURLY_RATE_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the removal of production hours.
    #[tool(
        name = "remove_production_hours",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove production hours",
        description = concat!("Asks a person to remove production hours of the history (`id`, the identifier of the value, as `read_venue` gives it): the value before it holds again from its day.", asked_not_done!()),
        annotations(
            title = "Ask to remove production hours",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_production_hours(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, PRODUCTION_HOURS_OBJECT_KIND)
            .await
    }

    /// `ask_request_inner` of the removal of a price of the kWh.
    #[tool(
        name = "remove_kwh_price",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to remove a price of the kWh",
        description = concat!("Asks a person to remove a price of the kWh of the history (`id`, the identifier of the value, as `read_venue` gives it): the value before it holds again from its day.", asked_not_done!()),
        annotations(
            title = "Ask to remove a price of the kWh",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_kwh_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        self.deletion_asked(arguments, KWH_PRICE_OBJECT_KIND).await
    }

    /// `sale_to_stop_inner`, then `ask_request_inner` of the deletion of the sale.
    #[tool(
        name = "stop_selling",
        input_schema = input_schema_of::<SaleOfAProductInput>(),
        title = "Ask to take a product off a channel",
        description = concat!("Asks a person to take a product off a channel it is sold on (`channelId`, `product`), with its price, its VAT rate of its own and its packaging there: its margin there is then `null`. A product without a price on the channel is refused (`product_not_sold`).", asked_not_done!()),
        annotations(
            title = "Ask to take a product off a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn stop_selling(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SaleOfAProductInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let sale = Object::Sale {
            channel: input.channel_id,
            product: input.product.into(),
        };
        answer_of(self.deletion_of(SALE_OBJECT_KIND, sale).await)
    }

    /// `packaging_to_remove_inner`, then `ask_request_inner` of the removal of the packaging.
    #[tool(
        name = "remove_packaging",
        input_schema = input_schema_of::<PackagingOfAProductInput>(),
        title = "Ask to remove a packaging of a product on a channel",
        description = concat!("Asks a person to remove a packaging (`articleId`) of a product on a channel (`channelId`, `product`): its cost there no longer counts it. A product without a price on the channel (`product_not_sold`) and an article that does not pack it (`article_not_packing`) are refused.", asked_not_done!()),
        annotations(
            title = "Ask to remove a packaging of a product on a channel",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn remove_packaging(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PackagingOfAProductInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let packaging = Object::Packaging {
            channel: input.channel_id,
            product: input.product.into(),
            article: input.article_id,
        };
        answer_of(
            self.deletion_of(SALE_PACKAGING_OBJECT_KIND, packaging)
                .await,
        )
    }
}
