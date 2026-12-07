//! The draft of a recipe from a sheet as read: the reading proposes, the core decides. The draft
//! keeps what the reading proposes for the name, the components and the steps, and what was
//! written beside it when the two differ; every number, unit, match and time is the core's, a time
//! kept only when the words of the sheet hold it. What the core cannot read is a line to review,
//! with its reason, never a guess.

use comptoir_kernel::{
    Dimension, Quantity, Ratio, Sign, Unit, folded_for_a_search, holds_the_search,
};

use super::appliance::{Appliance, ApplianceId};
use super::category::CategoryId;
use super::ingredient::{Article, ArticleId};
use super::recipe::RecipeId;
use super::sheet_as_read::{LineAsRead, ReadAndProposed, SheetAsRead, StepAsRead, TimeAsRead};

/// A recipe the draft may name as a component: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeNamed {
    pub id: RecipeId,
    pub name: String,
}

/// A category the draft may be put in: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryNamed {
    pub id: CategoryId,
    pub name: String,
}

/// What a draft is matched to: the articles, the recipes and the categories of the station, and
/// the appliances of the venue.
#[derive(Debug, Clone, Copy)]
pub struct Known<'a> {
    pub articles: &'a [Article],
    pub recipes: &'a [RecipeNamed],
    pub categories: &'a [CategoryNamed],
    pub appliances: &'a [Appliance],
}

/// The category the draft proposes: one of the station, or a new one, created with the recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftCategory {
    Existing { id: CategoryId, name: String },
    New { name: String },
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
    /// Whether the reading proposed another name than the one written.
    pub is_interpreted: bool,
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

/// The appliance of a step of the draft and its time in whole minutes: the appliance of the venue
/// whose name the reading wrote, without regard to its accents or the case of its letters, by its
/// identifier and its name as it is written now; or else the name read alone, with its capital.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftAppliance {
    pub name: String,
    /// The appliance of the venue the name is, none for a name the venue does not have.
    pub appliance_id: Option<ApplianceId>,
    pub minutes: i64,
}

/// A step of the draft: its text as proposed, and as written when the two differ; its times in
/// whole minutes, each none when the words of the sheet do not hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftStep {
    pub text: String,
    pub text_written: Option<String>,
    pub working_time: Option<i64>,
    pub resting_time: Option<i64>,
    /// The appliance and its time, such as "Four ventilé" for 45 minutes.
    pub appliance: Option<DraftAppliance>,
}

/// A recipe as the core read it from a sheet: what the person checks before it is created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeDraft {
    pub name: Option<String>,
    /// The name as written, when it differs from the name proposed.
    pub name_written: Option<String>,
    pub category: Option<DraftCategory>,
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

/// The draft of the sheet, its names matched to the articles, the recipes and the categories of
/// the station.
pub fn draft_of(sheet: &SheetAsRead, known: &Known<'_>) -> RecipeDraft {
    let name = sheet.name.kept().map(with_its_capital);
    let written = given(sheet.name.written.as_deref());
    RecipeDraft {
        name_written: written.filter(|written| Some(written) != name.as_ref()),
        name,
        category: sheet
            .category
            .as_deref()
            .and_then(|proposed| category_of(proposed, known.categories)),
        r#yield: yield_of(sheet.r#yield.as_deref()),
        lines: sheet
            .lines
            .iter()
            .map(|line| line_of(line, known.articles, known.recipes))
            .collect(),
        steps: sheet
            .steps
            .iter()
            .map(|step| step_of(step, known.appliances))
            .collect(),
    }
}

/// A text with its first letter in capital: `Brioche`, `Four ventilé`.
pub fn with_its_capital(text: &str) -> String {
    let text = text.trim();
    let mut characters = text.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + characters.as_str()
    })
}

/// A text of the sheet, none when it is empty.
fn given(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

/// What the draft keeps of a part (the proposal, or else what was written), and what was written
/// when it differs from what is kept.
fn kept_and_written(part: &ReadAndProposed) -> (Option<String>, Option<String>) {
    let kept = part.kept().map(str::to_string);
    let written = given(part.written.as_deref());
    (
        kept.clone(),
        written.filter(|written| Some(written) != kept.as_ref()),
    )
}

/// The category proposed: the one of the station whose folded name is the one proposed, or else a
/// new one under the name proposed, with its capital.
fn category_of(proposed: &str, categories: &[CategoryNamed]) -> Option<DraftCategory> {
    let proposed = given(Some(proposed))?;
    let folded = folded_for_a_search(&proposed);
    Some(
        match categories
            .iter()
            .find(|category| folded_for_a_search(&category.name) == folded)
        {
            Some(category) => DraftCategory::Existing {
                id: category.id,
                name: category.name.clone(),
            },
            None => DraftCategory::New {
                name: with_its_capital(&proposed),
            },
        },
    )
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
            name: with_its_capital(name),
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
    let dimension = quantity.as_ref().map(Quantity::dimension);
    let (kept, _) = kept_and_written(&line.name);
    let content = match kept {
        Some(name) if line.is_legible => {
            let proposed = content_of(&name, dimension, articles, recipes);
            match (&proposed, given(line.name.written.as_deref())) {
                // A name proposed the station does not know, written as one it knows: that one.
                (DraftContent::NewIngredient { .. }, Some(written)) if written != name => {
                    match content_of(&written, dimension, articles, recipes) {
                        DraftContent::NewIngredient { .. } => proposed,
                        known => known,
                    }
                }
                _ => proposed,
            }
        }
        _ => DraftContent::Unknown,
    };
    let is_interpreted = matches!(
        (given(line.name.written.as_deref()), given(line.name.proposed.as_deref())),
        (written, Some(proposed)) if written.as_deref() != Some(proposed.as_str())
    );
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
        is_interpreted,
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

/// The times the words of a sheet hold, in whole minutes, in their order: `1 h à 1 h 15` holds 60
/// and 75, `8 à 12 min` holds 12, `1 h 30` holds 90, `2h` 120. A number without its unit is none.
fn times_in(written: &str) -> Vec<i64> {
    let folded = folded_for_a_search(written);
    let mut times = Vec::new();
    let mut previous: Option<char> = None;
    for (at, character) in folded.char_indices() {
        let starts = character.is_ascii_digit() && !previous.is_some_and(|c| c.is_ascii_digit());
        previous = Some(character);
        if let Some(minutes) = starts.then(|| time_at(&folded[at..])).flatten() {
            times.push(minutes);
        }
    }
    times
}

/// The time at the start of a folded text, in whole minutes: `45 min`, `1 h 30`, `1h15`, `2 heures`.
fn time_at(text: &str) -> Option<i64> {
    let mut minutes: i64 = 0;
    let mut rest = text;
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
    (read_any && minutes > 0).then_some(minutes)
}

/// A time the reading proposes, kept when it is above zero and the words it comes from hold it:
/// the core never takes a number the sheet does not write.
fn time_checked(time: &TimeAsRead) -> Option<i64> {
    (time.minutes > 0 && times_in(&time.written).contains(&time.minutes)).then_some(time.minutes)
}

/// A step of the draft: its text proposed, and as written when they differ, and the times the
/// reading sorted, each checked against the words of the sheet; its appliance the one of the venue
/// whose folded name is the one read, as for a step typed by hand, or the name read alone. Nothing
/// is guessed from the text.
fn step_of(step: &StepAsRead, appliances: &[Appliance]) -> DraftStep {
    let (text, text_written) = kept_and_written(&step.text);
    DraftStep {
        text: text.unwrap_or_default(),
        text_written,
        working_time: step.working.as_ref().and_then(time_checked),
        resting_time: step.resting.as_ref().and_then(time_checked),
        appliance: step.appliance.as_ref().and_then(|appliance| {
            let name = with_its_capital(&appliance.name);
            let minutes = time_checked(&appliance.time)?;
            if name.is_empty() {
                return None;
            }
            let folded = folded_for_a_search(&name);
            Some(
                match appliances
                    .iter()
                    .find(|known| folded_for_a_search(known.name.value()) == folded)
                {
                    Some(known) => DraftAppliance {
                        name: known.name.value().to_string(),
                        appliance_id: Some(known.id),
                        minutes,
                    },
                    None => DraftAppliance {
                        name,
                        appliance_id: None,
                        minutes,
                    },
                },
            )
        }),
    }
}
