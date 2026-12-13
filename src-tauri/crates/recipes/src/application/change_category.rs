use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Name, Refusal};

use super::category_ports::{CategoryReading, CategoryReplacement, CategoryRepository};
use super::category_writes::{
    category_changed, category_name_already_used, refused, unknown_category_message,
};
use crate::domain::category::{
    Category, CategoryChange, CategoryChanging, CategoryField, CategoryId, CategoryOutcome,
};

/// Why changing a category is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeCategoryOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_colour`: the colour is not one of the colours of a category.
    InvalidColour,
    /// `invalid_icon`: the icon is not one of the icons of a category.
    InvalidIcon,
    /// `name_already_used`: another category has the name, whatever the case of its letters; it
    /// is given when it could be read once the unit had ended.
    NameAlreadyUsed { existing: Option<Box<Category>> },
    /// `unknown_category`: no category has the identifier.
    UnknownCategory,
}

impl ChangeCategoryOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(&self) -> Option<CategoryField> {
        match self {
            Self::InvalidName => Some(CategoryField::Name),
            Self::InvalidColour => Some(CategoryField::Colour),
            Self::InvalidIcon => Some(CategoryField::Icon),
            Self::NameAlreadyUsed { .. } | Self::UnknownCategory => None,
        }
    }
}

impl From<CategoryOutcome> for ChangeCategoryOutcome {
    fn from(outcome: CategoryOutcome) -> Self {
        match outcome {
            CategoryOutcome::InvalidName => Self::InvalidName,
            CategoryOutcome::InvalidColour => Self::InvalidColour,
            CategoryOutcome::InvalidIcon => Self::InvalidIcon,
        }
    }
}

/// What changing a category goes through: the categories read outside any unit, and the write
/// unit.
pub struct ChangeCategoryPorts<'a, R, U> {
    pub categories: &'a R,
    pub writes: &'a U,
}

/// The category a person changes, what changes of it, and who changes it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeCategoryRequest {
    pub id: CategoryId,
    /// Only the fields given change.
    pub change: CategoryChange,
    pub actor: Actor,
}

/// What the unit gives back: the category as it is now, a refusal, or the name another category
/// has already, to name that category once the unit has ended.
pub(crate) enum Changing {
    Changed(CategoryChanging),
    Refused(Refusal<ChangeCategoryOutcome>),
    NameTaken(Name),
}

/// Renames a category, sets its colour, its icon, or several of them, and records in the change
/// journal the fields whose value differs, each with its value before and after, both as one unit.
/// The value before is read inside the unit, the category read for a change first, so that two
/// changes made at the same time follow each other. A change that gives every field the value it
/// had keeps nothing and records nothing. Its place in the order stays.
pub async fn change_category<R, U>(
    ports: ChangeCategoryPorts<'_, R, U>,
    request: ChangeCategoryRequest,
) -> Result<Result<CategoryChanging, Refusal<ChangeCategoryOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: CategoryRepository<Error = U::Error>,
    R: CategoryReading<Error = U::Error>,
{
    let ChangeCategoryRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, &change).await
    };
    match ports.writes.run(&actor, work).await? {
        Changing::Changed(changing) => Ok(Ok(changing)),
        Changing::Refused(refusal) => Ok(Err(refusal)),
        Changing::NameTaken(name) => {
            let (message, existing) = category_name_already_used(ports.categories, &name)
                .await
                .map_err(WriteFailure::Failed)?;
            let outcome = ChangeCategoryOutcome::NameAlreadyUsed { existing };
            Ok(Err(Refusal { outcome, message }))
        }
    }
}

/// The work of the unit: reads the category for a change, changes it unless it is refused, and
/// records the fields that differ.
pub(crate) async fn change_with_its_entry<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: CategoryId,
    change: &CategoryChange,
) -> Result<Outcome<Changing>, S::Error> {
    let Some(before) = stores.find_category_for_change(id).await? else {
        return Ok(undone(unknown_category(id)));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(undone(refused(refusal))),
    };
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Changing::Changed(changing)));
    }
    let after = &changing.category;
    let not_replaced = match stores.replace_category(after).await? {
        CategoryReplacement::Replaced => None,
        CategoryReplacement::NameAlreadyUsed => Some(Changing::NameTaken(after.name().clone())),
        CategoryReplacement::UnknownCategory => Some(Changing::Refused(unknown_category(id))),
    };
    if let Some(not_replaced) = not_replaced {
        return Ok(Outcome::Undo(not_replaced));
    }
    entries.record(category_changed(&before, after, &changing.changed_fields));
    Ok(Outcome::Commit(Changing::Changed(changing)))
}

fn undone(refusal: Refusal<ChangeCategoryOutcome>) -> Outcome<Changing> {
    Outcome::Undo(Changing::Refused(refusal))
}

fn unknown_category(id: CategoryId) -> Refusal<ChangeCategoryOutcome> {
    Refusal {
        outcome: ChangeCategoryOutcome::UnknownCategory,
        message: unknown_category_message(id),
    }
}
