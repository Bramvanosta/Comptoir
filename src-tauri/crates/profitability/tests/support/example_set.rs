//! The example data set as the material cost takes it, and the check of a line against its
//! reference case.
//!
//! Profitability lists no other context, its tests included (tests/dependency_rules.rs), so the
//! inputs Recipes and Purchasing give it are made here from the example data by the rules
//! `reference-cases.md` writes for the person who computes it by hand: the quantity bought is the
//! quantity divided by one minus the loss; the unit price of an article is the latest price of its
//! preferred offer dated on or before the day, divided by its pack size, for the reference
//! quantity of the article. The same set read through Recipes and Purchasing themselves is the
//! composition of the app crate.

use std::cmp::Ordering;

use comptoir_example_data::{
    ExampleArticle, ExampleChargePeriod, ExampleComponent, ExampleData, ExampleOffer,
    ExampleRecipe, ExampleStep, ReferenceLine, example_data,
};
use comptoir_kernel::{
    CalendarDay, Conversion, Duration, Quantity, QuantityOutcome, Ratio, Sign, Unit,
    folded_for_a_search,
};
use comptoir_profitability::{
    Appliance, ApplianceOfAStepToCost, ArticleId, ArticlePrice, ArticleToCost, ChargePeriod,
    ComponentId, ComponentToCost, CostLine, Dated, FixedCharge, FixedChargeAmountDescription,
    FixedChargeDescription, History, IngredientToCost, KwhPrice, NestedRecipeToCost,
    NoUnitPriceReason, OfferId, OfferToCost, ProductionHours, RecipeId, RecipeToCost,
    SettingsToCost, StepApplianceToCost, StepToCost, TargetHourlyRate,
};

use super::{conversion, unit_price};

const PERCENT: i32 = 100;

/// The recipes and the articles of the example data set, as the costs take them.
pub struct ExampleSetToCost {
    /// Every recipe of the set, each after every recipe it holds.
    pub recipes: Vec<RecipeToCost>,
    pub articles: Vec<ArticleToCost>,
}

/// The weight of a piece of an article, as the conversion it holds.
fn conversions_of(article: &ExampleArticle) -> Vec<Conversion> {
    article
        .piece_weight
        .iter()
        .map(|weight| conversion(Quantity::of(1, Unit::Piece), weight.clone()))
        .collect()
}

/// The unit price of an article on a day: the latest price of its preferred offer dated on or
/// before the day, divided by its pack size brought to the reference quantity of the article.
fn price_of(set: &ExampleData, article: &ExampleArticle, day: CalendarDay) -> ArticlePrice {
    let Some(offer) = set
        .offers
        .iter()
        .find(|offer| offer.article_id == article.id && offer.is_preferred)
    else {
        return Err(NoUnitPriceReason::NoOffer);
    };
    price_at(set, article, offer, day)
}

/// The unit price of an article at one of its offers on a day: the latest price of the offer dated
/// on or before the day, divided by its pack size brought to the reference quantity of the
/// article.
fn price_at(
    set: &ExampleData,
    article: &ExampleArticle,
    offer: &ExampleOffer,
    day: CalendarDay,
) -> ArticlePrice {
    let Some(price) = set
        .purchase_prices
        .iter()
        .filter(|price| price.offer_id == offer.id && price.date.compare(&day) != Sign::Positive)
        .max_by(|first, second| Ordering::from(first.date.compare(&second.date)))
    else {
        return Err(NoUnitPriceReason::NoPrice);
    };
    let per = article.unit.reference_quantity();
    let conversions = conversions_of(article);
    let pack = offer
        .pack_size
        .in_unit(per.unit(), conversions.first())
        .map_err(|refusal| {
            let QuantityOutcome::MissingConversion { from, to } = refusal.outcome;
            NoUnitPriceReason::PackDoesNotConvert { from, to }
        })?;
    Ok(unit_price(price.amount.clone(), &pack))
}

/// The offers of an article, each with the unit price of the article at it on a day; the set has
/// no variant.
fn offers_of(set: &ExampleData, article: &ExampleArticle, day: CalendarDay) -> Vec<OfferToCost> {
    set.offers
        .iter()
        .filter(|offer| offer.article_id == article.id)
        .map(|offer| OfferToCost {
            id: OfferId::from(offer.id),
            price: price_at(set, article, offer, day),
            priced_on: None,
            variant_id: None,
            is_preferred: offer.is_preferred,
            is_preferred_in_variant: false,
        })
        .collect()
}

/// The quantity bought of an ingredient: its quantity divided by one minus its loss.
fn bought(quantity: &Quantity, loss: Option<&Ratio>) -> Quantity {
    let Some(loss) = loss else {
        return quantity.clone();
    };
    let kept = Ratio::from(PERCENT).minus(loss);
    let factor = Ratio::from(PERCENT)
        .divided_by(&kept)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    quantity.times(&factor)
}

fn component_of(component: &ExampleComponent) -> ComponentToCost {
    match component {
        ExampleComponent::Recipe(nested) => ComponentToCost::Recipe(NestedRecipeToCost {
            id: ComponentId::from(nested.id),
            recipe_id: RecipeId::from(nested.nested_recipe_id),
            quantity: nested.quantity.clone(),
            on_demand: false,
        }),
        ExampleComponent::Ingredient(ingredient) => ComponentToCost::Ingredient(IngredientToCost {
            id: ComponentId::from(ingredient.id),
            article_id: ArticleId::from(ingredient.article_id),
            quantity: ingredient.quantity.clone(),
            quantity_bought: bought(&ingredient.quantity, ingredient.loss.as_ref()),
            offer_id: None,
            variant_id: None,
            on_demand: ingredient.on_demand,
        }),
    }
}

/// A time of a step of the example data, in whole minutes as a person types it.
fn duration_of(minutes: i64) -> Duration {
    Duration::of_minutes(minutes, "a time of a step of the example data")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The times of a step: its appliance is a name, matched to an appliance of the venue by the
/// application alone, so a name without an appliance here.
fn step_of(step: &ExampleStep) -> StepToCost {
    let appliance = step
        .appliance
        .zip(step.appliance_time)
        .map(|(name, minutes)| StepApplianceToCost {
            appliance: ApplianceOfAStepToCost::NameWithoutAnAppliance(name.to_string()),
            time: duration_of(minutes),
        });
    StepToCost {
        working_time: step.working_time.map(duration_of),
        appliance,
    }
}

fn recipe_of(recipe: &ExampleRecipe) -> RecipeToCost {
    RecipeToCost {
        id: RecipeId::from(recipe.id),
        name: recipe.name.to_string(),
        r#yield: recipe.r#yield.quantity.clone(),
        components: recipe.components.iter().map(component_of).collect(),
        steps: recipe.steps.iter().map(step_of).collect(),
    }
}

/// The example data set as the material cost takes it, its prices those of a day: by default the
/// set's today, on which its figures are those of the reference cases.
pub fn example_set_to_cost(day: Option<CalendarDay>) -> ExampleSetToCost {
    let set = example_data();
    let day = day.unwrap_or(set.today);
    ExampleSetToCost {
        recipes: set.recipes.iter().map(recipe_of).collect(),
        articles: set
            .articles
            .iter()
            .map(|article| ArticleToCost {
                id: ArticleId::from(article.id),
                name: article.name.to_string(),
                price: price_of(&set, article, day),
                priced_on: None,
                conversions: conversions_of(article),
                offers: offers_of(&set, article, day),
                variants: Vec::new(),
            })
            .collect(),
    }
}

/// The appliances of the example data, as the venue keeps them.
pub fn appliances_of_the_set() -> Vec<Appliance> {
    example_data()
        .appliances
        .iter()
        .map(|appliance| {
            comptoir_profitability::testing::an_appliance()
                .with_id(appliance.id.into())
                .named(appliance.name)
                .of_power(appliance.power.clone())
                .used_at(appliance.utilisation.clone())
                .build()
        })
        .collect()
}

/// The recipes with each step whose appliance is a name linked to the appliance of that name,
/// whatever its accents and the case of its letters, as the application links a name to an
/// appliance of the venue; a name that matches none stays a name without an appliance.
pub fn linked_to(mut recipes: Vec<RecipeToCost>, appliances: &[Appliance]) -> Vec<RecipeToCost> {
    let used = recipes
        .iter_mut()
        .flat_map(|recipe| &mut recipe.steps)
        .filter_map(|step| step.appliance.as_mut());
    for used in used {
        if let ApplianceOfAStepToCost::NameWithoutAnAppliance(name) = &used.appliance {
            let folded = folded_for_a_search(name);
            if let Some(appliance) = appliances
                .iter()
                .find(|appliance| appliance.folded_name() == folded)
            {
                used.appliance = ApplianceOfAStepToCost::Appliance(appliance.clone());
            }
        }
    }
    recipes
}

/// The recipes of the example data set with their steps linked to the appliances of the set, as
/// the application reads them: "Four à sole" alone stays a name without an appliance.
pub fn recipes_of_the_set_linked() -> Vec<RecipeToCost> {
    linked_to(example_set_to_cost(None).recipes, &appliances_of_the_set())
}

fn history_of<V: comptoir_profitability::WorkSettingValue>(values: Vec<Dated<V>>) -> History<V> {
    History::of(values).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The settings of the venue of the example data set, each with its history, as the venue keeps
/// them.
pub fn settings_of_the_set() -> SettingsToCost {
    let set = example_data();
    let fixed_charges = set
        .fixed_charges
        .iter()
        .map(|charge| {
            let amounts = charge
                .amounts
                .iter()
                .map(|amount| FixedChargeAmountDescription {
                    id: amount.id.into(),
                    date: amount.date,
                    amount: amount.amount.clone(),
                    period: match amount.period {
                        ExampleChargePeriod::Month => ChargePeriod::Month,
                        ExampleChargePeriod::Year => ChargePeriod::Year,
                    },
                })
                .collect();
            FixedCharge::define(FixedChargeDescription {
                id: charge.id.into(),
                name: charge.name.to_string(),
                amounts,
            })
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        })
        .collect();
    let rates = set.target_hourly_rates.iter().map(|rate| {
        let value = TargetHourlyRate::of(rate.amount.clone())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        Dated::new(rate.id.into(), rate.date, value)
    });
    let hours = set.production_hours.iter().map(|hours| {
        let value = ProductionHours::of(hours.hours_per_week.clone(), hours.weeks_per_year)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        Dated::new(hours.id.into(), hours.date, value)
    });
    let prices = set.kwh_prices.iter().map(|price| {
        let value = KwhPrice::of(price.amount.clone())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        Dated::new(price.id.into(), price.date, value)
    });
    SettingsToCost {
        target_hourly_rate: history_of(rates.collect()),
        production_hours: history_of(hours.collect()),
        fixed_charges,
        kwh_price: history_of(prices.collect()),
    }
}

/// Whether two quantities are the same, whatever units of one dimension they are written in.
fn is_same_quantity(first: Option<&Quantity>, second: Option<&Quantity>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => first.compare(second, None) == Ok(Sign::Zero),
        (first, second) => first.is_none() && second.is_none(),
    }
}

/// The figures of a line that differ from those its reference line writes, by their names.
pub fn differences_of(line: &CostLine, reference: &ReferenceLine) -> Vec<&'static str> {
    let bought = match line {
        CostLine::Ingredient(line) => &line.component.quantity_bought,
        CostLine::NestedRecipe(line) => &line.component.quantity,
    };
    let mut differences = Vec::new();
    if !is_same_quantity(Some(bought), Some(&reference.bought)) {
        differences.push("quantity bought");
    }
    let Ok(priced) = line.line_cost() else {
        if reference.cost.is_some() {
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

/// Holds that a line of a material cost has the figures its reference line writes: the quantity
/// bought, the converted quantity, the unit price and the cost, each compared whatever unit it is
/// written in, since the file writes 2 500 g where the cost converts to 2,5 kg.
#[track_caller]
pub fn assert_costs_as_written(line: &CostLine, reference: &ReferenceLine) {
    let differences = differences_of(line, reference);
    assert!(
        differences.is_empty(),
        "the line of {} differs from the file in: {}",
        reference.component,
        differences.join(", ")
    );
}
