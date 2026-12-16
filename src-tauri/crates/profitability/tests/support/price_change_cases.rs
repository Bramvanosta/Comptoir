//! The check of the costs at another price against the reference cases of a price that changes
//! (CPT-15.5): each recipe with its change, its batch before and after, exact, and its cost per
//! unit, rounded to the cent; each margin with its full cost on the channel, rounded to the cent,
//! its rate, to the tenth, and its state, before and after, with labour as the file computes them.

use std::collections::HashMap;

use comptoir_example_data::{PriceChangeCase, TargetState, price_change_cases};
use comptoir_kernel::shown_percent;
use comptoir_profitability::{
    Channel, ChannelId, CostsAtAnotherPrice, CountedParts, Margin, MarginState, Product, RecipeId,
};

use super::full_cost_cases::shown;

/// The case of a price that changes whose heading is given.
pub fn price_change_case(name: &str) -> PriceChangeCase {
    price_change_cases()
        .into_iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case of a price that changes is headed {name}"))
}

/// The state of a margin as the file writes it; a channel of the set always has a target.
fn state_of(state: MarginState) -> Option<TargetState> {
    match state {
        MarginState::Reached => Some(TargetState::Reached),
        MarginState::Under => Some(TargetState::Under),
        MarginState::Incomplete => Some(TargetState::Incomplete),
        MarginState::NoTarget => None,
    }
}

/// A side of a margin as the file shows it: the full cost on the channel, the rate and the state.
fn shown_side(margin: &Margin) -> (String, String, Option<TargetState>) {
    let total = margin
        .total(CountedParts::ALL)
        .unwrap_or_else(|missing| panic!("{}", missing.message()));
    (
        shown(&margin.full_cost.total(CountedParts::ALL).per_piece),
        shown_percent(&total.rate),
        state_of(total.state),
    )
}

/// Holds that the costs computed, with labour, are those the case writes: the same recipes, each
/// once, with their figures, and the same margins, each product on each channel, with theirs.
#[track_caller]
pub fn assert_costs_as_the_case_writes(
    costs: &CostsAtAnotherPrice,
    case: &PriceChangeCase,
    channels: &[Channel],
) {
    assert_eq!(
        costs.counted,
        CountedParts::ALL,
        "the file counts every part"
    );
    let names: Vec<&str> = costs
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    let written: Vec<&str> = case
        .recipes
        .iter()
        .map(|line| line.recipe.as_str())
        .collect();
    assert_eq!(
        names, written,
        "{}: the recipes that hold the article",
        case.name
    );
    for (recipe, line) in costs.recipes.iter().zip(&case.recipes) {
        let context = format!("{}: {}", case.name, line.recipe);
        assert_eq!(recipe.r#yield, line.r#yield, "{context}: the yield");
        assert_eq!(
            recipe.before.batch, line.batch_before,
            "{context}: the batch before"
        );
        assert_eq!(
            recipe.after.batch, line.batch_after,
            "{context}: the batch after"
        );
        assert_eq!(
            recipe.after.batch.minus(&recipe.before.batch),
            line.change,
            "{context}: the change"
        );
        for (per_unit, written) in [
            (&recipe.before.per_unit, &line.per_unit_before),
            (&recipe.after.per_unit, &line.per_unit_after),
        ] {
            assert_eq!(per_unit.unit(), written.unit, "{context}: the unit");
            assert_eq!(
                shown(per_unit.amount()),
                shown(&written.amount),
                "{context}: the cost per unit"
            );
        }
    }
    let recipe_names: HashMap<RecipeId, &str> = costs
        .recipes
        .iter()
        .map(|recipe| (recipe.recipe_id, recipe.name.as_str()))
        .collect();
    let channel_names: HashMap<ChannelId, String> = channels
        .iter()
        .map(|channel| (channel.id(), channel.name().value().to_string()))
        .collect();
    let named: Vec<(String, String)> = costs
        .margins
        .iter()
        .map(|margin| {
            let Product::Recipe(id) = margin.before.product() else {
                panic!("an article reaches no article changed");
            };
            (
                recipe_names[&id].to_string(),
                channel_names[&margin.before.channel_id()].clone(),
            )
        })
        .collect();
    let written: Vec<(String, String)> = case
        .margins
        .iter()
        .map(|line| (line.product.clone(), line.channel.clone()))
        .collect();
    assert_eq!(
        named, written,
        "{}: the products on their channels",
        case.name
    );
    for (margin, line) in costs.margins.iter().zip(&case.margins) {
        let context = format!("{}: {} on {}", case.name, line.product, line.channel);
        for side in [&margin.before, &margin.after] {
            assert_eq!(
                side.price_including_tax, line.price_including_tax,
                "{context}"
            );
            assert_eq!(side.vat_rate.rate(), Some(&line.vat_rate), "{context}");
            assert_eq!(side.target.as_ref(), Some(&line.target), "{context}");
            assert_eq!(
                side.full_cost.channel_costs.total, line.channel_costs,
                "{context}: the costs of the channel"
            );
        }
        assert_eq!(
            shown_side(&margin.before),
            (
                shown(&line.full_cost_before),
                shown_percent(&line.rate_before),
                Some(line.state_before)
            ),
            "{context}: before"
        );
        assert_eq!(
            shown_side(&margin.after),
            (
                shown(&line.full_cost_after),
                shown_percent(&line.rate_after),
                Some(line.state_after)
            ),
            "{context}: after"
        );
    }
}
