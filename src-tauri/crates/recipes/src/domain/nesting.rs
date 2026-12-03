use std::collections::HashMap;

use super::recipe::RecipeId;
use comptoir_kernel::Refusal;

/// A recipe as a path of nested recipes names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedRecipe {
    pub id: RecipeId,
    /// The name as it is written.
    pub name: String,
}

/// One recipe held by another as a component: `holder` has `nested` among its components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nesting {
    pub holder: NamedRecipe,
    pub nested: NamedRecipe,
}

/// Why a recipe may not hold a candidate as a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestingOutcome {
    /// `recipe_would_contain_itself`, with the path.
    RecipeWouldContainItself {
        /// The recipes from the recipe back to itself, in order: the recipe, the candidate it
        /// would hold, then each recipe the one before it holds, down to the recipe again.
        path: Vec<NamedRecipe>,
    },
}

/// The shortest way down from a recipe to another through what each holds: the recipes in order,
/// from the first to the one looked for. Nothing when there is none.
fn way_down(from: RecipeId, to: RecipeId, below: &[Nesting]) -> Option<Vec<NamedRecipe>> {
    let mut ways: HashMap<RecipeId, Vec<NamedRecipe>> = HashMap::from([(from, Vec::new())]);
    let mut reached = vec![from];
    let mut index = 0;
    while let Some(&holder_id) = reached.get(index) {
        index += 1;
        let way_to_holder = ways.get(&holder_id).cloned().unwrap_or_default();
        let held: Vec<&Nesting> = below
            .iter()
            .filter(|nesting| {
                nesting.holder.id == holder_id && !ways.contains_key(&nesting.nested.id)
            })
            .collect();
        for Nesting { holder, nested } in held {
            let mut way = if way_to_holder.is_empty() {
                vec![holder.clone()]
            } else {
                way_to_holder.clone()
            };
            way.push(nested.clone());
            ways.insert(nested.id, way);
            reached.push(nested.id);
        }
        if let Some(found) = ways.get(&to).filter(|found| !found.is_empty()) {
            return Some(found.clone());
        }
    }
    None
}

fn said(path: &[NamedRecipe]) -> String {
    let quoted: Vec<String> = path
        .iter()
        .map(|recipe| format!("\"{}\"", recipe.name))
        .collect();
    let (recipe, candidate, held) = (&quoted[0], &quoted[1], &quoted[2..]);
    std::iter::once(format!(
        "the recipe {recipe} would contain itself: {recipe} would hold {candidate}"
    ))
    .chain(held.iter().map(|name| format!("which holds {name}")))
    .collect::<Vec<_>>()
    .join(", ")
}

fn refused_with(path: Vec<NamedRecipe>) -> Refusal<NestingOutcome> {
    Refusal {
        message: said(&path),
        outcome: NestingOutcome::RecipeWouldContainItself { path },
    }
}

/// Whether a recipe may hold a candidate as a component: it may unless it would then contain
/// itself, which it would when the candidate is the recipe, or contains it at any depth. The
/// refusal names the path from the recipe back to itself, the shortest there is. A pure decision:
/// what the candidate contains is read by who asks, and given as `below`, the nestings below the
/// candidate, every recipe it holds and every one those hold, at any depth. Others may be given
/// beside them: they are not followed.
pub fn nesting_of(
    recipe: &NamedRecipe,
    candidate_id: RecipeId,
    below: &[Nesting],
) -> Result<(), Refusal<NestingOutcome>> {
    if candidate_id == recipe.id {
        return Err(refused_with(vec![recipe.clone(), recipe.clone()]));
    }
    match way_down(candidate_id, recipe.id, below) {
        None => Ok(()),
        Some(mut way) => {
            way.pop();
            Err(refused_with(
                std::iter::once(recipe.clone())
                    .chain(way)
                    .chain(std::iter::once(recipe.clone()))
                    .collect(),
            ))
        }
    }
}
