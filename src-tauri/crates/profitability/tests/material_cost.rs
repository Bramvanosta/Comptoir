//! The material cost of a recipe: each line, the total and the cost per unit, of recipes of
//! ingredients, of recipes that hold recipes, and of every recipe of the example data as its
//! reference case writes it. The cases of `material-cost.test.ts`, one test each.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{ReferenceCase, example_data, reference_cases};
use comptoir_kernel::{Amount, CalendarDay, Dimension, Quantity, Ratio, Unit};
use comptoir_profitability::{
    CostFault, CostLine, DatedPrice, MaterialCost, MissingCost, MissingItemReason,
    NoUnitPriceReason, PricedCost, RecipeId, material_costs_of,
};
use support::example_set::{ExampleSetToCost, assert_costs_as_written, example_set_to_cost};
use support::{
    a_nested_recipe, a_recipe_to_cost, an_article_to_cost, an_ingredient, conversion, euros, id,
    line_of, per_kilogram, unit_price,
};
use uuid::Uuid;

// Examples: a syrup and a sugar of a fictional pastry shop.
const SYRUP: u128 = 0xc1;
const SUGAR: u128 = 0xc2;
const BASE: u128 = 0xe2;
const SUGAR_IN_BULK: u128 = 0xf1;
const SUGAR_IN_BAGS: u128 = 0xf2;
const SUGAR_IN_CUBES: u128 = 0xf3;
const CANE: u128 = 0xa1;
const BEET: u128 = 0xa2;
const ICING: u128 = 0xa3;

fn sugar() -> support::ArticleToCostBuilder {
    an_article_to_cost()
        .with_id(id(SUGAR))
        .priced_at(unit_price(euros(135, 100), &per_kilogram()))
}

fn sugar_line() -> support::IngredientBuilder {
    an_ingredient()
        .of(id(SUGAR))
        .bought(Quantity::of(250, Unit::Gram))
}

fn costs_of(
    recipes: &[comptoir_profitability::RecipeToCost],
    articles: &[comptoir_profitability::ArticleToCost],
) -> Vec<Arc<MaterialCost>> {
    material_costs_of(recipes, articles).unwrap_or_else(|fault| panic!("{fault}"))
}

fn first_cost(
    recipes: &[comptoir_profitability::RecipeToCost],
    articles: &[comptoir_profitability::ArticleToCost],
) -> Arc<MaterialCost> {
    costs_of(recipes, articles).remove(0)
}

fn priced(line: &CostLine) -> &PricedCost {
    line.line_cost()
        .unwrap_or_else(|missing| panic!("the line misses its cost: {missing:?}"))
}

#[test]
fn costs_each_ingredient_at_its_quantity_bought_converted_to_the_unit_of_its_price_with_the_conversion_of_its_article_and_the_batch_per_kilogram_of_its_yield()
 {
    // 500 ml of syrup weigh 650 g at 1 300 g a litre: 0,65 kg at 2 € / kg is 1,30 €. 250 g of
    // sugar at 1,35 € / kg is 0,3375 €. The batch is 1,6375 €, for a yield of 600 g: 131/48 € / kg.
    let syrup = an_article_to_cost()
        .with_id(id(SYRUP))
        .priced_at(unit_price(euros(2, 1), &per_kilogram()))
        .converting([
            conversion(Quantity::of(1, Unit::Piece), Quantity::of(50, Unit::Gram)),
            conversion(Quantity::of(1, Unit::Litre), Quantity::of(1300, Unit::Gram)),
        ]);
    let recipe = a_recipe_to_cost()
        .yielding(Quantity::of(600, Unit::Gram))
        .with(
            an_ingredient()
                .of(id(SYRUP))
                .bought(Quantity::of(500, Unit::Millilitre)),
        )
        .with(sugar_line());

    let cost = first_cost(&[recipe.build()], &[syrup.build(), sugar().build()]);

    let syrup_line = priced(&cost.lines[0]);
    assert_eq!(
        syrup_line.converted,
        Some(Quantity::of(Ratio::of(65, 100), Unit::Kilogram))
    );
    assert_eq!(syrup_line.cost, euros(13, 10));
    let sugar_cost = priced(&cost.lines[1]);
    assert_eq!(sugar_cost.converted, None);
    assert_eq!(sugar_cost.cost, euros(3375, 10000));
    assert_eq!(cost.lines.len(), 2);
    assert_eq!(cost.total, euros(16375, 10000));
    assert_eq!(cost.per_unit, unit_price(euros(131, 48), &per_kilogram()));
}

#[test]
fn gives_no_cost_to_a_line_whose_quantity_does_not_convert_to_the_unit_of_its_price_names_the_conversion_missing_and_leaves_it_out_of_the_total()
 {
    let syrup = an_article_to_cost()
        .with_id(id(SYRUP))
        .priced_at(unit_price(euros(2, 1), &per_kilogram()));
    let recipe = a_recipe_to_cost()
        .with(
            an_ingredient()
                .of(id(SYRUP))
                .bought(Quantity::of(3, Unit::Piece)),
        )
        .with(sugar_line());

    let cost = first_cost(&[recipe.build()], &[syrup.build(), sugar().build()]);

    assert_eq!(
        cost.lines[0].line_cost(),
        Err(&MissingCost::QuantityDoesNotConvert {
            from: Dimension::Piece,
            to: Dimension::Mass
        })
    );
    assert_eq!(cost.total, euros(3375, 10000));
}

#[test]
fn gives_no_cost_to_a_line_whose_article_has_no_unit_price_says_why_and_leaves_it_out_of_the_total()
{
    let syrup = an_article_to_cost()
        .with_id(id(SYRUP))
        .not_priced(NoUnitPriceReason::NoOffer);
    let recipe = a_recipe_to_cost()
        .with(an_ingredient().of(id(SYRUP)))
        .with(sugar_line());

    let cost = first_cost(&[recipe.build()], &[syrup.build(), sugar().build()]);

    assert_eq!(
        cost.lines[0].line_cost(),
        Err(&MissingCost::NoUnitPrice(NoUnitPriceReason::NoOffer))
    );
    assert_eq!(cost.total, euros(3375, 10000));
}

#[test]
fn costs_an_ingredient_pinned_on_an_offer_at_that_offer_alone_and_a_pinned_offer_without_a_price_misses_it_never_taking_the_preferred_one()
 {
    // The preferred offer of the sugar is 1,35 € / kg, its bags 2 € / kg, its bulk without a price.
    let sugar = sugar()
        .with_offer(
            id(SUGAR_IN_BAGS),
            Ok(unit_price(euros(2, 1), &per_kilogram())),
        )
        .with_offer(id(SUGAR_IN_BULK), Err(NoUnitPriceReason::NoPrice));
    let recipe = a_recipe_to_cost()
        .with(sugar_line().pinned_on(id(SUGAR_IN_BAGS)))
        .with(sugar_line().pinned_on(id(SUGAR_IN_BULK)))
        .with(sugar_line());

    let cost = first_cost(&[recipe.build()], &[sugar.build()]);

    assert_eq!(priced(&cost.lines[0]).cost, euros(1, 2));
    assert_eq!(
        cost.lines[1].line_cost(),
        Err(&MissingCost::NoUnitPrice(NoUnitPriceReason::NoPrice))
    );
    assert_eq!(priced(&cost.lines[2]).cost, euros(3375, 10000));
    assert_eq!(cost.total, euros(8375, 10000));
}

#[test]
fn rc5_e_gives_the_day_of_each_purchase_price_the_cost_is_costed_at_on_its_line_and_down_a_nested_recipe_none_for_a_line_without_a_price()
 {
    let (in_june, in_july) = (day("2026-06-02"), day("2026-07-28"));
    // The preferred offer of the sugar is priced from 2 June, its bags from 28 July, its bulk
    // without a price.
    let sugar = sugar()
        .named("Sucre exemple")
        .priced_on(in_june)
        .with_offer_priced_on(
            id(SUGAR_IN_BAGS),
            Ok(unit_price(euros(2, 1), &per_kilogram())),
            in_july,
        )
        .with_offer(id(SUGAR_IN_BULK), Err(NoUnitPriceReason::NoPrice));
    let base = a_recipe_to_cost()
        .with_id(id(BASE))
        .named("Sirop exemple")
        .yielding(Quantity::of(1, Unit::Kilogram))
        .with(sugar_line());
    let recipe = a_recipe_to_cost()
        .with(
            a_nested_recipe()
                .with_id(line_of(id(0xa1)))
                .of(id(BASE))
                .using(Quantity::of(300, Unit::Gram)),
        )
        .with(
            sugar_line()
                .with_id(line_of(id(0xa2)))
                .pinned_on(id(SUGAR_IN_BAGS)),
        )
        .with(
            sugar_line()
                .with_id(line_of(id(0xa3)))
                .pinned_on(id(SUGAR_IN_BULK)),
        );

    let cost = first_cost(&[recipe.build(), base.build()], &[sugar.build()]);

    assert_eq!(
        cost.dated_prices(),
        vec![
            DatedPrice {
                line: line_of(id(0xa1)),
                article_id: id(SUGAR).into(),
                name: "Sucre exemple".to_string(),
                through: vec!["Sirop exemple".to_string()],
                day: in_june,
            },
            DatedPrice {
                line: line_of(id(0xa2)),
                article_id: id(SUGAR).into(),
                name: "Sucre exemple".to_string(),
                through: Vec::new(),
                day: in_july,
            },
        ]
    );
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

#[test]
fn costs_an_ingredient_asking_for_a_variant_at_its_preferred_offer_and_one_without_offer_misses_it_named_with_the_variant_never_taking_another()
 {
    // The preferred offer of the sugar is that of "Canne", 1,35 € / kg; "Betterave" is 2 € / kg;
    // "Glace" has no offer.
    let sugar = sugar()
        .named("Sucre exemple")
        .with_variant(
            id(CANE),
            "Canne",
            Ok(unit_price(euros(135, 100), &per_kilogram())),
            [],
        )
        .with_variant(
            id(BEET),
            "Betterave",
            Ok(unit_price(euros(2, 1), &per_kilogram())),
            [],
        )
        .with_variant(id(ICING), "Glace", Err(NoUnitPriceReason::NoOffer), []);
    let recipe = a_recipe_to_cost()
        .with(sugar_line().asking_for(id(BEET)))
        .with(sugar_line().asking_for(id(ICING)))
        .with(sugar_line());

    let cost = first_cost(&[recipe.build()], &[sugar.build()]);

    assert_eq!(priced(&cost.lines[0]).cost, euros(1, 2));
    assert_eq!(
        cost.lines[1].line_cost(),
        Err(&MissingCost::NoUnitPrice(NoUnitPriceReason::NoOffer))
    );
    assert_eq!(priced(&cost.lines[2]).cost, euros(3375, 10000));
    let missing: Vec<(String, MissingItemReason)> = cost
        .missing
        .iter()
        .map(|item| (item.article.name.clone(), item.reason))
        .collect();
    assert_eq!(
        missing,
        [(
            "Sucre exemple Glace".to_string(),
            MissingItemReason::NoOffer
        )]
    );
}

#[test]
fn an_offer_of_a_variant_pinned_converts_with_the_conversions_of_its_variant() {
    // The sugar in cubes, of the variant "Canne", is priced 4 € a piece: a cube of that variant
    // weighs 5 g, so 250 g are 50 pieces, 200 €. The article itself has no weight of a piece.
    let sugar = sugar()
        .with_variant(
            id(CANE),
            "Canne",
            Ok(unit_price(euros(135, 100), &per_kilogram())),
            [conversion(
                Quantity::of(1, Unit::Piece),
                Quantity::of(5, Unit::Gram),
            )],
        )
        .with_offer_of_variant(
            id(SUGAR_IN_CUBES),
            id(CANE),
            Ok(unit_price(euros(4, 1), &Quantity::of(1, Unit::Piece))),
        );
    let recipe = a_recipe_to_cost().with(sugar_line().pinned_on(id(SUGAR_IN_CUBES)));

    let cost = first_cost(&[recipe.build()], &[sugar.build()]);

    assert_eq!(priced(&cost.lines[0]).cost, euros(200, 1));
}

#[test]
fn refuses_as_a_fault_naming_the_recipe_an_ingredient_asking_for_a_variant_its_article_was_not_given_with()
 {
    let recipe = a_recipe_to_cost().with(sugar_line().asking_for(id(CANE)));
    let built = recipe.build();

    assert_eq!(
        material_costs_of(std::slice::from_ref(&built), &[sugar().build()]),
        Err(CostFault::VariantNotGiven {
            recipe: built.id,
            variant: id(CANE).into(),
        })
    );
}

#[test]
fn refuses_as_a_fault_naming_the_recipe_an_ingredient_pinned_on_an_offer_its_article_was_not_given_with()
 {
    let recipe = a_recipe_to_cost().with(sugar_line().pinned_on(id(SUGAR_IN_BAGS)));
    let built = recipe.build();

    assert_eq!(
        material_costs_of(std::slice::from_ref(&built), &[sugar().build()]),
        Err(CostFault::OfferNotGiven {
            recipe: built.id,
            offer: id(SUGAR_IN_BAGS).into(),
        })
    );
}

#[test]
fn costs_a_nested_recipe_at_its_own_cost_per_unit_of_its_yield_the_quantity_used_converted_to_the_unit_of_that_cost()
 {
    // The base yields 1,2 kg for 800 g of sugar at 1,35 € / kg, 1,08 €: 0,90 € / kg. 300 g of it
    // cost 0,27 €, beside 250 g of sugar at 0,3375 €.
    let base = a_recipe_to_cost()
        .with_id(id(BASE))
        .yielding(Quantity::of(Ratio::of(12, 10), Unit::Kilogram))
        .with(
            an_ingredient()
                .of(id(SUGAR))
                .bought(Quantity::of(800, Unit::Gram)),
        );
    let recipe = a_recipe_to_cost()
        .with(
            a_nested_recipe()
                .of(id(BASE))
                .using(Quantity::of(300, Unit::Gram)),
        )
        .with(sugar_line());

    let cost = first_cost(&[recipe.build(), base.build()], &[sugar().build()]);

    assert_eq!(
        priced(&cost.lines[0]),
        &PricedCost {
            converted: None,
            unit_price: unit_price(euros(90, 100), &per_kilogram()),
            cost: euros(27, 100),
        }
    );
    assert_eq!(cost.total, euros(6075, 10000));
}

#[test]
fn computes_each_recipe_once_however_many_paths_lead_to_it_each_nested_line_holds_the_one_cost_of_its_recipe()
 {
    // Ten recipes, each yielding 1 kg and holding 500 g of the next twice; the last holds 1 kg of
    // sugar. Computed once per path, the last would be computed 2^9 times.
    const LEVELS: u128 = 10;
    let half = |level: u128| {
        a_nested_recipe()
            .of(id(level + 1))
            .using(Quantity::of(500, Unit::Gram))
    };
    let recipes: Vec<_> = (0..LEVELS)
        .map(|level| {
            let recipe = a_recipe_to_cost()
                .with_id(id(level))
                .yielding(per_kilogram());
            if level == LEVELS - 1 {
                recipe.with(an_ingredient().of(id(SUGAR)).bought(per_kilogram()))
            } else {
                recipe.with(half(level)).with(half(level))
            }
            .build()
        })
        .collect();

    let costs = costs_of(&recipes, &[sugar().build()]);

    for (level, cost) in costs.iter().enumerate().take(costs.len() - 1) {
        for line in &cost.lines {
            let CostLine::NestedRecipe(line) = line else {
                panic!("the line of level {level} is not a nested recipe");
            };
            assert!(
                Arc::ptr_eq(&line.nested_cost, &costs[level + 1]),
                "the line of level {level} holds another cost than the one of its recipe"
            );
        }
    }
    assert_eq!(costs[0].total, euros(135, 100));
}

#[test]
fn refuses_as_a_fault_naming_the_recipe_recipes_that_hold_one_another_which_recipes_never_reads() {
    let (first, second) = (id(0x0a), id(0x0b));
    let holding = |id: Uuid, held: Uuid| {
        a_recipe_to_cost()
            .with_id(id)
            .yielding(per_kilogram())
            .with(
                a_nested_recipe()
                    .of(held)
                    .using(Quantity::of(500, Unit::Gram)),
            )
            .build()
    };

    let fault = material_costs_of(&[holding(first, second), holding(second, first)], &[])
        .expect_err("recipes that hold one another are a fault");

    assert_eq!(
        fault,
        CostFault::Cycle {
            recipe: RecipeId::from(first)
        }
    );
    assert_eq!(
        fault.to_string(),
        format!(
            "The recipe {first} is costed without a cycle: it holds itself through the recipes it nests."
        )
    );
}

#[test]
fn refuses_as_a_fault_naming_the_recipe_an_article_or_a_nested_recipe_not_given_a_nested_quantity_of_another_dimension_and_a_yield_of_zero()
 {
    let (recipe, base) = (id(0xe1), id(0xe2));
    let base_in_pieces = a_recipe_to_cost()
        .with_id(base)
        .yielding(Quantity::of(8, Unit::Piece))
        .build();
    let holding_the_base = |quantity: Quantity| {
        a_recipe_to_cost()
            .with_id(recipe)
            .with(a_nested_recipe().of(base).using(quantity))
            .build()
    };
    let cases = [
        (
            material_costs_of(
                &[a_recipe_to_cost()
                    .with_id(recipe)
                    .with(an_ingredient().of(id(SUGAR)))
                    .build()],
                &[],
            ),
            format!(
                "The recipe {recipe} is costed without the article {}.",
                id(SUGAR)
            ),
        ),
        (
            material_costs_of(&[holding_the_base(Quantity::of(1, Unit::Piece))], &[]),
            format!("The recipe {recipe} is costed without the recipe {base} it nests."),
        ),
        (
            material_costs_of(
                &[
                    holding_the_base(Quantity::of(500, Unit::Gram)),
                    base_in_pieces,
                ],
                &[],
            ),
            format!(
                "The recipe {recipe} is costed without a quantity of the dimension of the yield of {base}."
            ),
        ),
        (
            material_costs_of(
                &[a_recipe_to_cost()
                    .with_id(recipe)
                    .yielding(Quantity::of(0, Unit::Piece))
                    .build()],
                &[],
            ),
            format!("The recipe {recipe} is costed without a yield above zero."),
        ),
    ];

    for (costs, message) in cases {
        let fault = costs.expect_err(&message);
        assert_eq!(fault.to_string(), message);
    }
}

// The reference cases of the example data, computed by hand
// (src-tauri/crates/example-data/reference-cases.md).

const CENTS_IN_A_EURO: i32 = 100;

fn id_of_recipe(name: &str) -> RecipeId {
    let recipe = example_data()
        .recipes
        .into_iter()
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("The example data set has no recipe {name}."));
    RecipeId::from(recipe.id)
}

fn case_of(name: &str) -> ReferenceCase {
    reference_cases()
        .into_iter()
        .find(|reference| reference.recipe == name)
        .unwrap_or_else(|| panic!("The example data set has no reference case of {name}."))
}

/// An amount as a French screen shows it, such as `0,77 €`.
fn shown(amount: &Amount) -> String {
    let cents = amount.rounded_to_cents();
    let hundred = comptoir_kernel::BigInt::from(CENTS_IN_A_EURO);
    format!("{},{:0>2} €", &cents / &hundred, &cents % &hundred)
}

/// The cost of the recipe named, among the costs of the recipes of a set.
fn cost_named(name: &str, costs: &[Arc<MaterialCost>]) -> Arc<MaterialCost> {
    let id = id_of_recipe(name);
    costs
        .iter()
        .find(|cost| cost.recipe_id == id)
        .cloned()
        .unwrap_or_else(|| panic!("The example data set has no cost of {name}."))
}

fn costs_of_the_set(set: &ExampleSetToCost) -> Vec<Arc<MaterialCost>> {
    costs_of(&set.recipes, &set.articles)
}

/// Holds that a cost has the lines, the total and the cost per unit its reference case writes.
#[track_caller]
fn assert_as_written(cost: &MaterialCost, reference: &ReferenceCase) {
    let recipe = &reference.recipe;
    assert_eq!(
        cost.lines.len(),
        reference.lines.len(),
        "the lines of {recipe}"
    );
    for (line, written) in cost.lines.iter().zip(&reference.lines) {
        assert_costs_as_written(line, written);
    }
    assert_eq!(cost.total, reference.total, "the total of {recipe}");
    assert_eq!(
        cost.per_unit.unit(),
        reference.per_unit.unit,
        "the unit of the cost per unit of {recipe}"
    );
    assert_eq!(
        cost.per_unit.amount().rounded_to_cents(),
        reference.per_unit.amount.rounded_to_cents(),
        "the cost per unit of {recipe}"
    );
}

#[test]
fn cpt_08_1_knows_every_recipe_of_the_example_data_by_a_reference_case() {
    let mut cases: Vec<String> = reference_cases()
        .into_iter()
        .map(|reference| reference.recipe)
        .collect();
    let mut recipes: Vec<String> = example_data()
        .recipes
        .into_iter()
        .map(|recipe| recipe.name.to_string())
        .collect();
    cases.sort();
    recipes.sort();

    assert_eq!(cases, recipes);
}

#[test]
fn cpt_08_1_ac1_to_ac3_costs_each_recipe_of_the_example_data_as_its_reference_case_writes_it_each_line_the_total_and_the_cost_per_unit()
 {
    let costs = costs_of_the_set(&example_set_to_cost(None));

    for reference in reference_cases() {
        assert_as_written(&cost_named(&reference.recipe, &costs), &reference);
    }
}

/// For each line of a cost: whether it is a nested recipe, and whether it is priced.
fn kinds_of(cost: &MaterialCost) -> Vec<(bool, bool)> {
    cost.lines
        .iter()
        .map(|line| {
            (
                matches!(line, CostLine::NestedRecipe(_)),
                line.line_cost().is_ok(),
            )
        })
        .collect()
}

#[test]
fn cpt_08_1_ac1_and_cpt_14_9_ac1_costs_the_tart_three_recipes_and_two_ingredients_each_priced_9_5976_euros_for_the_batch_and_0_80_euros_per_piece()
 {
    // Since CPT-14.9 the citron vert has an offer, 2,00 € / kg: the tart is complete.
    let tart = cost_named(
        "Tartelette citron meringuée",
        &costs_of_the_set(&example_set_to_cost(None)),
    );

    // (a nested recipe, priced) for each line.
    assert_eq!(
        kinds_of(&tart),
        [
            (true, true),
            (true, true),
            (true, true),
            (false, true),
            (false, true)
        ]
    );
    assert_eq!(tart.total, Amount::of_euros(Ratio::of(95_976, 10_000)));
    assert_eq!(shown(&tart.total), "9,60 €");
    assert_eq!(tart.per_unit.unit(), Unit::Piece);
    assert_eq!(shown(tart.per_unit.amount()), "0,80 €");
}

#[test]
fn cpt_08_1_ac1_and_cpt_14_9_ac4_costs_the_entremets_with_its_puree_de_framboise_without_a_price_at_least_18_80_euros_for_the_batch_and_9_40_euros_per_piece()
 {
    // The entremets has taken the role of the tart as the recipe whose cost is incomplete.
    let entremets = cost_named(
        "Entremets framboise pistache",
        &costs_of_the_set(&example_set_to_cost(None)),
    );

    let unpriced: Vec<&str> = entremets
        .missing
        .iter()
        .map(|missing| missing.article.name.as_str())
        .collect();
    assert_eq!(unpriced, ["Purée de framboise"]);
    let kinds = kinds_of(&entremets);
    assert_eq!(
        kinds.iter().filter(|(_, priced)| !priced).count(),
        1,
        "{kinds:?}"
    );
    assert_eq!(kinds.last(), Some(&(false, false)));
    assert_eq!(shown(&entremets.total), "18,80 €");
    assert_eq!(entremets.per_unit.unit(), Unit::Piece);
    assert_eq!(shown(entremets.per_unit.amount()), "9,40 €");
}

#[test]
fn cpt_08_1_ac2_costs_the_tart_from_the_recipes_nested_in_it_three_deep_alone_as_the_expanded_read_gives_them_the_tart_first()
 {
    let set = example_set_to_cost(None);
    let expanded = [
        "Tartelette citron meringuée",
        "Crème citron",
        "Pâte sucrée",
        "Meringue italienne",
        "Crème pâtissière vanille",
    ];
    let recipes: Vec<_> = expanded
        .iter()
        .map(|name| {
            let id = id_of_recipe(name);
            set.recipes
                .iter()
                .find(|recipe| recipe.id == id)
                .cloned()
                .unwrap_or_else(|| panic!("The example data set has no recipe {name}."))
        })
        .collect();

    let costs = costs_of(&recipes, &set.articles);

    assert_eq!(costs.len(), expanded.len());
    for (cost, name) in costs.iter().zip(expanded) {
        assert_as_written(cost, &case_of(name));
    }
}

#[test]
fn cpt_08_1_ac5_uses_the_newer_of_the_prices_of_an_offer_and_the_cost_differs_from_the_one_at_the_older_price_by_the_quantity_bought_times_the_difference()
 {
    // The butter of the preferred offer is 9,10 € / kg from 2 October and 9,40 € / kg from
    // 12 November; it was 8,95 € / kg from 4 September. The pâte sucrée buys 450 g of it.
    let older_day =
        CalendarDay::parse("2026-11-11").unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let at_the_older = cost_named(
        "Pâte sucrée",
        &costs_of_the_set(&example_set_to_cost(Some(older_day))),
    );
    let at_the_newer = cost_named("Pâte sucrée", &costs_of_the_set(&example_set_to_cost(None)));

    assert_eq!(
        priced(&at_the_older.lines[0]).unit_price,
        unit_price(euros(910, 100), &per_kilogram())
    );
    assert_eq!(
        priced(&at_the_newer.lines[0]).unit_price,
        unit_price(euros(940, 100), &per_kilogram())
    );
    // 0,45 kg × (9,40 € - 9,10 €) = 0,135 €.
    assert_eq!(
        at_the_newer.total.minus(&at_the_older.total),
        euros(30, 100).times(&Ratio::of(45, 100))
    );
}
