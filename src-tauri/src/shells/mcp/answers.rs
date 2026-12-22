//! What the tools take and answer as a model reads them: their arguments read by the tool, a
//! refusal of their shape named by its field; an amount or a quantity taken as the decimal text a
//! person types and answered as its exact ratio beside a decimal text rounded to the hundredth; a
//! refusal answered as a result marked as an error, its first text the refusal's message, its
//! second text and its structured content the refusal, with its kind and its data; a list answered
//! in pages of fifty, the page size of the journal's reading.

use std::any::Any;
use std::sync::Arc;

use comptoir_journal::CHANGES_PER_PAGE;
use comptoir_kernel::{self as kernel, Amount, BigInt, RatioWireForm};
use rmcp::ErrorData;
use rmcp::handler::server::common::schema_for_input;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};
use rmcp::schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::contract::ErrorDto;

/// How many objects a page of a list holds: as many as a page of the journal (CPT-09.4), little
/// enough that a page stays far under the size a client accepts.
pub const OBJECTS_PER_PAGE: usize = CHANGES_PER_PAGE;

/// The most digits of the mark of a page: far more objects than a station keeps.
const MOST_DIGITS_OF_A_MARK: usize = 9;

/// The key of the decimal text answered beside an exact ratio.
pub const ROUNDED: &str = "rounded";

/// Which page of a list is asked.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PageInput {
    /// The mark of the next page, as the previous page gave it in `next`. Left out, or null, for
    /// the first page.
    #[serde(default)]
    pub after: Option<String>,
}

/// One object, by its identifier.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct IdInput {
    /// The identifier, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
}

/// A quantity as a person types it, as the commands take it.
pub use crate::contract::TypedQuantity as QuantityInput;

/// The answer of an operation: its JSON, each exact ratio with its decimal text rounded to the
/// hundredth beside it; or its refusal.
pub fn answer_of<T: Serialize>(answered: Result<T, ErrorDto>) -> Result<CallToolResult, ErrorData> {
    match answered {
        Ok(value) => {
            let mut value = serde_json::to_value(value).map_err(internal)?;
            with_rounded_ratios(&mut value);
            let text = serde_json::to_string(&value).map_err(internal)?;
            Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
        }
        Err(error) => refused(&error),
    }
}

/// A refusal as a tool answers it, `{"kind", "message", "data"}`: a result marked as an error,
/// whose first text is the refusal's message, a sentence, and whose second text and structured
/// content are the refusal itself, as MCP asks a structured content to be given as a text too.
pub fn refused(refusal: &impl Serialize) -> Result<CallToolResult, ErrorData> {
    let structured = serde_json::to_value(refusal).map_err(internal)?;
    let message = structured
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let json = serde_json::to_string(&structured).map_err(internal)?;
    let mut result =
        CallToolResult::error(vec![ContentBlock::text(message), ContentBlock::text(json)]);
    result.structured_content = Some(structured);
    Ok(result)
}

fn internal(error: serde_json::Error) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

/// The input of a tool read from its arguments, or the refusal of their shape as `invalid_input`
/// on the path of the field (`pieceWeight.value`, `id`): a key the input does not name, a field
/// missing, a value of another type, `null` where it is not taken, an identifier that is no UUID.
/// MCP holds such a refusal for an error of the tool's execution, which the assistant reads and
/// corrects, not one of the protocol.
pub fn input_of<T: DeserializeOwned>(arguments: JsonObject) -> Result<T, ErrorDto> {
    serde_path_to_error::deserialize(Value::Object(arguments)).map_err(|refusal| {
        let message = refusal.inner().to_string();
        let path = refusal.path().to_string();
        let parent = if path == "." { None } else { Some(path) };
        let field = match missing_field_of(&message) {
            Some(missing) => {
                parent.map_or_else(|| missing.to_string(), |p| format!("{p}.{missing}"))
            }
            None => parent.unwrap_or_default(),
        };
        ErrorDto::invalid_input(field, &message)
    })
}

/// The field serde says is missing, which the path of its refusal does not hold.
fn missing_field_of(message: &str) -> Option<&str> {
    message
        .strip_prefix("missing field `")
        .and_then(|rest| rest.split('`').next())
}

/// The input schema of a tool as the assistant reads it: the schema of `T` as rmcp makes it,
/// without the `default` schemars gives a field that may be left out (its `null` would say that
/// `null` is taken where it is refused), each description on one line.
pub fn input_schema_of<T: JsonSchema + Any>() -> Arc<JsonObject> {
    let made = schema_for_input::<T>()
        .unwrap_or_else(|e| panic!("the input schema of {}: {e}", std::any::type_name::<T>()));
    let mut schema = Value::Object(made.as_ref().clone());
    tidied(&mut schema);
    let Value::Object(schema) = schema else {
        unreachable!("a schema stays an object");
    };
    Arc::new(schema)
}

fn tidied(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some(Value::Object(properties)) = object.get_mut("properties") {
                for property in properties.values_mut() {
                    if let Value::Object(property) = property {
                        property.remove("default");
                    }
                }
            }
            if let Some(Value::String(description)) = object.get_mut("description") {
                *description = description.split_whitespace().collect::<Vec<_>>().join(" ");
            }
            object.values_mut().for_each(tidied);
        }
        Value::Array(values) => values.iter_mut().for_each(tidied),
        _ => {}
    }
}

/// Adds to every exact ratio of `value`, an object of a `numerator` and a `denominator`, its
/// decimal text rounded to the hundredth, under `rounded`.
fn with_rounded_ratios(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some(rounded) = rounded_of(object) {
                object.insert(ROUNDED.to_string(), Value::String(rounded));
                return;
            }
            object.values_mut().for_each(with_rounded_ratios);
        }
        Value::Array(values) => values.iter_mut().for_each(with_rounded_ratios),
        _ => {}
    }
}

/// The decimal text of an object that is a ratio, as the operations answer one: two texts alone.
fn rounded_of(object: &Map<String, Value>) -> Option<String> {
    let [numerator, denominator] = ["numerator", "denominator"].map(|key| object.get(key));
    let (Some(Value::String(numerator)), Some(Value::String(denominator))) =
        (numerator, denominator)
    else {
        return None;
    };
    if object.len() != 2 {
        return None;
    }
    let ratio = RatioWireForm {
        numerator: numerator.clone(),
        denominator: denominator.clone(),
    }
    .read()
    .ok()?;
    Some(decimal_of(&ratio))
}

/// A ratio as a decimal text rounded to the hundredth, half going away from zero as the kernel
/// rounds an amount to the cent, its decimals after a comma as a person writes them: `9,40`,
/// `-0,05`, `1250,00`. `Ratio::parse` reads it back.
pub fn decimal_of(ratio: &kernel::Ratio) -> String {
    let hundredths = Amount::of_euros(ratio.clone()).rounded_to_cents();
    let hundred = BigInt::from(100);
    let sign = if hundredths < BigInt::from(0) {
        "-"
    } else {
        ""
    };
    let magnitude = if hundredths < BigInt::from(0) {
        -hundredths
    } else {
        hundredths
    };
    format!(
        "{sign}{},{:0>2}",
        &magnitude / &hundred,
        (&magnitude % &hundred).to_string()
    )
}

/// A page of a list: the objects after the mark `after`, fifty at most, and the mark of the next
/// page, `None` on the last. A mark is the number of objects before its page, written as a page
/// gives it: a malformed text is refused on `after`; a mark beyond the end gives an empty last
/// page.
pub fn page_of<T>(
    objects: Vec<T>,
    after: Option<&str>,
) -> Result<(Vec<T>, Option<String>), ErrorDto> {
    page_of_size(objects, after, OBJECTS_PER_PAGE)
}

/// A page of a list of `size` objects at most, as `page_of` reads it.
pub fn page_of_size<T>(
    objects: Vec<T>,
    after: Option<&str>,
    size: usize,
) -> Result<(Vec<T>, Option<String>), ErrorDto> {
    let skipped = skipped_of(after)?;
    let total = objects.len();
    let page: Vec<T> = objects.into_iter().skip(skipped).take(size).collect();
    let next = next_of(skipped, page.len(), total);
    Ok((page, next))
}

/// The size of a page asked, from 1 to fifty, fifty when it is left out: refused on `pageSize`
/// otherwise.
pub fn page_size_of(asked: Option<u32>) -> Result<usize, ErrorDto> {
    match asked.map(usize::try_from) {
        None => Ok(OBJECTS_PER_PAGE),
        Some(Ok(size)) if (1..=OBJECTS_PER_PAGE).contains(&size) => Ok(size),
        Some(_) => Err(ErrorDto::invalid_input(
            "pageSize",
            "the size of a page is a whole number from 1 to 50",
        )),
    }
}

/// How many objects come before the page whose mark is `after`, none for the first page: a
/// malformed mark is refused on `after`.
pub fn skipped_of(after: Option<&str>) -> Result<usize, ErrorDto> {
    match after {
        Some(mark) => mark_of(mark).ok_or_else(|| {
            ErrorDto::invalid_input(
                "after",
                "the mark of the next page is the one a page gave as its next",
            )
        }),
        None => Ok(0),
    }
}

/// The mark of the page after one of `count` objects that `skipped` objects came before, in a list
/// of `total`: `None` on the last.
pub fn next_of(skipped: usize, count: usize, total: usize) -> Option<String> {
    let read = skipped.saturating_add(count);
    (read < total).then(|| read.to_string())
}

/// The number of objects a mark gives: a whole number above zero in base ten, without a sign or a
/// leading zero, of at most nine digits.
fn mark_of(text: &str) -> Option<usize> {
    let first = text.chars().next()?;
    let written = ('1'..='9').contains(&first)
        && text.len() <= MOST_DIGITS_OF_A_MARK
        && text.bytes().all(|byte| byte.is_ascii_digit());
    written.then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::Unit;

    fn decimal(numerator: i64, denominator: i64) -> String {
        decimal_of(&kernel::Ratio::of(numerator, denominator))
    }

    #[test]
    fn a_ratio_is_written_rounded_to_the_hundredth_half_away_from_zero() {
        assert_eq!(decimal(47, 5), "9,40");
        assert_eq!(decimal(1, 200), "0,01");
        assert_eq!(decimal(-1, 200), "-0,01");
        assert_eq!(decimal(-1, 1000), "0,00");
        assert_eq!(decimal(125_000, 100), "1250,00");
        assert_eq!(decimal(188, 1000), "0,19");
        assert_eq!(decimal(-205, 100), "-2,05");
        assert_eq!(decimal(0, 1), "0,00");
    }

    #[test]
    fn the_rounded_text_is_added_beside_each_ratio_alone() {
        let mut value = serde_json::json!({
            "amount": {"numerator": "47", "denominator": "5"},
            "list": [{"value": {"numerator": "1", "denominator": "3"}, "unit": "kilogram"}],
            "other": {"numerator": "1", "denominator": "2", "unit": "gram"},
            "name": "Article exemple",
        });

        with_rounded_ratios(&mut value);

        assert_eq!(
            value,
            serde_json::json!({
                "amount": {"numerator": "47", "denominator": "5", "rounded": "9,40"},
                "list": [{
                    "value": {"numerator": "1", "denominator": "3", "rounded": "0,33"},
                    "unit": "kilogram",
                }],
                "other": {"numerator": "1", "denominator": "2", "unit": "gram"},
                "name": "Article exemple",
            })
        );
    }

    /// An input of an example tool.
    #[derive(Debug, serde::Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    #[expect(dead_code, reason = "only read")]
    struct ExampleInput {
        id: uuid::Uuid,
        pack_size: ExampleQuantity,
        #[serde(default, deserialize_with = "crate::contract::present")]
        pack_name: Option<String>,
    }

    #[derive(Debug, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    #[expect(dead_code, reason = "only read")]
    struct ExampleQuantity {
        value: String,
        unit: Unit,
    }

    fn field_refused(arguments: Value) -> String {
        let Value::Object(arguments) = arguments else {
            panic!("an object");
        };
        let refusal = input_of::<ExampleInput>(arguments).expect_err("refused");
        let refusal = serde_json::to_value(refusal).expect("JSON");
        assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
        let message = refusal["message"].as_str().expect("a message");
        assert!(message.ends_with('.'), "{message}");
        refusal["data"]["field"]
            .as_str()
            .expect("a field")
            .to_string()
    }

    #[test]
    fn a_refusal_of_the_shape_of_the_arguments_names_the_path_of_its_field() {
        let id = "0190f0a0-0000-7000-8000-000000000000";
        let pack = serde_json::json!({"value": "25", "unit": "kilogram"});

        let cases = [
            (
                serde_json::json!({"id": id, "packSize": pack, "colour": "rouge"}),
                "colour",
            ),
            (serde_json::json!({"packSize": pack}), "id"),
            (
                serde_json::json!({"id": id, "packSize": {"unit": "gram"}}),
                "packSize.value",
            ),
            (
                serde_json::json!({"id": id, "packSize": {"value": "1", "unit": "tonne"}}),
                "packSize.unit",
            ),
            (
                serde_json::json!({"id": id, "packSize": pack, "packName": null}),
                "packName",
            ),
            (serde_json::json!({"id": "abc", "packSize": pack}), "id"),
            (serde_json::json!({"id": 3, "packSize": pack}), "id"),
        ];

        for (arguments, field) in cases {
            assert_eq!(field_refused(arguments.clone()), field, "{arguments}");
        }
    }

    #[test]
    fn a_mark_is_a_whole_number_above_zero_of_nine_digits_at_most() {
        assert_eq!(mark_of("50"), Some(50));
        assert_eq!(mark_of("999999999"), Some(999_999_999));
        for refused in ["", "0", "050", "-1", "+1", "1a", "5 0", "1000000000"] {
            assert_eq!(mark_of(refused), None, "{refused:?}");
        }
    }

    #[test]
    fn a_page_holds_fifty_objects_and_the_mark_of_the_next() {
        let objects: Vec<usize> = (0..101).collect();

        let (first, next) = page_of(objects.clone(), None).expect("a page");
        let (second, after_second) = page_of(objects.clone(), next.as_deref()).expect("a page");
        let (third, last) = page_of(objects.clone(), after_second.as_deref()).expect("a page");

        assert_eq!(first, (0..50).collect::<Vec<_>>());
        assert_eq!(next.as_deref(), Some("50"));
        assert_eq!(second, (50..100).collect::<Vec<_>>());
        assert_eq!(after_second.as_deref(), Some("100"));
        assert_eq!(third, [100]);
        assert_eq!(last, None);
        let (exactly, none) = page_of((0..50).collect::<Vec<_>>(), None).expect("a page");
        assert_eq!((exactly.len(), none), (50, None));
        let (beyond, none) = page_of(objects, Some("500")).expect("a page");
        assert_eq!((beyond, none), (Vec::new(), None));
    }

    #[test]
    fn a_page_of_two_holds_two_objects_and_a_size_outside_one_to_fifty_is_refused() {
        let objects: Vec<usize> = (0..4).collect();

        let (first, next) = page_of_size(objects.clone(), None, 2).expect("a page");
        let (second, last) = page_of_size(objects, next.as_deref(), 2).expect("a page");

        assert_eq!((first, next.as_deref()), (vec![0, 1], Some("2")));
        assert_eq!((second, last), (vec![2, 3], None));
        assert_eq!(page_size_of(None).expect("fifty"), OBJECTS_PER_PAGE);
        assert_eq!(page_size_of(Some(50)).expect("fifty"), 50);
        for refused in [0, 51] {
            let refusal = page_size_of(Some(refused)).expect_err("refused");
            assert_eq!(
                serde_json::to_value(refusal).expect("JSON")["data"]["field"],
                "pageSize"
            );
        }
    }

    #[test]
    fn a_mark_that_no_page_gave_is_refused_on_after() {
        let refused = page_of(vec![1], Some("abc")).expect_err("refused");

        assert_eq!(
            serde_json::to_value(refused).expect("JSON")["data"]["field"],
            "after"
        );
    }
}
