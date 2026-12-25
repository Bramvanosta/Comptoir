//! The contract of the nested recipes as the stores keep and read them (the TypeScript, removed in
//! CPT-07.27): a recipe kept as a component of another, the nestings below a recipe, the recipes
//! that hold a recipe, the nested recipes read as they are listed, and the expanded reads, one
//! recipe and every recipe below it or every recipe, read through their use cases with the
//! ingredients Purchasing tells. The locks of PostgreSQL are not cases here: a unit on SQLite holds
//! the lock of writing from its start.

use std::collections::BTreeSet;

use comptoir_kernel::{Quantity, Ratio, Unit};
use uuid::Uuid;

use super::recipes::{component, failed, for_change, grams, harness, recipe, recipe_id};
use super::{RecipesHarness, articles_of, in_a_unit, read, read_in_a_unit, tried_in_a_unit};
use crate::testing::{a_component, a_recipe};
use crate::{
    ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe, ComponentWithNestedRecipeId,
    ExpandedComponent, ExpandedRecipe, Ingredient, NamedRecipe, NestedRecipe, Nesting,
    ReadRecipeOutcome, ReadRecipePorts, Recipe, RecipeAmongExpanded, RecipeId, RecipeReading,
    RecipeRepository, list_expanded_recipes, read_expanded_recipe, read_recipe,
};

fn kilograms(value: impl Into<Ratio>) -> Quantity {
    Quantity::of(value, Unit::Kilogram)
}

fn pieces(value: i64) -> Quantity {
    Quantity::of(value, Unit::Piece)
}

/// A recipe as another reads it before it holds it.
fn listed(recipe: &Recipe) -> NestedRecipe {
    NestedRecipe {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
    }
}

fn named(recipe: &Recipe) -> NamedRecipe {
    NamedRecipe {
        id: recipe.id(),
        name: recipe.name().value().to_string(),
    }
}

/// The nestings below a recipe, read inside a unit.
async fn below<H: RecipesHarness>(harness: &H, id: RecipeId) -> Vec<Nesting> {
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.nestings_below(id).await
    })
    .await
}

/// The nestings below a recipe, each "<holder> holds <nested>", sorted.
async fn said_below<H: RecipesHarness>(harness: &H, id: RecipeId) -> Vec<String> {
    let mut said: Vec<String> = below(harness, id)
        .await
        .iter()
        .map(|nesting| format!("{} holds {}", nesting.holder.name, nesting.nested.name))
        .collect();
    said.sort();
    said
}

fn with_ingredient(component: &crate::Component, ingredient: Ingredient) -> ExpandedComponent {
    ExpandedComponent::WithIngredient(ComponentWithIngredient {
        component: component.clone(),
        ingredient,
    })
}

fn with_nested_recipe_id(component: &crate::Component, id: RecipeId) -> ExpandedComponent {
    ExpandedComponent::WithNestedRecipeId(ComponentWithNestedRecipeId {
        component: component.clone(),
        nested_recipe_id: id,
    })
}

fn among(recipe: &Recipe, components: Vec<ExpandedComponent>) -> RecipeAmongExpanded {
    RecipeAmongExpanded {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
        piece_weight_after_baking: recipe.piece_weight_after_baking().cloned(),
        without_nutrition_values: recipe.without_nutrition_values(),
        components,
        steps: recipe.steps().to_vec(),
    }
}

/// CPT-07.2 AC1: keeps a recipe whose yield is a mass as a component of another, with a quantity
/// in grams, beside an ingredient, and reads each with what it is a quantity of.
pub async fn keeps_a_recipe_yielding_a_mass_in_another_and_reads_each_component_with_what_it_is_of<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 60).await;
    let flour = articles.flour.id;
    let pastry = recipe(60, 2)
        .named("Pâte sucrée exemple 60")
        .yielding(kilograms(Ratio::of(6, 5)), None)
        .build();
    let of_pastry = component(60, 1, flour)
        .nesting(pastry.id())
        .measuring(grams(300))
        .noted("abaisse")
        .at(2)
        .build();
    let of_flour = component(60, 2, flour).at(1).build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(60, 1).build()).await?;
        stores.add_recipe(&pastry).await?;
        stores.add_component(recipe_id(60, 1), &of_pastry).await?;
        stores.add_component(recipe_id(60, 1), &of_flour).await
    })
    .await;

    let ports = ReadRecipePorts {
        recipes: harness.unit(),
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };
    let read = read(read_recipe(ports, recipe_id(60, 1)).await, "the tart");

    let components = read.map(|tart| tart.components);
    assert_eq!(
        components,
        Ok(vec![
            ComponentRead::WithIngredient(ComponentWithIngredient {
                component: of_flour.clone(),
                ingredient: Ingredient::from(&articles.flour),
            }),
            ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
                component: of_pastry.clone(),
                nested_recipe: listed(&pastry),
            }),
        ])
    );
    let kept = (
        of_pastry.nested_recipe_id(),
        of_pastry.article_id(),
        of_pastry.quantity().clone(),
        of_pastry.note().map(str::to_string),
    );
    assert_eq!(
        kept,
        (
            Some(pastry.id()),
            None,
            grams(300),
            Some("abaisse".to_string())
        )
    );
    let for_a_change = for_change(&harness, recipe_id(60, 1)).await;
    assert_eq!(
        for_a_change.map(|tart| tart.components().to_vec()),
        Some(vec![of_flour, of_pastry])
    );
}

/// Replaces the quantity and the note of a nested recipe alone: one given as an ingredient at
/// another position keeps its nested recipe and its position.
pub async fn replaces_the_quantity_and_the_note_of_a_nested_recipe_alone<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 61).await.flour.id;
    let pastry = recipe(61, 2)
        .named("Pâte sucrée exemple 61")
        .yielding(kilograms(1), None)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&recipe(61, 1).build()).await?;
        stores.add_recipe(&pastry).await?;
        let nesting = component(61, 1, flour)
            .nesting(pastry.id())
            .noted("abaisse")
            .at(4);
        stores
            .add_component(recipe_id(61, 1), &nesting.build())
            .await
    })
    .await;

    let replacing = component(61, 1, flour)
        .measuring(kilograms(2))
        .at(9)
        .build();
    let replaced = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_component(recipe_id(61, 1), &replacing).await
    })
    .await;

    assert!(replaced.is_ok(), "the replacement: {replaced:?}");
    let kept = for_change(&harness, recipe_id(61, 1)).await;
    let expected = component(61, 1, flour)
        .nesting(pastry.id())
        .measuring(kilograms(2))
        .at(4)
        .build();
    assert_eq!(
        kept.map(|tart| tart.components().to_vec()),
        Some(vec![expected])
    );
}

/// CPT-07.2 AC2: tells what a recipe contains, every nesting below it at any depth, each once
/// however many components make it, and none above it nor beside it.
pub async fn tells_every_nesting_below_a_recipe_each_once_and_none_above_it_nor_beside_it<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 62).await.flour.id;
    // The tart holds the cream twice and the pastry; the cream holds the syrup; the flan, beside
    // them, holds the syrup too; the glaze holds the tart.
    let names = ["Tarte", "Crème", "Pâte sucrée", "Sirop", "Flan", "Nappage"];
    let recipes: Vec<Recipe> = (1..)
        .zip(names)
        .map(|(number, name)| {
            recipe(62, number)
                .named(&format!("{name} exemple 62"))
                .build()
        })
        .collect();
    let nestings: [(u32, u32); 6] = [(1, 2), (1, 3), (1, 2), (2, 4), (5, 4), (6, 1)];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &recipes {
            stores.add_recipe(one).await?;
        }
        for (number, (holder, nested)) in (1..).zip(nestings) {
            let nesting = component(62, number, flour)
                .nesting(recipe_id(62, nested))
                .measuring(pieces(1))
                .at(i64::from(number));
            stores
                .add_component(recipe_id(62, holder), &nesting.build())
                .await?;
        }
        let ingredient = component(62, 9, flour).build();
        stores.add_component(recipe_id(62, 4), &ingredient).await
    })
    .await;
    let (tart, cream, pastry, syrup, glaze) = (
        &recipes[0],
        &recipes[1],
        &recipes[2],
        &recipes[3],
        &recipes[5],
    );
    let holds = |holder: &Recipe, nested: &Recipe| {
        format!("{} holds {}", holder.name().value(), nested.name().value())
    };

    assert_eq!(
        below(&harness, recipe_id(62, 2)).await,
        [Nesting {
            holder: named(cream),
            nested: named(syrup),
        }]
    );
    assert_eq!(
        said_below(&harness, recipe_id(62, 1)).await,
        [holds(cream, syrup), holds(tart, cream), holds(tart, pastry)]
    );
    assert_eq!(
        said_below(&harness, recipe_id(62, 6)).await,
        [
            holds(cream, syrup),
            holds(glaze, tart),
            holds(tart, cream),
            holds(tart, pastry)
        ]
    );
    assert_eq!(below(&harness, recipe_id(62, 4)).await, []);
    assert_eq!(below(&harness, recipe_id(62, 9)).await, []);
}

/// The five recipes of a case, "Recette exemple <case> A" to "E", the first four each holding the
/// next.
async fn five_nested_one_in_the_next<H: RecipesHarness>(harness: &H, case: u32) -> Vec<Recipe> {
    let flour = articles_of(harness, case).await.flour.id;
    let recipes: Vec<Recipe> = (1..=5)
        .zip("ABCDE".chars())
        .map(|(number, letter)| {
            recipe(case, number)
                .named(&format!("Recette exemple {case} {letter}"))
                .build()
        })
        .collect();
    in_a_unit(harness, async |stores: &mut H::Stores| {
        for one in &recipes {
            stores.add_recipe(one).await?;
        }
        for holder in 1..=4 {
            let nesting = component(case, holder, flour).nesting(recipe_id(case, holder + 1));
            stores
                .add_component(recipe_id(case, holder), &nesting.build())
                .await?;
        }
        Ok(())
    })
    .await;
    recipes
}

/// CPT-07.2 AC2: tells every nesting below the first of five recipes nested one in the next, down
/// to the fifth, and none above the one asked.
pub async fn tells_every_nesting_below_the_first_of_five_recipes_nested_one_in_the_next<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let recipes = five_nested_one_in_the_next(&harness, 68).await;
    let below_in_order = async |number: usize| {
        let mut nestings = below(&harness, recipes[number - 1].id()).await;
        nestings.sort_by(|first, second| first.holder.name.cmp(&second.holder.name));
        nestings
    };
    let nesting = |holder: usize| Nesting {
        holder: named(&recipes[holder - 1]),
        nested: named(&recipes[holder]),
    };

    assert_eq!(
        below_in_order(1).await,
        [nesting(1), nesting(2), nesting(3), nesting(4)]
    );
    assert_eq!(below_in_order(3).await, [nesting(3), nesting(4)]);
}

/// CPT-07.2 AC4: tells the three recipes that hold a recipe as a component, directly and not
/// through another, each once by its identifier and its name as it is written, in the order of
/// their names whatever the case of their letters, inside a unit and outside one.
pub async fn tells_the_three_recipes_that_hold_a_recipe_directly_each_once_in_the_order_of_their_names<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 63).await.flour.id;
    // Kept in an order that is neither the one told nor its reverse. The order is the one of the
    // kernel, whatever the case of the letters: "a" comes before "Z", which the order of the code
    // points would put first, and "z" before "é", which a collation might.
    let holders = [
        "Zeste exemple 63",
        "abricot exemple 63",
        "éclair exemple 63",
    ];
    let nesting = |number: u32, nested: u32| {
        component(63, number, flour)
            .nesting(recipe_id(63, nested))
            .measuring(pieces(1))
    };
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        let pastry = recipe(63, 8).named("Pâte sucrée exemple 63").build();
        stores.add_recipe(&pastry).await?;
        let entremets = recipe(63, 7).named("Entremets exemple 63").build();
        stores.add_recipe(&entremets).await?;
        for (number, name) in (1..).zip(holders) {
            stores
                .add_recipe(&recipe(63, number).named(name).build())
                .await?;
            stores
                .add_component(recipe_id(63, number), &nesting(number, 8).build())
                .await?;
        }
        // The same recipe twice in one recipe, and a recipe that holds it through another alone.
        let again = nesting(5, 8).at(2).build();
        stores.add_component(recipe_id(63, 2), &again).await?;
        stores
            .add_component(recipe_id(63, 7), &nesting(6, 2).build())
            .await
    })
    .await;
    let holder = |number: u32, name: &str| NamedRecipe {
        id: recipe_id(63, number),
        name: name.to_string(),
    };
    let holding_the_pastry = [
        holder(2, "abricot exemple 63"),
        holder(1, "Zeste exemple 63"),
        holder(3, "éclair exemple 63"),
    ];
    let holding_the_apricot = [holder(7, "Entremets exemple 63")];

    for number in [8, 2, 7] {
        let id = recipe_id(63, number);
        let outside = read(harness.unit().recipes_holding(id).await, "the holders");
        let inside = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.recipes_holding_for_change(id).await
        })
        .await;
        let expected: &[NamedRecipe] = match number {
            8 => &holding_the_pastry,
            2 => &holding_the_apricot,
            _ => &[],
        };
        assert_eq!(outside, expected, "outside a unit, those of {number}");
        assert_eq!(inside, expected, "inside a unit, those of {number}");
    }
}

/// CPT-07.2 AC4: reads the recipes that components nest as they are listed, with their yield and
/// without their components, each once however many times it is asked, in one read, and fails for
/// an identifier no recipe has.
pub async fn reads_the_recipes_components_nest_as_they_are_listed_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 66).await.flour.id;
    let pastry = recipe(66, 1)
        .named("Pâte sucrée exemple 66")
        .yielding(kilograms(Ratio::of(6, 5)), None)
        .build();
    let cream = recipe(66, 2).named("Crème exemple 66").build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&pastry).await?;
        stores.add_recipe(&cream).await?;
        let ingredient = component(66, 1, flour).build();
        stores.add_component(pastry.id(), &ingredient).await
    })
    .await;
    let nested = async |ids: &[RecipeId]| harness.unit().nested_recipes_of_components(ids).await;

    let mut read_twice = read(
        nested(&[pastry.id(), cream.id(), pastry.id()]).await,
        "the nested recipes",
    );
    read_twice.sort_by_key(|one| Uuid::from(one.id));
    let not_kept = nested(&[pastry.id(), recipe_id(66, 9)]).await;

    assert_eq!(read_twice, [listed(&pastry), listed(&cream)]);
    assert_eq!(read(nested(&[]).await, "no nested recipe"), []);
    assert!(not_kept.is_err(), "a recipe not kept: {not_kept:?}");
}

/// Reads through the unit a recipe kept from deletion, and one read without a lock, as it is
/// listed, with its yield, alone or several at once, each once; none kept from deletion for an
/// identifier no recipe has, and the unit fails for one read without a lock, alone or among others.
pub async fn reads_through_the_unit_a_recipe_kept_from_deletion_and_one_read_without_a_lock<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let flour = articles_of(&harness, 64).await.flour.id;
    let pastry = recipe(64, 1)
        .named("Pâte sucrée exemple 64")
        .yielding(kilograms(Ratio::of(6, 5)), None)
        .with([component(64, 1, flour)])
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&pastry).await.map(|_| ())
    })
    .await;

    let read = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores
                .find_nested_recipe_kept_from_deletion(pastry.id())
                .await?,
            stores
                .find_nested_recipe_kept_from_deletion(recipe_id(64, 9))
                .await?,
            stores
                .nested_recipe_of_component_for_change(pastry.id())
                .await?,
            stores
                .nested_recipes_of_components_for_change(&[pastry.id(), pastry.id()])
                .await?,
            stores.nested_recipes_of_components_for_change(&[]).await?,
        ))
    })
    .await;
    let not_kept = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .nested_recipe_of_component_for_change(recipe_id(64, 9))
            .await
    })
    .await;
    let not_kept_among = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .nested_recipes_of_components_for_change(&[pastry.id(), recipe_id(64, 9)])
            .await
    })
    .await;

    assert_eq!(
        read,
        (
            Some(listed(&pastry)),
            None,
            listed(&pastry),
            vec![listed(&pastry)],
            Vec::new()
        ),
        "kept from deletion, then none, then without a lock, then each once, then none asked"
    );
    failed(not_kept, "a nested recipe not kept");
    failed(not_kept_among, "a nested recipe not kept among others");
}

/// CPT-07.2 AC3: reads the first of five recipes nested one in the next with its components
/// expanded: the ingredients of the fifth are in the answer, each recipe once, level by level from
/// the first, its components in the order of their positions.
pub async fn reads_the_first_of_five_recipes_nested_one_in_the_next_expanded_level_by_level<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 65).await;
    let (flour, egg) = (articles.flour.id, articles.egg.id);
    // Each of the first four holds some flour after the next recipe, kept before it; the fifth
    // holds an egg then flour, kept in the other order. The second holds the third again, last,
    // and the first holds a sixth recipe, without components, last: no recipe is nearer the first
    // than through the chain, so the fifth is read only four levels down.
    let levels: Vec<Recipe> = (1..=6)
        .map(|depth| {
            recipe(65, depth)
                .named(&format!("Recette exemple 65 de niveau {depth}"))
                .yielding(kilograms(i64::from(depth)), None)
                .build()
        })
        .collect();
    let lines: Vec<[crate::Component; 2]> = (1..=4)
        .map(|depth| {
            [
                component(65, depth, flour)
                    .measuring(grams(i64::from(depth)))
                    .at(9)
                    .build(),
                component(65, depth + 4, flour)
                    .nesting(recipe_id(65, depth + 1))
                    .measuring(grams(i64::from(depth) * 100))
                    .at(4)
                    .build(),
            ]
        })
        .collect();
    let of_the_fifth = [
        component(65, 9, flour).measuring(grams(20)).at(8).build(),
        component(65, 10, egg).measuring(pieces(2)).at(2).build(),
    ];
    let again = component(65, 11, flour)
        .nesting(recipe_id(65, 3))
        .measuring(grams(50))
        .at(12)
        .build();
    let beside = component(65, 12, flour)
        .nesting(recipe_id(65, 6))
        .measuring(grams(60))
        .at(12)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &levels {
            stores.add_recipe(one).await?;
        }
        let of_each = lines.iter().chain(std::iter::once(&of_the_fifth));
        for (number, components) in (1..).zip(of_each) {
            for one in components {
                stores.add_component(recipe_id(65, number), one).await?;
            }
        }
        stores.add_component(recipe_id(65, 2), &again).await?;
        stores.add_component(recipe_id(65, 1), &beside).await
    })
    .await;
    let expanded = async |number: u32| {
        let ports = ReadRecipePorts {
            recipes: harness.unit(),
            ingredients: &articles.ingredients,
            appliances: &articles.appliances,
        };
        let expanded = read_expanded_recipe(ports, recipe_id(65, number)).await;
        read(expanded, "the expanded read").map_err(|refusal| refusal.outcome)
    };

    let first = expanded(1).await;

    let of_flour = || Ingredient::from(&articles.flour);
    let fifth = among(
        &levels[4],
        vec![
            with_ingredient(&of_the_fifth[1], Ingredient::from(&articles.egg)),
            with_ingredient(&of_the_fifth[0], of_flour()),
        ],
    );
    let above = |depth: u32| {
        let [ingredient, nesting] = &lines[depth as usize - 1];
        let mut components = vec![
            with_nested_recipe_id(nesting, recipe_id(65, depth + 1)),
            with_ingredient(ingredient, of_flour()),
        ];
        match depth {
            1 => components.push(with_nested_recipe_id(&beside, recipe_id(65, 6))),
            2 => components.push(with_nested_recipe_id(&again, recipe_id(65, 3))),
            _ => {}
        }
        among(&levels[depth as usize - 1], components)
    };
    // Level by level from the first: the sixth is met under the first, before the third.
    assert_eq!(
        first,
        Ok(ExpandedRecipe {
            recipe_id: recipe_id(65, 1),
            recipes: vec![
                above(1),
                above(2),
                among(&levels[5], vec![]),
                above(3),
                above(4),
                fifth.clone()
            ],
        })
    );
    assert_eq!(
        expanded(5).await,
        Ok(ExpandedRecipe {
            recipe_id: recipe_id(65, 5),
            recipes: vec![fifth],
        })
    );
    assert_eq!(expanded(9).await, Err(ReadRecipeOutcome::UnknownRecipe));
    let below_the_first = harness
        .unit()
        .find_recipe_and_every_recipe_below(recipe_id(65, 1))
        .await;
    let ids: BTreeSet<Uuid> = read(below_the_first, "the recipes below")
        .iter()
        .map(|one| Uuid::from(one.id()))
        .collect();
    let expected = (1..=6).map(|number| Uuid::from(recipe_id(65, number)));
    assert_eq!(ids, expected.collect());
    let below_none = harness
        .unit()
        .find_recipe_and_every_recipe_below(recipe_id(65, 9))
        .await;
    assert_eq!(read(below_none, "the recipes below none"), []);
}

/// Reads expanded each of 21 recipes once, each holding the next twice, whatever the number of
/// paths down to the last.
pub async fn reads_expanded_each_of_21_recipes_once_each_holding_the_next_twice<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 67).await;
    let flour = articles.flour.id;
    // More recipes and components than the identifiers of a case can number.
    let level_id = |number: u32| -> RecipeId {
        let text = format!("00000000-0000-4000-8000-0008e67{number:05x}");
        Uuid::parse_str(&text)
            .unwrap_or_else(|e| panic!("the identifier {text}: {e}"))
            .into()
    };
    let component_of = |number: u32| {
        let text = format!("00000000-0000-4000-8000-000867{number:06x}");
        let id = Uuid::parse_str(&text).unwrap_or_else(|e| panic!("the identifier {text}: {e}"));
        a_component().with_id(id.into()).of(flour)
    };
    let levels: Vec<Recipe> = (1..=21)
        .map(|number| {
            a_recipe()
                .with_id(level_id(number))
                .named(&format!("Recette exemple 67 de niveau {number}"))
                .yielding(kilograms(1), None)
                .build()
        })
        .collect();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &levels {
            stores.add_recipe(one).await?;
        }
        for (index, one) in (0..).zip(&levels) {
            for position in [1, 2] {
                let line = component_of(2 * index + position).at(i64::from(position));
                let line = match levels.get(index as usize + 1) {
                    Some(below) => line.nesting(below.id()),
                    None => line,
                };
                stores.add_component(one.id(), &line.build()).await?;
            }
        }
        Ok(())
    })
    .await;
    let ports = ReadRecipePorts {
        recipes: harness.unit(),
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };

    let read = read(
        read_expanded_recipe(ports, levels[0].id()).await,
        "the expanded read",
    );

    let Ok(read) = read else {
        panic!("the first level is not kept");
    };
    let what_of = |component: &ExpandedComponent| match component {
        ExpandedComponent::WithIngredient(one) => Uuid::from(one.ingredient.id),
        ExpandedComponent::WithNestedRecipeId(one) => Uuid::from(one.nested_recipe_id),
    };
    let walked: Vec<(RecipeId, Vec<Uuid>)> = read
        .recipes
        .iter()
        .map(|one| (one.id, one.components.iter().map(what_of).collect()))
        .collect();
    let expected: Vec<(RecipeId, Vec<Uuid>)> = levels
        .iter()
        .enumerate()
        .map(|(index, one)| {
            let below = levels
                .get(index + 1)
                .map_or(Uuid::from(flour), |below| Uuid::from(below.id()));
            (one.id(), vec![below, below])
        })
        .collect();
    assert_eq!(read.recipe_id, levels[0].id());
    assert_eq!(walked, expected);
}

/// CPT-08.2: reads every recipe expanded, each once with its components in the order of their
/// positions, a nested recipe by its identifier, a recipe without a component too.
pub async fn reads_every_recipe_expanded_each_once_with_its_components_in_their_order<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let articles = articles_of(&harness, 69).await;
    let (flour, egg) = (articles.flour.id, articles.egg.id);
    let [tart, cream, empty] = [1, 2, 3].map(|number| {
        recipe(69, number)
            .named(&format!("Recette exemple 69 numéro {number}"))
            .yielding(kilograms(1), None)
            .build()
    });
    let of_the_tart = [
        component(69, 1, flour).measuring(grams(100)).at(5).build(),
        component(69, 2, flour)
            .nesting(cream.id())
            .measuring(grams(300))
            .at(2)
            .build(),
        component(69, 3, flour)
            .nesting(cream.id())
            .measuring(grams(50))
            .at(9)
            .build(),
    ];
    let of_the_cream = [
        component(69, 4, flour).measuring(grams(20)).at(8).build(),
        component(69, 5, egg).measuring(pieces(2)).at(3).build(),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in [&cream, &empty, &tart] {
            stores.add_recipe(one).await?;
        }
        for one in &of_the_tart {
            stores.add_component(tart.id(), one).await?;
        }
        for one in &of_the_cream {
            stores.add_component(cream.id(), one).await?;
        }
        Ok(())
    })
    .await;
    let ports = ReadRecipePorts {
        recipes: harness.unit(),
        ingredients: &articles.ingredients,
        appliances: &articles.appliances,
    };

    let mut every = read(list_expanded_recipes(ports).await, "every recipe expanded");

    every.retain(|one| one.name.value().starts_with("Recette exemple 69 "));
    every.sort_by_key(|one| Uuid::from(one.id));
    let (of_flour, of_egg) = (
        Ingredient::from(&articles.flour),
        Ingredient::from(&articles.egg),
    );
    assert_eq!(
        every,
        [
            among(
                &tart,
                vec![
                    with_nested_recipe_id(&of_the_tart[1], cream.id()),
                    with_ingredient(&of_the_tart[0], of_flour.clone()),
                    with_nested_recipe_id(&of_the_tart[2], cream.id()),
                ]
            ),
            among(
                &cream,
                vec![
                    with_ingredient(&of_the_cream[1], of_egg),
                    with_ingredient(&of_the_cream[0], of_flour),
                ]
            ),
            among(&empty, vec![]),
        ]
    );
}

/// The tests of every case of this suite for a harness: `nesting_contract!(Harness, #[test] with
/// at_once)` or `nesting_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! nesting_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(nesting; [$($form)*];
            keeps_a_recipe_yielding_a_mass_in_another_and_reads_each_component_with_what_it_is_of,
            replaces_the_quantity_and_the_note_of_a_nested_recipe_alone,
            tells_every_nesting_below_a_recipe_each_once_and_none_above_it_nor_beside_it,
            tells_every_nesting_below_the_first_of_five_recipes_nested_one_in_the_next,
            tells_the_three_recipes_that_hold_a_recipe_directly_each_once_in_the_order_of_their_names,
            reads_the_recipes_components_nest_as_they_are_listed_and_fails_for_one_not_kept,
            reads_through_the_unit_a_recipe_kept_from_deletion_and_one_read_without_a_lock,
            reads_the_first_of_five_recipes_nested_one_in_the_next_expanded_level_by_level,
            reads_expanded_each_of_21_recipes_once_each_holding_the_next_twice,
            reads_every_recipe_expanded_each_once_with_its_components_in_their_order,
        );
    };
}
