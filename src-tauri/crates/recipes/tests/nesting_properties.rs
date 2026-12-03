//! The properties of the TypeScript's nesting (removed in CPT-07.27), rewritten with proptest:
//! whatever the additions of recipes into recipes, each judged by the nesting and kept when it is
//! accepted.

use std::collections::HashSet;

use comptoir_kernel::Refusal;
use comptoir_recipes::{NamedRecipe, Nesting, NestingOutcome, RecipeId, nesting_of};
use proptest::prelude::*;
use uuid::Uuid;

// Example recipes, as many as a venue nests at once and more than a path needs to go round.
const RECIPE_COUNT: usize = 7;
const MOST_ADDITIONS: usize = 40;

fn recipes() -> Vec<NamedRecipe> {
    (0..RECIPE_COUNT)
        .map(|index| NamedRecipe {
            id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e0 + index as u128).into(),
            name: format!("Recette exemple {index}"),
        })
        .collect()
}

/// The additions asked: the recipe of the first number would hold the recipe of the second.
fn additions() -> impl Strategy<Value = Vec<(usize, usize)>> {
    prop::collection::vec((0..RECIPE_COUNT, 0..RECIPE_COUNT), 0..=MOST_ADDITIONS)
}

/// The nestings below a recipe among those kept, as a store reads them: the walk downwards.
fn nestings_below(recipe_id: RecipeId, kept: &[Nesting]) -> Vec<Nesting> {
    let mut reached = HashSet::new();
    let mut to_read = vec![recipe_id];
    while let Some(id) = to_read.pop() {
        if reached.insert(id) {
            to_read.extend(
                kept.iter()
                    .filter(|nesting| nesting.holder.id == id)
                    .map(|nesting| nesting.nested.id),
            );
        }
    }
    kept.iter()
        .filter(|nesting| reached.contains(&nesting.holder.id))
        .cloned()
        .collect()
}

/// A refusal with the candidate refused and what was kept when it was.
struct Refused {
    path: Vec<NamedRecipe>,
    candidate: NamedRecipe,
    kept: Vec<Nesting>,
}

/// Asks each addition in turn, keeps those accepted, and gives the refusals with what was kept.
fn decided(asked: &[(usize, usize)]) -> (Vec<Nesting>, Vec<Refused>) {
    let recipes = recipes();
    let mut kept: Vec<Nesting> = Vec::new();
    let mut refusals = Vec::new();
    for &(holder_index, nested_index) in asked {
        let (holder, nested) = (&recipes[holder_index], &recipes[nested_index]);
        match nesting_of(holder, nested.id, &nestings_below(nested.id, &kept)) {
            Ok(()) => kept.push(Nesting {
                holder: holder.clone(),
                nested: nested.clone(),
            }),
            Err(Refusal {
                outcome: NestingOutcome::RecipeWouldContainItself { path },
                ..
            }) => refusals.push(Refused {
                path,
                candidate: nested.clone(),
                kept: kept.clone(),
            }),
        }
    }
    (kept, refusals)
}

/// Whether some recipe contains itself among the nestings: judged apart from the decision, by
/// removing again and again the recipes that hold nothing left, until none can be removed.
fn holds_a_cycle(nestings: &[Nesting]) -> bool {
    let mut left = nestings.to_vec();
    loop {
        let holders: HashSet<RecipeId> = left.iter().map(|nesting| nesting.holder.id).collect();
        let further: Vec<Nesting> = left
            .iter()
            .filter(|nesting| holders.contains(&nesting.nested.id))
            .cloned()
            .collect();
        if further.len() == left.len() {
            return !left.is_empty();
        }
        left = further;
    }
}

proptest! {
    #[test]
    fn cpt_07_2_ac2_no_sequence_of_accepted_additions_makes_a_recipe_contain_itself(
        asked in additions(),
    ) {
        prop_assert!(!holds_a_cycle(&decided(&asked).0));
    }

    #[test]
    fn cpt_07_2_ac2_an_addition_is_refused_only_when_keeping_it_would_make_a_recipe_contain_itself(
        asked in additions(),
    ) {
        let (kept, refusals) = decided(&asked);

        for refusal in &refusals {
            prop_assert!(refusal.path.len() >= 2, "a refusal names a path of fewer than two recipes");
            let addition = Nesting {
                holder: refusal.path[0].clone(),
                nested: refusal.path[1].clone(),
            };
            prop_assert!(holds_a_cycle(&[refusal.kept.clone(), vec![addition]].concat()));
        }
        prop_assert_eq!(kept.len() + refusals.len(), asked.len());
    }

    #[test]
    fn cpt_07_2_ac2_the_path_a_refusal_names_is_a_real_one_it_starts_and_ends_at_the_recipe_goes_through_the_candidate_next_each_recipe_after_the_candidate_is_held_by_the_one_before_it_and_each_is_named_by_its_own_name(
        asked in additions(),
    ) {
        let recipes = recipes();
        for Refused { path, candidate, kept } in decided(&asked).1 {
            prop_assert!(path.len() >= 2);
            prop_assert_eq!(path.last(), path.first());
            prop_assert_eq!(&path[1], &candidate);
            for recipe in &path {
                prop_assert_eq!(Some(recipe), recipes.iter().find(|one| one.id == recipe.id));
            }
            for step in path[1..].windows(2) {
                let is_held = kept.iter().any(|nesting| {
                    nesting.holder.id == step[0].id && nesting.nested.id == step[1].id
                });
                prop_assert!(is_held);
            }
        }
    }
}
