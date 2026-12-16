//! The properties of the full cost (CPT-14.1 AC5), with proptest. Any recipe: ingredients of
//! articles priced or not, steps with a working time, an appliance of the venue or a name without
//! one, and bases nested in it with their own; doubled, every quantity and every time, its bases'
//! included, doubles the cost of the batch, exactly. Identifiers and names are examples.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::example_data;
use comptoir_kernel::{Amount, Duration, Quantity, Ratio, Unit};
use comptoir_profitability::{
    Appliance, ApplianceOfAStepToCost, ArticleId, ArticlePrice, ArticleToCost, ComponentId,
    ComponentToCost, CountedParts, FullCost, IngredientToCost, NestedRecipeToCost,
    NoUnitPriceReason, RecipeId, RecipeToCost, StepApplianceToCost, StepToCost, full_costs_of,
};
use proptest::prelude::*;
use support::example_set::{appliances_of_the_set, settings_of_the_set};
use support::{id, unit_price};

// Bounded so that the run stays fast: up to a thousand, in thousandths at the finest.
const LARGEST: i64 = 1000;
const FINEST: i64 = 1000;
const LONGEST_MINUTES: i64 = 240;
const ARTICLES: u128 = 3;
const BASES: u128 = 2;
const MOST_COMPONENTS: usize = 4;
const MOST_STEPS: usize = 4;

fn above_zero() -> impl Strategy<Value = Ratio> {
    (1..=LARGEST, 1..=FINEST).prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn masses() -> impl Strategy<Value = Quantity> {
    (
        above_zero(),
        proptest::sample::select(vec![Unit::Gram, Unit::Kilogram]),
    )
        .prop_map(|(value, unit)| Quantity::of(value, unit))
}

fn prices() -> impl Strategy<Value = ArticlePrice> {
    prop_oneof![
        above_zero().prop_map(|euros| Ok(unit_price(
            Amount::of_euros(euros),
            &Quantity::of(1, Unit::Kilogram)
        ))),
        Just(Err(NoUnitPriceReason::NoOffer)),
    ]
}

fn article_id_of(index: u128) -> ArticleId {
    ArticleId::from(id(0xc0 + index))
}

fn articles() -> impl Strategy<Value = Vec<ArticleToCost>> {
    proptest::collection::vec(prices(), ARTICLES as usize).prop_map(|prices| {
        (0..)
            .zip(prices)
            .map(|(index, price)| ArticleToCost {
                id: article_id_of(index),
                name: format!("Article exemple {index}"),
                price,
                priced_on: None,
                offers: Vec::new(),
                conversions: Vec::new(),
                variants: Vec::new(),
            })
            .collect()
    })
}

fn minutes(whole: i64) -> Duration {
    Duration::of_minutes(whole, "a time of an example step")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The appliance of a step: one of the venue's, by its place, or a name without an appliance.
fn appliances_of_a_step() -> impl Strategy<Value = ApplianceOfAStepToCost> {
    let of_the_venue: Vec<Appliance> = appliances_of_the_set();
    prop_oneof![
        3 => proptest::sample::select(of_the_venue).prop_map(ApplianceOfAStepToCost::Appliance),
        1 => Just(ApplianceOfAStepToCost::NameWithoutAnAppliance("Four exemple".to_string())),
    ]
}

fn steps() -> impl Strategy<Value = Vec<StepToCost>> {
    let step = (
        proptest::option::of(1..=LONGEST_MINUTES),
        proptest::option::of((appliances_of_a_step(), 1..=LONGEST_MINUTES)),
    )
        .prop_map(|(working_time, appliance)| StepToCost {
            working_time: working_time.map(minutes),
            appliance: appliance.map(|(appliance, time)| StepApplianceToCost {
                appliance,
                time: minutes(time),
            }),
        });
    proptest::collection::vec(step, 0..=MOST_STEPS)
}

fn ingredients(prefix: u128) -> impl Strategy<Value = Vec<ComponentToCost>> {
    proptest::collection::vec((0..ARTICLES, masses()), 1..=MOST_COMPONENTS).prop_map(move |lines| {
        (0..)
            .zip(lines)
            .map(|(index, (article, quantity_bought))| {
                ComponentToCost::Ingredient(IngredientToCost {
                    id: ComponentId::from(id((prefix << 8) + index)),
                    article_id: article_id_of(article),
                    quantity: quantity_bought.clone(),
                    quantity_bought,
                    offer_id: None,
                    variant_id: None,
                    on_demand: false,
                })
            })
            .collect()
    })
}

fn base_id_of(index: u128) -> RecipeId {
    RecipeId::from(id(0xe0 + index))
}

/// The bases, the second holding the first when it is asked to, as a crème citron holds a crème
/// pâtissière.
fn bases() -> impl Strategy<Value = Vec<RecipeToCost>> {
    (
        proptest::collection::vec((masses(), ingredients(0xb0), steps()), BASES as usize),
        proptest::option::of(masses()),
    )
        .prop_map(|(given, nested)| {
            (0..)
                .zip(given)
                .map(|(index, (r#yield, mut components, steps))| {
                    if let (1, Some(quantity)) = (index, nested.clone()) {
                        components.push(ComponentToCost::Recipe(NestedRecipeToCost {
                            id: ComponentId::from(id(0x0e00 + index)),
                            recipe_id: base_id_of(0),
                            quantity,
                            on_demand: false,
                        }));
                    }
                    RecipeToCost {
                        id: base_id_of(index),
                        name: format!("Base exemple {index}"),
                        r#yield,
                        components,
                        steps,
                    }
                })
                .collect()
        })
}

/// A recipe with its ingredients, its steps and the bases it holds, with the bases and the
/// articles.
#[derive(Debug, Clone)]
struct Given {
    recipes: Vec<RecipeToCost>,
    articles: Vec<ArticleToCost>,
}

fn recipes() -> impl Strategy<Value = Given> {
    (
        articles(),
        bases(),
        ingredients(0xa0),
        proptest::collection::vec(proptest::option::of(masses()), BASES as usize),
        steps(),
        1..=LARGEST,
    )
        .prop_map(|(articles, bases, ingredients, uses, steps, pieces)| {
            let nested = (0..).zip(uses).filter_map(|(index, used)| {
                Some(ComponentToCost::Recipe(NestedRecipeToCost {
                    id: ComponentId::from(id(0x0d00 + index)),
                    recipe_id: base_id_of(index),
                    quantity: used?,
                    on_demand: false,
                }))
            });
            let recipe = RecipeToCost {
                id: RecipeId::from(id(0xe9)),
                name: "Recette exemple".to_string(),
                r#yield: Quantity::of(pieces, Unit::Piece),
                components: ingredients.into_iter().chain(nested).collect(),
                steps,
            };
            Given {
                recipes: std::iter::once(recipe).chain(bases).collect(),
                articles,
            }
        })
}

fn twice(duration: Duration) -> Duration {
    let whole = i64::try_from(duration.minutes()).expect("an example step lasts a few hours");
    minutes(whole * 2)
}

/// The recipe with every quantity, its yield and every time doubled.
fn doubled(recipe: &RecipeToCost) -> RecipeToCost {
    let two = Ratio::from(2);
    RecipeToCost {
        r#yield: recipe.r#yield.times(&two),
        components: recipe
            .components
            .iter()
            .map(|component| match component {
                ComponentToCost::Ingredient(ingredient) => {
                    ComponentToCost::Ingredient(IngredientToCost {
                        quantity: ingredient.quantity.times(&two),
                        quantity_bought: ingredient.quantity_bought.times(&two),
                        ..ingredient.clone()
                    })
                }
                ComponentToCost::Recipe(nested) => ComponentToCost::Recipe(NestedRecipeToCost {
                    quantity: nested.quantity.times(&two),
                    ..nested.clone()
                }),
            })
            .collect(),
        steps: recipe
            .steps
            .iter()
            .map(|step| StepToCost {
                working_time: step.working_time.map(twice),
                appliance: step.appliance.as_ref().map(|used| StepApplianceToCost {
                    appliance: used.appliance.clone(),
                    time: twice(used.time),
                }),
            })
            .collect(),
        ..recipe.clone()
    }
}

fn full_cost_of(recipes: &[RecipeToCost], articles: &[ArticleToCost]) -> FullCost {
    full_costs_of(
        recipes,
        articles,
        &settings_of_the_set(),
        &example_data().today,
    )
    .unwrap_or_else(|fault| panic!("{fault}"))
    .remove(0)
}

/// The batch with and without labour, then each part.
fn amounts_of(cost: &FullCost) -> [Amount; 6] {
    [
        cost.total(CountedParts::ALL).batch.clone(),
        cost.total(CountedParts::ALL.without_labour()).batch.clone(),
        cost.material.total.clone(),
        cost.labour.amount.clone(),
        cost.energy.amount.clone(),
        cost.workshop.amount.clone(),
    ]
}

proptest! {
    #[test]
    fn ac5_given_any_recipe_when_every_quantity_and_every_time_is_doubled_the_cost_of_the_batch_doubles_exactly(
        given in recipes(),
    ) {
        let doubled_recipes: Vec<RecipeToCost> = given.recipes.iter().map(doubled).collect();

        let once = full_cost_of(&given.recipes, &given.articles);
        let twice = full_cost_of(&doubled_recipes, &given.articles);

        prop_assert_eq!(
            amounts_of(&twice),
            amounts_of(&once).map(|amount| amount.times(&Ratio::from(2)))
        );
        prop_assert_eq!(&twice.total(CountedParts::ALL).per_unit, &once.total(CountedParts::ALL).per_unit);
        prop_assert_eq!(&twice.total(CountedParts::ALL).missing, &once.total(CountedParts::ALL).missing);
    }
}
