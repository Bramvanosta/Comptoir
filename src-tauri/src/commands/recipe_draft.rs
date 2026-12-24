//! The operation of the draft of a recipe read from a photo of its sheet (CPT-24.4): the sheet as
//! the reading read it, with what it proposes, becomes a draft whose every number, unit, time and
//! match is the core's, matched to the articles, the recipes and the categories of the station. It
//! writes nothing.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::{
    BEFORE_A_COLON, Duration, IdGenerator, Refusal, in_french_order, shown_count, shown_duration,
};
use comptoir_profitability::{ApplianceReading, ApplianceRepository};
use comptoir_purchasing::{
    self as purchasing, ArticleAddition, ArticleDescription, ArticleReading, ArticleRepository,
    create_article_in_a_unit, list_articles,
};
use comptoir_recipes::{
    self as recipes, AddStepOutcome, CategoryDescription, CategoryNamed, CategoryReading,
    CategoryRepository, ComponentAddingOutcome, ComponentOutcome, DraftLineOf, DraftLineOutcome,
    DraftLineToCreate, DraftOutcome, DraftToCreate, IngredientReading, Ingredients, Known,
    NamesKnown, NestedRecipeAddingOutcome, RecipeDescription, RecipeNamed, RecipeOutcome,
    RecipeReading, RecipeRepository, SheetAsRead, StepContent, YieldDescription,
    create_from_draft_in_a_unit, draft_of, list_categories, list_recipes, look_of_a_new_category,
};
use uuid::Uuid;

use super::components::LONGEST_NOTE_READ;
use super::input::{
    LONGEST_NAME_READ, bounded, name_refused, quantity_refused, typed_bounded, typed_quantity,
};
use super::recipes::{
    LONGEST_YIELD_NOUN_READ, failed, name_already_used, name_judged, noun_refused,
    quantity_of_a_line,
};
use super::steps::{LONGEST_APPLIANCE_READ, LONGEST_TEXT_READ, name_of as step_field_name};
use crate::contract::{
    ArticleCreatedFromDraft, DraftAppliance, DraftCategory, DraftContent, DraftCreation, DraftLine,
    DraftLineCreation, DraftLineKept, DraftStep, DraftStepCreation, DraftYield, ErrorDto,
    RecipeCreatedFromDraft, RecipeDraft, sentence_of,
};
use crate::profitability::CostsPorts;
use crate::recipes::{AppliancesOfProfitability, as_a_step_reads_it, as_recipes_read_it};

/// What a draft is matched to: the articles of the station that are not packaging, as Recipes
/// reads them, its recipes and its categories by their names, and the appliances of the venue as a
/// step reads them; beside them, what the screen draws on the line of each, which is not sent for
/// the reading.
#[derive(Debug, Clone, Default)]
pub struct KnownToADraft {
    pub articles: Vec<recipes::Article>,
    pub recipes: Vec<RecipeNamed>,
    pub categories: Vec<CategoryNamed>,
    pub appliances: Vec<recipes::Appliance>,
    pub looks: HashMap<Uuid, DraftLook>,
}

/// What the line of an article or a recipe of the station draws: the key of its icon and, for a
/// recipe, its category, whose hue the badge takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftLook {
    pub icon: String,
    pub category_id: Option<String>,
}

impl KnownToADraft {
    /// The names the reading is told of, so that it writes them as the station does: of the
    /// appliances, their names alone.
    pub fn names(&self) -> NamesKnown {
        NamesKnown {
            articles: self
                .articles
                .iter()
                .map(|article| article.name.clone())
                .collect(),
            recipes: self
                .recipes
                .iter()
                .map(|recipe| recipe.name.clone())
                .collect(),
            categories: self
                .categories
                .iter()
                .map(|category| category.name.clone())
                .collect(),
            appliances: self
                .appliances
                .iter()
                .map(|appliance| appliance.name.value().to_string())
                .collect(),
        }
    }

    /// What `draft_of` matches a sheet to.
    pub fn known(&self) -> Known<'_> {
        Known {
            articles: &self.articles,
            recipes: &self.recipes,
            categories: &self.categories,
            appliances: &self.appliances,
        }
    }
}

/// The articles, the recipes, the categories and the appliances a draft is matched to: four reads
/// whatever their number, not one transaction. The appliances in the order of their names, as the
/// reading is told them.
pub async fn known_to_a_draft<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
) -> Result<KnownToADraft, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    let read_articles = list_articles(ports.purchasing)
        .await
        .map_err(ErrorDto::database)?;
    let read_recipes = list_recipes(ports.recipes)
        .await
        .map_err(ErrorDto::database)?;
    let categories = list_categories(ports.recipes)
        .await
        .map_err(ErrorDto::database)?
        .iter()
        .map(|category| CategoryNamed {
            id: category.id(),
            name: category.name().value().to_string(),
        })
        .collect();
    let mut appliances: Vec<recipes::Appliance> = ports
        .appliances
        .list_appliances()
        .await
        .map_err(ErrorDto::database)?
        .iter()
        .map(as_a_step_reads_it)
        .collect();
    appliances.sort_by(|one, other| in_french_order(one.name.value(), other.name.value()).into());
    let articles: Vec<&purchasing::Article> = read_articles
        .iter()
        .filter(|article| article.article_type() != purchasing::ArticleType::Packaging)
        .collect();
    let looks = articles
        .iter()
        .map(|article| {
            let look = DraftLook {
                icon: article.icon().as_str().to_string(),
                category_id: None,
            };
            (Uuid::from(article.id()), look)
        })
        .chain(read_recipes.iter().map(|recipe| {
            let look = DraftLook {
                icon: recipe.icon.name().to_string(),
                category_id: recipe.category_id.map(|category| category.to_string()),
            };
            (Uuid::from(recipe.id), look)
        }))
        .collect();
    let recipes = read_recipes
        .into_iter()
        .map(|recipe| RecipeNamed {
            id: recipe.id,
            name: recipe.name.value().to_string(),
        })
        .collect();
    Ok(KnownToADraft {
        articles: articles.into_iter().map(as_recipes_read_it).collect(),
        recipes,
        categories,
        appliances,
        looks,
    })
}

/// The draft of the sheet as the screen shows it, its names matched to what is known.
pub fn draft_shown(sheet: &SheetAsRead, known: &KnownToADraft) -> RecipeDraft {
    shown(&draft_of(sheet, &known.known()), &known.looks)
}

/// The draft of the sheet, its names matched to the articles of the station that are not packaging,
/// to its recipes, to its categories and to the appliances of the venue. Four reads whatever their
/// number, not one transaction.
pub async fn draft_of_a_sheet_inner<P, R, I, V, E>(
    ports: &CostsPorts<'_, P, R, I, V>,
    sheet: &SheetAsRead,
) -> Result<RecipeDraft, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    V: ApplianceReading<Error = E>,
    E: Display,
{
    Ok(draft_shown(sheet, &known_to_a_draft(ports).await?))
}

/// The draft as the screen shows it.
fn shown(draft: &recipes::RecipeDraft, looks: &HashMap<Uuid, DraftLook>) -> RecipeDraft {
    let to_review = u32::try_from(draft.lines_to_review()).expect("a count of lines fits a u32");
    RecipeDraft {
        name: draft.name.clone().unwrap_or_default(),
        name_read_shown: draft.name_written.as_deref().map(read_shown),
        category: draft.category.as_ref().map(|category| match category {
            recipes::DraftCategory::Existing { id, name } => DraftCategory::Existing {
                id: id.to_string(),
                name: name.clone(),
            },
            recipes::DraftCategory::New { name } => DraftCategory::New { name: name.clone() },
        }),
        r#yield: DraftYield {
            written: draft.r#yield.written.clone(),
            quantity: draft.r#yield.quantity.as_ref().map(quantity_of_a_line),
            noun: draft.r#yield.noun.clone(),
        },
        lines: draft
            .lines
            .iter()
            .map(|line| line_shown(line, looks))
            .collect(),
        steps: draft.steps.iter().map(step_shown).collect(),
        lines_to_review: to_review,
        lines_to_review_shown: to_review_shown(to_review),
        to_review_left_shown: (0..=to_review).map(to_review_shown).collect(),
    }
}

/// What was read, as the screen quotes it under what the draft keeps: `Lu « Recette brioche »`.
fn read_shown(written: &str) -> String {
    format!("Lu «\u{202F}{written}\u{202F}»")
}

/// How many lines are to review, written, `None` when none is.
fn to_review_shown(count: u32) -> Option<String> {
    (count > 0).then(|| shown_count(u64::from(count), "ligne à revoir", "lignes à revoir"))
}

/// What the screen says to do of a line to review, by its reason.
fn to_do_shown(line: &recipes::DraftLine, reason: recipes::ReviewReason) -> String {
    match reason {
        recipes::ReviewReason::Illegible => "Tape l'article, ou laisse la ligne.".to_string(),
        recipes::ReviewReason::NoQuantity => {
            "Aucune quantité lue\u{202F}: tape-la, ou laisse la ligne.".to_string()
        }
        recipes::ReviewReason::UnknownUnit => format!(
            "Unité «\u{202F}{}\u{202F}» inconnue\u{202F}: tape la quantité, ou laisse la ligne.",
            line.unit_written.as_deref().unwrap_or_default()
        ),
        recipes::ReviewReason::AnotherDimension => {
            "L'article se dose dans une autre unité\u{202F}: tape la quantité, ou laisse la ligne."
                .to_string()
        }
    }
}

/// The look of an article or a recipe matched, which the reads of the draft hold.
fn look_of(looks: &HashMap<Uuid, DraftLook>, id: Uuid) -> DraftLook {
    looks
        .get(&id)
        .cloned()
        .unwrap_or_else(|| panic!("No look was read for {id}, matched by the draft."))
}

fn line_shown(line: &recipes::DraftLine, looks: &HashMap<Uuid, DraftLook>) -> DraftLine {
    DraftLine {
        written: line.written.clone(),
        content: match &line.content {
            recipes::DraftContent::Article { id, name } => DraftContent::Article {
                id: id.to_string(),
                name: name.clone(),
                icon: look_of(looks, Uuid::from(*id)).icon,
            },
            recipes::DraftContent::Recipe { id, name } => {
                let look = look_of(looks, Uuid::from(*id));
                DraftContent::Recipe {
                    id: id.to_string(),
                    name: name.clone(),
                    icon: look.icon,
                    category_id: look.category_id,
                }
            }
            // The icon the article will have once created, as the core gives it from its name.
            recipes::DraftContent::NewIngredient { name, unit } => DraftContent::NewIngredient {
                name: name.clone(),
                unit: (*unit).into(),
                icon: comptoir_icons::suggested_for(name)
                    .unwrap_or(purchasing::ArticleType::Ingredient.icon())
                    .as_str()
                    .to_string(),
            },
            recipes::DraftContent::Unknown => DraftContent::Unknown,
        },
        read_shown: read_shown(&line.written),
        is_interpreted: line.is_interpreted,
        quantity: line.quantity.as_ref().map(quantity_of_a_line),
        unit_written: line.unit_written.clone(),
        note: line.note.clone(),
        to_review: line.to_review.map(Into::into),
        to_review_shown: line.to_review.map(|reason| to_do_shown(line, reason)),
    }
}

/// A step as the screen shows it, a time too long for a count of minutes left empty; under it,
/// what was read and the appliance of the venue the reading named.
fn step_shown(step: &recipes::DraftStep) -> DraftStep {
    let minutes = |time: i64| u32::try_from(time).ok();
    let appliance = step.appliance.as_ref().and_then(|appliance| {
        minutes(appliance.minutes).map(|minutes| DraftAppliance {
            name: appliance.name.clone(),
            appliance_id: appliance.appliance_id.map(|id| id.to_string()),
            minutes,
            time_shown: minutes_shown(minutes),
        })
    });
    let text_read_shown = step.text_written.as_deref().map(read_shown);
    DraftStep {
        text: step.text.clone(),
        read_shown: said_under(text_read_shown.as_deref(), appliance.as_ref()),
        text_read_shown,
        working_minutes: step.working_time.and_then(minutes),
        working_shown: step.working_time.and_then(minutes).map(minutes_shown),
        resting_minutes: step.resting_time.and_then(minutes),
        resting_shown: step.resting_time.and_then(minutes).map(minutes_shown),
        appliance,
    }
}

/// What is said under a step: what was read, then the appliance of the venue the reading named,
/// `Lu « pétrir 5 min + sel », au batteur mélangeur de l'établissement`; none when neither is.
fn said_under(read: Option<&str>, appliance: Option<&DraftAppliance>) -> Option<String> {
    let of_the_venue = appliance
        .filter(|appliance| appliance.appliance_id.is_some())
        .map(|appliance| {
            format!(
                "au {} de l'établissement",
                with_its_first_letter(&appliance.name, char::to_lowercase)
            )
        });
    match (read, of_the_venue) {
        (Some(read), Some(of_the_venue)) => Some(format!("{read}, {of_the_venue}")),
        (Some(read), None) => Some(read.to_string()),
        (None, Some(of_the_venue)) => {
            Some(with_its_first_letter(&of_the_venue, char::to_uppercase))
        }
        (None, None) => None,
    }
}

/// A text with its first letter changed: small inside a sentence (`batteur mélangeur`), or a
/// capital at its start (`Au batteur mélangeur`).
/// The key a draft gives the name of a new article, as `Name` folds it: two lines whose names
/// fold the same make one new article, and a name that folds as an article kept makes none. None
/// for a name `Name` refuses. The line of a request counts its new articles by it too (CPT-16.17).
pub(super) fn key_of_a_new_article(name: &str) -> Option<String> {
    comptoir_kernel::Name::parse(name, "")
        .ok()
        .map(|name| name.folded().to_string())
}

pub(super) fn with_its_first_letter<C: Iterator<Item = char>>(
    text: &str,
    changed: fn(char) -> C,
) -> String {
    let mut characters = text.chars();
    characters.next().map_or_else(String::new, |first| {
        changed(first).collect::<String>() + characters.as_str()
    })
}

/// A time of a step in whole minutes as a recipe writes it (`45 min`, `1 h 30`).
fn minutes_shown(minutes: u32) -> String {
    Duration::of_minutes(i64::from(minutes), "a time of a step")
        .map_or_else(|_| format!("{minutes} min"), |time| shown_duration(&time))
}

/// What creating a recipe from its draft goes through: the unit, composed with the source of its
/// writes (`photo`) where the command is, the articles of Purchasing read inside it, what gives an
/// identifier, and the actor every write is journaled with.
pub struct DraftCreationPorts<'a, U, I> {
    pub unit: &'a U,
    pub ingredients: &'a I,
    pub ids: &'a dyn IdGenerator,
    pub actor: &'a Actor,
}

/// A new ingredient of the draft, defined before the unit, and the lines it is the article of.
pub(super) struct NewArticle {
    pub(super) article: purchasing::Article,
    first_line: usize,
}

/// Creates the recipe of the draft as the person kept it, all in one unit journaled with the
/// actor and the source of the ports: its new ingredients as articles without a price, the
/// recipe, its components and its steps, each through the rules of a recipe typed by hand. Every
/// field is read before the unit, the first one refused named by its path (`lines.2.quantity`);
/// a new ingredient whose folded name is an article's takes that article, and two lines of one new
/// ingredient take one article. A refusal inside the unit, a recipe's name already used included,
/// keeps nothing of it, no article included.
pub async fn create_recipe_from_draft_inner<U, I, E>(
    ports: &DraftCreationPorts<'_, U, I>,
    draft: DraftCreation,
) -> Result<RecipeCreatedFromDraft, ErrorDto>
where
    U: WriteUnit<Error = E> + ArticleReading<Error = E>,
    U::Stores: ArticleRepository<Error = E>
        + RecipeRepository<Error = E>
        + CategoryRepository<Error = E>
        + ApplianceRepository<Error = E>,
    I: Ingredients<U::Stores, Error = E>,
    E: Display + std::error::Error + Send + Sync + 'static,
{
    let read = draft_read(ports, &draft).await?;
    let (ingredients, ids) = (ports.ingredients, ports.ids);
    let appliances = AppliancesOfProfitability::new(ports.unit);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        draft_created_in(stores, entries, (ingredients, &appliances), ids, &read).await
    };
    let created = ports.unit.run(ports.actor, work).await.map_err(failed)?;
    let recipe: recipes::Recipe = created.map_err(|refusal| match refusal {
        Ok(refusal) => draft_refused(&draft, &read.to_create, &refusal),
        Err(refused) => refused,
    })?;
    let created: Vec<ArticleCreatedFromDraft> = read
        .new_articles
        .iter()
        .map(|new| ArticleCreatedFromDraft {
            id: Uuid::from(new.article.id()).to_string(),
            name: new.article.name().value().to_string(),
        })
        .collect();
    Ok(RecipeCreatedFromDraft {
        id: recipe.id().to_string(),
        created_shown: created_said(&created),
        articles_created: created,
    })
}

/// A draft read before the unit that creates it: what it creates, and its new ingredients as the
/// articles it creates first.
pub(super) struct DraftRead {
    pub(super) to_create: DraftToCreate,
    pub(super) new_articles: Vec<NewArticle>,
}

/// What a draft's recipe is refused with: by Recipes, by its rules, or on a field of the draft.
pub(super) type DraftRefused = Result<Refusal<DraftOutcome>, ErrorDto>;

/// Every field of the draft read before its unit, the first one refused named by its path, and the
/// articles of its lines read outside any unit: what `draft_created_in` creates (CPT-16.11 reads it
/// for a request too, inside the unit of the request).
pub(super) async fn draft_read<U, I, E>(
    ports: &DraftCreationPorts<'_, U, I>,
    draft: &DraftCreation,
) -> Result<DraftRead, ErrorDto>
where
    U: ArticleReading<Error = E>,
    E: Display,
{
    typed_bounded("name", &draft.name, LONGEST_NAME_READ)?;
    name_judged(&draft.name)?;
    let yield_quantity = typed_quantity("yield", &draft.r#yield)?;
    if let Some(noun) = &draft.yield_noun {
        typed_bounded("yieldNoun", noun, LONGEST_YIELD_NOUN_READ)?;
    }
    let (lines, new_articles) = lines_read(ports, &draft.lines).await?;
    let steps = steps_read(&draft.steps)?;
    let new_category = match (&draft.new_category, draft.category_id) {
        (Some(name), None) => Some(new_category_of(ports, name)?),
        _ => None,
    };
    let to_create = DraftToCreate {
        recipe: RecipeDescription {
            id: ports.ids.new_id().into(),
            name: draft.name.clone(),
            r#yield: YieldDescription {
                quantity: yield_quantity.clone(),
                noun: draft.yield_noun.clone(),
            },
            category_id: draft.category_id.map(Into::into),
            icon: None,
            category_icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: false,
        },
        new_category,
        lines,
        steps,
    };
    Ok(DraftRead {
        to_create,
        new_articles,
    })
}

/// The work of the unit that creates a draft read: its new ingredients as articles without a
/// price, then the recipe, its components and its steps, through the rules of a recipe typed by
/// hand; a refusal undoes the unit.
pub(super) async fn draft_created_in<S, I, A, E>(
    stores: &mut S,
    entries: &mut Entries,
    (ingredients, appliances): (&I, &A),
    ids: &dyn IdGenerator,
    read: &DraftRead,
) -> Result<Outcome<Result<recipes::Recipe, DraftRefused>>, E>
where
    S: ArticleRepository<Error = E> + RecipeRepository<Error = E> + CategoryRepository<Error = E>,
    I: Ingredients<S, Error = E>,
    A: recipes::Appliances<S, Error = E>,
{
    for new in &read.new_articles {
        let addition = create_article_in_a_unit(stores, entries, &new.article).await?;
        if addition != ArticleAddition::Added {
            let message = format!("an article is already named {}", new.article.name().value());
            let field = format!("lines.{}.content.name", new.first_line);
            let refused = ErrorDto::invalid_input(field, &message);
            return Ok(Outcome::Undo(Err(Err(refused))));
        }
    }
    Ok(
        match create_from_draft_in_a_unit(
            stores,
            entries,
            ingredients,
            appliances,
            ids,
            &read.to_create,
        )
        .await?
        {
            Ok(recipe) => Outcome::Commit(Ok(recipe)),
            Err(refusal) => Outcome::Undo(Err(Ok(refusal))),
        },
    )
}

/// The new category of the draft, under the name kept, its icon and its colour given by the
/// lexicon as the form of a new category offers them first; or the refusal of its name.
fn new_category_of<U, I>(
    ports: &DraftCreationPorts<'_, U, I>,
    name: &str,
) -> Result<recipes::Category, ErrorDto> {
    typed_bounded("newCategory", name, LONGEST_NAME_READ)?;
    let (icon, colour) = look_of_a_new_category(name);
    recipes::Category::define(&CategoryDescription {
        id: ports.ids.new_id().into(),
        name: name.to_string(),
        colour: colour.name().to_string(),
        icon: icon.name().to_string(),
        position: 1,
    })
    .map_err(|refusal| name_refused("newCategory", name, &refusal.message))
}

/// What the screen says once the recipe is created, naming the articles created with it.
fn created_said(created: &[ArticleCreatedFromDraft]) -> String {
    let names: Vec<&str> = created
        .iter()
        .map(|article| article.name.as_str())
        .collect();
    match names.len() {
        0 => "Recette créée depuis la photo.".to_string(),
        1 => format!(
            "Recette créée depuis la photo, avec 1 nouvel article sans prix{BEFORE_A_COLON} {}.",
            names[0]
        ),
        count => format!(
            "Recette créée depuis la photo, avec {count} nouveaux articles sans prix{BEFORE_A_COLON} {}.",
            names.join(", ")
        ),
    }
}

/// The lines of the draft read, each new ingredient defined once by its folded name, or the
/// existing article of that folded name taken instead; or the refusal of the first field refused.
async fn lines_read<U, I, E>(
    ports: &DraftCreationPorts<'_, U, I>,
    typed: &[DraftLineCreation],
) -> Result<(Vec<DraftLineToCreate>, Vec<NewArticle>), ErrorDto>
where
    U: ArticleReading<Error = E>,
    E: Display,
{
    let asks_for_new = typed
        .iter()
        .any(|line| matches!(line.content, DraftLineKept::NewIngredient { .. }));
    let existing: HashMap<String, purchasing::ArticleId> = if asks_for_new {
        list_articles(ports.unit)
            .await
            .map_err(ErrorDto::database)?
            .iter()
            .map(|article| (article.name().folded().to_string(), article.id()))
            .collect()
    } else {
        HashMap::new()
    };
    let mut new_articles: Vec<NewArticle> = Vec::new();
    let mut lines = Vec::with_capacity(typed.len());
    for (index, line) in typed.iter().enumerate() {
        let quantity = typed_quantity(&format!("lines.{index}.quantity"), &line.quantity)?;
        if let Some(note) = &line.note {
            bounded(&format!("lines.{index}.note"), note, LONGEST_NOTE_READ)?;
        }
        let of = match &line.content {
            DraftLineKept::Article { id } => DraftLineOf::Article((*id).into()),
            DraftLineKept::Recipe { id } => DraftLineOf::Recipe((*id).into()),
            DraftLineKept::NewIngredient { name, unit } => {
                let field = format!("lines.{index}.content.name");
                typed_bounded(&field, name, LONGEST_NAME_READ)?;
                let article = purchasing::Article::define(ArticleDescription {
                    id: ports.ids.new_id().into(),
                    name: name.clone(),
                    article_type: purchasing::ArticleType::Ingredient,
                    unit: (*unit).into(),
                    piece_weight: None,
                    litre_weight: None,
                    icon: None,
                })
                .map_err(|refusal| name_refused(&field, name, &refusal.message))?;
                let folded = key_of_a_new_article(name).unwrap_or_default();
                let id = match existing.get(&folded) {
                    Some(id) => *id,
                    None => match new_articles
                        .iter()
                        .find(|new| new.article.name().folded() == folded)
                    {
                        Some(new) => new.article.id(),
                        None => {
                            let id = article.id();
                            new_articles.push(NewArticle {
                                article,
                                first_line: index,
                            });
                            id
                        }
                    },
                };
                DraftLineOf::Article(Uuid::from(id).into())
            }
        };
        lines.push(DraftLineToCreate {
            of,
            quantity,
            note: line.note.clone(),
        });
    }
    Ok((lines, new_articles))
}

/// The steps of the draft read, their times whole minutes when typed.
fn steps_read(typed: &[DraftStepCreation]) -> Result<Vec<StepContent>, ErrorDto> {
    typed
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let field = |name: &str| format!("steps.{index}.{name}");
            bounded(&field("text"), &step.text, LONGEST_TEXT_READ)?;
            let appliance = step
                .appliance
                .as_deref()
                .filter(|name| !name.trim().is_empty());
            if let Some(appliance) = appliance {
                bounded(&field("appliance"), appliance, LONGEST_APPLIANCE_READ)?;
            }
            Ok(StepContent {
                text: step.text.clone(),
                working_time: minutes_of(&field("workingTime"), step.working_time.as_deref())?,
                appliance: appliance.map(str::to_string),
                appliance_id: step.appliance_id.map(Into::into),
                appliance_time: minutes_of(
                    &field("applianceTime"),
                    step.appliance_time.as_deref(),
                )?,
                resting_time: minutes_of(&field("restingTime"), step.resting_time.as_deref())?,
            })
        })
        .collect()
}

/// A time typed, whole minutes, none when blank or left out.
fn minutes_of(field: &str, typed: Option<&str>) -> Result<Option<i64>, ErrorDto> {
    let Some(text) = typed.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    match text.parse::<i64>() {
        Ok(minutes) if text.chars().all(|c| c.is_ascii_digit()) => Ok(Some(minutes)),
        _ => Err(ErrorDto::invalid_input(
            field,
            "a time is a whole number of minutes",
        )),
    }
}

/// The refusal of the draft, about the field of the first thing refused.
pub(super) fn draft_refused(
    draft: &DraftCreation,
    to_create: &DraftToCreate,
    refusal: &Refusal<DraftOutcome>,
) -> ErrorDto {
    let message = refusal.message.as_str();
    match refusal.outcome {
        DraftOutcome::Recipe(RecipeOutcome::InvalidName) => {
            name_refused("name", &draft.name, message)
        }
        DraftOutcome::Recipe(RecipeOutcome::InvalidYield) => {
            quantity_refused("yield", &to_create.recipe.r#yield.quantity, message)
        }
        DraftOutcome::Recipe(RecipeOutcome::InvalidYieldNoun) => {
            noun_refused(draft.yield_noun.as_deref(), message)
        }
        DraftOutcome::Recipe(RecipeOutcome::InvalidIcon) => {
            ErrorDto::invalid_input("icon", message)
        }
        DraftOutcome::Recipe(RecipeOutcome::InvalidWeight | RecipeOutcome::NotInPieces) => {
            ErrorDto::invalid_input("pieceWeightAfterBaking", message)
        }
        DraftOutcome::NameAlreadyUsed => name_already_used(sentence_of(message), None),
        DraftOutcome::CategoryNameAlreadyUsed => ErrorDto::invalid_input("newCategory", message),
        DraftOutcome::Line { index, outcome } => {
            let field = |name: &str| format!("lines.{index}.{name}");
            let quantity = &to_create.lines[index].quantity;
            match outcome {
                DraftLineOutcome::Component(ComponentAddingOutcome::Component(
                    ComponentOutcome::InvalidQuantity,
                ))
                | DraftLineOutcome::NestedRecipe(NestedRecipeAddingOutcome::InvalidQuantity) => {
                    quantity_refused(&field("quantity"), quantity, message)
                }
                DraftLineOutcome::Component(ComponentAddingOutcome::Component(
                    ComponentOutcome::InvalidNote,
                ))
                | DraftLineOutcome::NestedRecipe(NestedRecipeAddingOutcome::InvalidNote) => {
                    ErrorDto::invalid_input(field("note"), message)
                }
                DraftLineOutcome::Component(_)
                | DraftLineOutcome::UnknownArticle
                | DraftLineOutcome::UnknownRecipe => {
                    ErrorDto::invalid_input(field("content"), message)
                }
            }
        }
        DraftOutcome::Step { index, outcome } => {
            let name = AddStepOutcome::from(outcome)
                .field()
                .map_or("text", step_field_name);
            ErrorDto::invalid_input(format!("steps.{index}.{name}"), message)
        }
        DraftOutcome::UnknownAppliance { index } => {
            ErrorDto::invalid_input(format!("steps.{index}.appliance"), message)
        }
    }
}
