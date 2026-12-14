//! The tools of the deletions and the removals (CPT-16.3), one per deletion and removal of the
//! core, each named after its command. None deletes: each asks the deletion as a request to
//! validate (`ask_request_inner`, CPT-16.11), which checks it by the rules of its operation in a
//! unit that keeps nothing, refuses it now as its command refuses it, or keeps the request waiting
//! in Activité, where a person accepts it, which runs it, or refuses it (Q-209). Every tool goes
//! through one path, `deletion_asked`, with the kind of the object as the journal names it; a tool
//! is its declaration alone. A product is taken off a channel, and a packaging removed, by the
//! channel and the product, as their commands take them: the sale, or the packaging, is read first
//! outside any unit and asked by its identifier.

use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND, SUPPLIER_OBJECT_KIND,
    VARIANT_OBJECT_KIND,
};
use comptoir_recipes::{COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::{ErrorData, tool, tool_router};
use serde::Serialize;
use uuid::Uuid;

use super::answers::{IdInput, answer_of, input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::commands::{ask_request_inner, request_waiting_said};
use crate::contract::{ErrorDto, RequestAsked, RequestStateShown};

/// What every tool that asks a request answers: the request, waiting for a person, and the
/// sentence of the core saying a person validates it in Activité.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestWaiting {
    request_id: String,
    state: RequestStateShown,
    said: String,
}

impl RequestWaiting {
    /// The request of the identifier, kept waiting.
    pub(super) fn of(request_id: String) -> Self {
        Self {
            request_id,
            state: RequestStateShown::Waiting,
            said: request_waiting_said(),
        }
    }
}

/// What the description of every tool of a deletion says after what it would delete, the same for
/// each.
macro_rules! asked_not_done {
    () => {
        " Changes nothing now: it leaves a request to validate, which waits in Activit\u{E9} until a person accepts it, which deletes it, or refuses it. A deletion the rules refuse is refused now, with the kind and the data its command gives, and nothing is asked. Answers `requestId`, `state` (`waiting`) and `said`, the sentence of the application saying a person validates it in Activit\u{E9}. The request is kept in the change journal with your name."
    };
}

impl ComptoirMcp {
    /// The router of the tools of the deletions and the removals.
    pub(super) fn deletion_tools() -> ToolRouter<Self> {
        Self::deletion_router()
    }

    /// The deletion of the object of the kind asked as a request to validate, the object by the
    /// identifier the arguments give.
    async fn deletion_asked(
        &self,
        arguments: JsonObject,
        object_kind: &str,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(self.deletion_of(object_kind, Ok(input.id)).await)
    }

    /// The deletion of the object of the kind, of the identifier read, asked as a request.
    async fn deletion_of(
        &self,
        object_kind: &str,
        object_id: Result<Uuid, ErrorDto>,
    ) -> Result<RequestWaiting, ErrorDto> {
        let asked = RequestAsked::Deletion {
            object_kind: object_kind.to_string(),
            object_id: object_id?,
        };
        let request_id = ask_request_inner(&self.purchasing().ports().await, asked).await?;
        Ok(RequestWaiting::of(request_id))
    }
}

#[tool_router(router = deletion_router)]
impl ComptoirMcp {
    /// `ask_request_inner` of the deletion of an article.
    #[tool(
        name = "delete_article",
        input_schema = input_schema_of::<IdInput>(),
        title = "Ask to delete an article",
        description = concat!("Asks a person to delete an article (`id`, as `list_articles` gives it), with its variants. An article that has offers or that a recipe holds is refused (`article_in_use`), one sold on a channel (`article_sold`) or packing a product on one (`article_used_as_packaging`) too, each naming them.", asked_not_done!()),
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
}
