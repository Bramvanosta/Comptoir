use comptoir_journal::Entries;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::component_pointed_at;
use crate::domain::ingredient::ArticleId;

/// Points every component that names the article `from` at the article `to` through the stores of
/// the unit that merges two articles, every other field of each kept, and records the change of
/// each in the entries of the unit, in the order of their identifiers: an entry that holds
/// `articleId` from `from` to `to`. What Recipes offers Purchasing, through the app crate, for a
/// merge (CPT-15.10); nothing is judged here, the merge judged it before.
pub async fn point_components_at_article<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    from: ArticleId,
    to: ArticleId,
) -> Result<(), S::Error> {
    let pointed = stores.point_components_at_article(from, to).await?;
    for component_id in pointed {
        entries.record(component_pointed_at(component_id, from, to));
    }
    Ok(())
}
