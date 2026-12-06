//! The use cases of the costs of the recipes, on the recipes and the articles to cost kept in
//! memory: the cases of `recipe-costs.test.ts`, one test each.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::example_data;
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Dimension, Quantity, Refusal, Unit};
use comptoir_profitability::testing::InMemoryCostsToRead;
use comptoir_profitability::{
    ArticleId, ArticleToCost, MissingItem, MissingItemReason, NamedToCost, NoUnitPriceReason,
    ReadRecipeCostOutcome, RecipeId, RecipeToCost, list_recipe_costs, read_recipe_cost,
};
use support::example_set::example_set_to_cost;
use support::{
    a_nested_recipe, a_recipe_to_cost, an_article_to_cost, an_ingredient, euros, id, line_of,
    per_kilogram, unit_price,
};
use uuid::Uuid;

// Examples: the recipes and articles of a fictional pastry shop, and the example data set.
const SUGAR: (u128, &str) = (0xc1, "Sucre exemple");
const VANILLA: (u128, &str) = (0xc2, "Vanille exemple");
const TART: (u128, &str) = (0xe1, "Tarte exemple");
const CREAM: (u128, &str) = (0xe2, "Crème exemple");
const CUSTARD: (u128, &str) = (0xe3, "Crème pâtissière exemple");
const NO_RECIPE: u128 = 0xe9;

fn half_a_kilogram() -> Quantity {
    Quantity::of(500, Unit::Gram)
}

fn sugar() -> ArticleToCost {
    an_article_to_cost()
        .with_id(id(SUGAR.0))
        .named(SUGAR.1)
        .priced_at(unit_price(euros(2, 1), &per_kilogram()))
        .build()
}

fn vanilla() -> ArticleToCost {
    an_article_to_cost()
        .with_id(id(VANILLA.0))
        .named(VANILLA.1)
        .not_priced(NoUnitPriceReason::NoOffer)
        .build()
}

fn recipe_named((last, name): (u128, &str)) -> support::RecipeToCostBuilder {
    a_recipe_to_cost()
        .with_id(id(last))
        .named(name)
        .yielding(per_kilogram())
}

fn ingredient_of((last, _): (u128, &str), quantity: Quantity) -> support::IngredientBuilder {
    an_ingredient()
        .with_id(line_of(id(last)))
        .of(id(last))
        .bought(quantity)
}

fn nested((last, _): (u128, &str)) -> support::NestedRecipeBuilder {
    a_nested_recipe()
        .with_id(line_of(id(last)))
        .of(id(last))
        .using(half_a_kilogram())
}

fn recipe_id((last, _): (u128, &str)) -> RecipeId {
    RecipeId::from(id(last))
}

fn named_recipe((last, name): (u128, &str)) -> NamedToCost<RecipeId> {
    NamedToCost {
        id: RecipeId::from(id(last)),
        name: name.to_string(),
    }
}

fn named_article((last, name): (u128, &str)) -> NamedToCost<ArticleId> {
    NamedToCost {
        id: ArticleId::from(id(last)),
        name: name.to_string(),
    }
}

/// A tart that holds a cream, which holds a custard of vanilla without a price.
fn nested_three_deep() -> InMemoryCostsToRead {
    InMemoryCostsToRead::holding(
        vec![
            recipe_named(TART)
                .with(ingredient_of(SUGAR, half_a_kilogram()))
                .with(nested(CREAM))
                .build(),
            recipe_named(CREAM)
                .with(ingredient_of(SUGAR, half_a_kilogram()))
                .with(nested(CUSTARD))
                .build(),
            recipe_named(CUSTARD)
                .with(ingredient_of(VANILLA, half_a_kilogram()))
                .build(),
        ],
        vec![sugar(), vanilla()],
    )
}

fn vanilla_through(path: &[(u128, &str)]) -> MissingItem {
    MissingItem {
        article: named_article(VANILLA),
        reason: MissingItemReason::NoOffer,
        paths: vec![path.iter().copied().map(named_recipe).collect()],
    }
}

/// The identifier of a recipe or an article of the example data set, by its name.
fn id_of_example(name: &str) -> Uuid {
    let set = example_data();
    let recipes = set.recipes.iter().map(|recipe| (recipe.name, recipe.id));
    let articles = set
        .articles
        .iter()
        .map(|article| (article.name, article.id));
    recipes
        .chain(articles)
        .find_map(|(named, id)| (named == name).then_some(id))
        .unwrap_or_else(|| panic!("The example data set has no {name}."))
}

fn the_example_set() -> InMemoryCostsToRead {
    let set = example_set_to_cost(None);
    InMemoryCostsToRead::holding(set.recipes, set.articles)
}

#[test]
fn cpt_08_2_ac1_reads_the_cost_of_the_entremets_of_the_example_data_the_puree_de_framboise_without_an_offer_left_out_of_the_total_and_named_with_its_reason()
 {
    // Since CPT-14.9 the tart is complete: the entremets has taken its role.
    let kept = the_example_set();
    let entremets = "Entremets framboise pistache";
    let entremets_id = RecipeId::from(id_of_example(entremets));

    let read = at_once(read_recipe_cost(kept.ports(), entremets_id));

    let cost = read
        .expect("in memory, nothing fails")
        .expect("the entremets is found");
    assert_eq!(cost.recipe_id, entremets_id);
    assert_eq!(
        cost.missing,
        vec![MissingItem {
            article: NamedToCost {
                id: ArticleId::from(id_of_example("Purée de framboise")),
                name: "Purée de framboise".to_string(),
            },
            reason: MissingItemReason::NoOffer,
            paths: vec![vec![NamedToCost {
                id: entremets_id,
                name: entremets.to_string(),
            }]],
        }]
    );
    assert_eq!(cost.total.rounded_to_cents().to_string(), "1880");
}

#[test]
fn cpt_08_2_ac2_reads_a_recipe_that_holds_an_incomplete_one_as_incomplete_each_path_from_the_recipe_read_alone_and_among_every_recipe()
 {
    let kept = nested_three_deep();

    let tart = at_once(read_recipe_cost(kept.ports(), recipe_id(TART)));
    let cream = at_once(read_recipe_cost(kept.ports(), recipe_id(CREAM)));
    let every = at_once(list_recipe_costs(kept.ports())).expect("in memory, nothing fails");

    let tart = tart.expect("nothing fails").expect("the tart is found");
    assert_eq!(tart.recipe_id, recipe_id(TART));
    assert_eq!(tart.missing, vec![vanilla_through(&[TART, CREAM, CUSTARD])]);
    let cream = cream.expect("nothing fails").expect("the cream is found");
    assert_eq!(cream.recipe_id, recipe_id(CREAM));
    assert_eq!(cream.missing, vec![vanilla_through(&[CREAM, CUSTARD])]);
    let read: Vec<(RecipeId, Vec<MissingItem>)> = every
        .iter()
        .map(|cost| (cost.recipe_id, cost.missing.clone()))
        .collect();
    assert_eq!(
        read,
        vec![
            (
                recipe_id(TART),
                vec![vanilla_through(&[TART, CREAM, CUSTARD])]
            ),
            (recipe_id(CREAM), vec![vanilla_through(&[CREAM, CUSTARD])]),
            (recipe_id(CUSTARD), vec![vanilla_through(&[CUSTARD])]),
        ]
    );
}

#[test]
fn cpt_08_2_ac3_reads_the_missing_conversion_of_a_quantity_in_pieces_of_an_article_without_the_weight_of_a_piece_apart_from_a_missing_price()
 {
    let kept = InMemoryCostsToRead::holding(
        vec![
            recipe_named(TART)
                .with(ingredient_of(SUGAR, Quantity::of(2, Unit::Piece)))
                .with(ingredient_of(VANILLA, half_a_kilogram()))
                .build(),
        ],
        vec![sugar(), vanilla()],
    );

    let read = at_once(read_recipe_cost(kept.ports(), recipe_id(TART)));

    let cost = read.expect("nothing fails").expect("the tart is found");
    assert_eq!(
        cost.missing,
        vec![
            MissingItem {
                article: named_article(SUGAR),
                reason: MissingItemReason::QuantityDoesNotConvert {
                    from: Dimension::Piece,
                    to: Dimension::Mass,
                },
                paths: vec![vec![named_recipe(TART)]],
            },
            MissingItem {
                article: named_article(VANILLA),
                reason: MissingItemReason::NoOffer,
                paths: vec![vec![named_recipe(TART)]],
            },
        ]
    );
}

#[test]
fn cpt_08_2_ac4_reads_every_recipe_of_the_example_data_none_incomplete_but_the_entremets() {
    let kept = the_example_set();

    let every = at_once(list_recipe_costs(kept.ports())).expect("in memory, nothing fails");

    let read: Vec<Uuid> = every.iter().map(|cost| cost.recipe_id.into()).collect();
    let set: Vec<Uuid> = example_data().recipes.iter().map(|r| r.id).collect();
    assert_eq!(read, set);
    let incomplete: Vec<Uuid> = every
        .iter()
        .filter(|cost| !cost.missing.is_empty())
        .map(|cost| cost.recipe_id.into())
        .collect();
    assert_eq!(
        incomplete,
        vec![id_of_example("Entremets framboise pistache")]
    );
}

#[test]
fn refuses_the_cost_of_a_recipe_no_recipe_has_as_a_value() {
    let no_recipe = RecipeId::from(id(NO_RECIPE));

    let read = at_once(read_recipe_cost(nested_three_deep().ports(), no_recipe));

    assert_eq!(
        read.expect("in memory, nothing fails"),
        Err(Refusal {
            outcome: ReadRecipeCostOutcome::UnknownRecipe,
            message: format!("no recipe has the identifier {}", id(NO_RECIPE)),
        })
    );
}

#[test]
fn reads_the_recipe_asked_whatever_the_place_its_port_gives_it_among_those_below_it() {
    // The port gives the custard first, then the cream, then the tart: the cost read is the
    // tart's, never the first given.
    let kept = nested_three_deep();
    let recipes: Vec<RecipeToCost> = at_once(
        comptoir_profitability::RecipesToCost::recipe_to_cost_with_every_recipe_below(
            &kept,
            recipe_id(TART),
        ),
    )
    .expect("nothing fails")
    .expect("the tart is found");
    assert_ne!(recipes[0].id, recipe_id(TART));

    let tart = at_once(read_recipe_cost(kept.ports(), recipe_id(TART)));

    let tart = tart.expect("nothing fails").expect("the tart is found");
    assert_eq!(tart.recipe_id, recipe_id(TART));
}
