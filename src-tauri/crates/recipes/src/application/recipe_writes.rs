use comptoir_journal::{Journaled, journaled_quantity, journaled_ratio};
use comptoir_kernel::{Name, Refusal};
use serde_json::{Value, json};

use super::recipe_ports::{ListedRecipe, RecipeReading};
use crate::domain::appliance::ApplianceId;
use crate::domain::component::{Component, ComponentField, ComponentId};
use crate::domain::ingredient::ArticleId;
use crate::domain::loss::Loss;
use crate::domain::recipe::{Recipe, RecipeField, RecipeId, RecipeOutcome};
use crate::domain::step::{Step, StepField, StepId};

/// The kind of object a recipe is in the change journal.
pub const RECIPE_OBJECT_KIND: &str = "recipe";
/// The kind of object a component of a recipe is in the change journal.
pub const COMPONENT_OBJECT_KIND: &str = "recipe-component";
/// The kind of object a step of a recipe is in the change journal.
pub const STEP_OBJECT_KIND: &str = "recipe-step";

/// The fields of a recipe its creation sets, in the order the change journal lists them: one is
/// created without a weight of a piece after baking and unmarked.
const RECIPE_FIELDS: [RecipeField; 5] = [
    RecipeField::Name,
    RecipeField::Yield,
    RecipeField::YieldNoun,
    RecipeField::CategoryId,
    RecipeField::Icon,
];

/// Every field of a recipe, in the order the change journal lists them: what its deletion keeps,
/// so that undoing it gives the recipe back whole.
const EVERY_RECIPE_FIELD: [RecipeField; 7] = [
    RecipeField::Name,
    RecipeField::Yield,
    RecipeField::YieldNoun,
    RecipeField::CategoryId,
    RecipeField::Icon,
    RecipeField::PieceWeightAfterBaking,
    RecipeField::WithoutNutritionValues,
];

fn name_of_recipe_field(field: RecipeField) -> &'static str {
    match field {
        RecipeField::Name => "name",
        RecipeField::Yield => "yield",
        RecipeField::YieldNoun => "yieldNoun",
        RecipeField::CategoryId => "categoryId",
        RecipeField::Icon => "icon",
        RecipeField::PieceWeightAfterBaking => "pieceWeightAfterBaking",
        RecipeField::WithoutNutritionValues => "withoutNutritionValues",
    }
}

/// The value of a field of a recipe as the change journal keeps it: the name as it is written,
/// the quantity of the yield in the exact wire form of a quantity, the noun of its pieces or
/// `null` when it has none, its category by its identifier or `null` when it is in none, its icon
/// by its key, the weight of a piece after baking in the exact wire form of a quantity or `null`
/// when it has none, and its mark without nutrition values.
fn value_of_recipe(recipe: &Recipe, field: RecipeField) -> Value {
    match field {
        RecipeField::Name => json!(recipe.name().value()),
        RecipeField::Yield => journaled_quantity(Some(recipe.r#yield().quantity())),
        RecipeField::YieldNoun => json!(recipe.r#yield().noun()),
        RecipeField::CategoryId => json!(recipe.category_id().map(|id| id.to_string())),
        RecipeField::Icon => json!(recipe.icon().name()),
        RecipeField::PieceWeightAfterBaking => {
            journaled_quantity(recipe.piece_weight_after_baking())
        }
        RecipeField::WithoutNutritionValues => json!(recipe.without_nutrition_values()),
    }
}

/// How the change journal tells the changes of a recipe.
pub const JOURNALED_RECIPE: Journaled<Recipe, RecipeField> = Journaled {
    object_kind: RECIPE_OBJECT_KIND,
    name_of: name_of_recipe_field,
    value_of: value_of_recipe,
};

/// The entry of the creation of a recipe: the value of every field.
pub fn recipe_created(recipe: &Recipe) -> comptoir_journal::ObjectChange {
    JOURNALED_RECIPE.created(recipe.id().to_string(), &RECIPE_FIELDS, recipe)
}

/// The entry of the deletion of a recipe: the value every field had.
pub fn recipe_deleted(recipe: &Recipe) -> comptoir_journal::ObjectChange {
    JOURNALED_RECIPE.deleted(recipe.id().to_string(), &EVERY_RECIPE_FIELD, recipe)
}

/// The fields of a component as the change journal names them: beyond those a person sets, its
/// recipe, what it is a quantity of and its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ComponentEntryField {
    RecipeId,
    ArticleId,
    NestedRecipeId,
    Quantity,
    Note,
    Loss,
    Offer,
    Variant,
    OnDemand,
    Position,
}

impl From<ComponentField> for ComponentEntryField {
    fn from(field: ComponentField) -> Self {
        match field {
            ComponentField::Quantity => Self::Quantity,
            ComponentField::Note => Self::Note,
            ComponentField::Loss => Self::Loss,
            ComponentField::Offer => Self::Offer,
            ComponentField::Variant => Self::Variant,
            ComponentField::OnDemand => Self::OnDemand,
        }
    }
}

/// Every field of a component, in the order the change journal lists them.
const COMPONENT_FIELDS: [ComponentEntryField; 7] = [
    ComponentEntryField::RecipeId,
    ComponentEntryField::ArticleId,
    ComponentEntryField::NestedRecipeId,
    ComponentEntryField::Quantity,
    ComponentEntryField::Note,
    ComponentEntryField::Loss,
    ComponentEntryField::Position,
];

/// A component with the recipe it is a line of, which its entries name.
struct ComponentOfRecipe {
    recipe_id: RecipeId,
    component: Component,
}

fn name_of_component_field(field: ComponentEntryField) -> &'static str {
    match field {
        ComponentEntryField::RecipeId => "recipeId",
        ComponentEntryField::ArticleId => "articleId",
        ComponentEntryField::NestedRecipeId => "nestedRecipeId",
        ComponentEntryField::Quantity => "quantity",
        ComponentEntryField::Note => "note",
        ComponentEntryField::Loss => "loss",
        ComponentEntryField::Offer => "offerId",
        ComponentEntryField::Variant => "variantId",
        ComponentEntryField::OnDemand => "onDemand",
        ComponentEntryField::Position => "position",
    }
}

/// The value of a field of a component as the change journal keeps it: its recipe by its
/// identifier, its article or its nested recipe by its identifier, the other of the two being
/// `null`, the quantity in the exact wire form of a quantity, the note as it is written or `null`
/// when it has none, the percentage of its loss in the exact wire form of a ratio or `null` when it
/// has none, and its position.
fn value_of_component(of_recipe: &ComponentOfRecipe, field: ComponentEntryField) -> Value {
    let component = &of_recipe.component;
    match field {
        ComponentEntryField::RecipeId => json!(of_recipe.recipe_id.to_string()),
        ComponentEntryField::ArticleId => json!(component.article_id().map(|id| id.to_string())),
        ComponentEntryField::NestedRecipeId => {
            json!(component.nested_recipe_id().map(|id| id.to_string()))
        }
        ComponentEntryField::Quantity => journaled_quantity(Some(component.quantity())),
        ComponentEntryField::Note => json!(component.note()),
        ComponentEntryField::Loss => journaled_ratio(component.loss().map(Loss::percentage)),
        ComponentEntryField::Offer => json!(component.offer_id().map(|id| id.to_string())),
        ComponentEntryField::Variant => json!(component.variant_id().map(|id| id.to_string())),
        ComponentEntryField::OnDemand => json!(component.is_on_demand()),
        ComponentEntryField::Position => json!(component.position()),
    }
}

/// How the change journal tells the changes of a component.
const JOURNALED_COMPONENT: Journaled<ComponentOfRecipe, ComponentEntryField> = Journaled {
    object_kind: COMPONENT_OBJECT_KIND,
    name_of: name_of_component_field,
    value_of: value_of_component,
};

fn of_recipe(recipe_id: RecipeId, component: &Component) -> ComponentOfRecipe {
    ComponentOfRecipe {
        recipe_id,
        component: component.clone(),
    }
}

/// The entry of the creation of a component: the value of every field, its offer only when it is
/// pinned on one, its variant only when it asks for one and `onDemand` only when it is on demand
/// (an entry without them had none).
pub fn component_created(recipe_id: RecipeId, added: &Component) -> comptoir_journal::ObjectChange {
    let object = of_recipe(recipe_id, added);
    JOURNALED_COMPONENT.created(added.id().to_string(), &fields_of_component(added), &object)
}

/// The entry of the change of a component: the fields that differ, each with its value before and
/// after.
pub fn component_changed(
    recipe_id: RecipeId,
    before: &Component,
    after: &Component,
    changed_fields: &[ComponentField],
) -> comptoir_journal::ObjectChange {
    let fields: Vec<ComponentEntryField> = changed_fields.iter().copied().map(Into::into).collect();
    let (before, after) = (of_recipe(recipe_id, before), of_recipe(recipe_id, after));
    JOURNALED_COMPONENT.changed(after.component.id().to_string(), &fields, &before, &after)
}

/// The entry of the removal of a component: the value every field had, its offer only when it is
/// pinned on one, its variant only when it asks for one and `onDemand` only when it is on demand
/// (an entry without them had none).
pub fn component_deleted(
    recipe_id: RecipeId,
    removed: &Component,
) -> comptoir_journal::ObjectChange {
    let object = of_recipe(recipe_id, removed);
    JOURNALED_COMPONENT.deleted(
        removed.id().to_string(),
        &fields_of_component(removed),
        &object,
    )
}

/// The entry of a component pointed at another article, as a merge of two articles points every
/// component of the article merged at the article kept: `articleId` alone, from the article it
/// named to the one it names, every other field of it kept.
pub fn component_pointed_at(
    component_id: ComponentId,
    from: ArticleId,
    to: ArticleId,
) -> comptoir_journal::ObjectChange {
    let field = name_of_component_field(ComponentEntryField::ArticleId);
    comptoir_journal::ObjectChange {
        object_kind: COMPONENT_OBJECT_KIND.to_string(),
        object_id: component_id.to_string(),
        action: comptoir_journal::ChangeAction::Changed,
        fields: vec![comptoir_journal::FieldChange::changed(
            field,
            json!(from.to_string()),
            json!(to.to_string()),
        )],
    }
}

/// The fields of a component its creation and its removal list: every field, with its offer only
/// when it is pinned on one, its variant only when it asks for one and whether it is on demand only
/// when it is, each before its position.
fn fields_of_component(component: &Component) -> Vec<ComponentEntryField> {
    let mut fields = COMPONENT_FIELDS.to_vec();
    if component.offer_id().is_some() {
        fields.insert(fields.len() - 1, ComponentEntryField::Offer);
    }
    if component.variant_id().is_some() {
        fields.insert(fields.len() - 1, ComponentEntryField::Variant);
    }
    if component.is_on_demand() {
        fields.insert(fields.len() - 1, ComponentEntryField::OnDemand);
    }
    fields
}

/// The fields of a step as the change journal names them: beyond those a person sets, its recipe,
/// and its appliance in two, the name without an appliance (`Step(StepField::Appliance)`) and the
/// appliance of the venue by its identifier (`ApplianceId`), the other of the two `null`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum StepEntryField {
    RecipeId,
    Step(StepField),
    ApplianceId,
}

/// Every field of a step, in the order the change journal lists them.
const STEP_FIELDS: [StepEntryField; 8] = [
    StepEntryField::RecipeId,
    StepEntryField::Step(StepField::Text),
    StepEntryField::Step(StepField::WorkingTime),
    StepEntryField::Step(StepField::Appliance),
    StepEntryField::ApplianceId,
    StepEntryField::Step(StepField::ApplianceTime),
    StepEntryField::Step(StepField::RestingTime),
    StepEntryField::Step(StepField::Position),
];

/// A step with the recipe it is a step of, which its entries name.
struct StepOfRecipe {
    recipe_id: RecipeId,
    step: Step,
}

fn name_of_step_field(field: StepEntryField) -> &'static str {
    match field {
        StepEntryField::RecipeId => "recipeId",
        StepEntryField::Step(StepField::Text) => "text",
        StepEntryField::Step(StepField::WorkingTime) => "workingTime",
        StepEntryField::Step(StepField::Appliance) => "appliance",
        StepEntryField::ApplianceId => "applianceId",
        StepEntryField::Step(StepField::ApplianceTime) => "applianceTime",
        StepEntryField::Step(StepField::RestingTime) => "restingTime",
        StepEntryField::Step(StepField::Position) => "position",
    }
}

/// The value of a field of a step as the change journal keeps it: its recipe by its identifier,
/// the text as it is written, each time in minutes or `null` when it has none, the name without an
/// appliance as it is written or `null`, the appliance of the venue by its identifier or `null`,
/// and its position.
fn value_of_step(of_recipe: &StepOfRecipe, field: StepEntryField) -> Value {
    let content = of_recipe.step.content();
    match field {
        StepEntryField::RecipeId => json!(of_recipe.recipe_id.to_string()),
        StepEntryField::Step(StepField::Text) => json!(content.text),
        StepEntryField::Step(StepField::WorkingTime) => json!(content.working_time),
        StepEntryField::Step(StepField::Appliance) => json!(content.appliance),
        StepEntryField::ApplianceId => json!(content.appliance_id.map(|id| id.to_string())),
        StepEntryField::Step(StepField::ApplianceTime) => json!(content.appliance_time),
        StepEntryField::Step(StepField::RestingTime) => json!(content.resting_time),
        StepEntryField::Step(StepField::Position) => json!(of_recipe.step.position()),
    }
}

/// How the change journal tells the changes of a step.
const JOURNALED_STEP: Journaled<StepOfRecipe, StepEntryField> = Journaled {
    object_kind: STEP_OBJECT_KIND,
    name_of: name_of_step_field,
    value_of: value_of_step,
};

fn step_of_recipe(recipe_id: RecipeId, step: &Step) -> StepOfRecipe {
    StepOfRecipe {
        recipe_id,
        step: step.clone(),
    }
}

/// The entry of the creation of a step: the value of every field.
pub fn step_created(recipe_id: RecipeId, added: &Step) -> comptoir_journal::ObjectChange {
    let object = step_of_recipe(recipe_id, added);
    JOURNALED_STEP.created(added.id().to_string(), &STEP_FIELDS, &object)
}

/// The entry of the change of a step: the fields that differ, each with its value before and
/// after; a change of its appliance names the name without an appliance, the appliance of the
/// venue, or both, as each differs.
pub fn step_changed(
    recipe_id: RecipeId,
    before: &Step,
    after: &Step,
    changed_fields: &[StepField],
) -> comptoir_journal::ObjectChange {
    let (held_before, held_after) = (before.content(), after.content());
    let fields: Vec<StepEntryField> = changed_fields
        .iter()
        .flat_map(|&field| match field {
            StepField::Appliance => vec![
                (held_before.appliance != held_after.appliance)
                    .then_some(StepEntryField::Step(StepField::Appliance)),
                (held_before.appliance_id != held_after.appliance_id)
                    .then_some(StepEntryField::ApplianceId),
            ],
            field => vec![Some(StepEntryField::Step(field))],
        })
        .flatten()
        .collect();
    let (before, after) = (
        step_of_recipe(recipe_id, before),
        step_of_recipe(recipe_id, after),
    );
    JOURNALED_STEP.changed(after.step.id().to_string(), &fields, &before, &after)
}

/// The entry of the removal of a step: the value every field had, its position among them. The
/// steps a removal brings closer to the first get no entry: their order follows from it.
pub fn step_deleted(recipe_id: RecipeId, removed: &Step) -> comptoir_journal::ObjectChange {
    let object = step_of_recipe(recipe_id, removed);
    JOURNALED_STEP.deleted(removed.id().to_string(), &STEP_FIELDS, &object)
}

/// The field of the entry of a recipe whose steps were moved: the order of their identifiers,
/// the first step first. An addition and a removal are told by the entry of their step, its
/// position among its fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum StepOrderField {
    StepOrder,
}

fn name_of_step_order_field(field: StepOrderField) -> &'static str {
    match field {
        StepOrderField::StepOrder => "stepOrder",
    }
}

/// The steps of a recipe in their order, by their identifiers.
struct StepOrder(Vec<StepId>);

impl StepOrder {
    fn of(steps: &[Step]) -> Self {
        Self(steps.iter().map(Step::id).collect())
    }
}

fn value_of_step_order(order: &StepOrder, field: StepOrderField) -> Value {
    match field {
        StepOrderField::StepOrder => {
            let ids = order.0.iter().map(|id| Value::String(id.to_string()));
            Value::Array(ids.collect())
        }
    }
}

/// How the change journal tells a move of the steps of a recipe: one entry of the recipe.
const JOURNALED_STEP_ORDER: Journaled<StepOrder, StepOrderField> = Journaled {
    object_kind: RECIPE_OBJECT_KIND,
    name_of: name_of_step_order_field,
    value_of: value_of_step_order,
};

/// The entry of a move of the steps of a recipe: the order of their identifiers before and
/// after, one fact rather than one entry per step shifted.
pub fn steps_reordered(
    recipe_id: RecipeId,
    before: &[Step],
    after: &[Step],
) -> comptoir_journal::ObjectChange {
    JOURNALED_STEP_ORDER.changed(
        recipe_id.to_string(),
        &[StepOrderField::StepOrder],
        &StepOrder::of(before),
        &StepOrder::of(after),
    )
}

/// The refusal of a recipe, as the outcome of a use case that refuses it.
pub fn refused<O: From<RecipeOutcome>>(refusal: Refusal<RecipeOutcome>) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_recipe_message(id: RecipeId) -> String {
    format!("no recipe has the identifier {id}")
}

/// The message of the refusal of a component the recipe does not have, one of another recipe
/// included.
pub fn unknown_component_message(id: ComponentId) -> String {
    format!("the recipe has no component with the identifier {id}")
}

/// The message of the refusal of a step the recipe does not have, one of another recipe included.
pub fn unknown_step_message(id: StepId) -> String {
    format!("the recipe has no step with the identifier {id}")
}

pub fn unknown_appliance_message(id: ApplianceId) -> String {
    format!("no appliance of the venue has the identifier {id}")
}

pub fn unknown_article_message(id: ArticleId) -> String {
    format!("no article has the identifier {id}")
}

/// The message of the refusal of a name a recipe has already, which names that recipe as it is
/// written, and that recipe. It is read once the unit that refused has ended; when it is gone by
/// then, the name asked for stands for it.
pub async fn name_already_used<R: RecipeReading>(
    recipes: &R,
    name: &Name,
) -> Result<(String, Option<Box<ListedRecipe>>), R::Error> {
    let existing = recipes.find_recipe_by_name(name).await?;
    let said = existing
        .as_ref()
        .map_or(name, |recipe| &recipe.name)
        .value();
    Ok((
        format!("the name is already used by the recipe \"{said}\""),
        existing.map(Box::new),
    ))
}
