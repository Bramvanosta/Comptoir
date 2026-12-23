//! The tools of a change of the unit an article is dosed in (CPT-6). `preview_article_dose` reads
//! what the change would do, as the sheet "Doser … en …" shows it. The change writes the article,
//! its offers, the lines of its recipes and its packaging in one write, so the assistant only asks
//! it (decided by Bram on 2026-12-23): `change_article_dose` reads its preview, asks it as a
//! request to validate (`ask_request_inner`, CPT-16.11), writes nothing in Purchasing, Recipes nor
//! Profitability, and answers the preview with the sentence of the core saying a person validates
//! it in Activité, where `accept_request` runs it in one write, which Activité undoes whole.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{answer_of, input_of, input_schema_of, refused};
use super::deletions::RequestWaiting;
use super::profitability::{CountedPartsInput, counted_parts_of};
use super::server::ComptoirMcp;
use crate::commands::preview_article_dose_inner;
use crate::contract::{ArticleDoseTyped, ErrorDto, RequestAsked, ShownArticleDose, present};
use crate::profitability::{CostsPorts, FullCostsPorts};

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
    /// left out of the call, every part is counted. The request itself ignores it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// A change of dose asked: the request that waits for a person, what the core says of it, and what
/// the change would do, as its preview reads it.
#[derive(Debug, Serialize)]
struct DoseAsked {
    #[serde(flatten)]
    waiting: RequestWaiting,
    dose: ShownArticleDose,
}

impl ComptoirMcp {
    /// The router of the tools of a change of dose.
    pub(super) fn doses_tools() -> ToolRouter<Self> {
        Self::doses_router()
    }

    /// What the change of dose would do, today at the venue on the parts counted asked, or the
    /// refusal of the change.
    async fn dose_previewed(&self, input: &ArticleDoseInput) -> Result<ShownArticleDose, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        preview_article_dose_inner(
            &purchasing,
            &costs,
            input.article_id,
            input.dose.clone(),
            counted_parts_of(input.counted_parts),
        )
        .await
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
        answer_of(self.dose_previewed(&input).await)
    }

    /// `preview_article_dose_inner`, then `ask_request_inner` of the change of dose.
    #[tool(
        name = "change_article_dose",
        input_schema = input_schema_of::<ArticleDoseInput>(),
        title = "Ask to change the unit of an article",
        description = "Asks a person to dose an article (`articleId`) in another unit (`dose`), with what follows, in one change: the weights given kept on the article; each offer and each line of a recipe that still converts stays as typed, and those that would stop converting take the value given in `values`, or the one their mass gives between pieces and litres, or stay as they are, their cost incomplete; each packaging takes its quantity per piece in the new unit, from the weight of a piece or from `values`, refused when neither. An article sold on a channel stays in pieces (`article_sold`). Read `preview_article_dose` first. Changes nothing now: it leaves a request to validate, which waits in Activité until a person accepts it, which doses the article in one change `undo_write` undoes whole, or refuses it. A change the rules refuse is refused now and nothing is asked. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activité, `request`, what the person will be asked, the request as Activité lists it (`verbShown`, `objectShown`, `detailShown`), and `dose`, what it would change as `preview_article_dose` reads it. The request is kept in the change journal with your name.",
        annotations(
            title = "Ask to change the unit of an article",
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
        // The preview is read first, outside any write: a change it refuses asks nothing.
        let dose = match self.dose_previewed(&input).await {
            Ok(dose) => dose,
            Err(refusal) => return refused(&refusal),
        };
        let asked = RequestAsked::Dose {
            article_id: input.article_id,
            dose: input.dose,
        };
        let waiting = self.request_asked(asked).await;
        answer_of(waiting.map(|waiting| DoseAsked { waiting, dose }))
    }
}
