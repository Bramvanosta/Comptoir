//! The reading tools of the journal and of the requests (CPT-16.5): what the assistant reads of
//! Activité. `list_changes` calls `list_changes_inner`, the changes by write, the latest first, as
//! the journal's command reads them, with whether each was undone; `list_requests` calls
//! `list_requests_of_a_page_inner`, the requests of the states asked as their lines on top of
//! Activité say them, with who decided each and when: the assistant learns there what became of
//! the requests it asked. They write nothing.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::answers::{
    OBJECTS_PER_PAGE, answer_of, input_of, input_schema_of, next_of, refused, skipped_of,
};
use super::server::ComptoirMcp;
use crate::commands::{list_changes_inner, list_requests_of_a_page_inner};
use crate::contract::{
    ErrorDto, JournalQuery, RequestPageAsked, RequestStateShown, RequestWithItsDecision,
};
use crate::profitability::{CostsPorts, FullCostsPorts};

/// Which page of the journal is asked, of one actor or of all.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ChangesPageInput {
    /// The key of an actor, as a change gives it in `actor.key`, for its changes alone. Left out,
    /// or null, for the changes of every actor.
    #[serde(default)]
    pub actor: Option<String>,
    /// The mark of the next page, as the previous page gave it in `next`. Left out, or null, for
    /// the first page.
    #[serde(default)]
    pub after: Option<String>,
}

/// A state of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum RequestStateInput {
    Waiting,
    Accepted,
    Refused,
}

/// Which page of the requests is asked, of which states.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct RequestsPageInput {
    /// The states of the requests listed: `waiting`, `accepted`, `refused`. Left out, null or
    /// empty, every state.
    #[serde(default)]
    pub states: Option<Vec<RequestStateInput>>,
    /// The mark of the next page, as the previous page gave it in `next`. Left out, or null, for
    /// the first page.
    #[serde(default)]
    pub after: Option<String>,
}

/// Every state a request is in.
const EVERY_STATE: [RequestStateShown; 3] = [
    RequestStateShown::Waiting,
    RequestStateShown::Accepted,
    RequestStateShown::Refused,
];

impl RequestsPageInput {
    /// The states asked, every state when none is.
    fn states(&self) -> Vec<RequestStateShown> {
        match self.states.as_deref() {
            None | Some([]) => EVERY_STATE.to_vec(),
            Some(states) => {
                let mut asked: Vec<RequestStateShown> = Vec::new();
                for state in states {
                    let shown = match state {
                        RequestStateInput::Waiting => RequestStateShown::Waiting,
                        RequestStateInput::Accepted => RequestStateShown::Accepted,
                        RequestStateInput::Refused => RequestStateShown::Refused,
                    };
                    if !asked.contains(&shown) {
                        asked.push(shown);
                    }
                }
                asked
            }
        }
    }
}

/// A page of the requests: each with its decision, the count of those waiting written, and the
/// mark of the next page.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RequestsPage {
    requests: Vec<RequestWithItsDecision>,
    count_shown: String,
    next: Option<String>,
}

impl ComptoirMcp {
    /// The router of the reading tools of the journal and of the requests.
    pub(super) fn activity_tools() -> ToolRouter<Self> {
        Self::activity_router()
    }

    async fn requests_page(&self, input: RequestsPageInput) -> Result<RequestsPage, ErrorDto> {
        let skipped = skipped_of(input.after.as_deref())?;
        let purchasing = self.purchasing().ports().await;
        let recipes = self.recipes().ports();
        let venue = self.venue().ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let journal = self.journal();
        let journal = journal.ports().await?;
        let asked = RequestPageAsked {
            states: input.states(),
            skipped,
            count: OBJECTS_PER_PAGE,
        };
        let page = list_requests_of_a_page_inner(purchasing.unit, &journal, &costs, asked).await?;
        let next = next_of(skipped, page.requests.len(), page.total);
        Ok(RequestsPage {
            requests: page.requests,
            count_shown: page.count_shown,
            next,
        })
    }
}

#[tool_router(router = activity_router)]
impl ComptoirMcp {
    /// `list_changes_inner`.
    #[tool(
        name = "list_changes",
        input_schema = input_schema_of::<ChangesPageInput>(),
        title = "Change journal",
        description = "The changes kept in the change journal, one per write, the latest first, fifty a page, of one actor when `actor` gives its key, as Activité lists them; `today` and `yesterday` are the days at the station. Each change with its write (`write`), its instant (`happenedAt`, in UTC) and its day and time at the station, its actor (`actor`: `kind` `person`, `assistant` or `system`, its `key`, its `nameShown`), its action (`created`, `changed`, `deleted`), its object with the names it had then (`object`), its fields with their values before and after (`fields`), every entry of its write (`entries`), the write it undoes when it is an undo (`undoes`), and the write that undid it, `null` for a write that stands (`undoneBy`). A request asked waits in `list_requests` and is not a change; its decision is. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Change journal",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_changes(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ChangesPageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let query = JournalQuery {
            actor: input.actor,
            after: input.after,
            search: None,
        };
        let journal = self.journal();
        let read = async { list_changes_inner(&journal.ports().await?, query).await };
        answer_of(read.await)
    }

    /// `list_requests_of_a_page_inner`, by page.
    #[tool(
        name = "list_requests",
        input_schema = input_schema_of::<RequestsPageInput>(),
        title = "Requests to validate",
        description = "The requests the assistants asked (a deletion, a removal, a merge of two articles, a recipe written whole, the prices of a supplier), of the states asked (`states`: `waiting`, `accepted`, `refused`; every state when left out), the waiting ones the earliest asked first, then the decided ones the latest decided first, fifty a page, each as Activité lists it: its `id`, its `state`, what it `asks` (`deletion`, `supplierPrices`, `wholeRecipe`, `merge`), the assistant that asked it (`actor`), the sentences of its line (`verbShown`, `objectShown`, `detailShown`), its time at the station and its instant (`time`, `askedAt`); and who decided it and when (`decided`: the person at a station as `actor`, `day` and `time` at the station, `decidedAt` in UTC), `null` while it waits. `countShown` says how many wait, as the application says it. A request accepted is applied; one refused wrote nothing. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Requests to validate",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_requests(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: RequestsPageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        answer_of(self.requests_page(input).await)
    }
}
