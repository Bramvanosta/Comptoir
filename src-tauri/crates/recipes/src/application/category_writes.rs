use comptoir_journal::{Journaled, ObjectChange};
use comptoir_kernel::{Name, Refusal};
use serde_json::{Value, json};

use super::category_ports::CategoryReading;
use crate::domain::category::{Category, CategoryField, CategoryId, CategoryOutcome};

/// The kind of object a category is in the change journal.
pub const CATEGORY_OBJECT_KIND: &str = "category";

/// Every field of a category, in the order the change journal lists them.
const CATEGORY_FIELDS: [CategoryField; 4] = [
    CategoryField::Name,
    CategoryField::Colour,
    CategoryField::Icon,
    CategoryField::Position,
];

fn name_of_category_field(field: CategoryField) -> &'static str {
    match field {
        CategoryField::Name => "name",
        CategoryField::Colour => "colour",
        CategoryField::Icon => "icon",
        CategoryField::Position => "position",
    }
}

/// The value of a field of a category as the change journal keeps it: the name as it is written,
/// the colour and the icon by their keys, and its place in the order.
fn value_of_category(category: &Category, field: CategoryField) -> Value {
    match field {
        CategoryField::Name => json!(category.name().value()),
        CategoryField::Colour => json!(category.colour().name()),
        CategoryField::Icon => json!(category.icon().name()),
        CategoryField::Position => json!(category.position()),
    }
}

/// How the change journal tells the changes of a category.
const JOURNALED_CATEGORY: Journaled<Category, CategoryField> = Journaled {
    object_kind: CATEGORY_OBJECT_KIND,
    name_of: name_of_category_field,
    value_of: value_of_category,
};

/// The entry of the creation of a category: the value of every field.
pub fn category_created(category: &Category) -> ObjectChange {
    JOURNALED_CATEGORY.created(category.id().to_string(), &CATEGORY_FIELDS, category)
}

/// The entry of the deletion of a category: the value every field had, its place among them.
pub fn category_deleted(category: &Category) -> ObjectChange {
    JOURNALED_CATEGORY.deleted(category.id().to_string(), &CATEGORY_FIELDS, category)
}

/// The entry of the change of a category: the fields that differ, each with its value before and
/// after.
pub fn category_changed(
    before: &Category,
    after: &Category,
    changed_fields: &[CategoryField],
) -> ObjectChange {
    JOURNALED_CATEGORY.changed(after.id().to_string(), changed_fields, before, after)
}

/// The refusal of a category, as the outcome of a use case that refuses it.
pub fn refused<O: From<CategoryOutcome>>(refusal: Refusal<CategoryOutcome>) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_category_message(id: CategoryId) -> String {
    format!("no category has the identifier {id}")
}

/// The message of the refusal of a name a category has already, which names that category as it
/// is written, and that category. It is read once the unit that refused has ended; when it is gone
/// by then, the name asked for stands for it.
pub async fn category_name_already_used<R: CategoryReading>(
    categories: &R,
    name: &Name,
) -> Result<(String, Option<Box<Category>>), R::Error> {
    let existing = categories.find_category_by_name(name).await?;
    let said = existing.as_ref().map_or(name, |category| category.name());
    Ok((
        format!(
            "the name is already used by the category \"{}\"",
            said.value()
        ),
        existing.map(Box::new),
    ))
}
