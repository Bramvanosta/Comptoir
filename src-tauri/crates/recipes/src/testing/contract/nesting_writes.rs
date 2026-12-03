//! The contract of the nested recipes written with their entries (the TypeScript's "the nested
//! recipes", removed in CPT-07.27), each through its use case on the stores of the harness. A case
//! of PostgreSQL at the same time is a case here when both orders give an answer it accepts; where
//! a second write waited for a lock and the order changes the answer, the SQLite crate proves it on
//! two connections.

use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{ChangeAction, FieldChange};
use comptoir_kernel::{Quantity, Refusal, Unit};
use futures_util::future::join;
use serde_json::{Value, json};

use super::recipe_writes::{
    change, component_id, component_ids, create, entry, find, grams, journaled, kept, pieces,
    recipe_id,
};
use super::{RecipesHarness, an_actor, read, recorder};
use crate::testing::a_component;
use crate::{
    AddNestedRecipeOutcome, AddNestedRecipePorts, AddNestedRecipeRequest, ChangeRecipeOutcome,
    ComponentWithNestedRecipe, NamedRecipe, RecipeChange, RecipeId, YieldDescription,
    add_nested_recipe,
};

type Nested = Result<ComponentWithNestedRecipe, Refusal<AddNestedRecipeOutcome>>;

/// The recipes of a case created through their use case, each yielding 1 kg: "Recette exemple
/// <case> A", then B and so on, under the identifiers 1, 2 and so on of the case; and the
/// identifiers of the components added, in the order they are asked.
pub struct RecipesOfACase<H> {
    pub harness: H,
    pub case: u32,
    pub ids: TheseIds,
}

impl<H: RecipesHarness> RecipesOfACase<H> {
    /// The recipe of the number, as a path names it.
    pub fn named(&self, number: u32) -> NamedRecipe {
        NamedRecipe {
            id: recipe_id(self.case, number),
            name: name_of(self.case, number),
        }
    }

    /// Adds a quantity of one recipe of the case to another, by their numbers.
    pub async fn nest(&self, holder: u32, nested: u32, quantity: Quantity) -> Nested {
        self.nest_noted(holder, nested, quantity, None).await
    }

    async fn nest_noted(
        &self,
        holder: u32,
        nested: u32,
        quantity: Quantity,
        note: Option<&str>,
    ) -> Nested {
        let ports = AddNestedRecipePorts {
            writes: self.harness.unit(),
            ids: &self.ids,
        };
        let request = AddNestedRecipeRequest {
            recipe_id: recipe_id(self.case, holder),
            nested_recipe_id: recipe_id(self.case, nested),
            quantity,
            note: note.map(str::to_string),
            actor: an_actor(),
        };
        read(add_nested_recipe(ports, request).await, "the addition")
    }

    /// What the recipe of the number nests, in the order of its components.
    pub async fn nested_by(&self, number: u32) -> Vec<RecipeId> {
        let found = find(&self.harness, recipe_id(self.case, number)).await;
        let components = found.map(|recipe| recipe.components().to_vec());
        let nested = components.unwrap_or_default().into_iter();
        nested.filter_map(|one| one.nested_recipe_id()).collect()
    }
}

fn name_of(case: u32, number: u32) -> String {
    let letter = char::from(b'A' + u8::try_from(number - 1).unwrap_or(0));
    format!("Recette exemple {case} {letter}")
}

/// Creates the recipes of a case.
pub async fn given_recipes<H: RecipesHarness>(case: u32, count: u32) -> RecipesOfACase<H> {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    for number in 1..=count {
        let r#yield = YieldDescription {
            quantity: Quantity::of(1, Unit::Kilogram),
            noun: None,
        };
        let name = name_of(case, number);
        let created = create(&harness, recipe_id(case, number), &name, r#yield).await;
        created.unwrap_or_else(|refusal| panic!("a recipe: {}", refusal.message));
    }
    RecipesOfACase {
        harness,
        case,
        ids: component_ids(case, 6),
    }
}

fn path_of(refused: &Nested) -> Option<Vec<NamedRecipe>> {
    match refused {
        Err(Refusal {
            outcome: AddNestedRecipeOutcome::RecipeWouldContainItself { path },
            ..
        }) => Some(path.clone()),
        _ => None,
    }
}

/// CPT-07.2 AC1: keeps the component of a recipe whose yield is a mass added to another with a
/// quantity in grams, without an article, and the entry of its creation together.
pub async fn keeps_a_recipe_yielding_a_mass_added_to_another_and_the_entry_of_its_creation<
    H: RecipesHarness,
>() {
    let the = given_recipes::<H>(30, 2).await;

    let added = the.nest_noted(1, 2, grams(300), Some("abaisse")).await;

    let added = added.unwrap_or_else(|refusal| panic!("the addition: {}", refusal.message));
    assert_eq!(added.nested_recipe.id, recipe_id(30, 2));
    let kept_component = a_component()
        .with_id(component_id(30, 1))
        .nesting(recipe_id(30, 2))
        .measuring(grams(300))
        .noted("abaisse")
        .at(1)
        .build();
    let tart = find(&the.harness, recipe_id(30, 1)).await;
    assert_eq!(
        tart.map(|recipe| recipe.components().to_vec()),
        Some(vec![kept_component])
    );
    assert_eq!(
        journaled(&the.harness, component_id(30, 1)).await,
        [entry(
            "recipe-component",
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(recipe_id(30, 1).to_string())),
                FieldChange::created("articleId", Value::Null),
                FieldChange::created("nestedRecipeId", json!(recipe_id(30, 2).to_string())),
                FieldChange::created("quantity", kept("300", "gram")),
                FieldChange::created("note", json!("abaisse")),
                FieldChange::created("loss", Value::Null),
                FieldChange::created("position", json!(1)),
            ],
        )]
    );
}

/// CPT-07.2 AC2: refuses to add A to B when A contains B, and to a recipe that B contains, as
/// values that name the path, every unit ending, and keeps and journals nothing.
pub async fn refuses_to_add_a_to_b_when_a_contains_b_and_to_a_recipe_b_contains_naming_the_path<
    H: RecipesHarness,
>() {
    let the = given_recipes::<H>(31, 3).await;
    for (holder, nested) in [(1, 2), (2, 3)] {
        let added = the.nest(holder, nested, grams(100)).await;
        assert!(added.is_ok(), "{holder} holds {nested}: {added:?}");
    }

    let refusals = [
        the.nest(2, 1, grams(100)).await,
        the.nest(3, 1, grams(100)).await,
        the.nest(3, 3, grams(100)).await,
    ];

    let paths: Vec<Option<Vec<NamedRecipe>>> = refusals.iter().map(path_of).collect();
    let named = |numbers: &[u32]| Some(numbers.iter().map(|&n| the.named(n)).collect());
    assert_eq!(
        paths,
        [named(&[2, 1, 2]), named(&[3, 1, 2, 3]), named(&[3, 3])]
    );
    assert_eq!(
        refusals[1]
            .as_ref()
            .err()
            .map(|refusal| refusal.message.as_str()),
        Some(
            "the recipe \"Recette exemple 31 C\" would contain itself: \"Recette exemple 31 C\" \
             would hold \"Recette exemple 31 A\", which holds \"Recette exemple 31 B\", which \
             holds \"Recette exemple 31 C\""
        )
    );
    assert_eq!(the.nested_by(3).await, []);
    assert_eq!(the.nested_by(2).await, [recipe_id(31, 3)]);
    for refused in [3, 4, 5] {
        assert_eq!(journaled(&the.harness, component_id(31, refused)).await, []);
    }
}

/// CPT-07.2 AC2: refuses to add the first of five recipes nested one in the next to the fifth,
/// with the path through all five, and keeps and journals nothing.
pub async fn refuses_to_add_the_first_of_five_recipes_nested_one_in_the_next_to_the_fifth<
    H: RecipesHarness,
>() {
    let the = given_recipes::<H>(38, 5).await;
    for holder in 1..=4 {
        let added = the.nest(holder, holder + 1, grams(100)).await;
        assert!(added.is_ok(), "{holder}: {added:?}");
    }

    let refused = the.nest(5, 1, grams(100)).await;

    assert_eq!(
        refused
            .as_ref()
            .err()
            .map(|refusal| refusal.message.as_str()),
        Some(
            "the recipe \"Recette exemple 38 E\" would contain itself: \"Recette exemple 38 E\" \
             would hold \"Recette exemple 38 A\", which holds \"Recette exemple 38 B\", which \
             holds \"Recette exemple 38 C\", which holds \"Recette exemple 38 D\", which holds \
             \"Recette exemple 38 E\""
        )
    );
    let path: Vec<NamedRecipe> = [5, 1, 2, 3, 4, 5].map(|n| the.named(n)).to_vec();
    assert_eq!(path_of(&refused), Some(path));
    assert_eq!(the.nested_by(5).await, []);
    assert_eq!(journaled(&the.harness, component_id(38, 5)).await, []);
}

/// CPT-07.2 AC2: keeps exactly one of A added to B and B added to A at the same time, and refuses
/// the other with the path.
pub async fn keeps_exactly_one_of_a_added_to_b_and_b_added_to_a_at_the_same_time<
    H: RecipesHarness,
>() {
    let the = given_recipes::<H>(32, 2).await;

    let (into_b, into_a) = join(the.nest(2, 1, grams(100)), the.nest(1, 2, grams(100))).await;

    let (kept_in, refused_in, refused) = match (&into_b, &into_a) {
        (Ok(_), Err(_)) => (2, 1, &into_a),
        (Err(_), Ok(_)) => (1, 2, &into_b),
        _ => panic!("not exactly one kept: {into_b:?}, {into_a:?}"),
    };
    let path = [refused_in, kept_in, refused_in].map(|n| the.named(n));
    assert_eq!(path_of(refused), Some(path.to_vec()));
    assert_eq!(the.nested_by(kept_in).await, [recipe_id(32, refused_in)]);
    assert_eq!(the.nested_by(refused_in).await, []);
}

/// CPT-07.2 AC1: ends in one of the two states that hold together when the addition of a recipe
/// in grams and the change of its yield to pieces are asked at the same time: the component in
/// grams and the yield a mass, or the yield in pieces and no component.
pub async fn ends_in_one_of_two_states_when_a_yield_changes_dimension_as_the_recipe_is_added<
    H: RecipesHarness,
>() {
    let the = given_recipes::<H>(35, 2).await;
    let in_pieces = RecipeChange {
        r#yield: Some(YieldDescription {
            quantity: pieces(4),
            noun: Some("abaisses".to_string()),
        }),
        ..RecipeChange::default()
    };

    let (addition, changing) = join(
        the.nest(1, 2, grams(100)),
        change(&the.harness, recipe_id(35, 2), in_pieces),
    )
    .await;

    let units_of_the_component: Vec<Unit> = find(&the.harness, recipe_id(35, 1))
        .await
        .map(|recipe| {
            recipe
                .components()
                .iter()
                .map(|c| c.quantity().unit())
                .collect()
        })
        .unwrap_or_default();
    let unit_of_the_yield = find(&the.harness, recipe_id(35, 2))
        .await
        .map(|recipe| recipe.r#yield().quantity().unit());
    match (addition, changing) {
        (Ok(_), Err(refusal)) => {
            assert_eq!(
                refusal.outcome,
                ChangeRecipeOutcome::RecipeUsedAsAComponent {
                    uses: vec![the.named(1)]
                }
            );
            assert_eq!(units_of_the_component, [Unit::Gram]);
            assert_eq!(unit_of_the_yield, Some(Unit::Kilogram));
        }
        (Err(refusal), Ok(_)) => {
            assert_eq!(refusal.outcome, AddNestedRecipeOutcome::InvalidQuantity);
            assert_eq!(units_of_the_component, []);
            assert_eq!(unit_of_the_yield, Some(Unit::Piece));
        }
        (addition, changing) => panic!("no state that holds: {addition:?}, {changing:?}"),
    }
}

/// The tests of every case of this suite for a harness: `nesting_writes_contract!(Harness,
/// #[test] with at_once)` or `nesting_writes_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! nesting_writes_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(nesting_writes; [$($form)*];
            keeps_a_recipe_yielding_a_mass_added_to_another_and_the_entry_of_its_creation,
            refuses_to_add_a_to_b_when_a_contains_b_and_to_a_recipe_b_contains_naming_the_path,
            refuses_to_add_the_first_of_five_recipes_nested_one_in_the_next_to_the_fifth,
            keeps_exactly_one_of_a_added_to_b_and_b_added_to_a_at_the_same_time,
            ends_in_one_of_two_states_when_a_yield_changes_dimension_as_the_recipe_is_added,
        );
    };
}
