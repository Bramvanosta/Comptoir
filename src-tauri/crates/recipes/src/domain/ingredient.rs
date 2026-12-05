use comptoir_icons::IconKey;
use comptoir_kernel::Unit;

identifier!(
    /// The identifier of an article, as Purchasing gives it: a recipe knows an article by it.
    ArticleId
);

identifier!(
    /// The identifier of an offer of an article, as Purchasing gives it: the offer an ingredient is
    /// pinned on, whose price its cost takes in place of the preferred offer's.
    OfferId
);

/// What an article is bought for, as Purchasing says it, restated for what a recipe asks of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArticleType {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

/// An article of Purchasing as a recipe reads it before it takes it as an ingredient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub id: ArticleId,
    /// The name as it is written.
    pub name: String,
    pub r#type: ArticleType,
    /// The unit the article is dosed in.
    pub unit: Unit,
    /// The icon of the article, which the line of a component shows.
    pub icon: IconKey,
}
