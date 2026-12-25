use crate::application::ports::{ArticleFactsToLabel, CompositionsToLabel};
use crate::domain::composition::{ArticleId, RecipeId};
use crate::domain::recipe_allergens::RecipeAllergens;

/// What a recipe's allergens are read through: its composition from Recipes, the facts of its
/// articles from Purchasing.
pub struct LabellingPorts<'a, C, A> {
    pub compositions: &'a C,
    pub articles: &'a A,
}

/// The allergens of the recipe, drawn from its components at any depth and the facts of the
/// articles they reach; none when no recipe of the station has the identifier.
pub async fn read_recipe_allergens<C, A, E>(
    ports: LabellingPorts<'_, C, A>,
    recipe: RecipeId,
) -> Result<Option<RecipeAllergens>, E>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
{
    let Some(composition) = ports.compositions.composition_of(recipe).await? else {
        return Ok(None);
    };
    let reached: Vec<ArticleId> = (composition.articles_reached().into_iter())
        .map(|(article, _)| article)
        .collect();
    let facts = ports.articles.facts_of_articles(&reached).await?;
    Ok(Some(RecipeAllergens::of(&composition, &facts)))
}
