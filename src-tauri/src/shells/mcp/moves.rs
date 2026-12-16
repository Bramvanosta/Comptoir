//! The tools of the move of an offer and of the merge of two articles (CPT-15.14). Moving an offer
//! deletes nothing and is one change: `move_offer` calls `move_offer_inner` on the Purchasing the
//! assistant writes, applied at once and journaled with its name. Merging two articles deletes the
//! article merged and changes every recipe that holds it, so the assistant only asks it (Q-209,
//! Q-416): `merge_articles` reads its preview, asks it as a request to validate
//! (`ask_request_inner`, CPT-16.11), writes nothing in Purchasing nor Recipes, and answers the
//! preview with the sentence of the core saying a person validates it in Activité, where
//! `accept_request` runs it. `preview_article_merge` reads what a merge would change.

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
use crate::commands::{
    ArticleMergeAsked, OfferMoveAsked, move_offer_inner, preview_article_merge_inner,
};
use crate::contract::{ErrorDto, RequestAsked, ShownArticleMerge, present};
use crate::profitability::{CostsPorts, FullCostsPorts};

/// The move of an offer to another article.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OfferMoveInput {
    /// The identifier of the offer, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Uuid,
    /// The identifier of the article it goes to, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The identifier of the variant of that article it goes into, as `read_article` gives it:
    /// required when the article has variants, left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub variant_id: Option<Uuid>,
}

/// The merge of an article into the one kept.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ArticleMergeInput {
    /// The identifier of the article kept, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub kept_article_id: Uuid,
    /// The identifier of the article merged into it, which would disappear, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub merged_article_id: Uuid,
    /// The identifier of the offer, of either article, the article kept prefers after the merge;
    /// left out for its own preferred offer, or the merged article's when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub preferred_offer_id: Option<Uuid>,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// A merge asked: the request that waits for a person, what the core says of it, and what the
/// merge would change, as its preview reads it.
#[derive(Debug, Serialize)]
struct MergeAsked {
    #[serde(flatten)]
    waiting: RequestWaiting,
    merge: ShownArticleMerge,
}

impl ArticleMergeInput {
    fn asked(&self) -> ArticleMergeAsked {
        ArticleMergeAsked {
            kept_article_id: self.kept_article_id,
            merged_article_id: self.merged_article_id,
            preferred_offer_id: self.preferred_offer_id,
        }
    }
}

impl ComptoirMcp {
    /// The router of the tools of the move and the merge.
    pub(super) fn moves_tools() -> ToolRouter<Self> {
        Self::moves_router()
    }

    /// What the merge would change, today at the venue on the parts counted asked, or the refusal of
    /// the merge.
    async fn merge_previewed(
        &self,
        input: &ArticleMergeInput,
    ) -> Result<ShownArticleMerge, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        preview_article_merge_inner(
            &purchasing,
            &costs,
            input.asked(),
            counted_parts_of(input.counted_parts),
        )
        .await
    }
}

#[tool_router(router = moves_router)]
impl ComptoirMcp {
    /// `move_offer_inner`.
    #[tool(
        name = "move_offer",
        input_schema = input_schema_of::<OfferMoveInput>(),
        title = "Move an offer to another article",
        description = "Moves an offer to another article (`articleId`), into one of its variants when it has variants (`variantId`, required then), with its purchase prices, its supplier and its details: applied at once, one change. The offer becomes the preferred one of an article that had none; the preferred offer of an article or a variant that has other offers is not moved until another is chosen, an offer a recipe is pinned on is not moved, and its pack must convert to the unit of the article. Answers the offer as `read_article` lists it on the article it went to, with its unit price there. Kept in the change journal with your name.",
        annotations(
            title = "Move an offer to another article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn move_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OfferMoveInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let asked = OfferMoveAsked {
            offer_id: input.offer_id,
            article_id: input.article_id,
            variant_id: input.variant_id,
        };
        answer_of(move_offer_inner(&self.purchasing().ports().await, asked).await)
    }

    /// `preview_article_merge_inner`.
    #[tool(
        name = "preview_article_merge",
        input_schema = input_schema_of::<ArticleMergeInput>(),
        title = "What merging two articles would change",
        description = "What merging an article (`mergedArticleId`) into the one kept (`keptArticleId`) would change, today at the venue, on the parts counted (`countedParts`): `title`; `changes`, each recipe that follows the article merged with its cost per unit once merged, the offers it moves and the offer the article kept prefers after it; `offersMoved`, the offers it moves, each by its identifier; `preferredOfferId`, the offer the article kept prefers after it, the one given or, left out, its own preferred offer, or the merged article's when it has none; `recipesFollowing`, the recipes that follow the article merged; `recipesHoldingBoth` and `holdingBothSaid`, the recipes that hold both and keep two lines; `text`, `note` and `footnote`, every sentence written by the core. A merge that would be refused is refused as `merge_articles` refuses it. Read only.",
        annotations(
            title = "What merging two articles would change",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn preview_article_merge(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleMergeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(self.merge_previewed(&input).await)
    }

    /// `preview_article_merge_inner`, then `ask_request_inner` of the merge.
    #[tool(
        name = "merge_articles",
        input_schema = input_schema_of::<ArticleMergeInput>(),
        title = "Ask to merge two articles",
        description = "Asks a person to merge an article (`mergedArticleId`) into the one kept (`keptArticleId`): its offers would move to the article kept, which would prefer `preferredOfferId`, the identifier of the offer, of either article, the article kept prefers after the merge (left out for its own preferred offer, or the merged article's when it has none), every recipe that holds it would hold the article kept, and the article merged would disappear. Changes nothing now: it leaves a request to validate, which waits in Activité until a person accepts it, which merges them, or refuses it. A merge the rules refuse is refused now and nothing is asked. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activité, `request`, what the person will be asked, the request as Activité lists it (`verbShown`, `objectShown`, `detailShown`), and `merge`, what it would change as `preview_article_merge` reads it. The request is kept in the change journal with your name.",
        annotations(
            title = "Ask to merge two articles",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn merge_articles(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleMergeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        // The preview is read first, outside any write: a merge it refuses asks nothing.
        let merge = match self.merge_previewed(&input).await {
            Ok(merge) => merge,
            Err(refusal) => return refused(&refusal),
        };
        let asked = RequestAsked::Merge {
            merged_article_id: input.merged_article_id,
            kept_article_id: input.kept_article_id,
            preferred_offer_id: input.preferred_offer_id,
        };
        let waiting = self.request_asked(asked).await;
        answer_of(waiting.map(|waiting| MergeAsked { waiting, merge }))
    }
}
