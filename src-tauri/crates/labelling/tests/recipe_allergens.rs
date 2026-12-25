//! A recipe's allergens drawn from its components at any depth (CPT-26.5 AC1 to AC4 and AC5's
//! first half), through `read_recipe_allergens`, on the compositions and the facts of the articles
//! in memory holding the example data, against the fifth part of `reference-cases.md`. The
//! example data types the allergens of its articles on 30 November 2026, the day its components
//! are given as changed here. Every recipe, article and figure is an example of a fictional
//! pastry shop.

mod the_set;

use std::convert::Infallible;

use comptoir_example_data::{article_id, example_data, label_cases, recipe_id};
use comptoir_labelling::testing::at_once;
use comptoir_labelling::{
    Allergen, ArticleAllergens, ArticleFacts, Cereal, RecipeAllergens, TypedAllergens,
    read_recipe_allergens,
};
use the_set::{TheSet, day, recipe_in_memory, the_day_of_the_set};
use uuid::Uuid;

impl TheSet {
    fn read(&self, recipe: Uuid) -> Option<RecipeAllergens> {
        let read: Result<_, Infallible> =
            at_once(read_recipe_allergens(self.ports(), recipe.into()));
        read.unwrap_or_else(|never| match never {})
    }

    fn allergens_of(&self, recipe: Uuid) -> RecipeAllergens {
        self.read(recipe)
            .unwrap_or_else(|| panic!("a recipe of the set"))
    }
}

fn contained(allergens: &RecipeAllergens) -> Vec<(String, String)> {
    (allergens.contained.iter())
        .map(|contained| {
            (
                contained.allergen.named(),
                contained.brought_by.written.clone(),
            )
        })
        .collect()
}

fn traces(allergens: &RecipeAllergens) -> Vec<(&'static str, String)> {
    (allergens.traces.iter())
        .map(|trace| (trace.allergen.name(), trace.brought_by.written.clone()))
        .collect()
}

fn names(allergens: &[Allergen]) -> Vec<&'static str> {
    allergens.iter().map(|allergen| allergen.name()).collect()
}

fn to_complete(allergens: &RecipeAllergens) -> Vec<&str> {
    (allergens.to_complete.iter())
        .map(|article| article.name.as_str())
        .collect()
}

fn pairs(lines: &[(&str, &str)]) -> Vec<(String, String)> {
    (lines.iter())
        .map(|(named, brought_by)| (named.to_string(), brought_by.to_string()))
        .collect()
}

#[test]
fn cpt_26_5_ac1_the_tartelette_contains_gluten_of_blé_œufs_and_lait_each_brought_by_its_components_and_carried_by_its_articles()
 {
    let tartelette = TheSet::new().allergens_of(recipe_id::TARTELETTE);

    assert_eq!(
        contained(&tartelette),
        pairs(&[
            ("Gluten (blé)", "Crème citron, pâte sucrée, par farine T55"),
            (
                "Œufs",
                "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides"
            ),
            (
                "Lait",
                "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %"
            ),
        ])
    );
    assert_eq!(tartelette.contained.len(), 3, "3 of 14");
    let gluten = &tartelette.contained[0];
    assert_eq!(gluten.allergen.cereals, [Cereal::Wheat]);
    assert_eq!(
        (gluten.brought_by.articles.iter())
            .map(|article| uuid::Uuid::from(article.article))
            .collect::<Vec<_>>(),
        [article_id::FARINE]
    );
    assert!(tartelette.traces.is_empty());
}

/// CPT-26.10: what brings an allergen as the poster prints it, the components without the articles
/// after "par"; the articles alone when only the recipe's own ingredients bring it, the cookie's
/// trace of fruits à coque included.
#[test]
fn cpt_26_10_what_brings_an_allergen_on_the_poster_names_the_components_without_the_articles() {
    let set = TheSet::new();
    let components = |allergens: &RecipeAllergens| -> Vec<String> {
        (allergens.contained.iter())
            .map(|contained| contained.brought_by.components_written.clone())
            .chain(
                (allergens.traces.iter()).map(|trace| trace.brought_by.components_written.clone()),
            )
            .collect()
    };

    assert_eq!(
        components(&set.allergens_of(recipe_id::TARTELETTE)),
        [
            "Crème citron, pâte sucrée",
            "Crème citron, pâte sucrée, meringue italienne",
            "Crème citron, pâte sucrée, beurre doux 82 % pour les moules",
        ]
    );
    assert_eq!(
        components(&set.allergens_of(recipe_id::COOKIE)),
        [
            "Farine T55",
            "Oeufs entiers liquides",
            "Chocolat noir 64 %",
            "Beurre doux 82 %, chocolat noir 64 %",
            "Chocolat noir 64 %",
        ]
    );
}

#[test]
fn cpt_26_5_ac1_the_gluten_of_the_crème_citron_is_reached_through_the_crème_pâtissière_two_levels_below_the_tartelette()
 {
    let set = TheSet::new();
    let tartelette = set.allergens_of(recipe_id::TARTELETTE);
    let creme_citron = set.allergens_of(recipe_id::CREME_CITRON);

    let first = &tartelette.components[0];
    assert_eq!(
        (first.name.as_str(), first.is_a_base),
        ("Crème citron", true)
    );
    assert_eq!(
        first.contained[0].named(),
        "Gluten (blé)",
        "the crème citron holds no farine of its own"
    );
    assert_eq!(
        contained(&creme_citron)[0],
        (
            "Gluten (blé)".to_string(),
            "Crème pâtissière vanille, par farine T55".to_string()
        )
    );
}

#[test]
fn cpt_26_5_ac2_the_tartelette_is_incomplete_by_its_citron_vert_and_does_not_contain_eleven_under_reserve()
 {
    let tartelette = TheSet::new().allergens_of(recipe_id::TARTELETTE);

    assert_eq!(to_complete(&tartelette), ["Citron vert"]);
    assert!(!tartelette.is_complete());
    assert_eq!(
        names(&tartelette.not_contained),
        [
            "Crustacés",
            "Poissons",
            "Arachides",
            "Soja",
            "Fruits à coque",
            "Céleri",
            "Moutarde",
            "Sésame",
            "Sulfites",
            "Lupin",
            "Mollusques"
        ]
    );
    assert_eq!(
        tartelette.reservation().as_deref(),
        Some("sous réserve de Citron vert")
    );
}

#[test]
fn cpt_26_5_ac2_each_component_of_the_tartelette_gives_its_own_allergens_the_citron_vert_not_typed()
{
    let tartelette = TheSet::new().allergens_of(recipe_id::TARTELETTE);

    let given: Vec<(&str, Option<&str>, Vec<String>, bool)> = (tartelette.components.iter())
        .map(|component| {
            (
                component.name.as_str(),
                component.note.as_deref(),
                (component.contained.iter())
                    .map(|allergen| allergen.named())
                    .collect(),
                component.is_complete(),
            )
        })
        .collect();
    let named = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        given,
        [
            (
                "Crème citron",
                None,
                named(&["Gluten (blé)", "Œufs", "Lait"]),
                true
            ),
            (
                "Pâte sucrée",
                None,
                named(&["Gluten (blé)", "Œufs", "Lait"]),
                true
            ),
            ("Meringue italienne", None, named(&["Œufs"]), true),
            (
                "Beurre doux 82 %",
                Some("pour les moules"),
                named(&["Lait"]),
                true
            ),
            ("Citron vert", Some("zestes"), named(&[]), false),
        ]
    );
    let citron_vert = &tartelette.components[4];
    assert_eq!(
        (citron_vert.to_complete.iter())
            .map(|article| article.name.as_str())
            .collect::<Vec<_>>(),
        ["Citron vert"]
    );
}

#[test]
fn cpt_26_5_ac3_the_cookie_contains_four_may_contain_fruits_à_coque_by_its_chocolate_and_does_not_contain_nine()
 {
    let cookie = TheSet::new().allergens_of(recipe_id::COOKIE);

    assert_eq!(
        contained(&cookie),
        pairs(&[
            ("Gluten (blé)", "Farine T55"),
            ("Œufs", "Oeufs entiers liquides"),
            ("Soja", "Chocolat noir 64 %"),
            ("Lait", "Beurre doux 82 %, chocolat noir 64 %"),
        ])
    );
    assert_eq!(
        traces(&cookie),
        [("Fruits à coque", "Chocolat noir 64 %".to_string())]
    );
    assert!(cookie.is_complete());
    assert_eq!(cookie.reservation(), None);
    assert_eq!(cookie.not_contained.len(), 9);
    assert!(!cookie.not_contained.contains(&Allergen::Nuts));
}

#[test]
fn cpt_26_5_ac3_a_trace_the_recipe_contains_through_another_article_stays_contained_and_is_no_trace()
 {
    // The chocolat noir 64 % given lait as a trace in the place of contained (an example):
    // the butter still brings it.
    let set = TheSet::new();
    let facts = ArticleFacts {
        article: article_id::CHOCOLAT.into(),
        allergens: ArticleAllergens::Typed(TypedAllergens {
            contained: [Allergen::Soybeans].into(),
            traces: [Allergen::Milk, Allergen::Nuts].into(),
            ..TypedAllergens::default()
        }),
        allergens_changed_on: Some(the_day_of_the_set()),
        ..set.facts_of(article_id::CHOCOLAT)
    };
    let set = set.with(facts);
    let cookie = set.allergens_of(recipe_id::COOKIE);

    assert_eq!(
        contained(&cookie)[3],
        ("Lait".to_string(), "Beurre doux 82 %".to_string())
    );
    assert_eq!(
        traces(&cookie),
        [("Fruits à coque", "Chocolat noir 64 %".to_string())]
    );
    assert_eq!(cookie.not_contained.len(), 9);
}

#[test]
fn cpt_26_5_ac4_the_lait_entier_on_demand_of_the_thé_vert_sencha_brings_its_lait_said_sur_demande()
{
    let the = TheSet::new().allergens_of(recipe_id::THE_VERT_SENCHA);

    assert_eq!(
        contained(&the),
        pairs(&[("Lait", "Sur demande, par lait entier")])
    );
    let lait_entier = (the.components.iter())
        .find(|component| component.on_demand)
        .unwrap_or_else(|| panic!("the tea holds its milk on demand"));
    assert_eq!(lait_entier.name, "Lait entier");
    assert_eq!(names(&lait_entier.traces), Vec::<&str>::new());
    assert_eq!(the.not_contained.len(), 13);
}

#[test]
fn cpt_26_5_ac5_the_citron_vert_typed_with_none_on_2_december_2026_completes_the_tartelette_up_to_that_day()
 {
    let before = TheSet::new().allergens_of(recipe_id::TARTELETTE);
    let set = TheSet::new();
    let facts = ArticleFacts {
        article: article_id::CITRON_VERT.into(),
        allergens: ArticleAllergens::none(),
        allergens_changed_on: Some(day("2026-12-02")),
        ..set.facts_of(article_id::CITRON_VERT)
    };
    let set = set.with(facts);
    let tartelette = set.allergens_of(recipe_id::TARTELETTE);

    assert_eq!(
        before.up_to_date().as_deref(),
        Some("à jour du 30 nov. 2026")
    );
    assert!(tartelette.is_complete());
    assert_eq!(tartelette.reservation(), None);
    assert_eq!(tartelette.day, Some(day("2026-12-02")));
    assert_eq!(
        tartelette.up_to_date().as_deref(),
        Some("à jour du 2 déc. 2026")
    );
    assert_eq!(tartelette.not_contained.len(), 11);
    assert_eq!(contained(&tartelette), contained(&before));
}

#[test]
fn cpt_26_5_the_day_is_the_latest_change_of_the_components_of_the_recipe_and_of_its_bases_at_any_depth()
 {
    let data = example_data();
    // The crème pâtissière vanille, two levels below the tartelette, changed on 1 December 2026.
    let set = TheSet::new().with_recipe(recipe_in_memory(
        &data,
        recipe_id::CREME_PATISSIERE,
        day("2026-12-01"),
    ));

    assert_eq!(
        set.allergens_of(recipe_id::TARTELETTE)
            .up_to_date()
            .as_deref(),
        Some("à jour du 1er déc. 2026")
    );
    assert_eq!(
        set.allergens_of(recipe_id::COOKIE).up_to_date().as_deref(),
        Some("à jour du 30 nov. 2026"),
        "the cookie holds no crème pâtissière"
    );
}

#[test]
fn cpt_26_5_the_reservation_elides_de_before_a_vowel_and_joins_several_articles_to_complete() {
    let set = TheSet::new();
    let facts = ArticleFacts {
        article: article_id::OEUFS.into(),
        allergens: ArticleAllergens::NotTyped,
        allergens_changed_on: None,
        ..set.facts_of(article_id::OEUFS)
    };
    let set = set.with(facts);
    let tartelette = set.allergens_of(recipe_id::TARTELETTE);

    assert_eq!(
        tartelette.reservation().as_deref(),
        Some("sous réserve d'Oeufs entiers liquides et Citron vert")
    );
}

#[test]
fn cpt_26_5_a_recipe_the_station_does_not_have_has_no_allergens() {
    assert_eq!(TheSet::new().read(Uuid::from_u128(0x0bad)), None);
}

#[test]
fn cpt_26_5_ac1_to_ac4_each_recipe_of_the_set_draws_the_allergens_the_traces_and_what_is_to_complete_of_its_case()
 {
    let set = TheSet::new();
    for case in label_cases() {
        let recipe = (set.data.recipes.iter())
            .find(|recipe| recipe.name == case.recipe)
            .unwrap_or_else(|| panic!("{} is a recipe of the set", case.recipe));
        let allergens = set.allergens_of(recipe.id);
        let name = &case.recipe;

        assert_eq!(
            u32::try_from(allergens.contained.len()).ok(),
            Some(case.allergen_count),
            "{name}"
        );
        assert_eq!(
            (allergens.contained.iter())
                .map(|contained| (
                    contained.allergen.allergen.name().to_string(),
                    contained.brought_by.written.clone()
                ))
                .collect::<Vec<_>>(),
            (case.allergens.iter())
                .map(|line| (line.allergen.clone(), line.brought_by.clone()))
                .collect::<Vec<_>>(),
            "{name}"
        );
        assert_eq!(
            (allergens.traces.iter())
                .map(|trace| (
                    trace.allergen.name().to_string(),
                    trace.brought_by.written.clone()
                ))
                .collect::<Vec<_>>(),
            (case.traces.iter())
                .map(|line| (line.allergen.clone(), line.brought_by.clone()))
                .collect::<Vec<_>>(),
            "{name}"
        );
        assert_eq!(to_complete(&allergens), case.to_complete, "{name}");
    }
}
