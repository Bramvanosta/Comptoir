use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;

use super::category_ports::CategoryRepository;
use super::category_writes::{category_changed, unknown_category_message};
use crate::domain::category::{Category, CategoryField, CategoryId};
use crate::domain::category_order::{
    CategoryMoved, CategoryMoving, CategoryMovingOutcome, CategoryOrder,
};

/// Why moving a category is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveCategoryOutcome {
    /// `invalid_position`: a place that is not one of the order.
    InvalidPosition,
    /// `unknown_category`: no category has the identifier.
    UnknownCategory,
}

impl MoveCategoryOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<CategoryField> {
        match self {
            Self::InvalidPosition => Some(CategoryField::Position),
            Self::UnknownCategory => None,
        }
    }
}

/// What moving a category goes through: the write unit.
pub struct MoveCategoryPorts<'a, U> {
    pub writes: &'a U,
}

/// The category a person moves, the place it goes to, and who moves it, as the change journal
/// names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveCategoryRequest {
    pub id: CategoryId,
    /// The place the category goes to, from 1 to the number of categories.
    pub position: i64,
    pub actor: Actor,
}

pub(crate) type Moving = Result<Vec<Category>, Refusal<MoveCategoryOutcome>>;

/// Moves a category to a place of the order: the categories between where it was and where it
/// goes shift by one place, and every category whose place changes, the one moved included, gets
/// an entry of its own in the change journal, with its place before and after, in the new order.
/// A category is one object of the journal, so each entry tells the truth of its own object; the
/// categories whose place stays get none. The order is read and written inside one unit, so two
/// moves follow each other. A move to the place the category has keeps and records nothing. An
/// unknown category is refused before its place. It answers every category in its new order.
pub async fn move_category<U>(
    ports: MoveCategoryPorts<'_, U>,
    request: MoveCategoryRequest,
) -> Result<Moving, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: CategoryRepository<Error = U::Error>,
{
    let MoveCategoryRequest {
        id,
        position,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        move_with_their_entries(stores, entries, id, position).await
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit: reads the order, moves the category unless it is refused, keeps the
/// places that change, and records each of them.
pub(crate) async fn move_with_their_entries<S: CategoryRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: CategoryId,
    position: i64,
) -> Result<Outcome<Moving>, S::Error> {
    let order = CategoryOrder::of(stores.list_categories_for_change().await?);
    let CategoryMoving { categories, moved } = match order.move_category(id, position) {
        Ok(moving) => moving,
        Err(refusal) => {
            let (outcome, message) = match refusal.outcome {
                CategoryMovingOutcome::NotInTheOrder => (
                    MoveCategoryOutcome::UnknownCategory,
                    unknown_category_message(id),
                ),
                CategoryMovingOutcome::InvalidPosition => {
                    (MoveCategoryOutcome::InvalidPosition, refusal.message)
                }
            };
            return Ok(Outcome::Undo(Err(Refusal { outcome, message })));
        }
    };
    if !moved.is_empty() {
        let after: Vec<Category> = moved.iter().map(|moved| moved.after.clone()).collect();
        stores.reposition_categories(&after).await?;
        for CategoryMoved { before, after } in &moved {
            entries.record(category_changed(before, after, &[CategoryField::Position]));
        }
    }
    Ok(Outcome::Commit(Ok(categories)))
}
