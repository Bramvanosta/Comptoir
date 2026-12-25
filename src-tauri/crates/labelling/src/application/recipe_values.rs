use crate::application::ports::{ArticleFactsToLabel, CompositionsToLabel};
use crate::application::recipe_allergens::LabellingPorts;
use crate::domain::composition::{ArticleId, RecipeId};
use crate::domain::recipe_values::RecipeValues;

/// The nutrition values of the recipe, drawn from its components at any depth and the values of
/// the articles they reach; none when no recipe of the station has the identifier.
pub async fn read_recipe_values<C, A, E>(
    ports: LabellingPorts<'_, C, A>,
    recipe: RecipeId,
) -> Result<Option<RecipeValues>, E>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
{
    let Some(composition) = ports.compositions.composition_of(recipe).await? else {
        return Ok(None);
    };
    if composition.without_nutrition_values {
        return Ok(Some(RecipeValues::WithoutNutritionValues));
    }
    let reached: Vec<ArticleId> = (composition.articles_reached().into_iter())
        .map(|(article, _)| article)
        .collect();
    let facts = ports.articles.facts_of_articles(&reached).await?;
    Ok(Some(RecipeValues::of(&composition, &facts)))
}
