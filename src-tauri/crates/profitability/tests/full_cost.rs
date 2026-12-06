//! The full cost of a recipe (CPT-14.1 AC1 to AC4), computed from the example data set and proven
//! against the reference cases of M2: the tart's four parts and its total with and without labour,
//! its bases bringing their working time and their energy pro rata, and the entremets incomplete
//! with what it misses and where. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{example_data, recipe_id};
use comptoir_kernel::{Amount, CalendarDay, Ratio, Unit};
use comptoir_profitability::{
    ArticleId, FullCost, FullCostCause, Labour, MissingItem, MissingItemReason, MissingWorkSetting,
    NamedToCost, RecipeId, RecipeToCost, SettingsToCost, StepWithoutAnAppliance, WorkSetting,
    full_costs_of,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::{assert_costs_as_the_case_writes, case_of, cases_of_recipes, shown};
use support::{a_recipe_to_cost, id};
use uuid::Uuid;

fn today() -> CalendarDay {
    example_data().today
}

/// The full cost of every recipe of the set on its today, with the settings given.
fn full_costs_with(settings: &SettingsToCost) -> (Vec<FullCost>, Vec<RecipeToCost>) {
    let recipes = recipes_of_the_set_linked();
    let articles = example_set_to_cost(None).articles;
    let costs = full_costs_of(&recipes, &articles, settings, &today())
        .unwrap_or_else(|fault| panic!("{fault}"));
    (costs, recipes)
}

fn cost_of(id: Uuid, costs: &[FullCost]) -> &FullCost {
    let id = RecipeId::from(id);
    costs
        .iter()
        .find(|cost| cost.recipe_id == id)
        .unwrap_or_else(|| panic!("the full cost of the recipe {id}"))
}

/// The four parts of a full cost per unit, as a screen shows them.
fn parts_per_unit_shown(cost: &FullCost) -> [String; 4] {
    [
        &cost.material.total,
        &cost.labour.amount,
        &cost.energy.amount,
        &cost.workshop.amount,
    ]
    .map(|part| shown(cost.per_unit_of(part).amount()))
}

fn named_entremets() -> NamedToCost<RecipeId> {
    NamedToCost {
        id: RecipeId::from(recipe_id::ENTREMETS),
        name: "Entremets framboise pistache".to_string(),
    }
}

#[test]
fn ac1_the_tart_costs_0_80_of_material_2_00_of_labour_0_04_of_energy_0_90_of_workshop_3_74_a_piece_and_44_93_the_batch()
 {
    let (costs, recipes) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    assert_eq!(
        parts_per_unit_shown(tart),
        ["0,80 €", "2,00 €", "0,04 €", "0,90 €"].map(str::to_string)
    );
    assert_eq!(
        tart.with_labour.batch,
        Amount::of_euros(Ratio::of(4_492_885, 100_000))
    );
    assert_eq!(shown(&tart.with_labour.batch), "44,93 €");
    assert_eq!(tart.with_labour.per_unit.unit(), Unit::Piece);
    assert_eq!(shown(tart.with_labour.per_unit.amount()), "3,74 €");
    assert!(
        tart.with_labour.is_complete(),
        "{:?}",
        tart.with_labour.missing
    );
    assert_costs_as_the_case_writes(tart, &case_of("Tartelette citron meringuée"), &recipes);
}

#[test]
fn ac2_without_labour_the_tart_costs_1_74_a_piece_and_20_93_the_batch_its_share_of_the_workshop_kept()
 {
    let (costs, _) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    let without = tart.total(Labour::LeftOut);

    assert_eq!(
        without.batch,
        Amount::of_euros(Ratio::of(2_092_885, 100_000))
    );
    assert_eq!(shown(&without.batch), "20,93 €");
    assert_eq!(shown(without.per_unit.amount()), "1,74 €");
    assert_eq!(
        without.batch,
        tart.material
            .total
            .plus(&tart.energy.amount)
            .plus(&tart.workshop.amount)
    );
    assert_eq!(tart.workshop.amount, Amount::of_cents(1080));
    assert_eq!(tart.total(Labour::Included), &tart.with_labour);
}

#[test]
fn ac3_the_tart_works_72_minutes_and_draws_2_125_kwh_each_base_bringing_its_time_and_its_energy_pro_rata_the_creme_patissiere_through_the_creme_citron()
 {
    let (costs, recipes) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    assert_eq!(tart.labour.working_time.minutes, Ratio::from(72));
    assert_eq!(tart.workshop.working_time, tart.labour.working_time);
    assert_eq!(tart.energy.energy.kwh, Ratio::of(17, 8));
    assert_eq!(
        tart.energy.amount,
        Amount::of_euros(Ratio::of(53_125, 100_000))
    );
    let lemon_cream = &tart.labour.working_time.from_bases[0];
    assert_eq!(lemon_cream.name, "Crème citron");
    assert_eq!(lemon_cream.share_of_its_batch, Ratio::of(2, 5));
    let custard = &lemon_cream.from_its_bases()[0];
    assert_eq!(custard.name, "Crème pâtissière vanille");
    assert_eq!(custard.share_of_its_batch, Ratio::of(2, 25));
    assert_eq!(custard.own_minutes(), Ratio::from(2));
    // Each line of the working time and of the energy as the file writes it.
    assert_costs_as_the_case_writes(tart, &case_of("Tartelette citron meringuée"), &recipes);
}

#[test]
fn ac4_without_production_hours_the_entremets_is_incomplete_naming_its_puree_its_step_3_and_the_setting()
 {
    let settings = SettingsToCost {
        production_hours: Default::default(),
        ..settings_of_the_set()
    };
    let (costs, _) = full_costs_with(&settings);
    let entremets = cost_of(recipe_id::ENTREMETS, &costs);

    let expected = vec![
        FullCostCause::Article(MissingItem {
            article: NamedToCost {
                id: ArticleId::from(comptoir_example_data::article_id::PUREE_DE_FRAMBOISE),
                name: "Purée de framboise".to_string(),
            },
            reason: MissingItemReason::NoOffer,
            paths: vec![vec![named_entremets()]],
        }),
        FullCostCause::NameWithoutAnAppliance {
            step: StepWithoutAnAppliance {
                recipe_id: RecipeId::from(recipe_id::ENTREMETS),
                recipe_name: "Entremets framboise pistache".to_string(),
                number: 3,
                name: "Four à sole".to_string(),
            },
            paths: vec![vec![named_entremets()]],
        },
        FullCostCause::MissingSetting(MissingWorkSetting {
            setting: WorkSetting::ProductionHours,
            day: today(),
        }),
    ];
    assert_eq!(entremets.with_labour.missing, expected);
    assert_eq!(entremets.without_labour.missing, expected);
    assert!(entremets.workshop.amount.is_zero());
    // Every recipe misses the setting the same way.
    assert!(
        costs
            .iter()
            .all(|cost| cost.with_labour.missing.contains(&expected[2]))
    );
}

#[test]
fn ac4_with_the_settings_of_the_set_the_entremets_alone_reads_at_least_33_30_the_batch() {
    let (costs, recipes) = full_costs_with(&settings_of_the_set());
    let entremets = cost_of(recipe_id::ENTREMETS, &costs);

    assert!(!entremets.with_labour.is_complete());
    assert_eq!(entremets.with_labour.batch, Amount::of_cents(3330));
    assert_eq!(shown(entremets.with_labour.per_unit.amount()), "16,65 €");
    assert_costs_as_the_case_writes(
        entremets,
        &case_of("Entremets framboise pistache"),
        &recipes,
    );
}

#[test]
fn every_recipe_case_of_m2_is_computed_as_the_file_writes_it() {
    let (costs, recipes) = full_costs_with(&settings_of_the_set());
    let cases = cases_of_recipes();

    assert!(!cases.is_empty());
    for case in &cases {
        let recipe = recipes
            .iter()
            .find(|recipe| recipe.name == case.product)
            .unwrap_or_else(|| panic!("the recipe {}", case.product));
        assert_costs_as_the_case_writes(cost_of(recipe.id.into(), &costs), case, &recipes);
    }
}

#[test]
fn without_labour_a_missing_target_hourly_rate_is_no_cause_and_with_labour_it_is() {
    let settings = SettingsToCost {
        target_hourly_rate: Default::default(),
        ..settings_of_the_set()
    };
    let (costs, _) = full_costs_with(&settings);
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    let rate_missing = FullCostCause::MissingSetting(MissingWorkSetting {
        setting: WorkSetting::TargetHourlyRate,
        day: today(),
    });
    assert_eq!(tart.with_labour.missing, [rate_missing]);
    assert!(tart.without_labour.is_complete());
    assert_eq!(tart.with_labour.batch, tart.without_labour.batch);
    assert_eq!(shown(&tart.without_labour.batch), "20,93 €");
}

#[test]
fn a_missing_price_of_the_kwh_leaves_the_energy_out_naming_the_setting() {
    let settings = SettingsToCost {
        kwh_price: Default::default(),
        ..settings_of_the_set()
    };
    let (costs, _) = full_costs_with(&settings);
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    assert!(tart.energy.amount.is_zero());
    assert_eq!(
        tart.without_labour.missing,
        [FullCostCause::MissingSetting(MissingWorkSetting {
            setting: WorkSetting::KwhPrice,
            day: today(),
        })]
    );
}

#[test]
fn a_recipe_without_any_working_time_is_incomplete_with_labour_and_without() {
    let recipe = a_recipe_to_cost().with_id(id(0xe1)).build();
    let costs = full_costs_of(&[recipe], &[], &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));

    assert_eq!(costs[0].with_labour.missing, [FullCostCause::NoWorkingTime]);
    assert_eq!(
        costs[0].without_labour.missing,
        [FullCostCause::NoWorkingTime]
    );
    assert!(costs[0].with_labour.batch.is_zero());
}

#[test]
fn a_step_left_out_in_a_base_is_named_with_its_path_through_the_recipe_that_holds_it() {
    let base = a_recipe_to_cost()
        .with_id(id(0xe2))
        .named("Base exemple")
        .yielding(comptoir_kernel::Quantity::of(1, Unit::Kilogram))
        .working(Some(10))
        .naming("Four exemple", 20)
        .build();
    let tart = a_recipe_to_cost()
        .with_id(id(0xe1))
        .named("Tarte exemple")
        .with(
            support::a_nested_recipe()
                .of(id(0xe2))
                .using(comptoir_kernel::Quantity::of(500, Unit::Gram)),
        )
        .working(Some(30))
        .build();

    let costs = full_costs_of(&[tart, base], &[], &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));

    let Some(FullCostCause::NameWithoutAnAppliance { step, paths }) =
        costs[0].with_labour.missing.first()
    else {
        panic!("{:?}", costs[0].with_labour.missing);
    };
    assert_eq!((step.number, step.name.as_str()), (2, "Four exemple"));
    let names: Vec<Vec<&str>> = paths
        .iter()
        .map(|path| path.iter().map(|recipe| recipe.name.as_str()).collect())
        .collect();
    assert_eq!(names, [["Tarte exemple", "Base exemple"]]);
    assert_eq!(costs[0].labour.working_time.minutes, Ratio::from(35));
}
