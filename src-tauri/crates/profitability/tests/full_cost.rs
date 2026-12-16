//! The full cost of a recipe (CPT-14.1 AC1 to AC4), computed from the example data set and proven
//! against the reference cases of M2: the tart's four parts and its total with and without labour,
//! its bases bringing their working time and their energy pro rata, and the entremets incomplete
//! with what it misses and where. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{example_data, recipe_id};
use comptoir_kernel::{Amount, CalendarDay, Ratio, Unit};
use comptoir_profitability::{
    ArticleId, CountedParts, FullCost, FullCostCause, MissingItem, MissingItemReason,
    MissingWorkSetting, NamedToCost, RecipeId, RecipeToCost, SettingsToCost,
    StepWithoutAnAppliance, WorkSetting, full_costs_of,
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
        tart.total(CountedParts::ALL).batch,
        Amount::of_euros(Ratio::of(4_492_885, 100_000))
    );
    assert_eq!(shown(&tart.total(CountedParts::ALL).batch), "44,93 €");
    assert_eq!(tart.total(CountedParts::ALL).per_unit.unit(), Unit::Piece);
    assert_eq!(
        shown(tart.total(CountedParts::ALL).per_unit.amount()),
        "3,74 €"
    );
    assert!(
        tart.total(CountedParts::ALL).is_complete(),
        "{:?}",
        tart.total(CountedParts::ALL).missing
    );
    assert_costs_as_the_case_writes(tart, &case_of("Tartelette citron meringuée"), &recipes);
}

#[test]
fn ac2_without_labour_the_tart_costs_1_74_a_piece_and_20_93_the_batch_its_share_of_the_workshop_kept()
 {
    let (costs, _) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    let without = tart.total(CountedParts::ALL.without_labour());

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
    assert_eq!(
        tart.total(CountedParts::ALL).batch,
        without.batch.plus(&tart.labour.amount)
    );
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
    assert_eq!(entremets.total(CountedParts::ALL).missing, expected);
    assert_eq!(
        entremets.total(CountedParts::ALL.without_labour()).missing,
        expected
    );
    assert!(entremets.workshop.amount.is_zero());
    // Every recipe misses the setting the same way.
    assert!(
        costs
            .iter()
            .all(|cost| cost.total(CountedParts::ALL).missing.contains(&expected[2]))
    );
}

#[test]
fn ac4_with_the_settings_of_the_set_the_entremets_alone_reads_at_least_33_30_the_batch() {
    let (costs, recipes) = full_costs_with(&settings_of_the_set());
    let entremets = cost_of(recipe_id::ENTREMETS, &costs);

    assert!(!entremets.total(CountedParts::ALL).is_complete());
    assert_eq!(
        entremets.total(CountedParts::ALL).batch,
        Amount::of_cents(3330)
    );
    assert_eq!(
        shown(entremets.total(CountedParts::ALL).per_unit.amount()),
        "16,65 €"
    );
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
    assert_eq!(tart.total(CountedParts::ALL).missing, [rate_missing]);
    assert!(tart.total(CountedParts::ALL.without_labour()).is_complete());
    assert_eq!(
        tart.total(CountedParts::ALL).batch,
        tart.total(CountedParts::ALL.without_labour()).batch
    );
    assert_eq!(
        shown(&tart.total(CountedParts::ALL.without_labour()).batch),
        "20,93 €"
    );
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
        tart.total(CountedParts::ALL.without_labour()).missing,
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

    assert_eq!(
        costs[0].total(CountedParts::ALL).missing,
        [FullCostCause::NoWorkingTime]
    );
    assert_eq!(
        costs[0].total(CountedParts::ALL.without_labour()).missing,
        [FullCostCause::NoWorkingTime]
    );
    assert!(costs[0].total(CountedParts::ALL).batch.is_zero());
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

    let missing = costs[0].total(CountedParts::ALL).missing;
    let Some(FullCostCause::NameWithoutAnAppliance { step, paths }) = missing.first() else {
        panic!("{missing:?}");
    };
    assert_eq!((step.number, step.name.as_str()), (2, "Four exemple"));
    let names: Vec<Vec<&str>> = paths
        .iter()
        .map(|path| path.iter().map(|recipe| recipe.name.as_str()).collect())
        .collect();
    assert_eq!(names, [["Tarte exemple", "Base exemple"]]);
    assert_eq!(costs[0].labour.working_time.minutes, Ratio::from(35));
}

/// The tea of the mockup `Boisson-tasse` (CPT-14.13), a cup with 4 g of tea at 38,00 € the kg, 5 g
/// of sugar at 1,35 € the kg and 20 ml of milk at 1,00 € the litre, heated 2 minutes in a kettle of
/// 2 kW and worked 1 minute, its milk on demand or not.
fn the_tea(milk_on_demand: bool) -> (RecipeToCost, Vec<comptoir_profitability::ArticleToCost>) {
    use comptoir_kernel::Quantity;
    use support::{an_article_to_cost, an_ingredient, euros, line_of, per_kilogram, unit_price};
    let (tea, sugar, milk) = (id(0xc1), id(0xc2), id(0xc3));
    let kettle = comptoir_profitability::testing::an_appliance()
        .named("Bouilloire")
        .of_power(Ratio::from(2))
        .used_at(Ratio::from(100))
        .build();
    let milk_line = an_ingredient()
        .with_id(line_of(milk))
        .of(milk)
        .bought(Quantity::of(20, Unit::Millilitre));
    let recipe = a_recipe_to_cost()
        .with_id(id(0xe1))
        .named("Thé vert sencha")
        .yielding(Quantity::of(1, Unit::Piece))
        .with(
            an_ingredient()
                .with_id(line_of(tea))
                .of(tea)
                .bought(Quantity::of(4, Unit::Gram)),
        )
        .with(
            an_ingredient()
                .with_id(line_of(sugar))
                .of(sugar)
                .bought(Quantity::of(5, Unit::Gram)),
        )
        .with(if milk_on_demand {
            milk_line.on_demand()
        } else {
            milk_line
        })
        .using(&kettle, 2)
        .working(Some(1))
        .build();
    let articles = vec![
        an_article_to_cost()
            .with_id(tea)
            .named("Thé vert en vrac")
            .priced_at(unit_price(euros(38, 1), &per_kilogram()))
            .build(),
        an_article_to_cost()
            .with_id(sugar)
            .named("Sucre semoule")
            .priced_at(unit_price(euros(135, 100), &per_kilogram()))
            .build(),
        an_article_to_cost()
            .with_id(milk)
            .named("Lait entier")
            .priced_at(unit_price(euros(1, 1), &Quantity::of(1, Unit::Litre)))
            .build(),
    ];
    (recipe, articles)
}

/// The cost of the line of the component given, which has one.
fn cost_of_the_line(cost: &FullCost, line: comptoir_profitability::ComponentId) -> Amount {
    cost.material
        .lines
        .iter()
        .find(|found| match found {
            comptoir_profitability::CostLine::Ingredient(ingredient) => {
                ingredient.component.id == line
            }
            comptoir_profitability::CostLine::NestedRecipe(nested) => nested.component.id == line,
        })
        .and_then(|found| found.line_cost().ok())
        .map(|priced| priced.cost.clone())
        .unwrap_or_else(|| panic!("the cost of the line {line}"))
}

#[test]
fn cpt_14_13_ac1_the_milk_on_demand_gives_its_0_02_on_its_line_and_the_cup_costs_0_66_without_it() {
    let counted = {
        let (recipe, articles) = the_tea(false);
        full_costs_of(&[recipe], &articles, &settings_of_the_set(), &today())
            .unwrap_or_else(|fault| panic!("{fault}"))
            .remove(0)
    };
    let (recipe, articles) = the_tea(true);

    let costs = full_costs_of(&[recipe], &articles, &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));

    let cup = &costs[0];
    let milk = support::line_of(id(0xc3));
    assert_eq!(cost_of_the_line(cup, milk), Amount::of_cents(2));
    assert!(cup.material.lines[2].is_on_demand());
    assert_eq!(
        parts_per_unit_shown(cup),
        ["0,16 €", "0,33 €", "0,02 €", "0,15 €"].map(str::to_string)
    );
    assert_eq!(
        shown(cup.total(CountedParts::ALL).per_unit.amount()),
        "0,66 €"
    );
    assert!(cup.total(CountedParts::ALL).is_complete());
    // The milk counted, the cup costs its 0,02 € more.
    assert_eq!(
        shown(counted.total(CountedParts::ALL).per_unit.amount()),
        "0,68 €"
    );
    assert_eq!(
        counted.material.total.minus(&cup.material.total),
        Amount::of_cents(2)
    );
}

#[test]
fn cpt_14_13_ac1_a_line_on_demand_without_a_price_leaves_the_cost_complete() {
    use comptoir_profitability::{ArticleToCost, NoUnitPriceReason};
    let (recipe, articles) = the_tea(true);
    let articles: Vec<ArticleToCost> = articles
        .into_iter()
        .map(|article| {
            if article.id == ArticleId::from(id(0xc3)) {
                support::an_article_to_cost()
                    .with_id(id(0xc3))
                    .named("Lait entier")
                    .not_priced(NoUnitPriceReason::NoOffer)
                    .build()
            } else {
                article
            }
        })
        .collect();

    let costs = full_costs_of(&[recipe], &articles, &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));

    assert!(costs[0].material.lines[2].line_cost().is_err());
    assert!(
        costs[0].total(CountedParts::ALL).is_complete(),
        "{:?}",
        costs[0].total(CountedParts::ALL).missing
    );
    assert_eq!(
        shown(costs[0].total(CountedParts::ALL).per_unit.amount()),
        "0,66 €"
    );
}

#[test]
fn cpt_14_13_ac3_a_component_on_demand_of_a_base_stays_out_of_the_cost_of_the_recipe_that_uses_it()
{
    use comptoir_kernel::Quantity;
    use support::{
        a_nested_recipe, an_article_to_cost, an_ingredient, euros, per_kilogram, unit_price,
    };
    let (flour, decoration) = (id(0xc1), id(0xc2));
    let base = |on_demand: bool| {
        let decorated = an_ingredient()
            .with_id(support::line_of(decoration))
            .of(decoration)
            .bought(Quantity::of(100, Unit::Gram));
        a_recipe_to_cost()
            .with_id(id(0xe2))
            .named("Base exemple")
            .yielding(Quantity::of(1, Unit::Kilogram))
            .with(
                an_ingredient()
                    .with_id(support::line_of(flour))
                    .of(flour)
                    .bought(Quantity::of(1, Unit::Kilogram)),
            )
            .with(if on_demand {
                decorated.on_demand()
            } else {
                decorated
            })
            .working(Some(10))
            .build()
    };
    let recipe = a_recipe_to_cost()
        .with_id(id(0xe1))
        .named("Recette exemple")
        .with(
            a_nested_recipe()
                .of(id(0xe2))
                .using(Quantity::of(500, Unit::Gram)),
        )
        .working(Some(20))
        .build();
    let articles = vec![
        an_article_to_cost()
            .with_id(flour)
            .priced_at(unit_price(euros(2, 1), &per_kilogram()))
            .build(),
        an_article_to_cost()
            .with_id(decoration)
            .priced_at(unit_price(euros(30, 1), &per_kilogram()))
            .build(),
    ];
    let material_of = |on_demand: bool| {
        let costs = full_costs_of(
            &[recipe.clone(), base(on_demand)],
            &articles,
            &settings_of_the_set(),
            &today(),
        )
        .unwrap_or_else(|fault| panic!("{fault}"));
        (
            costs[0].material.total.clone(),
            costs[1].material.total.clone(),
        )
    };

    let (recipe_counted, base_counted) = material_of(false);
    let (recipe_on_demand, base_on_demand) = material_of(true);

    assert_eq!(base_counted, Amount::of_cents(500));
    assert_eq!(base_on_demand, Amount::of_cents(200));
    // Half the batch of the base: 2,50 € with the decoration, 1,00 € without it.
    assert_eq!(recipe_counted, Amount::of_cents(250));
    assert_eq!(recipe_on_demand, Amount::of_cents(100));
}

/// The parts counted that matter: every part, the material alone, and each part alone left out.
fn the_choices() -> [(&'static str, CountedParts); 5] {
    [
        ("every part", CountedParts::ALL),
        ("the material alone", CountedParts::MATERIAL_ALONE),
        ("without labour", CountedParts::ALL.without_labour()),
        ("without energy", CountedParts::ALL.without_energy()),
        ("without workshop", CountedParts::ALL.without_workshop()),
    ]
}

#[test]
fn rc_2_counted_parts_the_tart_counts_its_material_and_the_parts_counted_alone() {
    let (costs, _) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    let shown_of = |counted: CountedParts| {
        let total = tart.total(counted);
        (shown(&total.batch), shown(total.per_unit.amount()))
    };

    let pairs = |batch: &str, per_unit: &str| (batch.to_string(), per_unit.to_string());
    assert_eq!(shown_of(CountedParts::ALL), pairs("44,93 €", "3,74 €"));
    assert_eq!(
        shown_of(CountedParts::MATERIAL_ALONE),
        pairs("9,60 €", "0,80 €")
    );
    assert_eq!(
        shown_of(CountedParts::ALL.without_labour()),
        pairs("20,93 €", "1,74 €")
    );
    assert_eq!(
        shown_of(CountedParts::ALL.without_energy()),
        pairs("44,40 €", "3,70 €")
    );
    assert_eq!(
        shown_of(CountedParts::ALL.without_workshop()),
        pairs("34,13 €", "2,84 €")
    );
    for (choice, counted) in the_choices() {
        let parts = [
            (true, &tart.material.total),
            (counted.labour, &tart.labour.amount),
            (counted.energy, &tart.energy.amount),
            (counted.workshop, &tart.workshop.amount),
        ];
        let sum = parts
            .iter()
            .filter(|(is_counted, _)| *is_counted)
            .fold(Amount::zero(), |sum, (_, part)| sum.plus(part));
        assert_eq!(tart.total(counted).batch, sum, "{choice}");
        assert!(tart.total(counted).is_complete(), "{choice}");
    }
}

#[test]
fn rc_2_counted_parts_a_part_left_out_is_still_computed_whatever_is_counted() {
    let (costs, _) = full_costs_with(&settings_of_the_set());
    let tart = cost_of(recipe_id::TARTELETTE, &costs);

    assert_eq!(
        parts_per_unit_shown(tart),
        ["0,80 €", "2,00 €", "0,04 €", "0,90 €"]
    );
    assert_eq!(tart.workshop.amount, Amount::of_cents(1080));
    assert_eq!(tart.labour.amount, Amount::of_cents(2400));
}

#[test]
fn rc_2_counted_parts_a_setting_missing_is_a_cause_only_while_its_part_is_counted() {
    let settings = SettingsToCost {
        target_hourly_rate: Default::default(),
        production_hours: Default::default(),
        kwh_price: Default::default(),
        ..settings_of_the_set()
    };
    let (costs, _) = full_costs_with(&settings);
    let tart = cost_of(recipe_id::TARTELETTE, &costs);
    let missing = |setting| {
        FullCostCause::MissingSetting(MissingWorkSetting {
            setting,
            day: today(),
        })
    };
    let (rate, kwh, hours) = (
        missing(WorkSetting::TargetHourlyRate),
        missing(WorkSetting::KwhPrice),
        missing(WorkSetting::ProductionHours),
    );

    assert_eq!(
        tart.total(CountedParts::ALL).missing,
        [rate.clone(), kwh.clone(), hours.clone()]
    );
    assert_eq!(
        tart.total(CountedParts::ALL.without_labour()).missing,
        [kwh.clone(), hours.clone()]
    );
    assert_eq!(
        tart.total(CountedParts::ALL.without_energy()).missing,
        [rate.clone(), hours]
    );
    assert_eq!(
        tart.total(CountedParts::ALL.without_workshop()).missing,
        [rate, kwh]
    );
    assert!(tart.total(CountedParts::MATERIAL_ALONE).is_complete());
}

#[test]
fn rc_2_counted_parts_a_step_without_an_appliance_is_no_cause_without_energy() {
    let base = a_recipe_to_cost()
        .with_id(id(0xe2))
        .named("Base exemple")
        .yielding(comptoir_kernel::Quantity::of(1, Unit::Kilogram))
        .working(Some(10))
        .naming("Four exemple", 20)
        .build();
    let tart = a_recipe_to_cost()
        .with_id(id(0xe1))
        .with(
            support::a_nested_recipe()
                .of(id(0xe2))
                .using(comptoir_kernel::Quantity::of(500, Unit::Gram)),
        )
        .working(Some(30))
        .build();

    let costs = full_costs_of(&[tart, base], &[], &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));

    assert!(!costs[0].total(CountedParts::ALL).is_complete());
    assert!(
        costs[0]
            .total(CountedParts::ALL.without_energy())
            .is_complete()
    );
}

#[test]
fn rc_2_counted_parts_no_working_time_is_a_cause_while_labour_or_the_workshop_is_counted() {
    let recipe = a_recipe_to_cost().with_id(id(0xe1)).build();
    let costs = full_costs_of(&[recipe], &[], &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));
    let cost = &costs[0];

    for (choice, counted) in the_choices() {
        let expected: &[FullCostCause] = if counted.labour || counted.workshop {
            &[FullCostCause::NoWorkingTime]
        } else {
            &[]
        };
        assert_eq!(cost.total(counted).missing, expected, "{choice}");
    }
    let energy_alone = CountedParts::MATERIAL_ALONE;
    assert!(
        cost.total(CountedParts {
            energy: true,
            ..energy_alone
        })
        .is_complete()
    );
}
