//! The tools that write many objects in one call (CPT-16.12): a recipe written whole and the
//! prices of a supplier changed together. Neither writes: each asks its write as a request to
//! validate (`ask_request_inner`, CPT-16.11), which checks it by the rules of its operation in a
//! unit that keeps nothing, refuses it now on the path of its field, or keeps it waiting in
//! Activité, where a person accepts it, which writes it whole, or refuses it (Q-209). A recipe is
//! the creation from a draft (`DraftCreation`, CPT-24.6): its input is that of a draft created,
//! but for the times of its steps, whole minutes as `add_step` takes them. The prices are added in
//! one unit by `add_purchase_prices` of Purchasing, refused whole when one is.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize, Serializer};
use uuid::Uuid;

use super::answers::{QuantityInput, answer_of, input_of, input_schema_of, refused};
use super::server::ComptoirMcp;
use crate::contract::{
    AskedPriceTyped, ErrorDto, PriceOfTheListReason, RequestAsked, Unit, present,
};

/// A recipe written whole, as a draft is created: its name, its yield, its category or a new one,
/// its lines and its steps, in their order.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct WholeRecipeInput {
    /// Its name, unique whatever the case of its letters.
    pub name: String,
    /// What a batch of the recipe yields, above zero: a mass, a volume or a number of pieces.
    #[serde(rename = "yield")]
    pub recipe_yield: QuantityInput,
    /// What a piece of a yield in pieces is called, such as `parts`; left out otherwise.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String")]
    pub yield_noun: Option<String>,
    /// The identifier of the category of the recipe, as `list_categories` gives it; left out for
    /// none, or with `newCategory`.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub category_id: Option<Uuid>,
    /// The name of a new category created with the recipe, its colour and its icon chosen by its
    /// name; left out for none, or with `categoryId`, which wins when both are given.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String")]
    pub new_category: Option<String>,
    /// Its components, in their order.
    pub lines: Vec<WholeRecipeLineInput>,
    /// Its steps, in their order.
    pub steps: Vec<WholeRecipeStepInput>,
}

/// What a line of a recipe written whole is a quantity of: an article or a recipe by its
/// identifier, or a new ingredient, an article created with the recipe, without an offer, under
/// its name and in its unit; an article already named so, whatever the case of its letters, is
/// taken instead, and two lines of one new name make one article.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub enum WholeRecipeContentInput {
    /// An article, by its identifier as `list_articles` gives it.
    Article {
        #[schemars(with = "String", extend("format" = "uuid"))]
        id: Uuid,
    },
    /// A recipe nested in it, by its identifier as `list_recipes` gives it.
    Recipe {
        #[schemars(with = "String", extend("format" = "uuid"))]
        id: Uuid,
    },
    /// A new ingredient, by its name and the unit of its article.
    NewIngredient { name: String, unit: Unit },
}

/// A line of a recipe written whole: what it is a quantity of, its quantity, its note.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct WholeRecipeLineInput {
    pub content: WholeRecipeContentInput,
    /// How much goes into the recipe, above zero: in the dimension of the article's unit, or of
    /// the nested recipe's yield.
    pub quantity: QuantityInput,
    /// A note of at most 120 characters.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String")]
    pub note: Option<String>,
}

/// A step of a recipe written whole: its text, its times in whole minutes, and its appliance by
/// its name or its identifier.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct WholeRecipeStepInput {
    pub text: String,
    /// Whole minutes of work, from 1 to 43200.
    #[serde(
        default,
        deserialize_with = "present",
        serialize_with = "minutes_written",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub working_time: Option<i32>,
    /// The appliance the step uses by its name, such as `four`, given with its time: the
    /// appliance of the venue of that name, whatever its accents and case, or else a name without
    /// an appliance. Left out when `applianceId` is given.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String")]
    pub appliance: Option<String>,
    /// The identifier of the appliance of the venue the step uses, as a tool gave it, given with
    /// its time in the place of `appliance`.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub appliance_id: Option<Uuid>,
    /// Whole minutes in the appliance, from 1 to 43200, given with the appliance.
    #[serde(
        default,
        deserialize_with = "present",
        serialize_with = "minutes_written",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub appliance_time: Option<i32>,
    /// Whole minutes of rest, from 1 to 43200.
    #[serde(
        default,
        deserialize_with = "present",
        serialize_with = "minutes_written",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "i32", range(min = 1, max = 43200))]
    pub resting_time: Option<i32>,
}

/// A time of a step as a draft created takes it: whole minutes written.
fn minutes_written<S: Serializer>(minutes: &Option<i32>, serializer: S) -> Result<S::Ok, S::Error> {
    match minutes {
        Some(minutes) => serializer.serialize_str(&minutes.to_string()),
        None => serializer.serialize_none(),
    }
}

/// The prices of offers of one supplier from one day.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SupplierPricesInput {
    /// The identifier of the supplier, as `list_suppliers` gives it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub supplier_id: Uuid,
    /// The day every price applies from, `2025-11-12` for example: 2000-01-01 or later, tomorrow
    /// at the latest.
    pub date: String,
    /// The prices, at least one, each of an offer of that supplier without a price that day, each
    /// offer once.
    #[schemars(length(min = 1))]
    pub prices: Vec<SupplierPriceInput>,
}

/// A price of the prices of a supplier: its offer and the amount of its pack.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SupplierPriceInput {
    /// The identifier of the offer, as `read_article` gives it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Uuid,
    /// The amount of the pack in euros, excluding tax, zero or more, as a decimal text such as
    /// `9,40`.
    pub amount: String,
}

/// A refusal of the prices of a supplier as the tool answers it, on the fields it takes: an offer
/// of another supplier is `invalid_input` on the path of its offer (`prices.6.offerId`), with the
/// message of the core; a day refused is refused on `date`, the name of the field of every dated
/// input of the tools. Any other refusal is answered as the command answers it, a price refused
/// `price_of_the_list_refused` with its reason, the path of its offer and the sentence of the
/// window. A path counts the prices from 0, the message and the sentence from 1.
fn on_the_fields_of_the_tool(refusal: ErrorDto) -> ErrorDto {
    match refusal {
        ErrorDto::PriceOfTheListRefused { message, data }
            if data.reason == PriceOfTheListReason::OfferOfAnotherSupplier =>
        {
            ErrorDto::invalid_input(data.field, &message)
        }
        ErrorDto::InvalidInput { message, mut data } if data.field == "day" => {
            data.field = "date".to_string();
            ErrorDto::InvalidInput { message, data }
        }
        other => other,
    }
}

impl ComptoirMcp {
    /// The router of the tools that write many objects in one call.
    pub(super) fn in_one_call_tools() -> ToolRouter<Self> {
        Self::in_one_call_router()
    }
}

#[tool_router(router = in_one_call_router)]
impl ComptoirMcp {
    /// `ask_request_inner` of a recipe written whole.
    #[tool(
        name = "create_whole_recipe",
        input_schema = input_schema_of::<WholeRecipeInput>(),
        title = "Ask to create a whole recipe",
        description = "Asks a person to create a whole recipe in one write: its `name`, its `yield` with `yieldNoun` for pieces, its category (`categoryId`) or a new one (`newCategory`), its `lines` in their order, each an article, a nested recipe or a new ingredient (`{\"kind\": \"new_ingredient\", \"name\", \"unit\"}`, an article created without an offer, or the article of that name when one exists) with its `quantity` and `note`, and its `steps` in their order, each with its text, its times in whole minutes and its appliance by its name or its identifier. Prefer it to `create_recipe` then `add_component` and `add_step` one by one. Changes nothing now: it leaves a request to validate, which waits in Activit\u{E9} until a person accepts it, which creates it whole, or refuses it. A recipe the rules refuse is refused now on the path of its field (`lines.2.quantity.value`, `steps.1.text`), and nothing is asked. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activit\u{E9}, and `request`, what the person will be asked: the request as Activit\u{E9} lists it, who asked it, `verbShown`, `objectShown` and `detailShown`. The request is kept in the change journal with your name.",
        annotations(
            title = "Ask to create a whole recipe",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_whole_recipe(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: WholeRecipeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let recipe = match serde_json::to_value(&input) {
            Ok(recipe) => recipe,
            Err(error) => return Err(ErrorData::internal_error(error.to_string(), None)),
        };
        answer_of(
            self.request_asked(RequestAsked::WholeRecipe { recipe })
                .await,
        )
    }

    /// `ask_request_inner` of the prices of a supplier.
    #[tool(
        name = "add_supplier_prices",
        input_schema = input_schema_of::<SupplierPricesInput>(),
        title = "Ask to add the prices of a supplier",
        description = "Asks a person to add the new prices of offers of one supplier (`supplierId`) from one day (`date`, `2025-11-12` for example) in one write: `prices`, at least one, each the identifier of an offer of that supplier (`offerId`) and the amount of its pack in euros, excluding tax (`amount`). For a single price, `add_purchase_price` applies it at once. Changes nothing now: it leaves a request to validate, which waits in Activit\u{E9} until a person accepts it, which adds every price, or refuses it. The prices are refused whole when one is, now, and nothing is asked: an amount that is no decimal `invalid_input` on `prices.3.amount`, an offer of another supplier `invalid_input` on `prices.3.offerId`; an offer none has, an offer that has a price that day already or an offer given twice in the list `price_of_the_list_refused`, its `data` saying `field` (`prices.3.offerId`), `reason` (`unknown_offer`, `date_already_priced`, `offer_given_twice`) and `said`, the sentence of the application. A path counts the prices from 0, a message and a sentence from 1: `prices.3` is the fourth price, the price 4 of the list. Answers `requestId`, `state` (`waiting`), `said`, the sentence of the application saying a person validates it in Activit\u{E9}, and `request`, what the person will be asked: the request as Activit\u{E9} lists it, who asked it, `verbShown`, `objectShown` and `detailShown`. The request is kept in the change journal with your name.",
        annotations(
            title = "Ask to add the prices of a supplier",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_supplier_prices(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SupplierPricesInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let asked = RequestAsked::SupplierPrices {
            supplier_id: input.supplier_id,
            day: input.date,
            prices: input
                .prices
                .into_iter()
                .map(|price| AskedPriceTyped {
                    offer_id: price.offer_id,
                    amount: price.amount,
                })
                .collect(),
        };
        answer_of(
            self.request_asked(asked)
                .await
                .map_err(on_the_fields_of_the_tool),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::whole_recipe_read;
    use crate::contract::{DraftCreation, DraftLineKept};

    /// A recipe written whole, as the tool takes it, is read by the core as the draft it creates,
    /// each time whole minutes written, each field left out left out.
    #[test]
    fn a_whole_recipe_is_read_by_the_core_as_a_draft_created() {
        let arguments = serde_json::json!({
            "name": "Tarte exemple",
            "yield": { "value": "8", "unit": "piece" },
            "yieldNoun": "parts",
            "newCategory": "Tartes exemple",
            "lines": [
                { "content": { "kind": "article", "id": Uuid::nil() }, "quantity": { "value": "100", "unit": "gram" }, "note": "froid" },
                { "content": { "kind": "new_ingredient", "name": "Amande exemple", "unit": "gram" }, "quantity": { "value": "30", "unit": "gram" } },
            ],
            "steps": [
                { "text": "Cuire.", "workingTime": 5, "appliance": "four", "applianceTime": 30 },
                { "text": "Reposer.", "restingTime": 60 },
            ],
        });
        let serde_json::Value::Object(arguments) = arguments else {
            unreachable!("an object");
        };
        let input: WholeRecipeInput = input_of(arguments).expect("the input");

        let draft: DraftCreation =
            whole_recipe_read(&serde_json::to_value(&input).expect("JSON")).expect("a draft");

        assert_eq!(draft.name, "Tarte exemple");
        assert_eq!(draft.new_category.as_deref(), Some("Tartes exemple"));
        assert_eq!(draft.category_id, None);
        assert_eq!(draft.lines[0].note.as_deref(), Some("froid"));
        assert_eq!(draft.lines[1].note, None);
        assert!(matches!(
            &draft.lines[1].content,
            DraftLineKept::NewIngredient { name, .. } if name == "Amande exemple"
        ));
        assert_eq!(draft.steps[0].working_time.as_deref(), Some("5"));
        assert_eq!(draft.steps[0].appliance_time.as_deref(), Some("30"));
        assert_eq!(draft.steps[0].resting_time, None);
        assert_eq!(draft.steps[1].resting_time.as_deref(), Some("60"));
        assert_eq!(draft.steps[1].appliance_id, None);
    }
}
