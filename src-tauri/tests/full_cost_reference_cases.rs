//! The reference cases of M2 read through the operations of the full costs and the margins
//! (CPT-14.12), on the composed ports in memory: the example data set kept by Purchasing, Recipes
//! and the venue's stores of Profitability, on its today, each product's parts, totals and margins
//! as `reference-cases.md` writes them, as the operations write them for a screen. CPT-14.1,
//! CPT-14.6 and CPT-14.2 prove the same cases on inputs made by the file's own rules; this is the
//! proof through the contexts and the words of the figures. `full_costs_on_sqlite.rs` reads them
//! on SQLite.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::{FullCostCase, ProductKind, full_cost_cases};
use comptoir_journal::testing::at_once;
use comptoir_kernel::Amount;
use comptoir_lib::commands::{read_full_cost_inner, read_margins_of_product_inner};
use comptoir_lib::contract::{Labour, ShownMissing};
use full_costs_support::{
    Answered, StationOfM2, differences_from, product_of_the_case, the_example_of_m2,
};

/// What the operations answer of the product of a case, on the station in memory.
fn answered(station: &StationOfM2, case: &FullCostCase) -> Answered {
    let ports = station.ports();
    let product = product_of_the_case(case);
    let full_cost = |labour| {
        (case.kind == ProductKind::Recipe).then(|| {
            at_once(read_full_cost_inner(&ports, product.id, labour))
                .unwrap_or_else(|error| panic!("the full cost of {}: {error:?}", case.product))
        })
    };
    Answered {
        with_labour: full_cost(Labour::Included),
        without_labour: full_cost(Labour::LeftOut),
        channels: at_once(read_margins_of_product_inner(
            &ports,
            product,
            Labour::Included,
        ))
        .unwrap_or_else(|error| panic!("the margins of {}: {error:?}", case.product)),
    }
}

#[test]
fn cpt_14_12_ac1_reads_each_reference_case_of_m2_through_the_operations_its_parts_its_total_and_its_margins_as_the_file_writes_them()
 {
    let station = the_example_of_m2();

    let cases = full_cost_cases();
    assert_eq!(
        cases.len(),
        4,
        "the tart, the entremets, the lemonade and the tea"
    );
    for case in &cases {
        let differences = differences_from(case, &answered(&station, case));
        assert!(
            differences.is_empty(),
            "{} differs from reference-cases.md in: {}",
            case.product,
            differences.join(", ")
        );
    }
}

#[test]
fn cpt_14_12_ac1_the_entremets_is_incomplete_with_its_two_causes_its_purée_without_an_offer_and_its_step_naming_no_appliance()
 {
    let station = the_example_of_m2();
    let case = full_cost_cases()
        .into_iter()
        .find(|case| case.product == "Entremets framboise pistache")
        .expect("the case of the entremets");

    let answered = answered(&station, &case);

    let cost = answered.with_labour.expect("its full cost");
    assert!(cost.is_incomplete);
    assert_eq!(
        cost.missing,
        vec![
            ShownMissing {
                name: "Purée de framboise".to_string(),
                said_shown: "aucune offre".to_string(),
            },
            ShownMissing {
                name: "Four à sole".to_string(),
                said_shown: "appareil inconnu, étape 3".to_string(),
            },
        ]
    );
}

#[test]
fn cpt_14_12_ac1_tells_an_answer_apart_from_a_case_that_writes_one_figure_otherwise() {
    // The check of AC1 itself: the tart as the file writes it matches, and the same case with a
    // cent more on its cost per unit, on a part, or on its margin on one channel, or with two of
    // its parts in each other's place, does not.
    let station = the_example_of_m2();
    let tart = full_cost_cases()
        .into_iter()
        .find(|case| case.product == "Tartelette citron meringuée")
        .expect("the case of the tart");
    let answered = answered(&station, &tart);
    let a_cent = Amount::of_cents(1);
    let mut another_total = tart.clone();
    another_total.per_unit.value.amount = another_total.per_unit.value.amount.plus(&a_cent);
    let mut another_part = tart.clone();
    another_part.parts[0].per_unit.value = another_part.parts[0].per_unit.value.plus(&a_cent);
    let mut swapped = tart.clone();
    let (first, second) = (swapped.parts[0].part, swapped.parts[1].part);
    swapped.parts[0].part = second;
    swapped.parts[1].part = first;
    let mut another_margin = tart.clone();
    another_margin.channels[1].margin.value = another_margin.channels[1].margin.value.plus(&a_cent);

    assert_eq!(differences_from(&tart, &answered), Vec::<String>::new());
    assert_eq!(
        differences_from(&another_total, &answered),
        vec!["the cost per unit with labour".to_string()]
    );
    assert_eq!(
        differences_from(&another_part, &answered),
        vec![
            "the part Material per unit with labour".to_string(),
            "the part Material per unit without labour".to_string(),
        ]
    );
    assert!(
        differences_from(&swapped, &answered)
            .contains(&"the part Labour per unit with labour".to_string()),
        "{:?}",
        differences_from(&swapped, &answered)
    );
    assert_eq!(
        differences_from(&another_margin, &answered),
        vec!["the margin on Commande".to_string()]
    );
}
