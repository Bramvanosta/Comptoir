//! A recipe's nutrition values drawn from its components at any depth (CPT-26.6 AC1 to AC4),
//! through `read_recipe_values`, on the compositions and the facts of the articles in memory
//! holding the example data, against the fifth part of `reference-cases.md`. Every recipe,
//! article and figure is an example of a fictional pastry shop.

mod the_set;

use std::convert::Infallible;

use comptoir_example_data::{
    Counted as CaseCounted, LabelCase, Nutrients, Per, WrittenValues as CaseWritten, article_id,
    example_data, label_cases, recipe_id,
};
use comptoir_kernel::{Quantity, Ratio, Unit};
use comptoir_labelling::testing::at_once;
use comptoir_labelling::{
    ArticleFacts, ComponentValues, Counted, CountedForNothing, DrawnValues, NutritionValues,
    PerHundredGrams, RecipeValues, WrittenValues, read_recipe_values,
};
use the_set::{TheSet, recipe_in_memory, the_day_of_the_set};
use uuid::Uuid;

impl TheSet {
    fn read_values(&self, recipe: Uuid) -> Option<RecipeValues> {
        let read: Result<_, Infallible> = at_once(read_recipe_values(self.ports(), recipe.into()));
        read.unwrap_or_else(|never| match never {})
    }

    fn values_of(&self, recipe: Uuid) -> RecipeValues {
        self.read_values(recipe)
            .unwrap_or_else(|| panic!("a recipe of the set"))
    }

    fn drawn_of(&self, recipe: Uuid) -> DrawnValues {
        match self.values_of(recipe) {
            RecipeValues::Drawn(drawn) => *drawn,
            RecipeValues::WithoutNutritionValues => panic!("the recipe has values"),
        }
    }

    /// The set with a recipe of the set marked or not without nutrition values.
    fn marked(self, recipe: Uuid, without_nutrition_values: bool) -> Self {
        let data = example_data();
        let mut changed = recipe_in_memory(&data, recipe, the_day_of_the_set());
        changed.without_nutrition_values = without_nutrition_values;
        self.with_recipe(changed)
    }
}

/// An exact figure, as the cases write it: `322,493`, `340/3`.
fn exact(text: &str) -> Ratio {
    match text.split_once('/') {
        Some((numerator, denominator)) => exact(numerator)
            .divided_by(&exact(denominator))
            .unwrap_or_else(|_| panic!("{text} is a fraction")),
        None => Ratio::parse(text).unwrap_or_else(|_| panic!("{text} is a figure")),
    }
}

/// A text as the cases write it: a plain space between the groups of digits.
fn as_the_cases_write(text: &str) -> String {
    text.replace('\u{202F}', " ")
}

fn written_as_the_cases(written: &WrittenValues) -> [String; 8] {
    [
        &written.energy_kj,
        &written.energy_kcal,
        &written.fat,
        &written.saturates,
        &written.carbohydrate,
        &written.sugars,
        &written.protein,
        &written.salt,
    ]
    .map(|text| as_the_cases_write(text))
}

fn written_of(per: &NutritionValues) -> [String; 8] {
    written_as_the_cases(&per.written())
}

fn texts_of<const N: usize>(texts: [&str; N]) -> [String; N] {
    texts.map(str::to_string)
}

fn per_hundred_grams(drawn: &DrawnValues) -> &NutritionValues {
    match &drawn.per_hundred_grams {
        PerHundredGrams::Given(values) => values,
        other => panic!("per 100 g is given, not {other:?}"),
    }
}

fn component<'a>(drawn: &'a DrawnValues, name: &str) -> &'a ComponentValues {
    (drawn.components.iter())
        .find(|component| component.name == name)
        .unwrap_or_else(|| panic!("{name} is a component"))
}

fn grams(weight: &Quantity) -> Ratio {
    (weight.in_unit(Unit::Gram, None))
        .unwrap_or_else(|_| panic!("a weight is a mass"))
        .value()
        .clone()
}

#[test]
fn cpt_26_6_ac1_the_tartelette_is_drawn_from_its_bases_its_butter_and_its_citron_vert_counted_for_nothing()
 {
    let tartelette = TheSet::new().drawn_of(recipe_id::TARTELETTE);

    assert_eq!(tartelette.batch.fat, exact("322,493"));
    assert_eq!(tartelette.batch.carbohydrate, exact("679,649"));
    assert_eq!(tartelette.batch.protein, exact("76,1605"));
    assert_eq!(tartelette.batch.energy_kcal(), exact("5925,675"));
    assert_eq!(tartelette.batch.energy_kj(), exact("24781,0025"));
    let brought: Vec<(&str, Option<Ratio>)> = (tartelette.components.iter())
        .map(|component| {
            (
                component.name.as_str(),
                (component.values()).map(NutritionValues::energy_kcal),
            )
        })
        .collect();
    assert_eq!(
        brought,
        [
            ("Crème citron", Some(exact("2622,76"))),
            ("Pâte sucrée", Some(exact("1889,07"))),
            ("Meringue italienne", Some(exact("1265,125"))),
            ("Beurre doux 82 %", Some(exact("148,72"))),
            ("Citron vert", None),
        ]
    );
    assert_eq!(
        (component(&tartelette, "Crème citron").energy_written()).map(|t| as_the_cases_write(&t)),
        Some("2 623 kcal".to_string())
    );
    let counted_for_nothing: Vec<(&str, CountedForNothing)> = (tartelette.counted_for_nothing())
        .map(|(component, why)| (component.name.as_str(), why))
        .collect();
    assert_eq!(
        counted_for_nothing,
        [("Citron vert", CountedForNothing::NotTyped)]
    );
    assert_eq!(CountedForNothing::NotTyped.said(), "valeurs pas saisies");
    let written = texts_of([
        "2 065 kJ", "494 kcal", "27 g", "16 g", "57 g", "47 g", "6,3 g", "0,13 g",
    ]);
    assert_eq!(written_of(per_hundred_grams(&tartelette)), written);
    let per_piece = (tartelette.per_piece.as_ref()).unwrap_or_else(|| panic!("12 pieces"));
    assert_eq!(written_of(per_piece), written);
}

#[test]
fn cpt_26_6_ac2_the_flan_and_the_cookie_give_their_values_per_100_g_and_per_piece() {
    let set = TheSet::new();
    let flan = set.drawn_of(recipe_id::FLAN);
    let cookie = set.drawn_of(recipe_id::COOKIE);

    assert_eq!(
        written_of(per_hundred_grams(&flan)),
        texts_of([
            "1 104 kJ", "262 kcal", "8,6 g", "2,4 g", "35 g", "30 g", "12 g", "0,30 g"
        ])
    );
    let flan_piece = (flan.per_piece.as_ref()).unwrap_or_else(|| panic!("8 pieces"));
    assert_eq!(
        written_of(flan_piece),
        texts_of([
            "1 546 kJ", "367 kcal", "12 g", "3,4 g", "49 g", "42 g", "16 g", "0,42 g"
        ])
    );
    let cookie_100_g = written_of(per_hundred_grams(&cookie));
    assert_eq!(cookie_100_g[..2], texts_of(["2 157 kJ", "517 kcal"]));
    let cookie_piece = (cookie.per_piece.as_ref()).unwrap_or_else(|| panic!("24 pieces"));
    assert_eq!(cookie_piece.energy_kcal(), exact("284,5325"));
    assert_eq!(
        written_of(cookie_piece),
        texts_of([
            "1 186 kJ", "285 kcal", "18 g", "11 g", "26 g", "14 g", "4,0 g", "0,03 g"
        ])
    );
}

#[test]
fn cpt_26_6_ac3_the_paris_brest_waits_for_its_weight_after_baking_and_the_crème_citron_has_no_piece()
 {
    let set = TheSet::new();
    let paris_brest = set.drawn_of(recipe_id::PARIS_BREST);
    let creme_citron = set.drawn_of(recipe_id::CREME_CITRON);

    let piece = (paris_brest.per_piece.as_ref()).unwrap_or_else(|| panic!("10 pieces"));
    assert_eq!(written_of(piece)[..2], texts_of(["2 577 kJ", "621 kcal"]));
    assert!(paris_brest.waits_for_the_weight_after_baking());
    assert_eq!(
        paris_brest.per_hundred_grams,
        PerHundredGrams::WaitsForTheWeightAfterBaking
    );
    assert_eq!(
        as_the_cases_write(&per_hundred_grams(&creme_citron).written().energy_kcal),
        "437 kcal"
    );
    assert_eq!(creme_citron.per_piece, None);
    assert!(!creme_citron.waits_for_the_weight_after_baking());
}

#[test]
fn cpt_26_6_ac4_the_café_crème_without_its_mark_names_its_lait_entier_sans_poids() {
    let set = TheSet::new().marked(recipe_id::CAFE_CREME, false);
    let cafe_creme = set.drawn_of(recipe_id::CAFE_CREME);

    let lait_entier = component(&cafe_creme, "Lait entier");
    assert_eq!(lait_entier.weight, None);
    assert_eq!(
        lait_entier.counted,
        Counted::ForNothing(CountedForNothing::NoWeight)
    );
    assert_eq!(CountedForNothing::NoWeight.said(), "sans poids");
    // The coffee alone counts: 8 g of 13 g of protein per 100 g.
    assert_eq!(cafe_creme.batch.protein, exact("1,04"));
}

#[test]
fn cpt_26_6_ac4_the_thé_vert_sencha_marked_has_none_and_without_its_mark_its_milk_on_demand_counts_in_nothing()
 {
    let marked = TheSet::new();
    assert_eq!(
        marked.values_of(recipe_id::THE_VERT_SENCHA),
        RecipeValues::WithoutNutritionValues
    );

    let the = TheSet::new()
        .marked(recipe_id::THE_VERT_SENCHA, false)
        .drawn_of(recipe_id::THE_VERT_SENCHA);
    let names: Vec<&str> = (the.components.iter())
        .map(|component| component.name.as_str())
        .collect();
    assert!(
        !names.contains(&"Lait entier"),
        "the milk on demand is left out: {names:?}"
    );
    // The sucre's 5 g and the tea's 4 g alone: 5 + 1,6 g of carbohydrate, 1 g of protein.
    assert_eq!(the.batch.carbohydrate, exact("6,6"));
    assert_eq!(the.batch.protein, exact("1"));
    assert_eq!(the.batch.fat, exact("0,08"));
}

#[test]
fn cpt_26_6_a_recipe_the_station_does_not_have_has_no_values() {
    assert_eq!(TheSet::new().read_values(Uuid::from_u128(0x0bad)), None);
}

#[test]
fn cpt_26_6_the_citron_vert_typed_counts_by_the_weight_of_its_pieces() {
    // The citron vert typed from a reference table, 30 kcal of an example in carbohydrate alone.
    let set = TheSet::new();
    let facts = ArticleFacts {
        values: Some(NutritionValues {
            carbohydrate: exact("7,5"),
            ..NutritionValues::zero()
        }),
        ..set.facts_of(article_id::CITRON_VERT)
    };
    let tartelette = set.with(facts).drawn_of(recipe_id::TARTELETTE);

    let citron_vert = component(&tartelette, "Citron vert");
    assert_eq!(citron_vert.weight.as_ref().map(grams), Some(exact("80")));
    assert_eq!(
        (citron_vert.values()).map(NutritionValues::energy_kcal),
        Some(exact("24"))
    );
    assert_eq!(tartelette.counted_for_nothing().count(), 0);
}

/// How the case counts a component, as the core counts it.
fn counted_as_the_case(counted: &Counted) -> CaseCounted {
    match counted {
        Counted::Values(values) => CaseCounted::Values(Box::new(Nutrients {
            fat: values.fat.clone(),
            saturates: values.saturates.clone(),
            carbohydrate: values.carbohydrate.clone(),
            sugars: values.sugars.clone(),
            protein: values.protein.clone(),
            salt: values.salt.clone(),
            energy: values.energy_kcal(),
        })),
        Counted::ForNothing(CountedForNothing::NotTyped) => CaseCounted::NotTyped,
        Counted::ForNothing(CountedForNothing::NoWeight) => CaseCounted::NoWeight,
        Counted::ForNothing(CountedForNothing::WithoutNutritionValues) => {
            CaseCounted::WithoutValues
        }
    }
}

fn case_written(written: &CaseWritten) -> [String; 8] {
    [
        &written.energy_kj,
        &written.energy_kcal,
        &written.fat,
        &written.saturates,
        &written.carbohydrate,
        &written.sugars,
        &written.protein,
        &written.salt,
    ]
    .map(|text| text.to_string())
}

/// The values of a case drawn by the core, and what differs from the case, named.
fn differences_from(case: &LabelCase, values: &RecipeValues) -> Vec<String> {
    let name = &case.recipe;
    let Some(drawn) = values.drawn() else {
        return match case.without_nutrition_values {
            true => Vec::new(),
            false => vec![format!("{name}: no values drawn")],
        };
    };
    let mut differences = Vec::new();
    if case.without_nutrition_values {
        differences.push(format!("{name}: values drawn for a recipe marked without"));
    }
    let lines: Vec<(String, Option<Ratio>, CaseCounted)> = (drawn.components.iter())
        .map(|component| {
            (
                component.name.clone(),
                component.weight.as_ref().map(grams),
                counted_as_the_case(&component.counted),
            )
        })
        .collect();
    let expected: Vec<(String, Option<Ratio>, CaseCounted)> = (case.components.iter())
        .map(|line| {
            (
                line.component.clone(),
                line.weight.as_ref().map(grams),
                line.counted.clone(),
            )
        })
        .collect();
    if lines != expected {
        differences.push(format!(
            "{name}: components {lines:?}, expected {expected:?}"
        ));
    }
    if let Some(batch) = &case.batch {
        let core = counted_as_the_case(&Counted::Values(Box::new(drawn.batch.clone())));
        if core != CaseCounted::Values(Box::new(batch.nutrients.clone())) {
            differences.push(format!("{name}: batch {core:?}, expected {batch:?}"));
        }
    }
    if case.batch_energy_kj.as_ref() != Some(&drawn.batch.energy_kj()) {
        differences.push(format!("{name}: energy of a batch in kJ"));
    }
    let core_written: Vec<(Per, [String; 8])> = [
        (Per::HundredGrams, drawn.per_hundred_grams_given()),
        (Per::Piece, drawn.per_piece.as_ref()),
    ]
    .into_iter()
    .filter_map(|(per, values)| values.map(|values| (per, written_of(values))))
    .collect();
    let case_written: Vec<(Per, [String; 8])> = (case.written.iter())
        .map(|written| (written.per, case_written(written)))
        .collect();
    if core_written != case_written {
        differences.push(format!(
            "{name}: written {core_written:?}, expected {case_written:?}"
        ));
    }
    differences
}

trait GivenPerHundredGrams {
    fn per_hundred_grams_given(&self) -> Option<&NutritionValues>;
}

impl GivenPerHundredGrams for DrawnValues {
    fn per_hundred_grams_given(&self) -> Option<&NutritionValues> {
        match &self.per_hundred_grams {
            PerHundredGrams::Given(values) => Some(values.as_ref()),
            PerHundredGrams::WaitsForTheWeightAfterBaking | PerHundredGrams::NotAMass => None,
        }
    }
}

#[test]
fn cpt_26_6_ac1_to_ac4_each_recipe_of_the_set_draws_the_values_of_its_case() {
    let set = TheSet::new();
    let differences: Vec<String> = (label_cases().iter())
        .flat_map(|case| {
            let recipe = (set.data.recipes.iter())
                .find(|recipe| recipe.name == case.recipe)
                .unwrap_or_else(|| panic!("{} is a recipe of the set", case.recipe));
            differences_from(case, &set.values_of(recipe.id))
        })
        .collect();

    assert_eq!(differences, Vec::<String>::new());
}

#[test]
fn cpt_26_6_the_comparison_with_the_cases_catches_a_changed_figure_and_two_components_swapped() {
    let set = TheSet::new();
    let cases = label_cases();
    let tartelette = (cases.iter())
        .find(|case| case.recipe == "Tartelette citron meringuée")
        .unwrap_or_else(|| panic!("the tartelette has a case"));
    let values = set.values_of(recipe_id::TARTELETTE);
    assert_eq!(differences_from(tartelette, &values), Vec::<String>::new());

    let mut changed = tartelette.clone();
    changed.written[0].salt = "0,14 g".to_string();
    assert_eq!(differences_from(&changed, &values).len(), 1);
    let mut swapped = tartelette.clone();
    swapped.components.swap(0, 1);
    assert_eq!(differences_from(&swapped, &values).len(), 1);
    let mut batch = tartelette.clone();
    batch.batch_energy_kj = Some(exact("24781"));
    assert_eq!(differences_from(&batch, &values).len(), 1);
}
