use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Dimension, Name, Refusal, said_sold_on, said_used_by};

use super::category_ports::CategoryRepository;
use super::category_writes::unknown_category_message;
use super::recipe_ports::{ListedRecipe, RecipeReading, RecipeReplacement, RecipeRepository};
use super::recipe_writes::{JOURNALED_RECIPE, name_already_used, refused, unknown_recipe_message};
use super::sale_ports::RecipeSales;
use crate::domain::channel::{NamedChannel, in_the_order_of_their_names, said_channels};
use crate::domain::nesting::NamedRecipe;
use crate::domain::recipe::{
    Recipe, RecipeChange, RecipeChanging, RecipeField, RecipeId, RecipeOutcome,
};

/// Why changing a recipe is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeRecipeOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_yield`: the yield is not a quantity above zero.
    InvalidYield,
    /// `invalid_yield_noun`: the noun of a piece is missing for pieces, given otherwise, or not
    /// one line of 1 to 40 characters.
    InvalidYieldNoun,
    /// `invalid_icon`: the icon is neither `layers` nor a key of the catalogue of the icons.
    InvalidIcon,
    /// `invalid_weight`: the weight of a piece after baking is not a mass above zero.
    InvalidWeight,
    /// `not_in_pieces`: a weight of a piece after baking is given for a yield that is not in
    /// pieces.
    NotInPieces,
    /// `name_already_used`: another recipe has the name, whatever the case of its letters; it is
    /// given when it could be read once the unit had ended, boxed as it is far larger than the
    /// other refusals.
    NameAlreadyUsed { existing: Option<Box<ListedRecipe>> },
    /// `recipe_used_as_a_component`: the yield would change dimension while other recipes hold
    /// the recipe, each holding a quantity of the dimension it has; they are named each once, in
    /// the order of their names whatever the case of their letters.
    RecipeUsedAsAComponent { uses: Vec<NamedRecipe> },
    /// `recipe_sold`: the yield would become a mass or a volume while the recipe has a price on
    /// these channels, where only what counts in pieces is sold (Q-1102); they are named each
    /// once, in the order of their names in French.
    RecipeSold { channels: Vec<NamedChannel> },
    /// `unknown_recipe`: no recipe has the identifier.
    UnknownRecipe,
    /// `unknown_category`: no category has the identifier the recipe is put in.
    UnknownCategory,
}

impl ChangeRecipeOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<RecipeField> {
        match self {
            Self::InvalidName => Some(RecipeField::Name),
            Self::InvalidYield => Some(RecipeField::Yield),
            Self::InvalidYieldNoun => Some(RecipeField::YieldNoun),
            Self::InvalidIcon => Some(RecipeField::Icon),
            Self::InvalidWeight | Self::NotInPieces => Some(RecipeField::PieceWeightAfterBaking),
            Self::NameAlreadyUsed { .. }
            | Self::RecipeUsedAsAComponent { .. }
            | Self::RecipeSold { .. }
            | Self::UnknownRecipe
            | Self::UnknownCategory => None,
        }
    }
}

impl From<RecipeOutcome> for ChangeRecipeOutcome {
    fn from(outcome: RecipeOutcome) -> Self {
        match outcome {
            RecipeOutcome::InvalidName => Self::InvalidName,
            RecipeOutcome::InvalidYield => Self::InvalidYield,
            RecipeOutcome::InvalidYieldNoun => Self::InvalidYieldNoun,
            RecipeOutcome::InvalidIcon => Self::InvalidIcon,
            RecipeOutcome::InvalidWeight => Self::InvalidWeight,
            RecipeOutcome::NotInPieces => Self::NotInPieces,
        }
    }
}

/// What changing a recipe goes through: the recipes read outside any unit, the write unit, and
/// where a recipe is sold, asked through the stores of the unit.
pub struct ChangeRecipePorts<'a, R, U, C> {
    pub recipes: &'a R,
    pub writes: &'a U,
    pub sales: &'a C,
}

/// The recipe a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRecipeRequest {
    pub id: RecipeId,
    /// Only the fields given change: the name renames the recipe, the yield sets its yield, the
    /// category puts it in a category, or out of the one it is in when it is `Some(None)`, the
    /// weight of a piece after baking sets it, or takes it away when it is `Some(None)`, and the
    /// mark without nutrition values sets it or takes it away.
    pub change: RecipeChange,
    pub actor: Actor,
}

/// What the unit gives back: the recipe as it is now, a refusal, or the name another recipe has
/// already, to name that recipe once the unit has ended. The recipe is boxed, as it is far larger
/// than the other answers.
pub(crate) enum Changing {
    Changed(Box<RecipeChanging>),
    Refused(Refusal<ChangeRecipeOutcome>),
    NameTaken(Name),
}

/// Renames a recipe, sets its yield, puts it in a category or out of one, changes its icon, sets
/// or takes away its weight of a piece after baking and its mark without nutrition values, and records in the change
/// journal the fields whose value differs, each with its value before and after, both as one unit.
/// The value before is read inside the unit, the recipe read for a change first, so that two
/// changes made at the same time follow each other. A change that gives every field the value it
/// had keeps nothing and records nothing. Its components stay as they are. The yield of a recipe
/// keeps its dimension while other recipes hold the recipe as a component: the refusal names them.
/// Another quantity or another unit of the same dimension is accepted. A recipe sold on a channel
/// keeps a yield of pieces: the refusal names the channels (Q-1102). The category a recipe is put
/// in is read after the recipe, kept from deletion until the unit ends; an unknown one is refused
/// before the yield and the name are judged against the other recipes.
pub async fn change_recipe<R, U, C>(
    ports: ChangeRecipePorts<'_, R, U, C>,
    request: ChangeRecipeRequest,
) -> Result<Result<RecipeChanging, Refusal<ChangeRecipeOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: RecipeRepository<Error = U::Error> + CategoryRepository<Error = U::Error>,
    R: RecipeReading<Error = U::Error>,
    C: RecipeSales<U::Stores, Error = U::Error>,
{
    let ChangeRecipeRequest { id, change, actor } = request;
    let sales = ports.sales;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, sales, id, &change).await
    };
    match ports.writes.run(&actor, work).await? {
        Changing::Changed(changing) => Ok(Ok(*changing)),
        Changing::Refused(refusal) => Ok(Err(refusal)),
        Changing::NameTaken(name) => {
            let (message, existing) = name_already_used(ports.recipes, &name)
                .await
                .map_err(WriteFailure::Failed)?;
            let outcome = ChangeRecipeOutcome::NameAlreadyUsed { existing };
            Ok(Err(Refusal { outcome, message }))
        }
    }
}

/// The work of the unit: reads the recipe for a change, then the category it is put in, changes
/// it unless it is refused, and records the fields that differ.
pub(crate) async fn change_with_its_entry<S, C>(
    stores: &mut S,
    entries: &mut Entries,
    sales: &C,
    id: RecipeId,
    change: &RecipeChange,
) -> Result<Outcome<Changing>, <S as RecipeRepository>::Error>
where
    S: RecipeRepository + CategoryRepository<Error = <S as RecipeRepository>::Error>,
    C: RecipeSales<S, Error = <S as RecipeRepository>::Error>,
{
    let Some(before) = stores.find_recipe_for_change(id).await? else {
        return Ok(undone(unknown_recipe(id)));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(undone(refused(refusal))),
    };
    let after = &changing.recipe;
    if changing.changed_fields.contains(&RecipeField::CategoryId)
        && let Some(category_id) = after.category_id()
        && stores
            .find_category_kept_from_deletion(category_id)
            .await?
            .is_none()
    {
        return Ok(undone(Refusal {
            outcome: ChangeRecipeOutcome::UnknownCategory,
            message: unknown_category_message(category_id),
        }));
    }
    if let Some(refusal) = refusal_of_another_dimension(stores, &before, after).await? {
        return Ok(undone(refusal));
    }
    if let Some(refusal) = refusal_of_a_yield_not_sold(stores, sales, &before, after).await? {
        return Ok(undone(refusal));
    }
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Changing::Changed(Box::new(changing))));
    }
    let replacement = stores.replace_recipe(after).await?;
    if let Some(not_replaced) = not_replaced(replacement, after) {
        return Ok(Outcome::Undo(not_replaced));
    }
    let fields = &changing.changed_fields;
    entries.record(JOURNALED_RECIPE.changed(id.to_string(), fields, &before, after));
    Ok(Outcome::Commit(Changing::Changed(Box::new(changing))))
}

/// The refusal of a yield of another dimension while other recipes hold the recipe as a
/// component, or nothing: each holds a quantity of the dimension the yield has, which would no
/// longer be one of the recipe. Asked under the lock the unit holds on the recipe, which what adds
/// the recipe to another, or changes its quantity there, waits for, then meets the yield as it is
/// kept.
async fn refusal_of_another_dimension<S: RecipeRepository>(
    stores: &mut S,
    before: &Recipe,
    after: &Recipe,
) -> Result<Option<Refusal<ChangeRecipeOutcome>>, S::Error> {
    if after.r#yield().has_same_dimension_as(before.r#yield()) {
        return Ok(None);
    }
    let uses = stores.recipes_holding_for_change(before.id()).await?;
    if uses.is_empty() {
        return Ok(None);
    }
    let refused = format!(
        "the yield of the recipe \"{}\", {}, cannot become {}",
        before.name().value(),
        before.r#yield().said_dimension(),
        after.r#yield().said_dimension()
    );
    let said: Vec<String> = uses
        .iter()
        .map(|used| format!("the recipe \"{}\"", used.name))
        .collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    Ok(Some(Refusal {
        message: said_used_by(&refused, &said),
        outcome: ChangeRecipeOutcome::RecipeUsedAsAComponent { uses },
    }))
}

/// The refusal of a yield that becomes a mass or a volume while the recipe is sold on a channel,
/// or nothing: only what counts in pieces is sold in M2 (Q-1102). Asked under the lock the unit
/// holds on the recipe, which a sale of the recipe waits for, then meets the yield as it is kept.
async fn refusal_of_a_yield_not_sold<S, C: RecipeSales<S>>(
    stores: &mut S,
    sales: &C,
    before: &Recipe,
    after: &Recipe,
) -> Result<Option<Refusal<ChangeRecipeOutcome>>, C::Error> {
    let leaves_pieces = after.r#yield().quantity().dimension() != Dimension::Piece
        && !after.r#yield().has_same_dimension_as(before.r#yield());
    if !leaves_pieces {
        return Ok(None);
    }
    let channels = sales.channels_selling_recipe(stores, before.id()).await?;
    if channels.is_empty() {
        return Ok(None);
    }
    let channels = in_the_order_of_their_names(channels);
    let refused = format!(
        "the yield of the recipe \"{}\" cannot become {}",
        before.name().value(),
        after.r#yield().said_dimension()
    );
    let said = said_channels(&channels);
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    Ok(Some(Refusal {
        message: said_sold_on(&refused, &said),
        outcome: ChangeRecipeOutcome::RecipeSold { channels },
    }))
}

fn undone(refusal: Refusal<ChangeRecipeOutcome>) -> Outcome<Changing> {
    Outcome::Undo(Changing::Refused(refusal))
}

fn unknown_recipe(id: RecipeId) -> Refusal<ChangeRecipeOutcome> {
    Refusal {
        outcome: ChangeRecipeOutcome::UnknownRecipe,
        message: unknown_recipe_message(id),
    }
}

/// What the unit gives back when the recipe was not replaced, or nothing when it was.
fn not_replaced(replacement: RecipeReplacement, recipe: &Recipe) -> Option<Changing> {
    match replacement {
        RecipeReplacement::Replaced => None,
        RecipeReplacement::NameAlreadyUsed => Some(Changing::NameTaken(recipe.name().clone())),
        RecipeReplacement::UnknownRecipe => Some(Changing::Refused(unknown_recipe(recipe.id()))),
    }
}
