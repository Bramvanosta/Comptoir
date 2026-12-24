use super::category::{CategoryIcon, CategoryId};
use super::component::{
    Component, ComponentChange, ComponentContent, ComponentDescription, ComponentField,
    ComponentId, ComponentOutcome,
};
use super::ingredient::{Article, ArticleType, OfferId, VariantId};
use super::recipe_yield::{Yield, YieldOutcome};
use super::step::{Step, StepChange, StepContent, StepDescription, StepField, StepId, StepOutcome};
use comptoir_icons::suggested_for;
use comptoir_kernel::{Dimension, Name, NameOutcome, Quantity, Ratio, Refusal, Sign};
use uuid::Uuid;

identifier!(
    /// The identifier of a recipe, made by the core (UUID v7).
    RecipeId
);

/// The fields of a recipe a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecipeField {
    Name,
    Yield,
    YieldNoun,
    CategoryId,
    Icon,
    /// The weight of a piece after baking, of a yield in pieces (CPT-26.18).
    PieceWeightAfterBaking,
    /// The mark of a recipe without nutrition values (CPT-26.18).
    WithoutNutritionValues,
}

/// Why a recipe is refused, each about one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecipeOutcome {
    /// `invalid_name`, about the name.
    InvalidName,
    /// `invalid_yield`, about the yield.
    InvalidYield,
    /// `invalid_yield_noun`, about the noun of a piece of the yield.
    InvalidYieldNoun,
    /// `invalid_icon`, about the icon: neither `layers` nor a key of the catalogue of the icons.
    InvalidIcon,
    /// `invalid_weight`, about the weight of a piece after baking: not a mass above zero.
    InvalidWeight,
    /// `not_in_pieces`, about the weight of a piece after baking: given for a yield that is not in
    /// pieces.
    NotInPieces,
}

impl RecipeOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> RecipeField {
        match self {
            Self::InvalidName => RecipeField::Name,
            Self::InvalidYield => RecipeField::Yield,
            Self::InvalidYieldNoun => RecipeField::YieldNoun,
            Self::InvalidIcon => RecipeField::Icon,
            Self::InvalidWeight | Self::NotInPieces => RecipeField::PieceWeightAfterBaking,
        }
    }
}

/// Why a recipe is refused as it is kept, with its components and its steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecipeWithComponentsOutcome {
    /// The recipe itself is refused.
    Recipe(RecipeOutcome),
    /// One of its components is refused.
    Component(ComponentOutcome),
    /// `invalid_positions`: two components have one position, or one has a position that is not
    /// a whole number above zero.
    InvalidPositions,
    /// One of its steps is refused.
    Step(StepOutcome),
    /// `invalid_step_positions`: the positions of the steps do not follow each other from 1, each
    /// its own.
    InvalidStepPositions,
}

/// Why an ingredient is not added to a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentAddingOutcome {
    /// `article_is_packaging`: packaging belongs to the channels.
    ArticleIsPackaging,
    /// The component is refused.
    Component(ComponentOutcome),
}

/// Why a nested recipe is not added to a recipe, each about one field: it is added without a
/// loss, so its loss is never refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NestedRecipeAddingOutcome {
    /// `invalid_quantity`, about the quantity: not above zero, or not of the dimension of the
    /// yield of the nested recipe.
    InvalidQuantity,
    /// `invalid_note`, about the note.
    InvalidNote,
}

impl NestedRecipeAddingOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> ComponentField {
        match self {
            Self::InvalidQuantity => ComponentField::Quantity,
            Self::InvalidNote => ComponentField::Note,
        }
    }
}

/// Why a component of a recipe is not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentChangedOutcome {
    /// `not_a_component_of_the_recipe`.
    NotAComponentOfTheRecipe,
    /// The component once changed is refused.
    Component(ComponentOutcome),
}

/// Why a component of a recipe is not removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentRemovingOutcome {
    /// `not_a_component_of_the_recipe`.
    NotAComponentOfTheRecipe,
}

/// Why a step of a recipe is not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepChangedOutcome {
    /// `not_a_step_of_the_recipe`.
    NotAStepOfTheRecipe,
    /// The step once changed is refused.
    Step(StepOutcome),
}

/// Why a step of a recipe is not moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepMovingOutcome {
    /// `not_a_step_of_the_recipe`.
    NotAStepOfTheRecipe,
    /// `invalid_step_position`, about the position: one that is not one of the steps of the
    /// recipe.
    InvalidStepPosition,
}

/// Why a step of a recipe is not removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepRemovingOutcome {
    /// `not_a_step_of_the_recipe`.
    NotAStepOfTheRecipe,
}

/// What a yield is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YieldDescription {
    /// What the recipe really produces: a mass, a volume or a number of pieces, above zero.
    pub quantity: Quantity,
    /// What a piece is called, such as "parts": required for pieces, refused otherwise.
    pub noun: Option<String>,
}

/// What a recipe is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeDescription {
    pub id: RecipeId,
    pub name: String,
    pub r#yield: YieldDescription,
    /// The category the recipe is in, by its identifier; none when it is in none.
    pub category_id: Option<CategoryId>,
    /// The key of its icon, `layers` or one of the catalogue of the icons; none for the icon its
    /// name suggests, or else `category_icon`.
    pub icon: Option<String>,
    /// The icon of its category, which it takes when it is given none and its name suggests none;
    /// none when it is in none, and it then takes the chef's hat.
    pub category_icon: Option<CategoryIcon>,
    /// For a yield in pieces, what one piece weighs after baking, or the whole cake, weighed once:
    /// a mass above zero, none until it is weighed (CPT-26.18).
    pub piece_weight_after_baking: Option<Quantity>,
    /// Whether the recipe is marked without nutrition values, an infusion whose values as sold
    /// cannot be drawn from its leaves (AL, choice 16).
    pub without_nutrition_values: bool,
}

/// The icon of a recipe given none, whose name suggests none and which is in no category.
pub const ICON_OF_A_RECIPE: &str = "chef-hat";

/// The icon a recipe given none takes: the one its name suggests, or else its category's, or the
/// chef's hat when it is in none.
pub fn icon_suggested_for_a_recipe(
    name: &str,
    category_icon: Option<CategoryIcon>,
) -> CategoryIcon {
    suggested_for(name)
        .and_then(|key| CategoryIcon::of(key.as_str()))
        .or(category_icon)
        .unwrap_or_else(|| {
            CategoryIcon::of(ICON_OF_A_RECIPE).expect("the chef's hat is in the catalogue")
        })
}

/// What a person changes of a recipe: only the fields given change. A yield is given whole, its
/// quantity with the noun of its pieces, since one decides whether the other is expected. A
/// category given as `Some(None)` takes the recipe out of the one it is in. A weight of a piece
/// after baking given as `Some(None)` removes it; a yield that leaves pieces removes it too, unless
/// one is given, which is then refused.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecipeChange {
    pub name: Option<String>,
    pub r#yield: Option<YieldDescription>,
    pub category_id: Option<Option<CategoryId>>,
    /// The key of its icon, `layers` or one of the catalogue of the icons.
    pub icon: Option<String>,
    pub piece_weight_after_baking: Option<Option<Quantity>>,
    pub without_nutrition_values: Option<bool>,
}

/// A recipe once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeChanging {
    pub recipe: Recipe,
    /// The fields whose value differs: none when every field given has the value it had.
    pub changed_fields: Vec<RecipeField>,
}

/// What an ingredient is added with: the article read from Purchasing, a quantity, a note, the
/// percentage of its loss, and the offer it is pinned on or the variant it asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentAddition {
    pub id: ComponentId,
    pub article: Article,
    pub quantity: Quantity,
    pub note: Option<String>,
    /// The percentage lost in preparation, such as 20 for 20 %: 0 is no loss.
    pub loss: Option<Ratio>,
    /// The offer of the article the ingredient is pinned on, costed at that offer alone; none for
    /// the preferred offer. Whether it is one of the article is asked of Purchasing before.
    pub offer_id: Option<OfferId>,
    /// The variant of the article the ingredient asks for, costed at the preferred offer of that
    /// variant; none for any variant. Refused beside an offer, whose variant is the offer's.
    pub variant_id: Option<VariantId>,
}

/// What a nested recipe is added with: the recipe as it is now, a quantity and a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedRecipeAddition {
    pub id: ComponentId,
    pub nested_recipe: NestedRecipe,
    /// How much of the nested recipe goes into the recipe, in a unit of the dimension of its
    /// yield.
    pub quantity: Quantity,
    pub note: Option<String>,
}

/// Another recipe as a recipe reads it before it holds it as a component, with the category it
/// is in, which the line of the component shows. Equal to another when every field is, its name
/// compared as written.
#[derive(Debug, Clone)]
pub struct NestedRecipe {
    pub id: RecipeId,
    pub name: Name,
    pub r#yield: Yield,
    pub category_id: Option<CategoryId>,
    pub icon: CategoryIcon,
}

impl PartialEq for NestedRecipe {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.r#yield == other.r#yield
            && self.category_id == other.category_id
            && self.icon == other.icon
    }
}

impl Eq for NestedRecipe {}

/// The component to keep in the place of the one it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentChanged {
    pub before: Component,
    pub after: Component,
    /// The fields whose value differs: none when nothing is to be written.
    pub changed_fields: Vec<ComponentField>,
}

/// What a step is added with: its identifier, its text and its times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAddition {
    pub id: StepId,
    pub content: StepContent,
}

/// The step to keep in the place of the one it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepChanged {
    pub before: Step,
    pub after: Step,
    /// The fields whose value differs: none when nothing is to be written.
    pub changed_fields: Vec<StepField>,
}

/// What a move decides: every step in the new order, and those whose position changes, at their
/// new position; none when the step is already at the position given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepMoving {
    pub steps: Vec<Step>,
    pub moved: Vec<Step>,
}

/// The step to remove, the steps the recipe keeps in their order, and among them those after it,
/// each one position closer to the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRemoving {
    pub removed: Step,
    pub steps: Vec<Step>,
    pub moved: Vec<Step>,
}

/// A step back where a deletion removed it, and the steps from its position on, each one position
/// further from the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRestoring {
    pub restored: Step,
    pub moved: Vec<Step>,
}

const SAID_OF_THE_NAME: &str = "the name of a recipe";

/// The refusal of a weight of a piece after baking, or nothing: a mass above zero, given for a
/// yield in pieces alone.
fn judged_piece_weight_after_baking(
    weight: &Quantity,
    r#yield: &Yield,
) -> Result<(), Refusal<RecipeOutcome>> {
    if weight.dimension() != Dimension::Mass || weight.value().sign() != Sign::Positive {
        return Err(Refusal {
            outcome: RecipeOutcome::InvalidWeight,
            message: "the weight of a piece after baking is a mass above zero, such as 100 g"
                .to_string(),
        });
    }
    if r#yield.quantity().dimension() != Dimension::Piece {
        return Err(Refusal {
            outcome: RecipeOutcome::NotInPieces,
            message: format!(
                "the weight of a piece after baking is given for a yield in pieces only: this yield is in {}",
                r#yield.quantity().unit()
            ),
        });
    }
    Ok(())
}

/// The name of a recipe a text holds, or its refusal. Judged alone before the numbers typed beside
/// it are read, so that a form is refused on its first field.
pub fn judged_recipe_name(text: &str) -> Result<Name, Refusal<RecipeOutcome>> {
    Name::parse(text, SAID_OF_THE_NAME).map_err(|refusal| {
        refusal_of(refusal, |outcome| match outcome {
            NameOutcome::InvalidName => RecipeOutcome::InvalidName,
        })
    })
}
const FIRST_POSITION: i64 = 1;
/// The greatest position, the greatest whole number the interface counts exactly
/// (`Number.MAX_SAFE_INTEGER`), so that a position after the last never overflows.
const LAST_POSITION: i64 = (1 << 53) - 1;

fn refusal_of<From, To>(refusal: Refusal<From>, outcome: impl FnOnce(From) -> To) -> Refusal<To> {
    Refusal {
        outcome: outcome(refusal.outcome),
        message: refusal.message,
    }
}

fn not_a_component_of_the_recipe<Outcome>(outcome: Outcome) -> Refusal<Outcome> {
    Refusal {
        outcome,
        message: "the component is not one of the components of the recipe".to_string(),
    }
}

/// The refusal of a quantity of a nested recipe that is not of the dimension of the yield of that
/// recipe, or nothing: a recipe that yields a mass is dosed by a mass, in any unit of it.
fn refusal_of_quantity_of(
    nested_recipe: &NestedRecipe,
    quantity: &Quantity,
) -> Option<Refusal<ComponentOutcome>> {
    let yielded = nested_recipe.r#yield.quantity();
    (quantity.dimension() != yielded.dimension()).then(|| Refusal {
        outcome: ComponentOutcome::InvalidQuantity,
        message: format!(
            "the quantity of the recipe \"{}\" is {}, as its yield, which is in {}: it was given in {}",
            nested_recipe.name.value(),
            nested_recipe.r#yield.said_dimension(),
            yielded.unit(),
            quantity.unit()
        ),
    })
}

fn not_a_step_of_the_recipe<Outcome>(outcome: Outcome) -> Refusal<Outcome> {
    Refusal {
        outcome,
        message: "the step is not one of the steps of the recipe".to_string(),
    }
}

/// The position of the step at an index of the steps of a recipe.
fn step_position_at(index: usize) -> i64 {
    FIRST_POSITION + i64::try_from(index).expect("the steps of a recipe are fewer than 2^63")
}

/// The steps in the order given, at the positions that follow each other from the first.
fn renumbered(steps: Vec<&Step>) -> Vec<Step> {
    steps
        .into_iter()
        .enumerate()
        .map(|(index, step)| step.at(step_position_at(index)))
        .collect()
}

/// The steps among those after a change whose position is not the one they had before.
fn moved_among(before: &[Step], after: &[Step]) -> Vec<Step> {
    after
        .iter()
        .filter(|step| {
            !before
                .iter()
                .any(|kept| kept.id() == step.id() && kept.position() == step.position())
        })
        .cloned()
        .collect()
}

/// The steps described, in the order of their positions, or the refusal of a step, then of
/// positions that do not follow each other from 1.
fn steps_in_order(
    descriptions: &[StepDescription],
) -> Result<Vec<Step>, Refusal<RecipeWithComponentsOutcome>> {
    let mut steps = descriptions
        .iter()
        .map(Step::define)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|refusal| refusal_of(refusal, RecipeWithComponentsOutcome::Step))?;
    steps.sort_by_key(Step::position);
    let follow_each_other = steps
        .iter()
        .enumerate()
        .all(|(index, step)| step.position() == step_position_at(index));
    if !follow_each_other {
        return Err(Refusal {
            outcome: RecipeWithComponentsOutcome::InvalidStepPositions,
            message: "the steps of a recipe each have a position of their own, following each other from 1".to_string(),
        });
    }
    Ok(steps)
}

fn are_each_of_one_component(components: &[Component]) -> bool {
    let mut positions: Vec<i64> = components.iter().map(Component::position).collect();
    positions.sort_unstable();
    positions
        .iter()
        .all(|position| (FIRST_POSITION..=LAST_POSITION).contains(position))
        && positions.windows(2).all(|pair| pair[0] != pair[1])
}

/// Components, steps and a yield, under a name that belongs to one recipe whatever the case of
/// its letters. The recipe is the one place of the rules of its components: they are in one
/// order, each at a position of its own; one that is added comes last; an ingredient is an
/// article that is not packaging, and the same one may come twice; a nested recipe is dosed in a
/// unit of the dimension of its yield as it is when its quantity changes. A position is a key that
/// stays: removing a component leaves its place empty and moves no other, so the order is read
/// from the positions, which need not follow each other. Its steps are in one order too, their
/// positions following each other from 1: a step that is added comes last, a move shifts by one
/// the steps between where it was and where it goes, and a removal brings the steps after it one
/// position closer to the first. Each change of the components and of the steps answers its
/// refusal as a value or what is to be written; the recipe writes nothing itself and is never
/// changed: what reads it under the lock that keeps it from another change writes what is
/// answered. A recipe is in one category or in none. Equal to another when every field is, its
/// name compared as written.
#[derive(Debug, Clone)]
pub struct Recipe {
    id: RecipeId,
    name: Name,
    r#yield: Yield,
    category_id: Option<CategoryId>,
    icon: CategoryIcon,
    piece_weight_after_baking: Option<Quantity>,
    without_nutrition_values: bool,
    components: Vec<Component>,
    steps: Vec<Step>,
}

impl PartialEq for Recipe {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.r#yield == other.r#yield
            && self.category_id == other.category_id
            && self.icon == other.icon
            && self.piece_weight_after_baking == other.piece_weight_after_baking
            && self.without_nutrition_values == other.without_nutrition_values
            && self.components == other.components
            && self.steps == other.steps
    }
}

impl Eq for Recipe {}

impl Recipe {
    /// The recipe a description defines, without a component and without a step, or the refusal
    /// of its name, then of its yield, then of its icon, then of its weight of a piece after
    /// baking: not a mass above zero, then given for a yield that is not in pieces. Given no icon,
    /// it takes the one its name suggests, or its category's, or the chef's hat when it is in none.
    pub fn define(description: &RecipeDescription) -> Result<Self, Refusal<RecipeOutcome>> {
        let name = judged_recipe_name(&description.name)?;
        let YieldDescription { quantity, noun } = &description.r#yield;
        let r#yield = Yield::define(quantity.clone(), noun.as_deref()).map_err(|refusal| {
            refusal_of(refusal, |outcome| match outcome {
                YieldOutcome::InvalidYield => RecipeOutcome::InvalidYield,
                YieldOutcome::InvalidYieldNoun => RecipeOutcome::InvalidYieldNoun,
            })
        })?;
        let icon = match &description.icon {
            Some(key) => CategoryIcon::of(key).ok_or_else(|| Refusal {
                outcome: RecipeOutcome::InvalidIcon,
                message: "the icon of a recipe is `layers` or a key of the catalogue of the icons"
                    .to_string(),
            })?,
            None => icon_suggested_for_a_recipe(name.value(), description.category_icon),
        };
        if let Some(weight) = &description.piece_weight_after_baking {
            judged_piece_weight_after_baking(weight, &r#yield)?;
        }
        Ok(Self {
            id: description.id,
            name,
            r#yield,
            category_id: description.category_id,
            icon,
            piece_weight_after_baking: description.piece_weight_after_baking.clone(),
            without_nutrition_values: description.without_nutrition_values,
            components: Vec::new(),
            steps: Vec::new(),
        })
    }

    /// The recipe as it is kept, with its components and its steps, each given in any order: what
    /// reads a recipe back builds it here. Refused when the recipe or a component is, then when
    /// two components have one position or one a position that is not a whole number above zero,
    /// then when a step is, then when the positions of the steps do not follow each other from 1.
    pub fn of(
        description: &RecipeDescription,
        components: &[ComponentDescription],
        steps: &[StepDescription],
    ) -> Result<Self, Refusal<RecipeWithComponentsOutcome>> {
        let recipe = Self::define(description)
            .map_err(|refusal| refusal_of(refusal, RecipeWithComponentsOutcome::Recipe))?;
        let mut components = components
            .iter()
            .map(Component::define)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|refusal| refusal_of(refusal, RecipeWithComponentsOutcome::Component))?;
        if !are_each_of_one_component(&components) {
            return Err(Refusal {
                outcome: RecipeWithComponentsOutcome::InvalidPositions,
                message: "the components of a recipe each have a position of their own, a whole number above zero".to_string(),
            });
        }
        components.sort_by_key(Component::position);
        let steps = steps_in_order(steps)?;
        Ok(Self {
            components,
            steps,
            ..recipe
        })
    }

    pub fn id(&self) -> RecipeId {
        self.id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn r#yield(&self) -> &Yield {
        &self.r#yield
    }

    /// The category the recipe is in, by its identifier: one or none.
    pub fn category_id(&self) -> Option<CategoryId> {
        self.category_id
    }

    /// Its icon: `layers` or a key of the catalogue of the icons.
    pub fn icon(&self) -> CategoryIcon {
        self.icon
    }

    /// What one piece weighs after baking, or the whole cake: a mass above zero, for a yield in
    /// pieces alone; none until it is weighed.
    pub fn piece_weight_after_baking(&self) -> Option<&Quantity> {
        self.piece_weight_after_baking.as_ref()
    }

    /// Whether the recipe is marked without nutrition values.
    pub fn without_nutrition_values(&self) -> bool {
        self.without_nutrition_values
    }

    /// The components in their order, the one of their positions.
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// The steps of its method in their order, their positions following each other from 1.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// This recipe with the name, the yield, the category, the icon, the weight of a piece after
    /// baking and the mark without nutrition values a change gives, and which of its fields
    /// differ: none when every field given has the value it had, and the recipe is then this one.
    /// Its components and its steps stay as they are; a new name or a new category keeps the icon.
    /// A yield that leaves pieces takes the weight away, unless the change gives one, which is
    /// refused. Whether the category exists is asked beside the recipe.
    pub fn changed_by(
        &self,
        change: &RecipeChange,
    ) -> Result<RecipeChanging, Refusal<RecipeOutcome>> {
        let r#yield = change.r#yield.clone().unwrap_or_else(|| YieldDescription {
            quantity: self.r#yield.quantity().clone(),
            noun: self.r#yield.noun().map(str::to_string),
        });
        let piece_weight_after_baking = match &change.piece_weight_after_baking {
            Some(weight) => weight.clone(),
            None if r#yield.quantity.dimension() == Dimension::Piece => {
                self.piece_weight_after_baking.clone()
            }
            None => None,
        };
        let defined = Self::define(&RecipeDescription {
            id: self.id,
            name: change
                .name
                .clone()
                .unwrap_or_else(|| self.name.value().to_string()),
            r#yield,
            category_id: change.category_id.unwrap_or(self.category_id),
            icon: Some(
                change
                    .icon
                    .clone()
                    .unwrap_or_else(|| self.icon.name().to_string()),
            ),
            category_icon: None,
            piece_weight_after_baking,
            without_nutrition_values: change
                .without_nutrition_values
                .unwrap_or(self.without_nutrition_values),
        })?;
        let changed_fields: Vec<RecipeField> = [
            (self.name.value() != defined.name.value()).then_some(RecipeField::Name),
            (!self.r#yield.has_same_quantity_as(&defined.r#yield)).then_some(RecipeField::Yield),
            (self.r#yield.noun() != defined.r#yield.noun()).then_some(RecipeField::YieldNoun),
            (self.category_id != defined.category_id).then_some(RecipeField::CategoryId),
            (self.icon != defined.icon).then_some(RecipeField::Icon),
            (self.piece_weight_after_baking != defined.piece_weight_after_baking)
                .then_some(RecipeField::PieceWeightAfterBaking),
            (self.without_nutrition_values != defined.without_nutrition_values)
                .then_some(RecipeField::WithoutNutritionValues),
        ]
        .into_iter()
        .flatten()
        .collect();
        let recipe = if changed_fields.is_empty() {
            self.clone()
        } else {
            Self {
                components: self.components.clone(),
                steps: self.steps.clone(),
                ..defined
            }
        };
        Ok(RecipeChanging {
            recipe,
            changed_fields,
        })
    }

    /// The copy of this recipe, a recipe of its own: under the identifier and the name given, with
    /// its yield, its category, its icon, its weight of a piece after baking, its mark without
    /// nutrition values, its components and its steps, each under an identifier `new_id`
    /// gives, the components first, then the steps, each in its order.
    pub fn copied_as(&self, id: RecipeId, name: Name, mut new_id: impl FnMut() -> Uuid) -> Self {
        let components = self
            .components
            .iter()
            .map(|component| component.copied_as(new_id().into()))
            .collect();
        let steps = self
            .steps
            .iter()
            .map(|step| step.copied_as(new_id().into()))
            .collect();
        Self {
            id,
            name,
            r#yield: self.r#yield.clone(),
            category_id: self.category_id,
            icon: self.icon,
            piece_weight_after_baking: self.piece_weight_after_baking.clone(),
            without_nutrition_values: self.without_nutrition_values,
            components,
            steps,
        }
    }

    /// The component of the recipe that has the identifier.
    pub fn find(&self, component_id: ComponentId) -> Option<&Component> {
        self.components
            .iter()
            .find(|component| component.id() == component_id)
    }

    /// The ingredient to add to the recipe, after every component it has: an article of any type
    /// but packaging, which belongs to the channels, in a quantity above zero of any unit, whether
    /// or not it converts to the unit of the article, and the same article as often as wanted,
    /// with a loss when one is given, pinned on an offer or asking for a variant when one is given.
    /// An article that is packaging is refused before a quantity, a note, a variant beside an offer
    /// and a loss, in that order.
    pub fn add_component(
        &self,
        addition: &ComponentAddition,
    ) -> Result<Component, Refusal<ComponentAddingOutcome>> {
        let ComponentAddition {
            id,
            article,
            quantity,
            note,
            loss,
            offer_id,
            variant_id,
        } = addition;
        if article.r#type == ArticleType::Packaging {
            return Err(Refusal {
                outcome: ComponentAddingOutcome::ArticleIsPackaging,
                message: format!(
                    "the article \"{}\" is packaging: packaging belongs to the channels, not to the components of a recipe",
                    article.name
                ),
            });
        }
        Component::define(&ComponentDescription {
            id: *id,
            content: ComponentContent::Ingredient {
                article_id: article.id,
            },
            quantity: quantity.clone(),
            note: note.clone(),
            loss: loss.clone(),
            offer_id: *offer_id,
            variant_id: *variant_id,
            on_demand: false,
            position: self.position_after_the_last(),
        })
        .map_err(|refusal| refusal_of(refusal, ComponentAddingOutcome::Component))
    }

    /// The other recipe to add to the recipe, after every component it has, in a quantity above
    /// zero of a unit of the dimension of the yield of that recipe as it is now: grams or
    /// kilograms of a recipe that yields a mass, pieces of one that yields pieces. The same recipe
    /// as often as wanted. That the recipe would not contain itself is decided before
    /// (`nesting_of`). A quantity that is not above zero is refused before one of another
    /// dimension, and both before a note.
    pub fn add_nested_recipe(
        &self,
        addition: &NestedRecipeAddition,
    ) -> Result<Component, Refusal<NestedRecipeAddingOutcome>> {
        let NestedRecipeAddition {
            id,
            nested_recipe,
            quantity,
            note,
        } = addition;
        let definition = Component::define(&ComponentDescription {
            id: *id,
            content: ComponentContent::Recipe {
                nested_recipe_id: nested_recipe.id,
            },
            quantity: quantity.clone(),
            note: note.clone(),
            loss: None,
            offer_id: None,
            variant_id: None,
            on_demand: false,
            position: self.position_after_the_last(),
        })
        .map_err(|refusal| {
            refusal_of(refusal, |outcome| match outcome {
                ComponentOutcome::InvalidQuantity => NestedRecipeAddingOutcome::InvalidQuantity,
                ComponentOutcome::InvalidNote => NestedRecipeAddingOutcome::InvalidNote,
                ComponentOutcome::InvalidLoss
                | ComponentOutcome::InvalidOffer
                | ComponentOutcome::InvalidVariant => {
                    unreachable!("a nested recipe is added without a loss, an offer nor a variant")
                }
            })
        });
        if let Err(refusal) = &definition
            && refusal.outcome == NestedRecipeAddingOutcome::InvalidQuantity
        {
            return definition;
        }
        match refusal_of_quantity_of(nested_recipe, quantity) {
            Some(refusal) => Err(refusal_of(refusal, |_| {
                NestedRecipeAddingOutcome::InvalidQuantity
            })),
            None => definition,
        }
    }

    /// The quantity, the note and the loss of a component of the recipe, changed where it is:
    /// neither what it is a quantity of nor its position changes. A loss is refused for a nested
    /// recipe. A quantity given for a component that is a nested recipe is of the dimension of the
    /// yield of that recipe as it is now, so that recipe is given with the change; a change of the
    /// note alone leaves the quantity as it is, whatever it is. A quantity that is not above zero
    /// is refused first, then one of another dimension, then a note and a loss.
    ///
    /// # Panics
    ///
    /// When the quantity of a nested recipe is changed without that recipe, or with another: a
    /// fault of the caller.
    pub fn change_component(
        &self,
        component_id: ComponentId,
        change: &ComponentChange,
        nested_recipe: Option<&NestedRecipe>,
    ) -> Result<ComponentChanged, Refusal<ComponentChangedOutcome>> {
        let Some(before) = self.find(component_id) else {
            return Err(not_a_component_of_the_recipe(
                ComponentChangedOutcome::NotAComponentOfTheRecipe,
            ));
        };
        let as_changed = |refusal| refusal_of(refusal, ComponentChangedOutcome::Component);
        let changing = before.changed_by(change);
        if let Err(refusal) = &changing
            && refusal.outcome == ComponentOutcome::InvalidQuantity
        {
            return Err(as_changed(refusal.clone()));
        }
        if let Some(refusal) = Self::refusal_of_quantity_given_to(before, change, nested_recipe) {
            return Err(as_changed(refusal));
        }
        let changing = changing.map_err(as_changed)?;
        Ok(ComponentChanged {
            before: before.clone(),
            after: changing.component,
            changed_fields: changing.changed_fields,
        })
    }

    /// The component to remove from the recipe: the others keep their positions, and so their
    /// order.
    pub fn remove_component(
        &self,
        component_id: ComponentId,
    ) -> Result<Component, Refusal<ComponentRemovingOutcome>> {
        self.find(component_id).cloned().ok_or_else(|| {
            not_a_component_of_the_recipe(ComponentRemovingOutcome::NotAComponentOfTheRecipe)
        })
    }

    /// The step of the recipe that has the identifier.
    pub fn find_step(&self, step_id: StepId) -> Option<&Step> {
        self.steps.iter().find(|step| step.id() == step_id)
    }

    /// The step to add to the recipe, after every step it has, with its text and its times, or
    /// the refusal of the step.
    pub fn add_step(&self, addition: &StepAddition) -> Result<Step, Refusal<StepOutcome>> {
        Step::define(&StepDescription {
            id: addition.id,
            content: addition.content.clone(),
            position: step_position_at(self.steps.len()),
        })
    }

    /// The text and the times of a step of the recipe, changed where it is.
    pub fn change_step(
        &self,
        step_id: StepId,
        change: &StepChange,
    ) -> Result<StepChanged, Refusal<StepChangedOutcome>> {
        let Some(before) = self.find_step(step_id) else {
            return Err(not_a_step_of_the_recipe(
                StepChangedOutcome::NotAStepOfTheRecipe,
            ));
        };
        let changing = before
            .changed_by(change)
            .map_err(|refusal| refusal_of(refusal, StepChangedOutcome::Step))?;
        Ok(StepChanged {
            before: before.clone(),
            after: changing.step,
            changed_fields: changing.changed_fields,
        })
    }

    /// Moves a step of the recipe to a position, from 1 to the number of steps: the step at that
    /// position and those between move by one toward where it was, and no other. A step that is
    /// not one of the recipe is refused before its position.
    pub fn move_step(
        &self,
        step_id: StepId,
        position: i64,
    ) -> Result<StepMoving, Refusal<StepMovingOutcome>> {
        let Some(moving) = self.find_step(step_id) else {
            return Err(not_a_step_of_the_recipe(
                StepMovingOutcome::NotAStepOfTheRecipe,
            ));
        };
        let count = self.steps.len();
        let Some(index) = position
            .checked_sub(FIRST_POSITION)
            .and_then(|index| usize::try_from(index).ok())
            .filter(|index| *index < count)
        else {
            return Err(Refusal {
                outcome: StepMovingOutcome::InvalidStepPosition,
                message: format!(
                    "the position of a step is a whole number from {FIRST_POSITION} to {count}, the number of steps of the recipe"
                ),
            });
        };
        let mut reordered: Vec<&Step> = self
            .steps
            .iter()
            .filter(|step| step.id() != step_id)
            .collect();
        reordered.insert(index, moving);
        let steps = renumbered(reordered);
        let moved = moved_among(&self.steps, &steps);
        Ok(StepMoving { steps, moved })
    }

    /// The steps in the order of the identifiers given, as the undo of a move puts them back: those
    /// given that the recipe has, in that order, then those it has that are not given, a step
    /// added since, in their order, each at the position of its turn. Gives every step in that
    /// order and those whose position changes, none when the order is the one they have.
    pub fn steps_in_the_order(&self, order: &[StepId]) -> StepMoving {
        let mut in_turn: Vec<&Step> = Vec::with_capacity(self.steps.len());
        for step in order.iter().filter_map(|id| self.find_step(*id)) {
            if !in_turn.iter().any(|met| met.id() == step.id()) {
                in_turn.push(step);
            }
        }
        let others = self.steps.iter().filter(|step| !order.contains(&step.id()));
        in_turn.extend(others);
        let steps = renumbered(in_turn);
        let moved = moved_among(&self.steps, &steps);
        StepMoving { steps, moved }
    }

    /// The step a deletion removed, back at the position it had, or after the last step when the
    /// recipe has fewer steps since: the steps from that position on each move one position
    /// further from the first, as its removal had brought them closer.
    pub fn restore_step(&self, step: &Step) -> StepRestoring {
        let index = step
            .position()
            .checked_sub(FIRST_POSITION)
            .and_then(|index| usize::try_from(index).ok())
            .map_or(0, |index| index.min(self.steps.len()));
        let mut reordered: Vec<&Step> = self.steps.iter().collect();
        reordered.insert(index, step);
        let steps = renumbered(reordered);
        let restored = steps[index].clone();
        let moved = moved_among(&self.steps, &steps)
            .into_iter()
            .filter(|moved| moved.id() != step.id())
            .collect();
        StepRestoring { restored, moved }
    }

    /// The position a component a deletion removed takes back: its own, unless another component
    /// took it since, then after every component, as one added.
    pub fn position_of_a_component_back(&self, position: i64) -> i64 {
        let taken = self
            .components
            .iter()
            .any(|component| component.position() == position);
        if taken {
            self.position_after_the_last()
        } else {
            position
        }
    }

    /// The step to remove from the recipe: the steps after it each come one position closer to
    /// the first.
    pub fn remove_step(
        &self,
        step_id: StepId,
    ) -> Result<StepRemoving, Refusal<StepRemovingOutcome>> {
        let Some(removed) = self.find_step(step_id) else {
            return Err(not_a_step_of_the_recipe(
                StepRemovingOutcome::NotAStepOfTheRecipe,
            ));
        };
        let others: Vec<&Step> = self
            .steps
            .iter()
            .filter(|step| step.id() != step_id)
            .collect();
        let steps = renumbered(others);
        let moved = moved_among(&self.steps, &steps);
        Ok(StepRemoving {
            removed: removed.clone(),
            steps,
            moved,
        })
    }

    fn refusal_of_quantity_given_to(
        component: &Component,
        change: &ComponentChange,
        nested_recipe: Option<&NestedRecipe>,
    ) -> Option<Refusal<ComponentOutcome>> {
        let (Some(nested_recipe_id), Some(quantity)) =
            (component.nested_recipe_id(), &change.quantity)
        else {
            return None;
        };
        match nested_recipe {
            Some(nested_recipe) if nested_recipe.id == nested_recipe_id => {
                refusal_of_quantity_of(nested_recipe, quantity)
            }
            _ => panic!(
                "The quantity of the component {} is changed without the recipe it is a quantity of.",
                component.id()
            ),
        }
    }

    fn position_after_the_last(&self) -> i64 {
        self.components
            .last()
            .map_or(FIRST_POSITION, |last| last.position() + 1)
    }
}
