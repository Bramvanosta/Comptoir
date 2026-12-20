//! The tools of a change of the unit an article is dosed in (CPT-6). `preview_article_dose` reads
//! what the change would do, as the sheet "Doser … en …" shows it; `change_article_dose` calls
//! `change_article_dose_inner` on the Purchasing the assistant writes, the article, its offers, the
//! lines of its recipes and its packaging in one write, applied at once and journaled with its
//! name, which Activité undoes whole.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::Deserialize;
use uuid::Uuid;

use super::answers::{answer_of, input_of, input_schema_of, refused};
use super::profitability::{CountedPartsInput, counted_parts_of};
use super::server::ComptoirMcp;
use crate::commands::{change_article_dose_inner, preview_article_dose_inner};
use crate::contract::{ArticleDoseTyped, present};
use crate::profitability::{CostsPorts, FullCostsPorts};
use crate::purchasing::WhatFollowsADoseInTheContexts;

/// A change of the unit an article is dosed in.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ArticleDoseInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The unit asked (`gram`, `kilogram`, `millilitre`, `litre`, `piece`), the weight of a piece
    /// and of a litre to keep with it, each left out to keep the article's, and `values`, a value
    /// in the new unit for each row `preview_article_dose` answers with a field (`kind`: `offer`,
    /// `component` or `packaging`, its `id`, and its `value` as a decimal text).
    pub dose: ArticleDoseTyped,
    /// The parts of a cost the figures of the preview count beside the material, which they
    /// always count: `labour`, `energy` and `workshop`, each `true` unless the call says `false`;
    /// left out of the call, every part is counted. The change itself ignores it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

impl ComptoirMcp {
    /// The router of the tools of a change of dose.
    pub(super) fn doses_tools() -> ToolRouter<Self> {
        Self::doses_router()
    }
}

#[tool_router(router = doses_router)]
impl ComptoirMcp {
    /// `preview_article_dose_inner`.
    #[tool(
        name = "preview_article_dose",
        input_schema = input_schema_of::<ArticleDoseInput>(),
        title = "Preview a change of the unit of an article",
        description = "What dosing an article (`articleId`) in another unit (`dose`) would change, today at the venue, on the parts counted (`countedParts`): `title`, `text` and `action`; `weights`, the weight of a piece or of a litre the change needs, with what the article holds; `offers`, `recipes` (the lines of the recipes that hold it) and `packaging`, each row with what becomes of it (`fate`: `inTheUnit`, `converts`, which stays as typed, `rewritten` in the new unit, or `leftWithout` a value, its cost incomplete) and, for a row rewritten or left without, the `value` it takes; `changes`, the price of the preferred offer before and after and each cost that changes; `changesSaid`; `incomplete`, the recipes whose cost would be incomplete; `blocked`, the channels an article sold in pieces is on, which keep it in pieces; `canDose`. Every sentence is written by the core. Read only.",
        annotations(
            title = "Preview a change of the unit of an article",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn preview_article_dose(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleDoseInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer_of(
            preview_article_dose_inner(
                &purchasing,
                &costs,
                input.article_id,
                input.dose,
                counted_parts_of(input.counted_parts),
            )
            .await,
        )
    }

    /// `change_article_dose_inner`.
    #[tool(
        name = "change_article_dose",
        input_schema = input_schema_of::<ArticleDoseInput>(),
        title = "Change the unit of an article",
        description = "Doses an article (`articleId`) in another unit (`dose`), with what follows, in one change: the weights given kept on the article; each offer and each line of a recipe that still converts stays as typed, and those that would stop converting take the value given in `values`, or the one their mass gives between pieces and litres, or stay as they are, their cost incomplete; each packaging takes its quantity per piece in the new unit, from the weight of a piece or from `values`, refused when neither. An article sold on a channel stays in pieces (`article_sold`). Read `preview_article_dose` first. Answers `write`, which `undo_write` undoes whole, and `said`, the sentence of the application. Kept in the change journal with your name.",
        annotations(
            title = "Change the unit of an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_article_dose(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleDoseInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let purchasing = self.purchasing().ports().await;
        answer_of(
            change_article_dose_inner(
                &purchasing,
                &WhatFollowsADoseInTheContexts,
                input.article_id,
                input.dose,
            )
            .await,
        )
    }
}
