//! The operation of the draft of a recipe read from a photo of its sheet (CPT-24.4): the sheet as
//! the reading transcribed it becomes a draft whose every number, unit and match is the core's,
//! matched to the articles and the recipes of the station. It writes nothing.

use std::fmt::Display;

use comptoir_kernel::shown_count;
use comptoir_purchasing::{self as purchasing, ArticleReading, list_articles};
use comptoir_recipes::{
    self as recipes, IngredientReading, RecipeNamed, RecipeReading, SheetAsRead, draft_of,
    list_recipes,
};

use super::recipes::quantity_of_a_line;
use crate::contract::{
    DraftAppliance, DraftContent, DraftLine, DraftStep, DraftYield, ErrorDto, RecipeDraft,
};
use crate::profitability::CostsPorts;
use crate::recipes::as_recipes_read_it;

/// The draft of the sheet, its names matched to the articles of the station that are not packaging
/// and to its recipes. Two reads whatever the number of articles and recipes, not one transaction.
pub async fn draft_of_a_sheet_inner<P, R, I, E>(
    ports: &CostsPorts<'_, P, R, I>,
    sheet: &SheetAsRead,
) -> Result<RecipeDraft, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    E: Display,
{
    let articles: Vec<recipes::Article> = list_articles(ports.purchasing)
        .await
        .map_err(ErrorDto::database)?
        .iter()
        .filter(|article| article.article_type() != purchasing::ArticleType::Packaging)
        .map(as_recipes_read_it)
        .collect();
    let named: Vec<RecipeNamed> = list_recipes(ports.recipes)
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .map(|recipe| RecipeNamed {
            id: recipe.id,
            name: recipe.name.value().to_string(),
        })
        .collect();
    Ok(shown(&draft_of(sheet, &articles, &named)))
}

/// The draft as the screen shows it.
fn shown(draft: &recipes::RecipeDraft) -> RecipeDraft {
    let to_review = u32::try_from(draft.lines_to_review()).expect("a count of lines fits a u32");
    RecipeDraft {
        name: draft.name.clone().unwrap_or_default(),
        r#yield: DraftYield {
            written: draft.r#yield.written.clone(),
            quantity: draft.r#yield.quantity.as_ref().map(quantity_of_a_line),
            noun: draft.r#yield.noun.clone(),
        },
        lines: draft.lines.iter().map(line_shown).collect(),
        steps: draft.steps.iter().map(step_shown).collect(),
        lines_to_review: to_review,
        lines_to_review_shown: (to_review > 0)
            .then(|| shown_count(u64::from(to_review), "ligne à revoir", "lignes à revoir")),
    }
}

fn line_shown(line: &recipes::DraftLine) -> DraftLine {
    DraftLine {
        written: line.written.clone(),
        content: match &line.content {
            recipes::DraftContent::Article { id, name } => DraftContent::Article {
                id: id.to_string(),
                name: name.clone(),
            },
            recipes::DraftContent::Recipe { id, name } => DraftContent::Recipe {
                id: id.to_string(),
                name: name.clone(),
            },
            recipes::DraftContent::NewIngredient { name, unit } => DraftContent::NewIngredient {
                name: name.clone(),
                unit: (*unit).into(),
            },
            recipes::DraftContent::Unknown => DraftContent::Unknown,
        },
        quantity: line.quantity.as_ref().map(quantity_of_a_line),
        unit_written: line.unit_written.clone(),
        note: line.note.clone(),
        to_review: line.to_review.map(Into::into),
    }
}

/// A step as the screen shows it, a time too long for a count of minutes left empty.
fn step_shown(step: &recipes::DraftStep) -> DraftStep {
    let minutes = |time: i64| u32::try_from(time).ok();
    DraftStep {
        text: step.text.clone(),
        working_minutes: step.working_time.and_then(minutes),
        appliance: step.appliance.as_ref().and_then(|(name, time)| {
            minutes(*time).map(|minutes| DraftAppliance {
                name: name.clone(),
                minutes,
            })
        }),
    }
}
