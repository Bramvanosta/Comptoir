//! `RecipeSheetReading` on Anthropic's API: the key kept, one message with the photo and the
//! schema of the answer, the answer read into a sheet as written. The model only transcribes: the
//! core reads every number, unit and name. The model is named here alone, never on a screen.

use claude_api::{Client, Failure, ImageQuestion};
use comptoir_assistant::KeyStore;
use comptoir_recipes::{
    LineAsRead, NamesKnown, PhotoShows, ReadingFailure, RecipeSheetReading, SheetAsRead, StepAsRead,
};
use serde::Deserialize;
use serde_json::json;

/// The model that reads a sheet: Anthropic's larger one (decisions.md, "AI in the application,
/// choices B to F", B).
pub const READING_MODEL: &str = "claude-opus-5-5";

/// The most tokens of an answer, its thinking included: a sheet of forty lines fits well within.
const MAXIMUM_TOKENS: u32 = 16_000;

/// The reading on the API at a base, with the key of a store.
pub struct ClaudeSheetReading<S> {
    client: Client,
    keys: S,
}

impl<S: KeyStore> ClaudeSheetReading<S> {
    /// The reading on the API at `base` (`claude_api::ANTHROPIC_API`, or a local server in a test),
    /// with the key `keys` keeps.
    pub fn on(base: &str, keys: S) -> Self {
        Self {
            client: Client::new(base),
            keys,
        }
    }
}

/// The schema of the answer: every part of the sheet a text as written, an empty text where the
/// sheet gives none.
pub fn schema_of_a_sheet() -> serde_json::Value {
    let text = json!({ "type": "string" });
    json!({
        "type": "object",
        "properties": {
            "shows": { "type": "string", "enum": ["recipe", "not_a_recipe", "nothing"] },
            "name": text,
            "yield": text,
            "lines": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "written": text,
                        "quantity": text,
                        "unit": text,
                        "name": text,
                        "note": text,
                        "legible": { "type": "boolean" },
                    },
                    "required": ["written", "quantity", "unit", "name", "note", "legible"],
                    "additionalProperties": false,
                },
            },
            "steps": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "text": text,
                        "times": { "type": "array", "items": text },
                    },
                    "required": ["text", "times"],
                    "additionalProperties": false,
                },
            },
        },
        "required": ["shows", "name", "yield", "lines", "steps"],
        "additionalProperties": false,
    })
}

/// What the model is asked: to transcribe, never to convert, with the names the station knows.
pub fn question_of(names: &NamesKnown) -> String {
    format!(
        "The photo should show the sheet of a recipe of a pastry shop, in French, handwritten or \
         printed. Transcribe it, do not interpret it.\n\
         - shows: \"recipe\" when it shows a recipe, \"not_a_recipe\" when it shows something \
         else, \"nothing\" when nothing can be made out.\n\
         - name: the name of the recipe as written; yield: what it makes as written, such as \"2 \
         cakes\" or \"24 pièces\".\n\
         - lines: each ingredient line in order. written: the whole line as written. quantity: \
         the number as written (\"250\", \"1/2\", \"1,5\"), never converted. unit: as written \
         (\"g\", \"cl\", \"sachet\"), empty when there is none. name: the ingredient or recipe \
         named; when it is clearly one of the known names below, write that known name. note: \
         what follows the name, such as \"fondu\". legible: false when you cannot read the line, \
         then put what you could read in written.\n\
         - steps: each step in order, its text as written, and in times each duration it names \
         as written with what it applies to (\"10 min\", \"45 min four ventilé\").\n\
         Write an empty text for any part the sheet does not give. Never invent a quantity.\n\
         Known articles: {}\nKnown recipes: {}",
        names.articles.join(" | "),
        names.recipes.join(" | ")
    )
}

#[derive(Deserialize)]
struct AnswerOfASheet {
    shows: String,
    name: String,
    r#yield: String,
    lines: Vec<AnswerOfALine>,
    steps: Vec<AnswerOfAStep>,
}

#[derive(Deserialize)]
struct AnswerOfALine {
    written: String,
    quantity: String,
    unit: String,
    name: String,
    note: String,
    legible: bool,
}

#[derive(Deserialize)]
struct AnswerOfAStep {
    text: String,
    times: Vec<String>,
}

/// A text of the answer, none when it is empty.
fn given(text: String) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// The sheet an answer holds, or none when it does not fit the schema.
pub fn sheet_of(answer: serde_json::Value) -> Option<SheetAsRead> {
    let answer: AnswerOfASheet = serde_json::from_value(answer).ok()?;
    let shows = match answer.shows.as_str() {
        "recipe" => PhotoShows::ARecipe,
        "not_a_recipe" => PhotoShows::NotARecipe,
        "nothing" => PhotoShows::Nothing,
        _ => return None,
    };
    Some(SheetAsRead {
        shows,
        name: given(answer.name),
        r#yield: given(answer.r#yield),
        lines: answer
            .lines
            .into_iter()
            .map(|line| LineAsRead {
                written: line.written.trim().to_string(),
                quantity: given(line.quantity),
                unit: given(line.unit),
                name: given(line.name),
                note: given(line.note),
                is_legible: line.legible,
            })
            .collect(),
        steps: answer
            .steps
            .into_iter()
            .map(|step| StepAsRead {
                text: step.text.trim().to_string(),
                times: step.times.into_iter().filter_map(given).collect(),
            })
            .collect(),
    })
}

/// The failure of the reading a failure of the API is.
fn failure_of(failure: Failure) -> ReadingFailure {
    match failure {
        Failure::KeyRefused => ReadingFailure::KeyRefused,
        Failure::NoCredit => ReadingFailure::NoCredit,
        Failure::Busy => ReadingFailure::ProviderBusy,
        Failure::Unreachable => ReadingFailure::ProviderUnreachable,
        Failure::Unexpected | Failure::Declined | Failure::Cut => {
            eprintln!("comptoir: the reading of a sheet failed: {failure:?}");
            ReadingFailure::PhotoUnreadable
        }
    }
}

impl<S: KeyStore> RecipeSheetReading for ClaudeSheetReading<S> {
    async fn read_sheet(
        &self,
        jpeg: &[u8],
        names: &NamesKnown,
    ) -> Result<SheetAsRead, ReadingFailure> {
        let key = match self.keys.read_key().await {
            Ok(Some(key)) => key,
            Ok(None) => return Err(ReadingFailure::KeyMissing),
            Err(error) => {
                eprintln!("comptoir: the Keychain refused a request: {error}");
                return Err(ReadingFailure::KeyMissing);
            }
        };
        let schema = schema_of_a_sheet();
        let question = question_of(names);
        let answer = self
            .client
            .ask_about_an_image(
                key.as_sent(),
                &ImageQuestion {
                    model: READING_MODEL,
                    jpeg,
                    question: &question,
                    schema: &schema,
                    max_tokens: MAXIMUM_TOKENS,
                },
            )
            .await
            .map_err(failure_of)?;
        sheet_of(answer).ok_or_else(|| {
            eprintln!("comptoir: the answer of the reading does not fit its schema");
            ReadingFailure::PhotoUnreadable
        })
    }
}
