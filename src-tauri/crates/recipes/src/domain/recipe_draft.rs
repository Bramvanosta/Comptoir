//! The draft of a recipe from a sheet as read: the model transcribed, the core decides. Every
//! number, unit, time and match here is the core's; what it cannot read is a line to review, with
//! its reason, never a guess.

use comptoir_kernel::{
    Dimension, Quantity, Ratio, Sign, Unit, folded_for_a_search, holds_the_search,
};

use super::ingredient::{Article, ArticleId};
use super::recipe::RecipeId;
use super::sheet_as_read::{LineAsRead, SheetAsRead, StepAsRead};

/// A recipe the draft may name as a component: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeNamed {
    pub id: RecipeId,
    pub name: String,
}

/// What a line of the draft is a quantity of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftContent {
    /// An article of the station, found by its name.
    Article { id: ArticleId, name: String },
    /// A recipe of the station, nested.
    Recipe { id: RecipeId, name: String },
    /// An ingredient the station does not have yet, to create in the unit given: grams for a mass,
    /// millilitres for a volume, pieces for a count.
    NewIngredient { name: String, unit: Unit },
    /// Nothing the core could name.
    Unknown,
}

/// Why a line of the draft is to review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewReason {
    /// The reading could not make the line out.
    Illegible,
    /// The line gives no quantity the core reads.
    NoQuantity,
    /// The line gives a unit the core does not count in, such as "sachet" or "pincée".
    UnknownUnit,
    /// The line counts the article in another dimension than the one it is dosed in, such as
    /// pieces of an article dosed in grams.
    AnotherDimension,
}

impl ReviewReason {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::Illegible => "illegible",
            Self::NoQuantity => "no_quantity",
            Self::UnknownUnit => "unknown_unit",
            Self::AnotherDimension => "another_dimension",
        }
    }
}

/// A line of a component of the draft, its text as written so that a screen quotes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLine {
    pub written: String,
    pub content: DraftContent,
    /// The quantity the core read, none when it read none.
    pub quantity: Option<Quantity>,
    /// The unit as written, when the core does not count in it.
    pub unit_written: Option<String>,
    pub note: Option<String>,
    /// Why the line is to review; none when the core read all of it.
    pub to_review: Option<ReviewReason>,
}

/// The yield of the draft: the quantity the core read, with the noun of a piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftYield {
    pub written: Option<String>,
    pub quantity: Option<Quantity>,
    pub noun: Option<String>,
}

/// A step of the draft, its times read as whole minutes; a time the core cannot read is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftStep {
    pub text: String,
    pub working_time: Option<i64>,
    /// The appliance and its time, such as "Four ventilé" for 45 minutes.
    pub appliance: Option<(String, i64)>,
}

/// A recipe as the core read it from a sheet: what the person checks before it is created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeDraft {
    pub name: Option<String>,
    pub r#yield: DraftYield,
    pub lines: Vec<DraftLine>,
    pub steps: Vec<DraftStep>,
}

impl RecipeDraft {
    /// How many lines are to review.
    pub fn lines_to_review(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.to_review.is_some())
            .count()
    }
}

/// The draft of the sheet, its names matched to the articles and the recipes of the station.
pub fn draft_of(sheet: &SheetAsRead, articles: &[Article], recipes: &[RecipeNamed]) -> RecipeDraft {
    RecipeDraft {
        name: sheet.name.clone(),
        r#yield: yield_of(sheet.r#yield.as_deref()),
        lines: sheet
            .lines
            .iter()
            .map(|line| line_of(line, articles, recipes))
            .collect(),
        steps: sheet.steps.iter().map(step_of).collect(),
    }
}

/// A unit as written, read: its unit, and the factor that brings the number written to it (10
/// for centilitres in millilitres). None for a unit the core does not count in.
fn unit_of(written: &str) -> Option<(Unit, u32)> {
    let folded = folded_for_a_search(written);
    let word = folded.trim_end_matches('.');
    Some(match word {
        "g" | "gr" | "gramme" | "grammes" => (Unit::Gram, 1),
        "kg" | "kilo" | "kilos" | "kilogramme" | "kilogrammes" => (Unit::Kilogram, 1),
        "ml" | "millilitre" | "millilitres" => (Unit::Millilitre, 1),
        "cl" | "centilitre" | "centilitres" => (Unit::Millilitre, 10),
        "dl" | "decilitre" | "decilitres" => (Unit::Millilitre, 100),
        "l" | "litre" | "litres" => (Unit::Litre, 1),
        "piece" | "pieces" | "pc" | "pcs" | "u" | "unite" | "unites" => (Unit::Piece, 1),
        _ => return None,
    })
}

/// A number as written, above zero: a decimal (`250`, `1,5`) or a fraction (`1/2`).
fn number_of(written: &str) -> Option<Ratio> {
    let written = written.trim();
    let number = match written.split_once('/') {
        Some((numerator, denominator)) => Ratio::parse(numerator)
            .ok()?
            .divided_by(&Ratio::parse(denominator).ok()?)
            .ok()?,
        None => Ratio::parse(written).ok()?,
    };
    (number.sign() == Sign::Positive).then_some(number)
}

/// The quantity a number and a unit as written make, or why the core cannot read it. No unit is a
/// count of pieces, as "4 oeufs".
fn quantity_of(number: Option<&str>, unit: Option<&str>) -> Result<Quantity, ReviewReason> {
    let number = number.and_then(number_of).ok_or(ReviewReason::NoQuantity)?;
    let (unit, factor) = match unit {
        None => (Unit::Piece, 1),
        Some(unit) => unit_of(unit).ok_or(ReviewReason::UnknownUnit)?,
    };
    Ok(Quantity::of(number.times(&Ratio::of(factor, 1)), unit))
}

/// What a name read is, among the articles and the recipes: the one whose folded name is the one
/// read; else the one the search of components answers alone; else a new ingredient.
fn content_of(
    name: &str,
    dimension: Option<Dimension>,
    articles: &[Article],
    recipes: &[RecipeNamed],
) -> DraftContent {
    let folded = folded_for_a_search(name);
    if let Some(article) = articles
        .iter()
        .find(|article| folded_for_a_search(&article.name) == folded)
    {
        return article_content(article);
    }
    if let Some(recipe) = recipes
        .iter()
        .find(|recipe| folded_for_a_search(&recipe.name) == folded)
    {
        return recipe_content(recipe);
    }
    let found_articles: Vec<&Article> = articles
        .iter()
        .filter(|article| holds_the_search(&article.name, name))
        .collect();
    let found_recipes: Vec<&RecipeNamed> = recipes
        .iter()
        .filter(|recipe| holds_the_search(&recipe.name, name))
        .collect();
    match (found_articles.as_slice(), found_recipes.as_slice()) {
        ([article], []) => article_content(article),
        ([], [recipe]) => recipe_content(recipe),
        _ => DraftContent::NewIngredient {
            name: name.trim().to_string(),
            unit: match dimension {
                Some(Dimension::Mass) => Unit::Gram,
                Some(Dimension::Volume) => Unit::Millilitre,
                Some(Dimension::Piece) | None => Unit::Piece,
            },
        },
    }
}

fn article_content(article: &Article) -> DraftContent {
    DraftContent::Article {
        id: article.id,
        name: article.name.clone(),
    }
}

fn recipe_content(recipe: &RecipeNamed) -> DraftContent {
    DraftContent::Recipe {
        id: recipe.id,
        name: recipe.name.clone(),
    }
}

fn line_of(line: &LineAsRead, articles: &[Article], recipes: &[RecipeNamed]) -> DraftLine {
    let read = quantity_of(line.quantity.as_deref(), line.unit.as_deref());
    let quantity = read.as_ref().ok().cloned();
    let content = match line.name.as_deref() {
        Some(name) if line.is_legible => content_of(
            name,
            quantity.as_ref().map(Quantity::dimension),
            articles,
            recipes,
        ),
        _ => DraftContent::Unknown,
    };
    let to_review = if !line.is_legible || content == DraftContent::Unknown {
        Some(ReviewReason::Illegible)
    } else {
        match (&read, &content) {
            (Err(reason), _) => Some(*reason),
            (Ok(quantity), DraftContent::Article { id, .. }) => articles
                .iter()
                .find(|article| article.id == *id)
                .filter(|article| article.unit.dimension() != quantity.dimension())
                .map(|_| ReviewReason::AnotherDimension),
            (Ok(_), _) => None,
        }
    };
    DraftLine {
        written: line.written.clone(),
        content,
        quantity,
        unit_written: match read {
            Err(ReviewReason::UnknownUnit) => line.unit.clone(),
            _ => None,
        },
        note: line.note.clone(),
        to_review,
    }
}

/// The yield as written, `2 cakes`, `24 pièces`, `1,2 kg`, `pour 8 parts`: a number, then a unit
/// or the noun of a piece.
fn yield_of(written: Option<&str>) -> DraftYield {
    let unread = DraftYield {
        written: written.map(str::to_string),
        quantity: None,
        noun: None,
    };
    let Some(text) = written else {
        return unread;
    };
    let words: Vec<&str> = text
        .split_whitespace()
        .skip_while(|word| folded_for_a_search(word) == "pour")
        .collect();
    let Some((number, rest)) = words.split_first() else {
        return unread;
    };
    let Some(number) = number_of(number) else {
        return unread;
    };
    let rest = rest.join(" ");
    match unit_of(&rest) {
        Some((Unit::Piece, _)) | None if rest.is_empty() => unread,
        Some((unit, factor)) if unit != Unit::Piece => DraftYield {
            quantity: Some(Quantity::of(number.times(&Ratio::of(factor, 1)), unit)),
            ..unread
        },
        _ => DraftYield {
            quantity: Some(Quantity::of(number, Unit::Piece)),
            noun: Some(rest),
            ..unread
        },
    }
}

/// A time as written, in whole minutes, and what follows it: `45 min four ventilé` is 45 and
/// `four ventilé`, `1 h 30` is 90, `2h` is 120.
fn time_of(written: &str) -> Option<(i64, String)> {
    let folded = folded_for_a_search(written);
    let mut minutes: i64 = 0;
    let mut rest = folded.as_str().trim();
    let mut read_any = false;
    loop {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            break;
        }
        let value: i64 = digits.parse().ok()?;
        let after = rest[digits.len()..].trim_start();
        let (factor, unit_length) = if let Some(unit) = ["minutes", "minute", "mins", "min", "mn"]
            .iter()
            .find(|unit| after.starts_with(**unit))
        {
            (1, unit.len())
        } else if let Some(unit) = ["heures", "heure", "h"]
            .iter()
            .find(|unit| after.starts_with(**unit))
        {
            (60, unit.len())
        } else if read_any {
            // The minutes after the hours, as in `1 h 30`.
            (1, 0)
        } else {
            return None;
        };
        minutes = minutes.checked_add(value.checked_mul(factor)?)?;
        read_any = true;
        rest = after[unit_length..].trim_start();
    }
    if !read_any || minutes <= 0 {
        return None;
    }
    // What follows the time, in the case it was written in.
    let consumed = folded.trim().len() - rest.len();
    let original_rest = written.trim().get(consumed..).unwrap_or("").trim();
    Some((minutes, original_rest.to_string()))
}

/// The name of an appliance as a step names it, its first letter in capital: `Four ventilé`.
fn appliance_name(written: &str) -> String {
    let written = written
        .trim_start_matches(|c: char| c == ',' || c == '-' || c.is_whitespace())
        .trim_start_matches("au ")
        .trim_start_matches("en ");
    let mut characters = written.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + characters.as_str()
    })
}

fn step_of(step: &StepAsRead) -> DraftStep {
    let mut working_time = None;
    let mut appliance = None;
    for written in &step.times {
        let Some((minutes, rest)) = time_of(written) else {
            continue;
        };
        if rest.is_empty() {
            working_time.get_or_insert(minutes);
        } else if appliance.is_none() {
            appliance = Some((appliance_name(&rest), minutes));
        }
    }
    DraftStep {
        text: step.text.clone(),
        working_time,
        appliance,
    }
}
