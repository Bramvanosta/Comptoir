//! The guide of the connector (CPT-14.15): a reading tool that answers, by topic, how the tools
//! work together, in which order to fill in what a full cost needs, the rules every tool follows,
//! and what the tools of each domain do and do not do yet. Its texts are the files of `guide/`;
//! `tests/mcp_tool_schemas.rs` holds them to the tools the server lists.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::Deserialize;

use super::answers::{input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::PRODUCT_NAME;
use crate::contract::present;

/// A topic of the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum Topic {
    Start,
    Conventions,
    Purchasing,
    Recipes,
    Profitability,
    Forecast,
}

impl Topic {
    /// Every topic, `start` first.
    pub const ALL: [Self; 6] = [
        Self::Start,
        Self::Conventions,
        Self::Purchasing,
        Self::Recipes,
        Self::Profitability,
        Self::Forecast,
    ];

    /// The name the tool takes it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Conventions => "conventions",
            Self::Purchasing => "purchasing",
            Self::Recipes => "recipes",
            Self::Profitability => "profitability",
            Self::Forecast => "forecast",
        }
    }

    /// Its text, the name of the product written in it.
    pub fn text(self) -> String {
        let text = match self {
            Self::Start => include_str!("guide/start.md"),
            Self::Conventions => include_str!("guide/conventions.md"),
            Self::Purchasing => include_str!("guide/purchasing.md"),
            Self::Recipes => include_str!("guide/recipes.md"),
            Self::Profitability => include_str!("guide/profitability.md"),
            Self::Forecast => include_str!("guide/forecast.md"),
        };
        text.replace("{product}", PRODUCT_NAME)
    }
}

/// The topic asked, `start` when it is left out.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct GuideInput {
    /// `start` (where to start, the topics and the order of what a full cost needs),
    /// `conventions` (the rules every tool follows), `purchasing`, `recipes`, `profitability` or
    /// `forecast` (what the tools of the domain do and do not do yet); left out of the call, it is
    /// `start`.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Topic")]
    pub topic: Option<Topic>,
}

impl ComptoirMcp {
    /// The router of the guide.
    pub(super) fn guide_tools() -> ToolRouter<Self> {
        Self::guide_router()
    }
}

#[tool_router(router = guide_router)]
impl ComptoirMcp {
    /// The text of a topic of the guide.
    #[tool(
        name = "guide",
        input_schema = input_schema_of::<GuideInput>(),
        title = "Guide of the tools",
        description = "How to work with these tools, by topic (`topic`): `start`, the default, says what the application holds, lists the other topics and the order in which to fill in what a full cost needs; `conventions` the rules every tool follows (numbers, dates and ages, pages, identifiers, refusals, the change journal); `purchasing`, `recipes`, `profitability` and `forecast` what the tools of each domain read and write, how its figures are made, and what they do not do yet. Call it first. Read only.",
        annotations(
            title = "Guide of the tools",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn guide(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input = match input_of::<GuideInput>(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let topic = input.topic.unwrap_or(Topic::Start);
        Ok(CallToolResult::success(vec![ContentBlock::text(
            topic.text(),
        )]))
    }
}
