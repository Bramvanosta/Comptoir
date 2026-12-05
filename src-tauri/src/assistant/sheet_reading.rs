//! `RecipeSheetReading` on Anthropic's API: the key kept, one message with the photo and the
//! schema of the answer, the answer read into a sheet. The model reads what is written and
//! proposes, beside it, the name of the recipe alone, the names of the components, each step as a
//! sentence of a technical sheet, its times sorted, and a category (decisions.md, "The reading of
//! a sheet proposes", 2026-12-05); the core reads every quantity and unit, matches the names and
//! checks every time against the words of the sheet. The model is named here alone, never on a
//! screen.

use claude_api::{Client, Failure, ImageQuestion};
use comptoir_assistant::KeyStore;
use comptoir_recipes::{
    ApplianceAsRead, LineAsRead, NamesKnown, PhotoShows, ReadAndProposed, ReadingFailure,
    RecipeSheetReading, SheetAsRead, StepAsRead, TimeAsRead,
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
/// sheet gives none; beside the name, the name of each component and the text of each step, the
/// text proposed in its place; each time of a step the words it comes from and its whole minutes,
/// 0 where the step has none; the category proposed and whether it is a new one.
pub fn schema_of_a_sheet() -> serde_json::Value {
    let text = json!({ "type": "string" });
    let read_and_proposed = json!({
        "type": "object",
        "properties": { "written": text, "proposed": text },
        "required": ["written", "proposed"],
        "additionalProperties": false,
    });
    let time = json!({
        "type": "object",
        "properties": { "written": text, "minutes": { "type": "integer" } },
        "required": ["written", "minutes"],
        "additionalProperties": false,
    });
    json!({
        "type": "object",
        "properties": {
            "shows": { "type": "string", "enum": ["recipe", "not_a_recipe", "nothing"] },
            "name": read_and_proposed,
            "yield": text,
            "category": {
                "type": "object",
                "properties": { "proposed": text, "isNew": { "type": "boolean" } },
                "required": ["proposed", "isNew"],
                "additionalProperties": false,
            },
            "lines": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "written": text,
                        "quantity": text,
                        "unit": text,
                        "name": read_and_proposed,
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
                        "text": read_and_proposed,
                        "working": time,
                        "resting": time,
                        "appliance": {
                            "type": "object",
                            "properties": { "name": text, "time": time },
                            "required": ["name", "time"],
                            "additionalProperties": false,
                        },
                    },
                    "required": ["text", "working", "resting", "appliance"],
                    "additionalProperties": false,
                },
            },
        },
        "required": ["shows", "name", "yield", "category", "lines", "steps"],
        "additionalProperties": false,
    })
}

/// What the model is asked: to read what is written and to propose beside it, never to convert a
/// quantity nor to invent a time, with the names the station knows.
pub fn question_of(names: &NamesKnown) -> String {
    format!(
        "The photo should show the sheet of a recipe of a pastry shop, in French, handwritten or \
         printed. Read what is written, and beside it propose what a technical sheet would say. \
         Every \"written\" is the text of the sheet as it is written; every \"proposed\" is in \
         French, never changes a quantity, a time or the order of the sheet, and equals \
         \"written\" when there is nothing to change.\n\
         - shows: \"recipe\" when it shows a recipe, \"not_a_recipe\" when it shows something \
         else, \"nothing\" when nothing can be made out.\n\
         - name: written as on the sheet; proposed: the name of the recipe alone, with a capital, \
         without a word such as \"Recette\" or \"Fiche\" and without the yield (\"Recette brioche \
         (2 pièces)\" proposes \"Brioche\"). yield: what it makes as written, such as \"2 cakes\" \
         or \"24 pièces\", empty when the sheet gives none.\n\
         - category: proposed: the kind of pastry the recipe is, one of the known categories below \
         written as it is when one fits, else a new one in the plural with a capital \
         (\"Viennoiseries\", \"Biscuits\"); isNew: whether it is not one of the known ones.\n\
         - lines: each ingredient line in order. written: the whole line as written. quantity: \
         the number as written (\"250\", \"1/2\", \"1,5\"), never converted. unit: as written \
         (\"g\", \"cl\", \"sachet\"), empty when there is none. name: written: the ingredient or \
         recipe named, as written; proposed: when it is clearly one of the known articles or \
         recipes below, that known name as it is; else the name of the ingredient alone, with a \
         capital (\"farine\" proposes \"Farine\"). note: what follows the ingredient, such as \
         \"fondu\", and anything written after it that is not its name (an arrow, a part set aside, \
         what is left), as a short phrase (\"→ 25g (475g restants)\" gives \"dont 25 g mis de \
         côté\"). legible: false when you cannot read the line, then put what you could read in \
         written.\n\
         - steps: each step in order. text: written: as on the sheet; proposed: a sentence of a \
         technical sheet, in the infinitive or the imperative, with a capital and a full stop, no \
         abbreviation, \"+\" and \"=\" written as words, every quantity, time and temperature kept. \
         Then its times, each with written: the words of the sheet it comes from (\"1h à 1h15\"), \
         and minutes: the whole minutes; a range is its upper bound (\"1h à 1h15\" is 75); 0 and an \
         empty written when the step has none. working: the time of work by hand or of a mixing \
         done while watching. resting: a time the dough waits: a rise (pousse), a rest in the cold \
         (au frais, au froid), a proof in a proofer (étuve) when it is a rest; a rest is never an \
         appliance. appliance: name: the appliance a time runs on, with a capital, among those of \
         a pastry shop (Pétrin, Batteur, Four, Four ventilé, Étuve, Cuiseur), empty when none; \
         time: its time. A time the sheet does not write is 0, never guessed.\n\
         Write an empty text for any part the sheet does not give. Never invent a quantity.\n\
         Known articles: {}\nKnown recipes: {}\nKnown categories: {}",
        names.articles.join(" | "),
        names.recipes.join(" | "),
        names.categories.join(" | ")
    )
}

#[derive(Deserialize)]
struct AnswerOfASheet {
    shows: String,
    name: AnswerReadAndProposed,
    r#yield: String,
    category: AnswerOfACategory,
    lines: Vec<AnswerOfALine>,
    steps: Vec<AnswerOfAStep>,
}

#[derive(Deserialize)]
struct AnswerReadAndProposed {
    written: String,
    proposed: String,
}

/// The category of the answer. Its `isNew`, whether the model takes it for a new one, is left:
/// the core decides by the folded name.
#[derive(Deserialize)]
struct AnswerOfACategory {
    proposed: String,
}

#[derive(Deserialize)]
struct AnswerOfALine {
    written: String,
    quantity: String,
    unit: String,
    name: AnswerReadAndProposed,
    note: String,
    legible: bool,
}

#[derive(Deserialize)]
struct AnswerOfATime {
    written: String,
    minutes: i64,
}

#[derive(Deserialize)]
struct AnswerOfAnAppliance {
    name: String,
    time: AnswerOfATime,
}

#[derive(Deserialize)]
struct AnswerOfAStep {
    text: AnswerReadAndProposed,
    working: AnswerOfATime,
    resting: AnswerOfATime,
    appliance: AnswerOfAnAppliance,
}

/// A text of the answer, none when it is empty.
fn given(text: String) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn read_and_proposed(answer: AnswerReadAndProposed) -> ReadAndProposed {
    ReadAndProposed {
        written: given(answer.written),
        proposed: given(answer.proposed),
    }
}

/// A time of the answer, none when it gives no words or no minutes.
fn time_of(answer: AnswerOfATime) -> Option<TimeAsRead> {
    let written = given(answer.written)?;
    (answer.minutes != 0).then_some(TimeAsRead {
        written,
        minutes: answer.minutes,
    })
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
        name: read_and_proposed(answer.name),
        r#yield: given(answer.r#yield),
        category: given(answer.category.proposed),
        lines: answer
            .lines
            .into_iter()
            .map(|line| LineAsRead {
                written: line.written.trim().to_string(),
                quantity: given(line.quantity),
                unit: given(line.unit),
                name: read_and_proposed(line.name),
                note: given(line.note),
                is_legible: line.legible,
            })
            .collect(),
        steps: answer
            .steps
            .into_iter()
            .map(|step| StepAsRead {
                text: read_and_proposed(step.text),
                working: time_of(step.working),
                resting: time_of(step.resting),
                appliance: given(step.appliance.name).and_then(|name| {
                    time_of(step.appliance.time).map(|time| ApplianceAsRead { name, time })
                }),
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
