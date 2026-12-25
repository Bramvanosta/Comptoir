//! A recipe's list of ingredients drawn from its components at any depth (CPT-26.8 AC1 to AC5),
//! through `read_ingredients_list`, on the compositions and the facts of the articles in memory
//! holding the example data, against the fifth part of `reference-cases.md`. Every recipe,
//! article and figure is an example of a fictional pastry shop.

mod the_set;

use std::convert::Infallible;

use comptoir_example_data::{LabelCase, ListPart, article_id, label_cases, recipe_id};
use comptoir_kernel::{Quantity, Unit};
use comptoir_labelling::testing::{ComponentInMemory, HeldInMemory, RecipeInMemory, at_once};
use comptoir_labelling::{
    ArticleAllergens, ArticleFacts, IngredientPart, IngredientsList, Run, read_ingredients_list,
};
use the_set::{TheSet, the_day_of_the_set};
use uuid::Uuid;

impl TheSet {
    fn read_list(&self, recipe: Uuid) -> Option<IngredientsList> {
        let read: Result<_, Infallible> =
            at_once(read_ingredients_list(self.ports(), recipe.into()));
        read.unwrap_or_else(|never| match never {})
    }

    fn list_of(&self, recipe: Uuid) -> IngredientsList {
        self.read_list(recipe)
            .unwrap_or_else(|| panic!("a recipe of the set"))
    }
}

/// Runs as the cases write them, the bold between double asterisks.
fn with_asterisks(runs: &[Run]) -> String {
    (runs.iter())
        .map(|run| match run.bold {
            true => format!("**{}**", run.text),
            false => run.text.clone(),
        })
        .collect()
}

fn written(list: &IngredientsList) -> String {
    with_asterisks(&list.runs)
}

fn to_complete(list: &IngredientsList) -> Vec<&str> {
    (list.to_complete.iter())
        .map(|article| article.name.as_str())
        .collect()
}

fn without_weight(list: &IngredientsList) -> Vec<&str> {
    (list.without_weight.iter())
        .map(|part| part.name.as_str())
        .collect()
}

#[test]
fn cpt_26_8_ac1_the_tartelette_lists_its_bases_with_their_own_parts_in_brackets_at_any_depth() {
    let tartelette = TheSet::new().list_of(recipe_id::TARTELETTE);

    assert_eq!(
        written(&tartelette),
        "crème citron (jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, \
         sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, **beurre**, sucre, \
         **œufs**), meringue italienne (sucre, **œufs**), citron vert, **beurre**"
    );
    assert_eq!(
        tartelette.written(),
        "crème citron (jus de citron, beurre, sucre, crème pâtissière vanille (œufs, sucre, \
         farine de blé), œufs), pâte sucrée (farine de blé, beurre, sucre, œufs), meringue \
         italienne (sucre, œufs), citron vert, beurre"
    );
    let citron_vert = &tartelette.parts[3];
    assert_eq!(citron_vert.held_as, "Citron vert");
    assert_eq!(citron_vert.weight, Some(Quantity::of(80, Unit::Gram)));
    assert_eq!(to_complete(&tartelette), Vec::<&str>::new());
    assert_eq!(without_weight(&tartelette), Vec::<&str>::new());
}

#[test]
fn cpt_26_8_ac2_the_cookie_lists_the_chocolate_with_its_own_list_and_the_sucre_before_the_œufs_of_equal_weight()
 {
    let cookie = TheSet::new().list_of(recipe_id::COOKIE);

    assert_eq!(
        written(&cookie),
        "farine de **blé**, chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, \
         émulsifiant : lécithine de **soja**, **lait** entier en poudre), **beurre**, sucre, \
         **œufs**"
    );
    let (sucre, oeufs) = (&cookie.parts[3], &cookie.parts[4]);
    assert_eq!(
        (sucre.held_as.as_str(), oeufs.held_as.as_str()),
        ("Sucre semoule", "Oeufs entiers liquides")
    );
    assert_eq!(sucre.weight, oeufs.weight);
    assert_eq!(sucre.weight, Some(Quantity::of(200, Unit::Gram)));
    assert_eq!(to_complete(&cookie), Vec::<&str>::new());
}

#[test]
fn cpt_26_8_ac3_the_chocolate_without_a_name_on_the_label_is_followed_by_its_allergens_in_bold_and_is_to_complete()
 {
    let set = TheSet::new();
    let facts = ArticleFacts {
        label_name: None,
        ..set.facts_of(article_id::CHOCOLAT)
    };
    let cookie = set.with(facts).list_of(recipe_id::COOKIE);

    assert_eq!(
        written(&cookie),
        "farine de **blé**, chocolat noir 64 % (**soja**, **lait**), **beurre**, sucre, **œufs**"
    );
    assert_eq!(
        cookie.parts[1].written_name(),
        "chocolat noir 64 % (soja, lait)"
    );
    assert!(cookie.parts[1].allergens_added);
    assert_eq!(to_complete(&cookie), ["Chocolat noir 64 %"]);
}

#[test]
fn cpt_26_8_ac3_a_name_on_the_label_that_marks_no_word_is_followed_by_its_allergens_too() {
    let set = TheSet::new();
    let facts = ArticleFacts {
        label_name: Some(the_set::label_name("beurre")),
        ..set.facts_of(article_id::BEURRE)
    };
    let pate_sucree = set.with(facts).list_of(recipe_id::PATE_SUCREE);

    assert_eq!(
        written(&pate_sucree),
        "farine de **blé**, beurre (**lait**), sucre, **œufs**"
    );
    assert_eq!(to_complete(&pate_sucree), ["Beurre doux 82 %"]);
}

#[test]
fn cpt_26_8_ac3_gluten_added_in_brackets_is_named_by_its_cereal() {
    let set = TheSet::new();
    let facts = ArticleFacts {
        label_name: None,
        ..set.facts_of(article_id::FARINE)
    };
    let tartelette = set.with(facts).list_of(recipe_id::TARTELETTE);

    assert!(written(&tartelette).contains("pâte sucrée (farine T55 (**blé**), **beurre**"));
    assert_eq!(to_complete(&tartelette), ["Farine T55"]);
}

#[test]
fn cpt_26_8_ac4_the_lait_entier_on_demand_of_the_thé_vert_sencha_is_left_out() {
    let the = TheSet::new().list_of(recipe_id::THE_VERT_SENCHA);

    assert_eq!(written(&the), "sucre, thé vert en vrac");
    assert!(!the.parts.iter().any(|part| part.held_as == "Lait entier"));
}

#[test]
fn cpt_26_8_ac4_a_component_in_pieces_without_a_weight_comes_last_and_is_named() {
    // The citron vert without the weight of its piece (an example): its 1 piece weighs nothing
    // known.
    let set = TheSet::new();
    let facts = ArticleFacts {
        conversions: Vec::new(),
        ..set.facts_of(article_id::CITRON_VERT)
    };
    let tartelette = set.with(facts).list_of(recipe_id::TARTELETTE);

    assert!(
        written(&tartelette)
            .ends_with("meringue italienne (sucre, **œufs**), **beurre**, citron vert")
    );
    let citron_vert = (tartelette.parts.last()).unwrap_or_else(|| panic!("the tart has parts"));
    assert_eq!(citron_vert.weight, None);
    assert_eq!(without_weight(&tartelette), ["Citron vert"]);
}

#[test]
fn cpt_26_8_ac4_a_base_without_a_weight_comes_last_with_its_own_parts() {
    let brunch = TheSet::new().list_of(recipe_id::FORMULE_BRUNCH);

    assert!(written(&brunch).ends_with(", café crème (café en grains, **lait** entier)"));
    assert_eq!(without_weight(&brunch), ["Café crème", "Lait entier"]);
}

#[test]
fn cpt_26_8_ac5_a_name_keeps_its_capital_when_its_second_letter_is_one_and_loses_it_otherwise() {
    // A recipe of the tests (an example): 200 g of an article named "UHT Lait", 100 g of one
    // named "Sucre", neither with a name on the label nor an allergen.
    let (uht, sucre) = (Uuid::from_u128(0x0a01), Uuid::from_u128(0x0a02));
    let recipe = Uuid::from_u128(0x0a00);
    let component = |id: u128, article: Uuid, name: &str, grams: i64| ComponentInMemory {
        id: Uuid::from_u128(id).into(),
        held: HeldInMemory::Article {
            article: article.into(),
            name: name.to_string(),
        },
        note: None,
        quantity: Quantity::of(grams, Unit::Gram),
        on_demand: false,
    };
    let typed_with_none = |article: Uuid| ArticleFacts {
        article: article.into(),
        allergens: ArticleAllergens::none(),
        allergens_changed_on: Some(the_day_of_the_set()),
        values: None,
        conversions: Vec::new(),
        label_name: None,
    };
    let set = TheSet::new()
        .with(typed_with_none(uht))
        .with(typed_with_none(sucre))
        .with_recipe(RecipeInMemory {
            id: recipe.into(),
            name: "Recette exemple".to_string(),
            r#yield: Quantity::of(300, Unit::Gram),
            weight_after_baking: None,
            without_nutrition_values: false,
            components: vec![
                component(0x0a03, sucre, "Sucre", 100),
                component(0x0a04, uht, "UHT Lait", 200),
            ],
            changed_on: Some(the_day_of_the_set()),
        });
    let list = set.list_of(recipe);

    assert_eq!(written(&list), "UHT Lait, sucre");
    assert_eq!(to_complete(&list), Vec::<&str>::new());
}

#[test]
fn cpt_26_8_a_recipe_the_station_does_not_have_has_no_list() {
    assert_eq!(TheSet::new().read_list(Uuid::from_u128(0x0bad)), None);
}

/// The parts of a list as the table of a case gives them: each part's text, the base it is
/// inside and its weight, a base followed by its own parts.
fn parts_as_the_case(parts: &[IngredientPart], within: Option<&str>, table: &mut Vec<ListPart>) {
    for part in parts {
        let name = part.written_name();
        table.push(ListPart {
            part: name.clone(),
            within: within.map(str::to_string),
            weight: part.weight.clone(),
        });
        parts_as_the_case(&part.parts, Some(&name), table);
    }
}

/// The list of a case drawn by the core, and what differs from the case, named.
fn differences_from(case: &LabelCase, list: &IngredientsList) -> Vec<String> {
    let name = &case.recipe;
    let mut differences = Vec::new();
    let core = written(list);
    if core != case.list {
        differences.push(format!("{name}: list {core:?}, expected {:?}", case.list));
    }
    let mut table = Vec::new();
    parts_as_the_case(&list.parts, None, &mut table);
    if table != case.parts {
        differences.push(format!(
            "{name}: parts {table:?}, expected {:?}",
            case.parts
        ));
    }
    differences
}

#[test]
fn cpt_26_8_ac1_to_ac4_each_recipe_of_the_set_draws_the_list_of_its_case() {
    let set = TheSet::new();
    let differences: Vec<String> = (label_cases().iter())
        .flat_map(|case| {
            let recipe = (set.data.recipes.iter())
                .find(|recipe| recipe.name == case.recipe)
                .unwrap_or_else(|| panic!("{} is a recipe of the set", case.recipe));
            differences_from(case, &set.list_of(recipe.id))
        })
        .collect();

    assert_eq!(differences, Vec::<String>::new());
}

#[test]
fn cpt_26_8_the_comparison_with_the_cases_catches_a_changed_word_and_two_parts_swapped() {
    let set = TheSet::new();
    let cases = label_cases();
    let tartelette = (cases.iter())
        .find(|case| case.recipe == "Tartelette citron meringuée")
        .unwrap_or_else(|| panic!("the tartelette has a case"));
    let list = set.list_of(recipe_id::TARTELETTE);
    assert_eq!(differences_from(tartelette, &list), Vec::<String>::new());

    let mut changed = tartelette.clone();
    changed.list = changed.list.replace("**blé**", "blé");
    assert_eq!(differences_from(&changed, &list).len(), 1);
    let mut swapped = tartelette.clone();
    swapped.parts.swap(17, 18);
    assert_eq!(differences_from(&swapped, &list).len(), 1);
    let mut weighed = tartelette.clone();
    weighed.parts[0].weight = Some(Quantity::of(601, Unit::Gram));
    assert_eq!(differences_from(&weighed, &list).len(), 1);
}
