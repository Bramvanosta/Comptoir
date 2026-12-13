//! Recette M2 4: the total weight of the ingredients of a recipe, computed with its material cost:
//! a mass as it is, a volume or pieces with the conversions its cost converts with, a nested recipe
//! by its own weight for its yield, the loss not applied, the lines on demand left out, and the
//! lines whose weight is not known counted apart.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_kernel::{Quantity, Ratio, Unit};
use comptoir_profitability::{
    ArticleToCost, IngredientsWeight, MaterialCost, NoUnitPriceReason, RecipeToCost,
    material_costs_of,
};
use support::{
    a_nested_recipe, a_recipe_to_cost, an_article_to_cost, an_ingredient, conversion, euros, id,
    line_of, per_kilogram, unit_price,
};

// Examples: the articles and the recipes of a fictional pastry shop.
const SUGAR: u128 = 0xc1;
const SYRUP: u128 = 0xc2;
const EGG: u128 = 0xc3;
const VANILLA: u128 = 0xc4;
const CHOCOLATE: u128 = 0xc5;
const TART: u128 = 0xe1;
const CREAM: u128 = 0xe2;
const DARK: u128 = 0xa1;

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn weight_of(recipes: &[RecipeToCost], articles: &[ArticleToCost]) -> IngredientsWeight {
    let costs: Vec<Arc<MaterialCost>> =
        material_costs_of(recipes, articles).unwrap_or_else(|fault| panic!("{fault}"));
    costs[0].ingredients_weight.clone()
}

fn known(weight: Quantity, lines_without_a_weight: usize) -> IngredientsWeight {
    IngredientsWeight {
        known: Some(weight),
        lines_without_a_weight,
    }
}

fn sugar() -> ArticleToCost {
    an_article_to_cost().with_id(id(SUGAR)).build()
}

/// A syrup of 1 300 g a litre.
fn syrup() -> ArticleToCost {
    an_article_to_cost()
        .with_id(id(SYRUP))
        .converting([conversion(Quantity::of(1, Unit::Litre), grams(1_300))])
        .build()
}

/// An egg without a weight of a piece.
fn egg() -> ArticleToCost {
    an_article_to_cost().with_id(id(EGG)).build()
}

fn tart() -> support::RecipeToCostBuilder {
    a_recipe_to_cost().with_id(id(TART)).named("Tarte exemple")
}

#[test]
fn recette_m2_4_sums_the_masses_as_they_are_and_a_volume_converted_with_the_weight_of_a_litre() {
    // 250 g of sugar, 1 kg of sugar again, 500 ml of syrup at 1 300 g a litre: 1 900 g.
    let recipe = tart()
        .with(an_ingredient().of(id(SUGAR)).bought(grams(250)))
        .with(
            an_ingredient()
                .with_id(line_of(id(0x71)))
                .of(id(SUGAR))
                .bought(Quantity::of(1, Unit::Kilogram)),
        )
        .with(
            an_ingredient()
                .with_id(line_of(id(0x72)))
                .of(id(SYRUP))
                .bought(Quantity::of(500, Unit::Millilitre)),
        );

    let weight = weight_of(&[recipe.build()], &[sugar(), syrup()]);

    assert_eq!(weight, known(grams(1_900), 0));
    assert_eq!(weight.whole(), Some(&grams(1_900)));
}

#[test]
fn recette_m2_4_counts_the_quantity_in_the_recipe_its_loss_not_applied() {
    // 80 g of sugar with a loss of 20 %: 100 g bought, 80 g into the bowl.
    let recipe = tart().with(
        an_ingredient()
            .of(id(SUGAR))
            .weighing(grams(80), grams(100)),
    );

    assert_eq!(
        weight_of(&[recipe.build()], &[sugar()]),
        known(grams(80), 0)
    );
}

#[test]
fn recette_m2_4_weighs_an_ingredient_without_a_price_all_the_same() {
    let vanilla = an_article_to_cost()
        .with_id(id(VANILLA))
        .not_priced(NoUnitPriceReason::NoOffer)
        .build();
    let recipe = tart().with(an_ingredient().of(id(VANILLA)).bought(grams(10)));

    assert_eq!(
        weight_of(&[recipe.build()], &[vanilla]),
        known(grams(10), 0)
    );
}

#[test]
fn recette_m2_4_converts_pieces_with_the_weights_of_the_variant_asked_for_as_the_cost_does() {
    // The article weighs 5 g a piece, its dark variant 1 g: 30 pieces of it weigh 30 g, 30 of the
    // article 150 g.
    let chocolate = an_article_to_cost()
        .with_id(id(CHOCOLATE))
        .converting([conversion(Quantity::of(1, Unit::Piece), grams(5))])
        .with_variant(
            id(DARK),
            "noir",
            Ok(unit_price(euros(20, 1), &per_kilogram())),
            [conversion(Quantity::of(1, Unit::Piece), grams(1))],
        )
        .build();
    let asking = tart().with(
        an_ingredient()
            .of(id(CHOCOLATE))
            .asking_for(id(DARK))
            .bought(Quantity::of(30, Unit::Piece)),
    );
    let of_the_article = tart().with(
        an_ingredient()
            .of(id(CHOCOLATE))
            .bought(Quantity::of(30, Unit::Piece)),
    );

    assert_eq!(
        weight_of(&[asking.build()], std::slice::from_ref(&chocolate)),
        known(grams(30), 0)
    );
    assert_eq!(
        weight_of(&[of_the_article.build()], &[chocolate]),
        known(grams(150), 0)
    );
}

#[test]
fn recette_m2_4_counts_apart_a_line_whose_quantity_does_not_convert_to_a_mass() {
    let recipe = tart()
        .with(an_ingredient().of(id(SUGAR)).bought(grams(250)))
        .with(
            an_ingredient()
                .with_id(line_of(id(0x71)))
                .of(id(EGG))
                .bought(Quantity::of(2, Unit::Piece)),
        );

    let weight = weight_of(&[recipe.build()], &[sugar(), egg()]);

    assert_eq!(weight, known(grams(250), 1));
    assert_eq!(weight.whole(), None);
}

#[test]
fn recette_m2_4_knows_no_weight_without_a_component_nor_when_no_line_has_one() {
    assert_eq!(
        weight_of(&[tart().build()], &[]),
        IngredientsWeight {
            known: None,
            lines_without_a_weight: 0
        }
    );
    let eggs = tart().with(
        an_ingredient()
            .of(id(EGG))
            .bought(Quantity::of(2, Unit::Piece)),
    );
    assert_eq!(
        weight_of(&[eggs.build()], &[egg()]),
        IngredientsWeight {
            known: None,
            lines_without_a_weight: 1
        }
    );
}

#[test]
fn recette_m2_4_leaves_out_a_line_on_demand_as_the_cost_does() {
    let recipe = tart()
        .with(an_ingredient().of(id(SUGAR)).bought(grams(250)))
        .with(
            an_ingredient()
                .with_id(line_of(id(0x71)))
                .of(id(SYRUP))
                .bought(Quantity::of(20, Unit::Millilitre))
                .on_demand(),
        )
        .with(
            an_ingredient()
                .with_id(line_of(id(0x72)))
                .of(id(EGG))
                .bought(Quantity::of(1, Unit::Piece))
                .on_demand(),
        );

    assert_eq!(
        weight_of(&[recipe.build()], &[sugar(), syrup(), egg()]),
        known(grams(250), 0)
    );
}

fn cream_yielding(yield_: Quantity) -> support::RecipeToCostBuilder {
    // 600 g of sugar and 500 ml of syrup, 650 g: 1 250 g of ingredients.
    a_recipe_to_cost()
        .with_id(id(CREAM))
        .named("Crème exemple")
        .yielding(yield_)
        .with(an_ingredient().of(id(SUGAR)).bought(grams(600)))
        .with(
            an_ingredient()
                .with_id(line_of(id(0x73)))
                .of(id(SYRUP))
                .bought(Quantity::of(500, Unit::Millilitre)),
        )
}

#[test]
fn recette_m2_4_weighs_a_nested_recipe_used_by_a_mass_at_that_mass_whatever_its_ingredients() {
    let cream = cream_yielding(Quantity::of(1, Unit::Kilogram)).with(
        an_ingredient()
            .with_id(line_of(id(0x74)))
            .of(id(EGG))
            .bought(Quantity::of(2, Unit::Piece)),
    );
    let recipe = tart().with(a_nested_recipe().of(id(CREAM)).using(grams(300)));

    assert_eq!(
        weight_of(&[recipe.build(), cream.build()], &[sugar(), syrup(), egg()]),
        known(grams(300), 0)
    );
}

#[test]
fn recette_m2_4_weighs_a_nested_recipe_used_by_pieces_or_a_volume_by_its_ingredients_for_its_yield()
{
    // 1 250 g of ingredients for 10 pieces: 3 pieces weigh 375 g.
    let in_pieces = cream_yielding(Quantity::of(10, Unit::Piece));
    let recipe = tart().with(
        a_nested_recipe()
            .of(id(CREAM))
            .using(Quantity::of(3, Unit::Piece)),
    );
    assert_eq!(
        weight_of(&[recipe.build(), in_pieces.build()], &[sugar(), syrup()]),
        known(grams(375), 0)
    );

    // 1 250 g of ingredients for 1,5 l: 200 ml weigh 500/3 g, exact.
    let in_litres = cream_yielding(Quantity::of(Ratio::of(3, 2), Unit::Litre));
    let recipe = tart().with(
        a_nested_recipe()
            .of(id(CREAM))
            .using(Quantity::of(200, Unit::Millilitre)),
    );
    assert_eq!(
        weight_of(&[recipe.build(), in_litres.build()], &[sugar(), syrup()]),
        known(Quantity::of(Ratio::of(500, 3), Unit::Gram), 0)
    );
}

#[test]
fn recette_m2_4_knows_no_weight_of_a_nested_recipe_used_by_pieces_whose_own_weight_misses_a_line() {
    let cream = cream_yielding(Quantity::of(10, Unit::Piece)).with(
        an_ingredient()
            .with_id(line_of(id(0x74)))
            .of(id(EGG))
            .bought(Quantity::of(2, Unit::Piece)),
    );
    let recipe = tart()
        .with(an_ingredient().of(id(SUGAR)).bought(grams(250)))
        .with(
            a_nested_recipe()
                .of(id(CREAM))
                .using(Quantity::of(3, Unit::Piece)),
        );

    assert_eq!(
        weight_of(&[recipe.build(), cream.build()], &[sugar(), syrup(), egg()]),
        known(grams(250), 1)
    );
}
