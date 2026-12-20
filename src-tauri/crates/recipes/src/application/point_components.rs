use comptoir_journal::Entries;
use comptoir_kernel::Quantity;

use super::recipe_ports::RecipeRepository;
use super::recipe_writes::{component_changed, component_pointed_at};
use crate::domain::component::{ComponentChange, ComponentId};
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

/// Gives each component its quantity through the stores of the unit that changes the dose of an
/// article (CPT-6), every other field of it kept, and records the change of each in the entries of
/// the unit as a change of its quantity is journaled (`component_changed`), in the order given.
/// What Recipes offers Purchasing, through the app crate; nothing is judged of the article, the
/// change of dose judged it before, and a quantity is not judged against the yield of a nested
/// recipe, as only a component of an article is given. A component gone, or given the quantity it
/// has, is passed by.
pub async fn requantify_components<S: RecipeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    quantities: &[(ComponentId, Quantity)],
) -> Result<(), S::Error> {
    for (component_id, quantity) in quantities {
        let Some(recipe_id) = stores.recipe_of_component_for_change(*component_id).await? else {
            continue;
        };
        let Some(recipe) = stores.find_recipe_for_change(recipe_id).await? else {
            continue;
        };
        let change = ComponentChange {
            quantity: Some(quantity.clone()),
            ..ComponentChange::default()
        };
        let Ok(changed) = recipe.change_component(*component_id, &change, None) else {
            continue;
        };
        if changed.changed_fields.is_empty() {
            continue;
        }
        stores.replace_component(recipe_id, &changed.after).await?;
        entries.record(component_changed(
            recipe_id,
            &changed.before,
            &changed.after,
            &changed.changed_fields,
        ));
    }
    Ok(())
}
