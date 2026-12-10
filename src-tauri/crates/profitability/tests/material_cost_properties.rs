//! The properties of `material-cost.property.test.ts`, rewritten with proptest. Any recipe:
//! ingredients of articles priced or not, in any unit, converting or not, and recipes nested in it,
//! made of ingredients, of any yield. Identifiers and names are examples.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_kernel::{Amount, Dimension, Quantity, Ratio, Unit};
use comptoir_profitability::{
    ArticleId, ArticlePrice, ArticleToCost, ComponentId, ComponentToCost, IngredientToCost,
    NestedRecipeToCost, NoUnitPriceReason, RecipeId, RecipeToCost, material_costs_of,
};
use proptest::prelude::*;
use support::{conversion, id, unit_price};

// Bounded so that the run stays fast: up to a thousand, in thousandths at the finest.
const LARGEST: i64 = 1000;
const FINEST: i64 = 1000;
const ARTICLES: u128 = 4;
const BASES: u128 = 3;
const MOST_INGREDIENTS: usize = 5;

fn above_zero() -> impl Strategy<Value = Ratio> {
    (1..=LARGEST, 1..=FINEST).prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn zero_or_more() -> impl Strategy<Value = Ratio> {
    (0..=LARGEST, 1..=FINEST).prop_map(|(numerator, denominator)| Ratio::of(numerator, denominator))
}

fn units() -> impl Strategy<Value = Unit> {
    proptest::sample::select(Unit::ALL.to_vec())
}

fn quantities() -> impl Strategy<Value = Quantity> {
    (above_zero(), units()).prop_map(|(value, unit)| Quantity::of(value, unit))
}

fn units_of(dimension: Dimension) -> &'static [Unit] {
    match dimension {
        Dimension::Mass => &[Unit::Gram, Unit::Kilogram],
        Dimension::Volume => &[Unit::Millilitre, Unit::Litre],
        Dimension::Piece => &[Unit::Piece],
    }
}

fn weights() -> impl Strategy<Value = Quantity> {
    (
        above_zero(),
        proptest::sample::select(units_of(Dimension::Mass)),
    )
        .prop_map(|(value, unit)| Quantity::of(value, unit))
}

/// The weight of one of a unit, as a conversion of an article, or none.
fn weight_of(one: Unit) -> impl Strategy<Value = Option<comptoir_kernel::Conversion>> {
    proptest::option::of(weights().prop_map(move |weight| conversion(Quantity::of(1, one), weight)))
}

fn prices() -> impl Strategy<Value = ArticlePrice> {
    prop_oneof![
        (zero_or_more(), units()).prop_map(|(euros, unit)| Ok(unit_price(
            Amount::of_euros(euros),
            &unit.reference_quantity()
        ))),
        Just(Err(NoUnitPriceReason::NoOffer)),
    ]
}

fn article_id_of(index: u128) -> ArticleId {
    ArticleId::from(id(0xc0 + index))
}

fn articles() -> impl Strategy<Value = Vec<ArticleToCost>> {
    proptest::collection::vec(
        (prices(), weight_of(Unit::Piece), weight_of(Unit::Litre)),
        ARTICLES as usize,
    )
    .prop_map(|given| {
        (0..)
            .zip(given)
            .map(|(index, (price, of_a_piece, of_a_litre))| ArticleToCost {
                id: article_id_of(index),
                name: format!("Article exemple {index}"),
                price,
                priced_on: None,
                conversions: of_a_piece.into_iter().chain(of_a_litre).collect(),
                offers: Vec::new(),
                variants: Vec::new(),
            })
            .collect()
    })
}

fn ingredients(prefix: u128) -> impl Strategy<Value = Vec<ComponentToCost>> {
    proptest::collection::vec((0..ARTICLES, quantities()), 1..=MOST_INGREDIENTS).prop_map(
        move |lines| {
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
        },
    )
}

fn base_id_of(index: u128) -> RecipeId {
    RecipeId::from(id(0xe0 + index))
}

fn bases() -> impl Strategy<Value = Vec<RecipeToCost>> {
    (0..BASES)
        .map(|index| {
            (quantities(), ingredients(0xb0 + index)).prop_map(move |(r#yield, components)| {
                RecipeToCost {
                    id: base_id_of(index),
                    name: format!("Base exemple {index}"),
                    r#yield,
                    components,
                    steps: Vec::new(),
                }
            })
        })
        .collect::<Vec<_>>()
}

/// A use of a base or none: its quantity and the place of its unit among the units of the
/// dimension of the yield of the base.
fn uses() -> impl Strategy<Value = Vec<Option<(Ratio, usize)>>> {
    proptest::collection::vec(
        proptest::option::of((above_zero(), 0..2_usize)),
        BASES as usize,
    )
}

/// The uses of the bases chosen, each in a unit of the dimension of the yield of its base.
fn nested_in(bases: &[RecipeToCost], uses: Vec<Option<(Ratio, usize)>>) -> Vec<ComponentToCost> {
    (0..)
        .zip(bases.iter().zip(uses))
        .filter_map(|(index, (base, used))| {
            let (value, place) = used?;
            let units = units_of(base.r#yield.dimension());
            Some(ComponentToCost::Recipe(NestedRecipeToCost {
                id: ComponentId::from(id(0x0d00 + index)),
                recipe_id: base.id,
                quantity: Quantity::of(value, units[place % units.len()]),
                on_demand: false,
            }))
        })
        .collect()
}

/// A recipe with its ingredients and the bases it holds, with the bases and the articles.
#[derive(Debug, Clone)]
struct Given {
    recipe: RecipeToCost,
    bases: Vec<RecipeToCost>,
    articles: Vec<ArticleToCost>,
}

fn recipes() -> impl Strategy<Value = Given> {
    (articles(), bases(), ingredients(0xa0), uses(), quantities()).prop_map(
        |(articles, bases, of_ingredients, uses, r#yield)| {
            let components = of_ingredients
                .into_iter()
                .chain(nested_in(&bases, uses))
                .collect();
            Given {
                recipe: RecipeToCost {
                    id: RecipeId::from(id(0xe9)),
                    name: "Recette exemple".to_string(),
                    r#yield,
                    components,
                    steps: Vec::new(),
                },
                bases,
                articles,
            }
        },
    )
}

fn doubled(component: &ComponentToCost) -> ComponentToCost {
    let two = Ratio::from(2);
    match component {
        ComponentToCost::Ingredient(ingredient) => ComponentToCost::Ingredient(IngredientToCost {
            quantity: ingredient.quantity.times(&two),
            quantity_bought: ingredient.quantity_bought.times(&two),
            ..ingredient.clone()
        }),
        ComponentToCost::Recipe(nested) => ComponentToCost::Recipe(NestedRecipeToCost {
            quantity: nested.quantity.times(&two),
            ..nested.clone()
        }),
    }
}

fn total_of(recipe: &RecipeToCost, bases: &[RecipeToCost], articles: &[ArticleToCost]) -> Amount {
    let recipes: Vec<RecipeToCost> = std::iter::once(recipe.clone())
        .chain(bases.iter().cloned())
        .collect();
    material_costs_of(&recipes, articles)
        .unwrap_or_else(|fault| panic!("{fault}"))
        .remove(0)
        .total
        .clone()
}

proptest! {
    #[test]
    fn cpt_08_1_ac4_given_any_recipe_when_every_quantity_is_doubled_the_cost_of_the_batch_doubles(
        given in recipes(),
    ) {
        let twice = RecipeToCost {
            components: given.recipe.components.iter().map(doubled).collect(),
            ..given.recipe.clone()
        };

        prop_assert_eq!(
            total_of(&twice, &given.bases, &given.articles),
            total_of(&given.recipe, &given.bases, &given.articles).times(&Ratio::from(2))
        );
    }

    #[test]
    fn multiplies_the_cost_of_the_batch_by_what_multiplies_every_unit_price(
        given in recipes(),
        factor in above_zero(),
    ) {
        let scaled: Vec<ArticleToCost> = given
            .articles
            .iter()
            .map(|article| ArticleToCost {
                price: article.price.as_ref().map(|price| {
                    unit_price(
                        price.amount().times(&factor),
                        &Quantity::of(1, price.unit()),
                    )
                }).map_err(|reason| *reason),
                ..article.clone()
            })
            .collect();

        prop_assert_eq!(
            total_of(&given.recipe, &given.bases, &scaled),
            total_of(&given.recipe, &given.bases, &given.articles).times(&factor)
        );
    }
}
