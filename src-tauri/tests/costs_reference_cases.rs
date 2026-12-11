//! The reference cases of the material cost read through the composed ports of the costs: the
//! example data set kept by Purchasing and Recipes in memory, on its today, each recipe's lines,
//! total and cost per unit as `reference-cases.md` writes them by hand. CPT-08.4 proves the same
//! cases on inputs made by the file's own rules; this is the proof through the contexts.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;

use std::sync::Arc;

use comptoir_example_data::{
    ReferenceCase, ReferenceLine, article_id, example_data, offer_id, reference_cases,
};
use comptoir_journal::testing::at_once;
use comptoir_kernel::{Amount, Quantity, Sign};
use comptoir_profitability::{
    ArticleId, ArticlesToCost, CostLine, MaterialCost, MissingItem, MissingItemReason, NamedToCost,
    OfferId, RecipeCostPorts, RecipeId, list_recipe_costs,
};
use costs_support::the_example_set;
use uuid::Uuid;

/// Every cost of the example data set, read through the composed ports on its today.
fn costs_of_the_set() -> Vec<Arc<MaterialCost>> {
    let station = the_example_set().on(&example_data().today.to_string());
    let ports = station.ports();
    let (recipes, articles) = (ports.recipes_to_cost(), ports.articles_to_cost());
    let read = at_once(list_recipe_costs(RecipeCostPorts {
        recipes: &recipes,
        articles: &articles,
    }));
    read.unwrap_or_else(|failure| panic!("the costs of the set: {failure}"))
}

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

fn cost_named(name: &str, costs: &[Arc<MaterialCost>]) -> Arc<MaterialCost> {
    let id = RecipeId::from(id_of_example(name));
    let found = costs.iter().find(|cost| cost.recipe_id == id);
    found
        .cloned()
        .unwrap_or_else(|| panic!("no cost of {name} is read"))
}

/// The name of what a line is a quantity of, an article or a recipe of the example data set.
fn name_of(line: &CostLine) -> String {
    let id: Uuid = match line {
        CostLine::Ingredient(line) => line.component.article_id.into(),
        CostLine::NestedRecipe(line) => line.component.recipe_id.into(),
    };
    let set = example_data();
    let recipes = set.recipes.iter().map(|recipe| (recipe.id, recipe.name));
    let articles = set
        .articles
        .iter()
        .map(|article| (article.id, article.name));
    recipes
        .chain(articles)
        .find_map(|(of, name)| (of == id).then(|| name.to_string()))
        .unwrap_or_else(|| panic!("The example data set has nothing of {id}."))
}

/// Whether two quantities are the same, whatever units of one dimension they are written in.
fn is_same_quantity(first: Option<&Quantity>, second: Option<&Quantity>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => first.compare(second, None) == Ok(Sign::Zero),
        (first, second) => first.is_none() && second.is_none(),
    }
}

/// The figures of a line that differ from those its reference line writes, by their names: the
/// quantity bought, the converted quantity, the unit price and the cost, each compared whatever
/// unit it is written in, since the file writes 2 500 g where the cost converts to 2,5 kg.
fn differences_of(line: &CostLine, reference: &ReferenceLine) -> Vec<&'static str> {
    let bought = match line {
        CostLine::Ingredient(line) => &line.component.quantity_bought,
        CostLine::NestedRecipe(line) => &line.component.quantity,
    };
    let mut differences = Vec::new();
    if !is_same_quantity(Some(bought), Some(&reference.bought)) {
        differences.push("quantity bought");
    }
    let Ok(priced) = line.line_cost() else {
        if reference.cost.is_some() || reference.unit_price.is_some() {
            differences.push("cost (none computed)");
        }
        return differences;
    };
    if !is_same_quantity(priced.converted.as_ref(), reference.converted.as_ref()) {
        differences.push("converted quantity");
    }
    if reference.unit_price.as_ref() != Some(&priced.unit_price) {
        differences.push("unit price");
    }
    if reference.cost.as_ref() != Some(&priced.cost) {
        differences.push("cost");
    }
    differences
}

/// The figures of a cost that differ from those its reference case writes: each line, the total,
/// exact, and the cost per unit, rounded to the cent.
fn differences_from(cost: &MaterialCost, reference: &ReferenceCase) -> Vec<String> {
    let mut differences = Vec::new();
    if cost.lines.len() != reference.lines.len() {
        differences.push(format!(
            "{} lines read, {} written",
            cost.lines.len(),
            reference.lines.len()
        ));
    }
    for (line, written) in cost.lines.iter().zip(&reference.lines) {
        let named = name_of(line);
        if named != written.component {
            differences.push(format!("{named} in the place of {}", written.component));
        }
        for difference in differences_of(line, written) {
            differences.push(format!("{} of {}", difference, written.component));
        }
    }
    if cost.total != reference.total {
        differences.push("the total".to_string());
    }
    if cost.per_unit.unit() != reference.per_unit.unit
        || cost.per_unit.amount().rounded_to_cents() != reference.per_unit.amount.rounded_to_cents()
    {
        differences.push("the cost per unit".to_string());
    }
    differences
}

#[test]
fn cpt_08_5_ac4_reads_each_reference_case_through_purchasing_and_recipes_its_lines_its_exact_total_and_its_cost_per_unit_as_the_file_writes_them()
 {
    let costs = costs_of_the_set();

    let cases = reference_cases();
    assert_eq!(cases.len(), example_data().recipes.len());
    for reference in &cases {
        let cost = cost_named(&reference.recipe, &costs);
        let differences = differences_from(&cost, reference);
        assert!(
            differences.is_empty(),
            "{} differs from reference-cases.md in: {}",
            reference.recipe,
            differences.join(", ")
        );
    }
}

#[test]
fn cpt_08_5_ac4_and_cpt_14_9_ac4_misses_the_puree_de_framboise_without_an_offer_in_the_entremets_that_holds_it_alone()
 {
    // Since CPT-14.9 the citron vert has an offer and the tart is complete: the entremets, with
    // its purée de framboise without an offer, is the recipe whose cost is incomplete.
    let costs = costs_of_the_set();
    let entremets = "Entremets framboise pistache";

    let incomplete: Vec<(RecipeId, Vec<MissingItem>)> = costs
        .iter()
        .filter(|cost| !cost.missing.is_empty())
        .map(|cost| (cost.recipe_id, cost.missing.clone()))
        .collect();

    let entremets_id = RecipeId::from(id_of_example(entremets));
    assert_eq!(
        incomplete,
        vec![(
            entremets_id,
            vec![MissingItem {
                article: NamedToCost {
                    id: id_of_example("Purée de framboise").into(),
                    name: "Purée de framboise".to_string(),
                },
                reason: MissingItemReason::NoOffer,
                paths: vec![vec![NamedToCost {
                    id: entremets_id,
                    name: entremets.to_string(),
                }]],
            }]
        )]
    );
}

#[test]
fn cpt_08_5_ac4_tells_a_cost_apart_from_a_reference_case_that_writes_one_line_otherwise() {
    // The check of AC4 itself: the cream as the file writes it matches, and the same case with
    // one cent more on its first line, its first two lines in each other's place, or one cent more
    // on its total, does not.
    let costs = costs_of_the_set();
    let cream = reference_cases()
        .into_iter()
        .find(|reference| reference.recipe == "Crème pâtissière vanille")
        .expect("the case of the cream");
    let cost = cost_named(&cream.recipe, &costs);
    let a_cent = Amount::of_cents(1);
    let mut one_line_otherwise = cream.clone();
    let first = &mut one_line_otherwise.lines[0];
    first.cost = first.cost.as_ref().map(|cost| cost.plus(&a_cent));
    let mut swapped = cream.clone();
    swapped.lines.swap(0, 1);
    let mut another_total = cream.clone();
    another_total.total = another_total.total.plus(&a_cent);

    assert_eq!(differences_from(&cost, &cream), Vec::<String>::new());
    assert_eq!(
        differences_from(&cost, &one_line_otherwise),
        vec!["cost of Oeufs entiers liquides".to_string()]
    );
    assert!(
        differences_from(&cost, &swapped)
            .contains(&"Oeufs entiers liquides in the place of Sucre semoule".to_string()),
        "{:?}",
        differences_from(&cost, &swapped)
    );
    assert_eq!(
        differences_from(&cost, &another_total),
        vec!["the total".to_string()]
    );
}

#[test]
fn cpt_15_7_each_offer_to_cost_says_whether_it_is_the_preferred_offer_of_its_article() {
    let station = the_example_set().on(&example_data().today.to_string());
    let ports = station.ports();

    let articles = at_once(ports.articles_to_cost().every_article_to_cost())
        .unwrap_or_else(|failure| panic!("the articles of the set: {failure}"));

    let butter = ArticleId::from(article_id::BEURRE);
    let butter = articles
        .iter()
        .find(|article| article.id == butter)
        .expect("the butter");
    let preferred: Vec<(OfferId, bool, bool)> = butter
        .offers
        .iter()
        .map(|offer| (offer.id, offer.is_preferred, offer.is_preferred_in_variant))
        .collect();
    assert_eq!(
        preferred.len(),
        2,
        "the plaque of Laiterie exemple and the carton of Grossiste exemple"
    );
    for (id, is_preferred, is_preferred_in_variant) in preferred {
        assert_eq!(
            is_preferred,
            id == OfferId::from(offer_id::BEURRE_LAITERIE),
            "the plaque alone is preferred"
        );
        assert!(!is_preferred_in_variant, "the butter has no variant");
    }
}
