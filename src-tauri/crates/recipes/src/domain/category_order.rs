use super::category::{Category, CategoryField, CategoryId};
use comptoir_kernel::Refusal;

const FIRST_POSITION: i64 = 1;

/// Why a category is not moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryMovingOutcome {
    /// `not_in_the_order`: the category is not one of the order.
    NotInTheOrder,
    /// `invalid_position`, about the position: a place that is not one of the order.
    InvalidPosition,
}

impl CategoryMovingOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<CategoryField> {
        match self {
            Self::NotInTheOrder => None,
            Self::InvalidPosition => Some(CategoryField::Position),
        }
    }
}

/// One category whose place a move changes, as it was and as it is to be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryMoved {
    pub before: Category,
    pub after: Category,
}

/// What a move decides: every category in the new order, and those whose place changes, in the
/// new order too; none when the category is already at the place given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryMoving {
    pub categories: Vec<Category>,
    pub moved: Vec<CategoryMoved>,
}

/// The place of the category at an index of the order.
fn place_at(index: usize) -> i64 {
    FIRST_POSITION + i64::try_from(index).expect("the categories are fewer than 2^63")
}

/// The order of every category: a total order where each category has a place of its own, the
/// places following each other from 1 without a hole. A new category comes last; moving one to a
/// place shifts by one place each category between where it was and where it goes, and no other.
/// The one place of the rules of the order: what reads every category under the lock of the order
/// writes what it answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryOrder {
    categories: Vec<Category>,
}

impl CategoryOrder {
    /// The order of the categories given, in any order.
    ///
    /// # Panics
    ///
    /// When their places do not follow each other from 1, each its own: what keeps them holds
    /// that they do, so a hole is a fault.
    pub fn of(mut categories: Vec<Category>) -> Self {
        categories.sort_by_key(Category::position);
        let is_total = categories
            .iter()
            .enumerate()
            .all(|(index, category)| category.position() == place_at(index));
        assert!(
            is_total,
            "The places of the categories do not follow each other from {FIRST_POSITION}: {}.",
            categories
                .iter()
                .map(|category| category.position().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        Self { categories }
    }

    /// The categories in their order.
    pub fn categories(&self) -> &[Category] {
        &self.categories
    }

    /// The category at the place after every other: last.
    pub fn place_last(&self, category: &Category) -> Category {
        category.at(place_at(self.categories.len()))
    }

    /// Moves a category to a place of the order, from 1 to the number of categories: the category
    /// at that place and those between move by one place toward where it was. A category that is
    /// not one of the order is refused before its place.
    pub fn move_category(
        &self,
        category_id: CategoryId,
        position: i64,
    ) -> Result<CategoryMoving, Refusal<CategoryMovingOutcome>> {
        let Some(moving) = self
            .categories
            .iter()
            .find(|category| category.id() == category_id)
        else {
            return Err(Refusal {
                outcome: CategoryMovingOutcome::NotInTheOrder,
                message: "the category is not one of the order".to_string(),
            });
        };
        let count = self.categories.len();
        let Some(index) = position
            .checked_sub(FIRST_POSITION)
            .and_then(|index| usize::try_from(index).ok())
            .filter(|index| *index < count)
        else {
            return Err(Refusal {
                outcome: CategoryMovingOutcome::InvalidPosition,
                message: format!(
                    "the position of a category is a whole number from {FIRST_POSITION} to {count}, the number of categories"
                ),
            });
        };
        let mut reordered: Vec<&Category> = self
            .categories
            .iter()
            .filter(|category| category.id() != category_id)
            .collect();
        reordered.insert(index, moving);
        let categories: Vec<Category> = reordered
            .iter()
            .enumerate()
            .map(|(index, category)| category.at(place_at(index)))
            .collect();
        let moved = reordered
            .iter()
            .zip(&categories)
            .filter(|(before, after)| before.position() != after.position())
            .map(|(before, after)| CategoryMoved {
                before: (*before).clone(),
                after: after.clone(),
            })
            .collect();
        Ok(CategoryMoving { categories, moved })
    }
}
