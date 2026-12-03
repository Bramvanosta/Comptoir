use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{IdGenerator, Refusal};

use super::category_ports::{CategoryAddition, CategoryReading, CategoryRepository};
use super::category_writes::{category_created, category_name_already_used, refused};
use crate::domain::category::{Category, CategoryDescription, CategoryField, CategoryOutcome};
use crate::domain::category_order::CategoryOrder;

/// Why creating a category is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateCategoryOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_colour`: the colour is not one of the colours of a category.
    InvalidColour,
    /// `invalid_icon`: the icon is not one of the icons of a category.
    InvalidIcon,
    /// `name_already_used`: a category has the name, whatever the case of its letters; it is
    /// given when it could be read once the unit had ended.
    NameAlreadyUsed { existing: Option<Box<Category>> },
}

impl CreateCategoryOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<CategoryField> {
        match self {
            Self::InvalidName => Some(CategoryField::Name),
            Self::InvalidColour => Some(CategoryField::Colour),
            Self::InvalidIcon => Some(CategoryField::Icon),
            Self::NameAlreadyUsed { .. } => None,
        }
    }
}

impl From<CategoryOutcome> for CreateCategoryOutcome {
    fn from(outcome: CategoryOutcome) -> Self {
        match outcome {
            CategoryOutcome::InvalidName => Self::InvalidName,
            CategoryOutcome::InvalidColour => Self::InvalidColour,
            CategoryOutcome::InvalidIcon => Self::InvalidIcon,
        }
    }
}

/// What creating a category goes through: the categories read outside any unit, the write unit,
/// and what gives the identifier of the category.
pub struct CreateCategoryPorts<'a, R, U> {
    pub categories: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What a person creates a category with, and who creates it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateCategoryRequest {
    pub name: String,
    /// One of the colours of a category (`CategoryColour`), by its name.
    pub colour: String,
    /// One of the icons of a category (`CategoryIcon`), by its name.
    pub icon: String,
    pub actor: Actor,
}

/// The place a category is judged at before the unit gives it its own: any place is one.
const ANY_PLACE: i64 = 1;

/// Creates a category under a name no category has, whatever the case of its letters, with a
/// colour and an icon of their sets, last of the order, and records its creation in the change
/// journal with the value of every field, both as one unit. Its place is read inside the unit, so
/// two creations follow each other. Gives the category created, or the refusal; fails when the
/// unit does.
pub async fn create_category<R, U>(
    ports: CreateCategoryPorts<'_, R, U>,
    request: CreateCategoryRequest,
) -> Result<Result<Category, Refusal<CreateCategoryOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: CategoryRepository<Error = U::Error>,
    R: CategoryReading<Error = U::Error>,
{
    let CreateCategoryRequest {
        name,
        colour,
        icon,
        actor,
    } = request;
    let description = CategoryDescription {
        id: ports.ids.new_id().into(),
        name,
        colour,
        icon,
        position: ANY_PLACE,
    };
    let defined = match Category::define(&description) {
        Ok(category) => category,
        Err(refusal) => return Ok(Err(refused(refusal))),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        add_last_with_its_entry(stores, entries, &defined).await
    };
    if let Some(created) = ports.writes.run(&actor, work).await? {
        return Ok(Ok(created));
    }
    let (message, existing) = category_name_already_used(ports.categories, defined.name())
        .await
        .map_err(WriteFailure::Failed)?;
    let outcome = CreateCategoryOutcome::NameAlreadyUsed { existing };
    Ok(Err(Refusal { outcome, message }))
}

/// The work of the unit: places the category last of the order it reads, keeps it and records its
/// creation, or keeps nothing when its name is used.
async fn add_last_with_its_entry<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    defined: &Category,
) -> Result<Outcome<Option<Category>>, S::Error> {
    let order = CategoryOrder::of(stores.list_categories_for_change().await?);
    let category = order.place_last(defined);
    if stores.add_category(&category).await? != CategoryAddition::Added {
        return Ok(Outcome::Undo(None));
    }
    entries.record(category_created(&category));
    Ok(Outcome::Commit(Some(category)))
}
