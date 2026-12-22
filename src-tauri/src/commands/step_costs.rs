//! What the steps cost, as the page of a recipe and Appareils show it (CPT-11.10), every figure and
//! sentence written by the core: the costs of the steps of one recipe, at the target hourly rate
//! and the price of the kWh of today at the venue, of the parts counted; the energy of a step
//! for an appliance not yet created, from what was typed, writing nothing; and the screen
//! Appareils, its subtitle, the names without an appliance with their steps, each appliance with
//! the recipes that use it, the price of the kWh of today and the computation of the step of the
//! venue whose energy is highest. Recipes and Profitability meet here, each read through its own
//! use cases.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_kernel::{
    CalendarDay, Duration, Ratio, Sign, joined_in_french, listed_in_french, said_day,
    share_for_drawing, shown_amount, shown_amount_of_a_bill, shown_count, shown_duration,
    shown_number, shown_quantity_value,
};
use comptoir_profitability::{
    Appliance, ApplianceId, ApplianceReading, ApplianceUse, CostOfAStep, CostsOfTheSteps, Dated,
    EnergyOfAStep, KwhPrice, KwhPriceReading, MissingWorkSetting, ReadWorkSettingPorts, Valued,
    WorkSettingOnADay, WorkSettingReading, costs_of_the_steps, energy_of_an_appliance_to_create,
    kwh_of, read_appliances, read_kwh_price, read_target_hourly_rate,
};
use comptoir_recipes::{
    self as recipes, IngredientReading, ReadRecipeOutcome, ReadRecipePorts, RecipeReading,
    read_expanded_recipe, read_steps_with_an_appliance,
};
use uuid::Uuid;

use super::appliances::{KILOWATTS, PERCENT, refused, shown_appliance, shown_with};
use super::full_costs::{OUT_OF_THE_COST, counted_of};
use super::input::typed_number_in;
use super::steps::of_in_french;
use super::work_settings::held_said;
use crate::contract::{
    ApplianceEnergyCheck, ApplianceOnItsPage, AppliancesOnTheirPage, CountedParts, ErrorDto,
    ExactAppliance, ExactAppliances, KwhPriceOnTheAppliances, Ratio as ExactRatio,
    ShownApplianceEnergy, ShownCostOfAStep, ShownNameWithoutAnAppliance, ShownStepHoldingAName,
    ShownTimeOfTheSteps, ShownUseOfAnAppliance, StepCostOnItsPage, StepCostsOnItsPage,
    TypedRefusal, UnknownApplianceOfAStep, WithExact, sentence_of,
};
use crate::profitability::{AppliancesById, FullCostsPorts, appliances_of, step_to_cost};
use crate::venue::{VenueSettingsPorts, VenueSettingsUnit};

/// The whole of a bar of utilisation, in percent.
const A_HUNDRED: i32 = 100;

/// The unit a time of a step may be typed with.
const MINUTES: &str = "min";

/// Where a figure missing is said, the setting it misses.
const RATE_MISSING: &str = "le taux horaire cible manque";
const PRICE_MISSING: &str = "le prix du kWh manque";

/// What the price of the kWh multiplies in a computation: `× 0,25 €`.
fn times_the_price(price: &KwhPrice) -> String {
    format!("\u{D7} {}", shown_amount_of_a_bill(price.amount()))
}

/// The power, the time and the utilisation of an appliance as a computation multiplies them: `6
/// kW × 25 min × 60 %`.
fn power_time_and_utilisation(power: &Ratio, time: Duration, utilisation: &Ratio) -> String {
    format!(
        "{} \u{D7} {} \u{D7} {}",
        shown_with(power, KILOWATTS).0,
        shown_duration(&time),
        shown_with(utilisation, PERCENT).0
    )
}

/// A cost of a step written after its word (`Main d'oeuvre 5,00 €`), or the setting it misses.
fn cost_shown(word: &str, valued: &Valued, missing: &str) -> ShownCostOfAStep {
    match valued {
        Ok(amount) => ShownCostOfAStep {
            shown: format!("{word} {}", shown_amount(amount)),
            is_missing: false,
        },
        Err(_) => ShownCostOfAStep {
            shown: format!("{word} : {missing}"),
            is_missing: true,
        },
    }
}

/// The name of a step that matches no appliance, as its step says it.
fn unknown_appliance_of(name: &str) -> UnknownApplianceOfAStep {
    let quoted = listed_in_french(&[name]);
    UnknownApplianceOfAStep {
        name: name.to_string(),
        said: format!(
            "{quoted} n'est pas un appareil de l'\u{E9}tablissement : l'\u{E9}nergie de cette \
             \u{E9}tape n'est pas compt\u{E9}e."
        ),
        create_shown: format!("Cr\u{E9}er {quoted}"),
    }
}

/// What a step costs as its page shows it: its energy only when energy is counted.
fn step_cost_on_its_page(
    step: &recipes::Step,
    cost: &CostOfAStep,
    price: Option<&KwhPrice>,
    energy_counted: bool,
) -> StepCostOnItsPage {
    let position = u64::try_from(step.position()).expect("a position is from 1");
    let (energy, energy_line, unknown_appliance) = match &cost.energy {
        None => (None, None, None),
        Some(EnergyOfAStep::OfAnAppliance(_)) if !energy_counted => (None, None, None),
        Some(EnergyOfAStep::OfAnAppliance(used)) => {
            let energy = cost_shown("\u{C9}nergie", &used.cost, PRICE_MISSING);
            let line = price.map(|price| {
                format!(
                    "{} : {} {} le kWh",
                    energy.shown,
                    power_time_and_utilisation(
                        used.appliance.power(),
                        used.time,
                        used.appliance.utilisation()
                    ),
                    times_the_price(price)
                )
            });
            (Some(energy), line, None)
        }
        Some(EnergyOfAStep::NameWithoutAnAppliance { name, .. }) => {
            (None, None, Some(unknown_appliance_of(name)))
        }
    };
    StepCostOnItsPage {
        id: step.id().to_string(),
        number: shown_number(position),
        labour: cost
            .labour
            .as_ref()
            .map(|labour| cost_shown("Main d'oeuvre", labour, RATE_MISSING)),
        energy,
        energy_line,
        unknown_appliance,
    }
}

/// A total of the heading at its cost: ` à 13,33 €`, nothing when the cost is missing or not
/// counted.
fn at_its_cost(valued: Option<&Valued>) -> String {
    match valued {
        Some(Ok(amount)) => format!(" \u{E0} {}", shown_amount(amount)),
        _ => String::new(),
    }
}

/// The heading of the steps: their number, then each total that is not nothing, the working time
/// with its labour, each appliance with its energy, the time of the names without an appliance and
/// the resting time, joined as French joins a list (`6, avec 40 min de travail à 13,33 €, 25 min
/// de Four ventilé à 0,38 € et 2 h de repos`), the energy at no cost when it is not counted; the
/// number alone without a time.
fn heading_of(steps: &[recipes::Step], costs: &CostsOfTheSteps, energy_counted: bool) -> String {
    let count = shown_number(u64::try_from(steps.len()).expect("steps fit a u64"));
    let resting = steps
        .iter()
        .filter_map(recipes::Step::resting_time)
        .fold(Duration::ZERO, |total, time| total.plus(time));
    let mut parts = Vec::new();
    if costs.working_time.minutes() > 0 {
        parts.push(format!(
            "{} de travail{}",
            shown_duration(&costs.working_time),
            at_its_cost(costs.labour.as_ref())
        ));
    }
    for ApplianceUse {
        appliance,
        time,
        cost,
        ..
    } in &costs.appliances
    {
        parts.push(format!(
            "{} {}{}",
            shown_duration(time),
            of_in_french(appliance.name().value()),
            at_its_cost(energy_counted.then_some(cost))
        ));
    }
    if costs.without_an_appliance.minutes() > 0 {
        parts.push(format!(
            "{} d'appareil inconnu",
            shown_duration(&costs.without_an_appliance)
        ));
    }
    if resting.minutes() > 0 {
        parts.push(format!("{} de repos", shown_duration(&resting)));
    }
    if parts.is_empty() {
        count
    } else {
        format!("{count}, avec {}", joined_in_french(&parts))
    }
}

/// What a total of the times that is not counted says.
const NOT_COUNTED: &str = "non compt\u{E9}";

/// Each total of the steps that is not nothing as "Les temps" of the panel shows it: the working
/// time with its labour for the batch (`13,33 € la fournée`), `hors du coût` when labour is left
/// out, or the rate missing; each appliance with its energy (`0,38 € d'énergie`), `hors du coût`
/// when energy is left out, or the price missing; the time of the names without an appliance and
/// the resting time, not counted.
fn times_of(
    steps: &[recipes::Step],
    costs: &CostsOfTheSteps,
    energy_counted: bool,
) -> Vec<ShownTimeOfTheSteps> {
    let resting = steps
        .iter()
        .filter_map(recipes::Step::resting_time)
        .fold(Duration::ZERO, |total, time| total.plus(time));
    let time = |label: &str, detail: String, value: &Duration| ShownTimeOfTheSteps {
        label_shown: label.to_string(),
        detail_shown: detail,
        value_shown: shown_duration(value),
    };
    let mut times = Vec::new();
    if costs.working_time.minutes() > 0 {
        let detail = match &costs.labour {
            Some(Ok(amount)) => format!("{} la fourn\u{E9}e", shown_amount(amount)),
            Some(Err(_)) => RATE_MISSING.to_string(),
            None => OUT_OF_THE_COST.to_string(),
        };
        times.push(time("Travail", detail, &costs.working_time));
    }
    for ApplianceUse {
        appliance,
        time: used,
        cost,
        ..
    } in &costs.appliances
    {
        let detail = match cost {
            _ if !energy_counted => OUT_OF_THE_COST.to_string(),
            Ok(amount) => format!("{} d'\u{E9}nergie", shown_amount(amount)),
            Err(_) => PRICE_MISSING.to_string(),
        };
        times.push(time(appliance.name().value(), detail, used));
    }
    if costs.without_an_appliance.minutes() > 0 {
        times.push(time(
            "Appareil inconnu",
            NOT_COUNTED.to_string(),
            &costs.without_an_appliance,
        ));
    }
    if resting.minutes() > 0 {
        times.push(time("Repos", NOT_COUNTED.to_string(), &resting));
    }
    times
}

/// A value of a setting on a day as the domain values it: the value, or the setting missing.
fn value_of<V: comptoir_profitability::WorkSettingValue>(
    on_a_day: &WorkSettingOnADay<V>,
) -> Result<&V, MissingWorkSetting> {
    on_a_day
        .value
        .as_ref()
        .map(Dated::value)
        .map_err(|missing| *missing)
}

/// The costs of the steps of the recipe that has the identifier, as its page shows them, at the
/// target hourly rate and the price of the kWh of today at the venue, of the parts counted; the
/// refusal of a recipe none has. The recipe with its steps, then the appliances they use, then
/// the rate and the price, each read once.
pub async fn read_step_costs_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    id: Uuid,
    counted_parts: CountedParts,
) -> Result<StepCostsOnItsPage, ErrorDto>
where
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: WorkSettingReading<Error = E> + KwhPriceReading<Error = E>,
    E: Display,
{
    let read_ports = ReadRecipePorts {
        recipes: ports.costs.recipes,
        ingredients: ports.costs.ingredient_reading,
        // The steps hold their appliances by their identifiers, read from Profitability below.
        appliances: &(),
    };
    let read = read_expanded_recipe(read_ports, id.into())
        .await
        .map_err(ErrorDto::database)?;
    let expanded = read.map_err(|refusal| match refusal.outcome {
        ReadRecipeOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
            message: sentence_of(&refusal.message),
        },
    })?;
    let recipe = expanded
        .recipes
        .iter()
        .find(|recipe| recipe.id == expanded.recipe_id)
        .expect("an expanded read holds the recipe asked");
    let appliances: AppliancesById =
        appliances_of(ports.costs.appliances, std::slice::from_ref(recipe))
            .await
            .map_err(ErrorDto::database)?;
    let today = ports.costs.station_time.today();
    let reading = || ReadWorkSettingPorts {
        settings: ports.venue,
        station_time: ports.costs.station_time,
    };
    let rate = read_target_hourly_rate(reading(), Some(today))
        .await
        .map_err(ErrorDto::database)?;
    let price = read_kwh_price(reading(), Some(today))
        .await
        .map_err(ErrorDto::database)?;
    let steps_to_cost: Vec<_> = recipe
        .steps
        .iter()
        .map(|step| step_to_cost(step, &appliances))
        .collect();
    let costs = costs_of_the_steps(
        &steps_to_cost,
        value_of(&rate),
        value_of(&price),
        counted_of(counted_parts),
    );
    let known_price = value_of(&price).ok();
    Ok(StepCostsOnItsPage {
        steps: recipe
            .steps
            .iter()
            .zip(&costs.steps)
            .map(|(step, cost)| {
                step_cost_on_its_page(step, cost, known_price, counted_parts.energy)
            })
            .collect(),
        heading: heading_of(&recipe.steps, &costs, counted_parts.energy),
        times: times_of(&recipe.steps, &costs, counted_parts.energy),
    })
}

/// The minutes typed for the time of a step in `field`, with or without `min`: a whole number from
/// 1 to 30 days, refused on its field otherwise.
fn typed_minutes(field: &str, typed: &str) -> Result<Duration, ErrorDto> {
    let number = typed_number_in(field, typed, MINUTES)?;
    let is_whole = number.denominator() == Ratio::one().denominator();
    let minutes = is_whole
        .then(|| i64::try_from(number.numerator()).ok())
        .flatten();
    let reason = if number.sign() == Sign::Positive {
        TypedRefusal::NotADuration
    } else {
        TypedRefusal::NotAboveZero
    };
    match minutes.and_then(|minutes| Duration::of_minutes(minutes, "the time of a step").ok()) {
        Some(time) => Ok(time),
        None => Err(ErrorDto::refused_as_typed(
            field,
            reason,
            "the time of a step is a whole number of minutes from 1 to 43200 (30 days), such as 25",
        )),
    }
}

/// The energy of a step for an appliance not yet created, from its power, its utilisation, 100 %
/// when left blank, and the time of the step, each as typed, at the price of the kWh of today at
/// the venue: written whole, or the price missing. A power or a utilisation an appliance could not
/// hold is refused on its field, as the creation of the appliance refuses it. Nothing is written.
pub async fn check_appliance_energy_inner<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
    check: ApplianceEnergyCheck,
) -> Result<ShownApplianceEnergy, ErrorDto>
where
    U: VenueSettingsUnit<E>,
    E: Display,
{
    let power = typed_number_in("power", &check.power, KILOWATTS)?;
    let utilisation = if check.utilisation.trim().is_empty() {
        None
    } else {
        Some(typed_number_in("utilisation", &check.utilisation, PERCENT)?)
    };
    let time = typed_minutes("time", &check.time)?;
    let price = read_kwh_price(
        ReadWorkSettingPorts {
            settings: ports.unit,
            station_time: ports.station_time,
        },
        None,
    )
    .await
    .map_err(ErrorDto::database)?;
    let energy =
        energy_of_an_appliance_to_create(power, utilisation.clone(), time, value_of(&price))
            .map_err(|refusal| refused(&refusal, "", utilisation.as_ref()))?;
    let computation = power_time_and_utilisation(&energy.power, energy.time, &energy.utilisation);
    Ok(match (&energy.cost, value_of(&price)) {
        (Ok(amount), Ok(price)) => ShownApplianceEnergy {
            said: format!(
                "\u{C9}nergie de l'\u{E9}tape : {computation} {} = {}",
                times_the_price(price),
                shown_amount(amount)
            ),
            is_missing: false,
        },
        _ => ShownApplianceEnergy {
            said: format!("\u{C9}nergie de l'\u{E9}tape : {computation}, {PRICE_MISSING}"),
            is_missing: true,
        },
    })
}

/// The number of appliances as the subtitle of Appareils says it.
fn subtitle_of(count: usize) -> String {
    match count {
        0 => "Aucun appareil dont l'\u{E9}nergie se compte \u{E0} l'\u{E9}tape".to_string(),
        1 => "1 appareil dont l'\u{E9}nergie se compte \u{E0} l'\u{E9}tape".to_string(),
        _ => format!(
            "{} appareils dont l'\u{E9}nergie se compte \u{E0} l'\u{E9}tape",
            shown_number(u64::try_from(count).expect("appliances fit a u64"))
        ),
    }
}

/// The recipes that use an appliance, counted as the column "Sert dans" of Appareils says them:
/// `5 recettes`, `aucune recette`.
fn recipes_counted(count: usize) -> String {
    match count {
        0 => "aucune recette".to_string(),
        _ => shown_count(
            u64::try_from(count).expect("recipes fit a u64"),
            "recette",
            "recettes",
        ),
    }
}

/// The recipes that use an appliance, said within a sentence: `sert dans 5 recettes`.
fn serves_in(count: usize) -> String {
    match count {
        0 => "ne sert dans aucune recette".to_string(),
        _ => format!("sert dans {}", recipes_counted(count)),
    }
}

/// The recipes that use an appliance, said: `Sert dans 5 recettes`.
fn uses_said(count: usize) -> String {
    let said = serves_in(count);
    let mut letters = said.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// What an hour of an appliance draws, and costs at the price of the kWh of today, as its
/// inspector says it: `Une heure de marche : 6 kW × 60 % = 3,6 kWh, soit 0,90 € à 0,25 € le kWh.
/// Chaque étape qui le nomme en paie sa durée.`
fn hour_said(appliance: &Appliance, price: Option<&KwhPrice>) -> String {
    let kwh = appliance.power().times(&appliance.share_of_its_power());
    let drawn = format!(
        "Une heure de marche : {} \u{D7} {} = {}\u{A0}kWh",
        shown_with(appliance.power(), KILOWATTS).0,
        shown_with(appliance.utilisation(), PERCENT).0,
        shown_quantity_value(&kwh)
    );
    let cost = match price {
        Some(price) => format!(
            ", soit {} \u{E0} {} le kWh.",
            shown_amount(&price.amount().times(&kwh)),
            shown_amount_of_a_bill(price.amount())
        ),
        None => ", sans prix du kWh pour la compter.".to_string(),
    };
    format!("{drawn}{cost} Chaque \u{E9}tape qui le nomme en paie sa dur\u{E9}e.")
}

/// The recipes whose steps use an appliance, in the order of their names, each with the time of
/// its steps on it and the energy they cost a batch at the price of the kWh of today, the time
/// alone without a price.
fn uses_of(
    appliance: &Appliance,
    steps: &[&recipes::StepUsingAnAppliance],
    price: Option<&KwhPrice>,
) -> Vec<ShownUseOfAnAppliance> {
    let mut times: Vec<(&recipes::NamedRecipe, Duration)> = Vec::new();
    for step in steps {
        match times
            .iter_mut()
            .find(|(recipe, _)| recipe.id == step.recipe.id)
        {
            Some((_, time)) => *time = time.plus(step.time),
            None => times.push((&step.recipe, step.time)),
        }
    }
    times
        .into_iter()
        .map(|(recipe, time)| {
            let said = match price {
                Some(price) => format!(
                    "{}, {}",
                    shown_duration(&time),
                    shown_amount(&price.amount().times(&kwh_of(appliance, time)))
                ),
                None => shown_duration(&time),
            };
            ShownUseOfAnAppliance {
                recipe_id: recipe.id.to_string(),
                name: recipe.name.clone(),
                said,
            }
        })
        .collect()
}

/// An appliance as Appareils shows it, with the steps that use it, in the order of the names of
/// their recipes, at the price of the kWh of today.
fn appliance_on_its_page(
    appliance: &Appliance,
    steps: &[&recipes::StepUsingAnAppliance],
    count: usize,
    price: Option<&KwhPrice>,
) -> ApplianceOnItsPage {
    let shown = shown_appliance(appliance);
    let said = format!(
        "{} \u{E0} {}, {}",
        shown.power,
        shown.utilisation,
        serves_in(count)
    );
    ApplianceOnItsPage {
        uses_shown: uses_said(count),
        recipes_shown: recipes_counted(count),
        said,
        hour_said: hour_said(appliance, price),
        uses: uses_of(appliance, steps, price),
        uses_meta: (count > 0).then(|| format!("{}, par fourn\u{E9}e", recipes_counted(count))),
        utilisation_drawn: utilisation_drawn(appliance.utilisation()),
        appliance: shown,
    }
}

/// A step of a recipe as Appareils says it: `Étape 3 de Entremets framboise pistache`.
fn step_said(position: i64, recipe: &str) -> String {
    let position = u64::try_from(position).expect("a position is from 1");
    format!("\u{C9}tape {} de {recipe}", shown_number(position))
}

/// The price of the kWh of today, with the days it holds, as Appareils shows it.
fn kwh_price_on_the_appliances(
    price: &WorkSettingOnADay<KwhPrice>,
) -> Option<KwhPriceOnTheAppliances> {
    let today: &CalendarDay = &price.day;
    let dated = price.value.as_ref().ok()?;
    let held = price
        .history
        .iter()
        .find(|held| held.value.id() == dated.id())
        .map(|held| held_said(&held.from, held.until.as_ref(), today))?;
    Some(KwhPriceOnTheAppliances {
        amount: shown_amount_of_a_bill(dated.value().amount()),
        held,
    })
}

/// Where a utilisation in percent, above 0 and 100 at most, is drawn on a bar of 100.
fn utilisation_drawn(utilisation: &Ratio) -> String {
    share_for_drawing(utilisation, &Ratio::from(A_HUNDRED))
        .expect("a hundred is above zero, which has a share")
}

/// The screen Appareils, today at the venue: the steps that use an appliance, in one read of the
/// recipes; the appliances, in one read; and the price of the kWh with its history, in one read,
/// whatever the number of recipes.
pub async fn read_appliances_page_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
) -> Result<AppliancesOnTheirPage, ErrorDto>
where
    R: RecipeReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: KwhPriceReading<Error = E>,
    E: Display,
{
    Ok(read_appliances_page_with_exact_inner(ports).await?.shown)
}

/// The screen Appareils as `read_appliances_page_inner` reads it, with the exact power and
/// utilisation of each appliance and the price of the kWh of today beside it.
pub async fn read_appliances_page_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
) -> Result<WithExact<AppliancesOnTheirPage, ExactAppliances>, ErrorDto>
where
    R: RecipeReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: KwhPriceReading<Error = E>,
    E: Display,
{
    let steps = read_steps_with_an_appliance(ports.costs.recipes)
        .await
        .map_err(ErrorDto::database)?;
    let appliances = read_appliances(ports.costs.appliances)
        .await
        .map_err(ErrorDto::database)?;
    let price = read_kwh_price(
        ReadWorkSettingPorts {
            settings: ports.venue,
            station_time: ports.costs.station_time,
        },
        None,
    )
    .await
    .map_err(ErrorDto::database)?;
    let by_id: HashMap<ApplianceId, &Appliance> = appliances
        .iter()
        .map(|appliance| (appliance.id(), appliance))
        .collect();
    let names_without_an_appliance: Vec<ShownNameWithoutAnAppliance> = steps
        .names_without_an_appliance
        .iter()
        .map(|name| ShownNameWithoutAnAppliance {
            name: name.name.value().to_string(),
            name_shown: listed_in_french(&[name.name.value()]),
            steps: name
                .steps
                .iter()
                .map(|held| ShownStepHoldingAName {
                    recipe_id: held.recipe.id.to_string(),
                    step_id: held.step_id.to_string(),
                    said: format!(
                        "{}, {}",
                        step_said(held.position, &held.recipe.name),
                        shown_duration(&held.time)
                    ),
                })
                .collect(),
        })
        .collect();
    let on_their_page = appliances
        .iter()
        .map(|appliance| {
            let id = recipes::ApplianceId::from(Uuid::from(appliance.id()));
            let using: Vec<&recipes::StepUsingAnAppliance> = steps
                .using_an_appliance
                .iter()
                .filter(|step| step.appliance_id == id)
                .collect();
            let count = steps.recipes_using.get(&id).copied().unwrap_or(0);
            appliance_on_its_page(appliance, &using, count, value_of(&price).ok())
        })
        .collect();

    // The step whose energy is highest, the first in the order of the recipes among equals.
    let mut highest: Option<(&recipes::StepUsingAnAppliance, &Appliance, Ratio)> = None;
    for step in &steps.using_an_appliance {
        let id = ApplianceId::from(Uuid::from(step.appliance_id));
        // Never missing: the appliances are read after the steps, and none is deleted.
        let appliance = by_id
            .get(&id)
            .unwrap_or_else(|| panic!("Profitability keeps no appliance {id}, which a step uses."));
        let kwh = kwh_of(appliance, step.time);
        if highest
            .as_ref()
            .is_none_or(|(_, _, most)| kwh.compare(most) == Sign::Positive)
        {
            highest = Some((step, appliance, kwh));
        }
    }
    let example_step = match (highest, value_of(&price)) {
        (Some((step, appliance, kwh)), Ok(price)) => Some(format!(
            "{} : {} {} = {} pour la fourn\u{E9}e",
            step_said(step.position, &step.recipe.name),
            power_time_and_utilisation(appliance.power(), step.time, appliance.utilisation()),
            times_the_price(price),
            shown_amount(&price.amount().times(&kwh))
        )),
        _ => None,
    };
    let exact = ExactAppliances {
        appliances: appliances
            .iter()
            .map(|appliance| ExactAppliance {
                id: appliance.id().to_string(),
                power: ExactRatio::of(appliance.power()),
                utilisation: ExactRatio::of(appliance.utilisation()),
            })
            .collect(),
        kwh_price: value_of(&price)
            .ok()
            .map(|price| ExactRatio::of(price.amount().euros())),
    };
    let shown = AppliancesOnTheirPage {
        subtitle: subtitle_of(appliances.len()),
        day_shown: said_day(&price.day),
        names_count_shown: shown_number(
            u64::try_from(names_without_an_appliance.len()).expect("names fit a u64"),
        ),
        names_without_an_appliance,
        appliances: on_their_page,
        kwh_price: kwh_price_on_the_appliances(&price),
        example_step,
    };
    Ok(WithExact { shown, exact })
}

/// The Tauri commands of what the steps cost, each its operation on the Purchasing, the Recipes
/// and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ApplianceEnergyCheck, AppliancesOnTheirPage, CountedParts, ErrorDto, ShownApplianceEnergy,
        StepCostsOnItsPage,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The costs of the steps of one recipe as its page shows them, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_step_costs(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        id: Uuid,
        counted_parts: CountedParts,
    ) -> Result<StepCostsOnItsPage, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_step_costs_inner(&ports, id, counted_parts).await
    }

    /// The energy of a step for an appliance not yet created, as typed: nothing is written.
    #[tauri::command]
    #[specta::specta]
    pub async fn check_appliance_energy(
        venue: State<'_, VenueSettings>,
        check: ApplianceEnergyCheck,
    ) -> Result<ShownApplianceEnergy, ErrorDto> {
        super::check_appliance_energy_inner(&venue.ports().await, check).await
    }

    /// The screen Appareils.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_appliances_page(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
    ) -> Result<AppliancesOnTheirPage, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_appliances_page_inner(&ports).await
    }
}
