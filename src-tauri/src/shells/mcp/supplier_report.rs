//! The reading tools of the supplier report (CPT-16.5), each named after the command of its screen
//! and calling the same operation (CPT-15.8, CPT-15.9): what is bought from each supplier and the
//! prices changed since a day (`read_supplier_report_inner`), what is bought from one supplier and
//! how its prices moved (`read_purchases_of_supplier_inner`), the offers of an article compared and
//! what retaining another would change (`compare_offers_of_article_inner`), and what the last change
//! of a price did (`read_last_price_change_of_article_inner`), each in its `*_with_exact_inner`
//! form. Every figure and sentence is written by the core as the screen shows it, with the exact
//! amounts beside. The recipes under their target are counted on the channel asked, the first
//! created when none is, a channel none has refused, on the parts counted the call asks,
//! as the other reading tools count it. They write nothing.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{answer_of, input_of, input_schema_of, refused};
use super::profitability::{CountedPartsInput, counted_parts_of};
use super::server::ComptoirMcp;
use crate::commands::{
    ShownOn, channel_asked_inner, compare_offers_of_article_with_exact_inner,
    read_last_price_change_of_article_with_exact_inner,
    read_purchases_of_supplier_with_exact_inner, read_supplier_report_with_exact_inner,
};
use crate::contract::{ExactPriceChange, ShownPriceChange, WithExact, present};
use crate::profitability::{CostsPorts, FullCostsPorts};

/// The supplier report since a day, its articles kept by a search.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SupplierReportInput {
    /// The first day of the report, `2026-09-01` (an example) or as a person types it; left out,
    /// the first day of the month two months before today's, as the application opens it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub since: Option<String>,
    /// A text the name of an article holds, which keeps the articles cheaper elsewhere and the
    /// prices changed of those articles alone; left out, every article.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub search: Option<String>,
    /// The identifier of the channel the recipes under their target are counted on, as
    /// `list_channels` gives it; left out, the first channel created. A channel none has is
    /// refused.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Option<Uuid>,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// The purchases of one supplier since a day.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PurchasesOfSupplierInput {
    /// The identifier of the supplier, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub supplier_id: Uuid,
    /// The first day read, `2026-09-01` (an example) or as a person types it; left out, the first
    /// day of the month two months before today's, as the report opens it.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub since: Option<String>,
}

/// The offers of an article compared, one of them selected.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OfferComparisonInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The identifier of the offer of the article selected, compared with its preferred one;
    /// left out, the cheapest offer that is not the preferred one.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Option<Uuid>,
    /// The identifier of the channel the rates of the recipes are read on, as `list_channels`
    /// gives it; left out, the first channel created. A channel none has is refused.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Option<Uuid>,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// The last change of the price of an article.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct LastPriceChangeInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The parts of a cost the figures count beside the material, which they always count:
    /// `labour`, `energy` and `workshop` (the share of the workshop), each `true` unless the call
    /// says `false`; left out of the call, every part is counted.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "CountedPartsInput")]
    pub counted_parts: Option<CountedPartsInput>,
}

/// What the last change of the price of an article did, `null` when there is none to tell.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LastPriceChange {
    price_change: Option<WithExact<ShownPriceChange, ExactPriceChange>>,
}

impl ComptoirMcp {
    /// The router of the reading tools of the supplier report.
    pub(super) fn supplier_report_tools() -> ToolRouter<Self> {
        Self::supplier_report_router()
    }
}

#[tool_router(router = supplier_report_router)]
impl ComptoirMcp {
    /// `read_supplier_report_with_exact_inner`, then the channel asked checked.
    #[tool(
        name = "read_supplier_report",
        input_schema = input_schema_of::<SupplierReportInput>(),
        title = "Supplier report",
        description = "The supplier report as the application shows it, today at the venue, since a day (`since`): the day read and the days it may start from (`since`, `choices`), its subtitle; what is bought from each supplier (`suppliers`: its offers preferred, its other offers, its prices changed and its latest price, each said); the articles cheaper at another supplier than at their preferred offer (`cheaperElsewhere`); and the prices changed since the day (`changedPrices`), each with its article, its supplier, its pack, its price now and before, its change, and the recipes that reach its article with those under their target on the channel asked (`channelId`), on the parts counted (`countedParts`). Every figure and sentence is written as the application shows it (`9,40 €`, `+3,3 %`), and `exact` gives, by `offerId` in the same order, each article cheaper elsewhere (`cheaperElsewhere`: the unit price of its preferred offer and of the cheapest, their difference, in euros, and that difference in percent) and each price changed (`changedPrices`: the amount of its pack now and before and the unit price each gives, in euros, and its change in percent) as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. A day after today is refused (`report_day_after_today`), then a channel none has (`unknown_channel` on `channelId`). `read_purchases_of_supplier` reads one supplier, `compare_offers_of_article` one article. Read only.",
        annotations(
            title = "Supplier report",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_supplier_report(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SupplierReportInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let shown_on = ShownOn {
            channel_id: input.channel_id,
            counted_parts: counted_parts_of(input.counted_parts),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let search = input.search.unwrap_or_default();
        // The day is checked by the operation, before the channel: a day after today is refused
        // first, as the description says.
        let read = async {
            let report =
                read_supplier_report_with_exact_inner(&ports, input.since, search, shown_on)
                    .await?;
            channel_asked_inner(ports.venue, input.channel_id).await?;
            Ok(report)
        };
        answer_of(read.await)
    }

    /// `read_purchases_of_supplier_with_exact_inner`.
    #[tool(
        name = "read_purchases_of_supplier",
        input_schema = input_schema_of::<PurchasesOfSupplierInput>(),
        title = "Purchases of a supplier",
        description = "What is bought from one supplier (`supplierId`) since a day (`since`), today at the venue, as the application shows it: its subtitle; each of its offers (`offers`) with its article, its pack, its price now and per unit, the day of that price, its change since the day and how many recipes reach its article; and the curve of each offer with more than one price since the day (`curves`, each price with its `day`, its `amount` and its change from the one before), or what is said when no price moved (`unchanged`). Every figure and sentence is written as the application shows it, and `exact` gives, by `offerId` in the same order, each offer (`offers`: the amount of its pack today and the unit price it gives, in euros, and its change since the day in percent) and each curve (`curves`: each price by its `id`, the amount of its pack and the figure drawn, in euros) as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. A day after today is refused (`report_day_after_today`), then an unknown supplier (`unknown_supplier`). Read only.",
        annotations(
            title = "Purchases of a supplier",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_purchases_of_supplier(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PurchasesOfSupplierInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer_of(
            read_purchases_of_supplier_with_exact_inner(&ports, input.supplier_id, input.since)
                .await,
        )
    }

    /// `compare_offers_of_article_with_exact_inner`, the channel asked checked first.
    #[tool(
        name = "compare_offers_of_article",
        input_schema = input_schema_of::<OfferComparisonInput>(),
        title = "Offers of an article compared",
        description = "The offers of one article (`articleId`) compared with its preferred one, today at the venue, as the application shows them: those of the variant of the offer selected (`offerId`, the cheapest other offer when left out), the preferred one first, each with its supplier, its pack, what the article costs per unit from it since its day and its difference with the preferred one (`offers`); and, for an offer selected that is not the preferred one, what retaining it would change (`ifChosen`): the recipes whose cost per unit changes, their rate on the channel asked (`channelId`), on the parts counted (`countedParts`), and the sentence of the application. Every figure and sentence is written as the application shows it, and `exact` gives each offer by `offerId` in the same order (`offers`: the amount of its pack and the unit price it gives, its difference per unit with the preferred one in euros and in percent) and each recipe of `ifChosen` by `recipeId` (its cost per unit before and after, in euros, and its rate on the channel, in percent) as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. A channel none has is refused (`unknown_channel` on `channelId`), then an unknown article (`unknown_article`), then an offer that is not one of its offers (`unknown_offer`). `choose_preferred_offer` retains an offer. Read only.",
        annotations(
            title = "Offers of an article compared",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn compare_offers_of_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OfferComparisonInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let shown_on = ShownOn {
            channel_id: input.channel_id,
            counted_parts: counted_parts_of(input.counted_parts),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let read = async {
            channel_asked_inner(ports.venue, input.channel_id).await?;
            compare_offers_of_article_with_exact_inner(
                &ports,
                input.article_id,
                input.offer_id,
                shown_on,
            )
            .await
        };
        answer_of(read.await)
    }

    /// `read_last_price_change_of_article_with_exact_inner`.
    #[tool(
        name = "read_last_price_change_of_article",
        input_schema = input_schema_of::<LastPriceChangeInput>(),
        title = "Last price change of an article",
        description = "What the last change of the price of the preferred offer of one article (`articleId`) did, today at the venue, on the parts counted (`countedParts`), as the application tells it (`priceChange`): its title and its tone, the recipes whose cost per unit changed, each before and today, and one sentence for each margin under its target that the change lowered and each margin a fall raised to its target, on every channel. `priceChange` is `null` for an article without an offer, or whose preferred offer has no earlier price of another amount. Every figure and sentence is written as the application shows it, and `exact` gives the amount of the pack before and now and each recipe by `recipeId` in the same order (its cost per unit before and after, in euros; `rate` is `null`) as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. An unknown article is refused (`unknown_article`). Read only.",
        annotations(
            title = "Last price change of an article",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_last_price_change_of_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: LastPriceChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let (purchasing, recipes) = (self.purchasing().ports().await, self.recipes().ports());
        let venue = self.venue().ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let read = read_last_price_change_of_article_with_exact_inner(
            &ports,
            input.article_id,
            counted_parts_of(input.counted_parts),
        )
        .await;
        answer_of(read.map(|price_change| LastPriceChange { price_change }))
    }
}
