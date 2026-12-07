//! What a material cost misses, and where: one item per article and reason, with every distinct
//! path from the recipe costed to the recipe holding the line. The cases of
//! `incomplete-cost.test.ts`, one test each.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_kernel::{Dimension, Quantity, Unit};
use comptoir_profitability::{
    ArticleId, ArticleToCost, MaterialCost, MissingItem, MissingItemReason, NamedToCost,
    NoUnitPriceReason, RecipeId, RecipeToCost, material_costs_of,
};
use support::example_set::example_set_to_cost;
use support::{
    ArticleToCostBuilder, IngredientBuilder, NestedRecipeBuilder, RecipeToCostBuilder,
    a_nested_recipe, a_recipe_to_cost, an_article_to_cost, an_ingredient, euros, id, line_of,
    per_kilogram, unit_price,
};
use uuid::Uuid;

// Examples: the recipes and articles of a fictional pastry shop.
const SUGAR: (u128, &str) = (0xc1, "Sucre exemple");
const VANILLA: (u128, &str) = (0xc2, "Vanille exemple");
const LEMON: (u128, &str) = (0xc3, "Citron exemple");
const TART: (u128, &str) = (0xe1, "Tarte exemple");
const CREAM: (u128, &str) = (0xe2, "Crème exemple");
const CUSTARD: (u128, &str) = (0xe3, "Crème pâtissière exemple");
const DOUGH: (u128, &str) = (0xe4, "Pâte exemple");

fn half_a_kilogram() -> Quantity {
    Quantity::of(500, Unit::Gram)
}

fn article((last, name): (u128, &str)) -> ArticleToCostBuilder {
    an_article_to_cost().with_id(id(last)).named(name)
}

fn sugar() -> ArticleToCost {
    article(SUGAR)
        .priced_at(unit_price(euros(2, 1), &per_kilogram()))
        .build()
}

fn vanilla_without_an_offer() -> ArticleToCost {
    article(VANILLA)
        .not_priced(NoUnitPriceReason::NoOffer)
        .build()
}

fn lemon_per_kilogram() -> ArticleToCost {
    article(LEMON)
        .priced_at(unit_price(euros(3, 1), &per_kilogram()))
        .build()
}

fn ingredient_of((last, _): (u128, &str)) -> IngredientBuilder {
    ingredient_measuring((last, ""), half_a_kilogram())
}

fn ingredient_measuring((last, _): (u128, &str), quantity: Quantity) -> IngredientBuilder {
    an_ingredient()
        .with_id(line_of(id(last)))
        .of(id(last))
        .bought(quantity)
}

fn nested((last, _): (u128, &str)) -> NestedRecipeBuilder {
    a_nested_recipe()
        .with_id(line_of(id(last)))
        .of(id(last))
        .using(half_a_kilogram())
}

fn recipe_named((last, name): (u128, &str)) -> RecipeToCostBuilder {
    a_recipe_to_cost()
        .with_id(id(last))
        .named(name)
        .yielding(per_kilogram())
}

fn named_article((last, name): (u128, &str)) -> NamedToCost<ArticleId> {
    NamedToCost {
        id: ArticleId::from(id(last)),
        name: name.to_string(),
    }
}

fn named_recipe((last, name): (u128, &str)) -> NamedToCost<RecipeId> {
    NamedToCost {
        id: RecipeId::from(id(last)),
        name: name.to_string(),
    }
}

fn path(recipes: &[(u128, &str)]) -> Vec<NamedToCost<RecipeId>> {
    recipes.iter().copied().map(named_recipe).collect()
}

fn item(
    article: (u128, &str),
    reason: MissingItemReason,
    paths: &[&[(u128, &str)]],
) -> MissingItem {
    MissingItem {
        article: named_article(article),
        reason,
        paths: paths.iter().map(|each| path(each)).collect(),
    }
}

/// A component identifier an example writes, of its own.
fn another_line(last: u128) -> comptoir_profitability::ComponentId {
    line_of(Uuid::from_u128(id(last).as_u128() | (0xf << 116)))
}

/// The cost of the first recipe given.
fn cost_of(recipes: &[RecipeToCost], articles: &[ArticleToCost]) -> Arc<MaterialCost> {
    material_costs_of(recipes, articles)
        .unwrap_or_else(|fault| panic!("{fault}"))
        .remove(0)
}

#[test]
fn cpt_08_2_ac1_leaves_an_ingredient_without_a_price_out_of_the_total_and_names_it_with_its_reason()
{
    let tart = recipe_named(TART)
        .with(ingredient_of(SUGAR))
        .with(ingredient_of(VANILLA));

    let cost = cost_of(&[tart.build()], &[sugar(), vanilla_without_an_offer()]);

    assert_eq!(cost.total, euros(1, 1));
    assert_eq!(
        cost.missing,
        [item(VANILLA, MissingItemReason::NoOffer, &[&[TART]])]
    );
}

#[test]
fn cpt_08_2_ac1_names_two_articles_without_an_offer_in_one_recipe_as_two_items_one_per_article() {
    let tart = recipe_named(TART)
        .with(ingredient_of(VANILLA))
        .with(ingredient_of(LEMON));
    let lemon_without_an_offer = article(LEMON)
        .not_priced(NoUnitPriceReason::NoOffer)
        .build();

    let cost = cost_of(
        &[tart.build()],
        &[vanilla_without_an_offer(), lemon_without_an_offer],
    );

    assert_eq!(
        cost.missing,
        [
            item(VANILLA, MissingItemReason::NoOffer, &[&[TART]]),
            item(LEMON, MissingItemReason::NoOffer, &[&[TART]]),
        ]
    );
}

#[test]
fn cpt_08_2_ac1_names_an_article_whose_preferred_offer_has_no_price_and_one_whose_pack_does_not_convert_with_the_dimensions_of_the_pack_and_of_the_article()
 {
    let no_price = article(VANILLA).not_priced(NoUnitPriceReason::NoPrice);
    let pack_does_not_convert = article(LEMON).not_priced(NoUnitPriceReason::PackDoesNotConvert {
        from: Dimension::Piece,
        to: Dimension::Mass,
    });
    let tart = recipe_named(TART)
        .with(ingredient_of(VANILLA))
        .with(ingredient_of(LEMON));

    let cost = cost_of(
        &[tart.build()],
        &[no_price.build(), pack_does_not_convert.build()],
    );

    assert_eq!(
        cost.missing,
        [
            item(VANILLA, MissingItemReason::NoPrice, &[&[TART]]),
            item(
                LEMON,
                MissingItemReason::PackDoesNotConvert {
                    from: Dimension::Piece,
                    to: Dimension::Mass
                },
                &[&[TART]]
            ),
        ]
    );
}

#[test]
fn cpt_08_2_ac2_makes_a_recipe_that_holds_an_incomplete_recipe_incomplete_and_names_the_path_from_it_to_the_recipe_that_holds_the_line()
 {
    let tart = recipe_named(TART)
        .with(ingredient_of(SUGAR))
        .with(nested(CREAM));
    let cream = recipe_named(CREAM)
        .with(ingredient_of(SUGAR))
        .with(nested(CUSTARD));
    let custard = recipe_named(CUSTARD).with(ingredient_of(VANILLA));

    let cost = cost_of(
        &[tart.build(), cream.build(), custard.build()],
        &[sugar(), vanilla_without_an_offer()],
    );

    // 0,5 kg of sugar at 2 € / kg, then 0,5 kg of a cream of 1 kg that costs 1 €: 1,50 €.
    assert_eq!(cost.total, euros(3, 2));
    assert_eq!(
        cost.missing,
        [item(
            VANILLA,
            MissingItemReason::NoOffer,
            &[&[TART, CREAM, CUSTARD]]
        )]
    );
}

#[test]
fn cpt_08_2_ac2_names_an_article_missing_in_a_recipe_reached_by_two_paths_once_with_both_paths_and_each_path_once_however_many_lines_lead_along_it()
 {
    // The tart holds the cream and the dough; both hold the custard, the cream twice; the custard
    // and the dough each miss the vanilla.
    let tart = recipe_named(TART).with(nested(CREAM)).with(nested(DOUGH));
    let cream = recipe_named(CREAM)
        .with(nested(CUSTARD))
        .with(nested(CUSTARD).with_id(another_line(CUSTARD.0)));
    let dough = recipe_named(DOUGH)
        .with(nested(CUSTARD))
        .with(ingredient_of(VANILLA));
    let custard = recipe_named(CUSTARD)
        .with(ingredient_of(VANILLA))
        .with(ingredient_of(VANILLA).with_id(another_line(VANILLA.0)));

    let cost = cost_of(
        &[tart, cream, dough, custard].map(RecipeToCostBuilder::build),
        &[vanilla_without_an_offer()],
    );

    assert_eq!(
        cost.missing,
        [item(
            VANILLA,
            MissingItemReason::NoOffer,
            &[
                &[TART, CREAM, CUSTARD],
                &[TART, DOUGH, CUSTARD],
                &[TART, DOUGH]
            ]
        )]
    );
}

#[test]
fn cpt_08_2_ac3_names_a_quantity_in_pieces_of_an_article_without_the_weight_of_a_piece_as_a_missing_conversion_apart_from_a_missing_price_and_from_a_conversion_of_another_dimension()
 {
    let tart = recipe_named(TART)
        .with(ingredient_measuring(LEMON, Quantity::of(2, Unit::Piece)))
        .with(ingredient_of(VANILLA))
        .with(ingredient_of(LEMON))
        .with(
            ingredient_measuring(LEMON, Quantity::of(1, Unit::Litre))
                .with_id(another_line(LEMON.0)),
        );

    let cost = cost_of(
        &[tart.build()],
        &[lemon_per_kilogram(), vanilla_without_an_offer()],
    );

    assert_eq!(cost.total, euros(3, 2));
    assert_eq!(
        cost.missing,
        [
            item(
                LEMON,
                MissingItemReason::QuantityDoesNotConvert {
                    from: Dimension::Piece,
                    to: Dimension::Mass
                },
                &[&[TART]]
            ),
            item(VANILLA, MissingItemReason::NoOffer, &[&[TART]]),
            item(
                LEMON,
                MissingItemReason::QuantityDoesNotConvert {
                    from: Dimension::Volume,
                    to: Dimension::Mass
                },
                &[&[TART]]
            ),
        ]
    );
}

#[test]
fn cpt_08_2_ac4_misses_nothing_in_a_recipe_whose_every_component_has_a_price_at_any_depth() {
    let tart = recipe_named(TART)
        .with(ingredient_of(SUGAR))
        .with(nested(CREAM));
    let cream = recipe_named(CREAM).with(ingredient_of(LEMON));

    let cost = cost_of(
        &[tart.build(), cream.build()],
        &[sugar(), lemon_per_kilogram()],
    );

    assert_eq!(cost.missing, []);
}

#[test]
fn cpt_08_2_ac1_and_ac4_in_the_example_data_misses_the_puree_de_framboise_without_an_offer_in_the_entremets_alone_and_nothing_in_any_other_recipe()
 {
    // Since CPT-14.9 the citron vert has an offer: the entremets has taken the role of the tart.
    let set = example_set_to_cost(None);
    let data = example_data();
    let entremets = data
        .recipes
        .iter()
        .find(|recipe| recipe.name == "Entremets framboise pistache")
        .unwrap_or_else(|| panic!("The example data set has no Entremets framboise pistache."));
    let puree = data
        .articles
        .iter()
        .find(|article| article.name == "Purée de framboise")
        .unwrap_or_else(|| panic!("The example data set has no Purée de framboise."));

    let costs =
        material_costs_of(&set.recipes, &set.articles).unwrap_or_else(|fault| panic!("{fault}"));

    let incomplete: Vec<_> = costs
        .iter()
        .filter(|cost| !cost.missing.is_empty())
        .collect();
    assert_eq!(
        incomplete
            .iter()
            .map(|cost| cost.recipe_id)
            .collect::<Vec<_>>(),
        [RecipeId::from(entremets.id)]
    );
    assert_eq!(
        incomplete[0].missing,
        [MissingItem {
            article: NamedToCost {
                id: ArticleId::from(puree.id),
                name: puree.name.to_string()
            },
            reason: MissingItemReason::NoOffer,
            paths: vec![vec![NamedToCost {
                id: RecipeId::from(entremets.id),
                name: entremets.name.to_string()
            }]],
        }]
    );
}
