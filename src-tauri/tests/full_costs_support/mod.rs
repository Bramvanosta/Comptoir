//! The example data set of M2 in memory, composed into the ports of the full costs as the
//! application composes them on SQLite (`FullCostsPorts`): Purchasing and Recipes as the costs keep
//! them (`costs_support`), the recipes with their steps, and the venue's stores of Profitability
//! holding the venue, its settings, its appliances, its channels and its sales, read on the set's
//! today. And the operations' answers read by their figures.

use comptoir_example_data::{
    Bound, ChannelCase, CostPart, ExampleChargePeriod, ExampleProduct, FullCostCase, MissingReason,
    ProductKind, TargetState, example_data,
};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit,
};
use comptoir_kernel::{
    Amount, Ratio, shown_amount, shown_by_reference_unit, shown_percentage, shown_quantity_value,
};
use comptoir_lib::contract::{
    CountedParts, FullCostPartKind, MarginStateShown, ShownChannelOfAProduct, ShownFullCost,
    ShownMargin, SoldProduct,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_profitability::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryFixedCharges, InMemoryKwhPrices, InMemoryVenue,
    InMemoryVenueSettings, InMemoryWorkSettings, a_channel, a_sale, a_venue, an_appliance,
};
use comptoir_profitability::{
    ChargePeriod, Dated, FixedCharge, FixedChargeAmountDescription, FixedChargeDescription,
    KwhPrice, Product, ProductionHours, TargetHourlyRate,
};
use comptoir_purchasing::testing::InMemoryPurchasing;
use comptoir_recipes::testing::{InMemoryIngredients, InMemoryRecipes};
use uuid::Uuid;

use crate::costs_support::{Station, the_example_set_with_its_steps};

/// The venue's stores of Profitability as the example data set fills them: the venue, subject to
/// VAT, its fixed charges, its settings of the work, its appliances, its price of the kWh, its
/// channels and its sales.
pub fn venue_of_the_set() -> InMemoryVenueSettings {
    let set = example_data();
    let charges: Vec<FixedCharge> = set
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
    let rates: Vec<Dated<TargetHourlyRate>> = set
        .target_hourly_rates
        .iter()
        .map(|rate| {
            let value = TargetHourlyRate::of(rate.amount.clone())
                .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            Dated::new(rate.id.into(), rate.date, value)
        })
        .collect();
    let hours: Vec<Dated<ProductionHours>> = set
        .production_hours
        .iter()
        .map(|hours| {
            let value = ProductionHours::of(hours.hours_per_week.clone(), hours.weeks_per_year)
                .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            Dated::new(hours.id.into(), hours.date, value)
        })
        .collect();
    let prices: Vec<Dated<KwhPrice>> = set
        .kwh_prices
        .iter()
        .map(|price| {
            let value = KwhPrice::of(price.amount.clone())
                .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            Dated::new(price.id.into(), price.date, value)
        })
        .collect();
    let appliances: Vec<_> = set
        .appliances
        .iter()
        .map(|appliance| {
            an_appliance()
                .with_id(appliance.id.into())
                .named(appliance.name)
                .of_power(appliance.power.clone())
                .used_at(appliance.utilisation.clone())
                .build()
        })
        .collect();
    let channels: Vec<_> = set
        .channels
        .iter()
        .map(|channel| {
            let built = a_channel().with_id(channel.id.into()).named(channel.name);
            let built = match &channel.default_vat_rate {
                Some(rate) => built.with_vat_rate(rate.clone()),
                None => built,
            };
            let built = match &channel.flat_amount_per_piece {
                Some(amount) => built.with_flat_amount(amount.clone()),
                None => built,
            };
            let built = match &channel.target_margin_rate {
                Some(rate) => built.aiming_at(rate.clone()),
                None => built,
            };
            built.build()
        })
        .collect();
    let sales: Vec<_> = set
        .sales
        .iter()
        .map(|sale| {
            let product = match sale.product {
                ExampleProduct::Recipe(id) => Product::Recipe(id.into()),
                ExampleProduct::Article(id) => Product::Article(id.into()),
            };
            let built = a_sale()
                .with_id(sale.id.into())
                .of(product)
                .on(sale.channel_id.into())
                .at(sale.price.clone());
            let built = match &sale.vat_rate {
                Some(rate) => built.with_vat_rate(rate.clone()),
                None => built,
            };
            sale.packaging.iter().fold(built, |built, packaging| {
                built.packed_in(
                    packaging.id.into(),
                    packaging.article_id.into(),
                    packaging.quantity_per_piece.clone(),
                )
            })
        })
        .map(comptoir_profitability::testing::SaleBuilder::build)
        .collect();
    InMemoryVenueSettings {
        venue: InMemoryVenue::holding(a_venue().build()),
        charges: InMemoryFixedCharges::holding(&charges),
        work: InMemoryWorkSettings::holding(&rates, &hours),
        appliances: InMemoryAppliances::holding(&appliances),
        kwh_prices: InMemoryKwhPrices::holding(&prices),
        channels: InMemoryChannels::holding(&channels).selling(&sales),
        ..InMemoryVenueSettings::default()
    }
}

/// Purchasing, Recipes and the venue's stores of Profitability in memory on a day at the venue.
pub struct StationOfM2 {
    pub contexts: Station,
    pub venue: InMemoryWriteUnit<InMemoryVenueSettings>,
}

/// The ports of the full costs on the stores in memory.
pub type FullCostsInMemory<'a> = FullCostsPorts<
    'a,
    InMemoryWriteUnit<InMemoryPurchasing>,
    InMemoryWriteUnit<InMemoryRecipes>,
    InMemoryIngredients,
    InMemoryWriteUnit<InMemoryVenueSettings>,
    InMemoryWriteUnit<InMemoryVenueSettings>,
    InMemoryFailure,
>;

impl StationOfM2 {
    /// The venue's stores holding `venue` beside what Purchasing and Recipes keep, read on a day at
    /// the venue (`2026-11-30`).
    pub fn of(contexts: Station, venue: InMemoryVenueSettings, day: &str) -> Self {
        let recorder = ChangeRecorder::new(
            std::sync::Arc::new(FixedClock::at(time(&format!("{day}T12:00:00Z")))),
            std::sync::Arc::new(IdsInOrder::default()),
            example_station(),
        );
        // The stores read the journal of their unit, so a write of the venue can be undone.
        let journal = InMemoryJournal::default();
        Self {
            contexts,
            venue: InMemoryWriteUnit::on(journal.clone(), venue.reading(journal), recorder),
        }
    }

    /// The ports of the full costs, as `FullCostsPorts::of` composes them on SQLite: the
    /// appliances of the steps read from the venue's stores.
    pub fn ports(&self) -> FullCostsInMemory<'_> {
        FullCostsPorts {
            costs: CostsPorts {
                purchasing: &self.contexts.purchasing,
                station_time: &self.contexts.station_time,
                recipes: &self.contexts.recipes,
                ingredient_reading: &self.contexts.ingredients,
                appliances: &self.venue,
            },
            venue: &self.venue,
            not_kept: InMemoryFailure,
        }
    }
}

/// The example data set of M2 in memory, on its today.
pub fn the_example_of_m2() -> StationOfM2 {
    let today = example_data().today.to_string();
    StationOfM2::of(
        the_example_set_with_its_steps().on(&today),
        venue_of_the_set(),
        &today,
    )
}

/// The identifier of a recipe or an article of the example data set, by its name.
pub fn id_of_example(name: &str) -> Uuid {
    let set = example_data();
    let recipes = set.recipes.iter().map(|recipe| (recipe.name, recipe.id));
    let articles = set
        .articles
        .iter()
        .map(|article| (article.name, article.id));
    let channels = set
        .channels
        .iter()
        .map(|channel| (channel.name, channel.id));
    recipes
        .chain(articles)
        .chain(channels)
        .find_map(|(named, id)| (named == name).then_some(id))
        .unwrap_or_else(|| panic!("The example data set has no {name}."))
}

/// A figure written as the core writes it: a space that never breaks before `€` and `%`, as
/// `3,74 €` and `40,3 %` are written in the ticket with a plain space.
pub fn written(figure: &str) -> String {
    figure
        .replace(" €", "\u{A0}\u{20AC}")
        .replace(" %", "\u{A0}%")
}

/// A figure of a reference case as the core writes it, after `au moins` or `au plus` when the case
/// writes it bounded.
fn bounded(shown: String, bound: Bound) -> String {
    match bound {
        Bound::Equal => shown,
        Bound::AtLeast => format!("au moins {shown}"),
        Bound::AtMost => format!("au plus {shown}"),
    }
}

/// A rate in percent as a setting of a channel is written: `10 %`, `5,5 %`.
fn rate_written(rate: &Ratio) -> String {
    format!("{}\u{A0}%", shown_quantity_value(rate))
}

/// The kind of a part the panel shows for a part of a reference case; none for the purchase price
/// of an article, which has no full cost of a recipe.
fn kind_of(part: CostPart) -> Option<FullCostPartKind> {
    match part {
        CostPart::Material => Some(FullCostPartKind::Material),
        CostPart::Labour => Some(FullCostPartKind::Labour),
        CostPart::Energy => Some(FullCostPartKind::Energy),
        CostPart::Workshop => Some(FullCostPartKind::Workshop),
        CostPart::PurchasePrice => None,
    }
}

/// The figures of a full cost answered that differ from those its reference case writes, with
/// labour or without it: each part per unit, the cost per unit and its unit, the batch, and what it
/// misses.
fn differences_of_the_cost(
    case: &FullCostCase,
    shown: &ShownFullCost,
    counted_parts: CountedParts,
) -> Vec<String> {
    let mut differences = Vec::new();
    let (batch, per_unit, said) = if counted_parts.labour {
        (&case.batch, &case.per_unit, "with labour")
    } else {
        (
            &case.batch_without_labour,
            &case.per_unit_without_labour,
            "without labour",
        )
    };
    for part in &case.parts {
        let Some(kind) = kind_of(part.part) else {
            continue;
        };
        let found = shown.parts.iter().find(|shown| shown.part == kind);
        if found.map(|found| found.value_shown.clone()) != Some(shown_amount(&part.per_unit.value))
        {
            differences.push(format!("the part {kind:?} per unit {said}"));
        }
    }
    if shown.cost_shown != bounded(shown_amount(&per_unit.value.amount), per_unit.bound) {
        differences.push(format!("the cost per unit {said}"));
    }
    if shown.per_shown != shown_by_reference_unit(per_unit.value.unit) {
        differences.push(format!("the unit {said}"));
    }
    if shown.batch_shown != bounded(shown_amount(&batch.value), batch.bound) {
        differences.push(format!("the batch {said}"));
    }
    let missing: Vec<(String, String)> = case
        .missing
        .iter()
        .map(|line| {
            let reason = match (line.reason, line.step) {
                (MissingReason::NoOffer, _) => "aucune offre".to_string(),
                (MissingReason::NameWithoutAnAppliance, Some(step)) => {
                    format!("appareil inconnu, \u{E9}tape {step}")
                }
                (MissingReason::NameWithoutAnAppliance, None) => "appareil inconnu".to_string(),
            };
            (line.missing.clone(), reason)
        })
        .collect();
    let answered: Vec<(String, String)> = shown
        .missing
        .iter()
        .map(|missing| (missing.name.clone(), missing.said_shown.clone()))
        .collect();
    if answered != missing {
        differences.push(format!("what it misses {said}"));
    }
    differences
}

/// The figures of the margin of a product on a channel answered that differ from those its
/// reference case writes on that channel.
fn differences_of_the_margin(case: &ChannelCase, shown: &ShownMargin) -> Vec<String> {
    let mut differences = Vec::new();
    let on = &case.channel;
    let mut differ = |what: &str, answered: Option<&String>, written: String| {
        if answered != Some(&written) {
            differences.push(format!("{what} on {on}"));
        }
    };
    differ(
        "the price including tax",
        Some(&shown.price_shown),
        shown_amount(&case.price_including_tax),
    );
    differ(
        "the VAT rate",
        shown.vat_rate_shown.as_ref(),
        rate_written(&case.vat_rate),
    );
    differ(
        "the price excluding tax",
        shown.price_excluding_tax_shown.as_ref(),
        shown_amount(&case.price_excluding_tax),
    );
    let flat = case
        .costs
        .iter()
        .find(|line| line.cost == "Flat amount per piece");
    differ(
        "the flat amount",
        Some(&shown.flat_amount_shown),
        flat.map_or_else(|| "aucun".to_string(), |line| shown_amount(&line.amount)),
    );
    let packaging: Vec<&Amount> = case
        .costs
        .iter()
        .filter(|line| line.cost != "Flat amount per piece")
        .map(|line| &line.amount)
        .collect();
    differ(
        "the packaging",
        Some(&shown.packaging_shown),
        if packaging.is_empty() {
            "aucun".to_string()
        } else {
            shown_amount(
                &packaging
                    .into_iter()
                    .fold(Amount::zero(), |sum, cost| sum.plus(cost)),
            )
        },
    );
    differ(
        "the full cost on the channel",
        Some(&shown.full_cost_shown),
        bounded(shown_amount(&case.full_cost.value), case.full_cost.bound),
    );
    differ(
        "the margin",
        shown.margin_shown.as_ref(),
        shown_amount(&case.margin.value),
    );
    differ(
        "the margin rate",
        shown.rate_shown.as_ref(),
        shown_percentage(&case.margin_rate.value),
    );
    let at_most = (case.margin.bound == Bound::AtMost).then(|| "au plus".to_string());
    if shown.at_most_shown != at_most {
        differences.push(format!("the bound of the margin on {on}"));
    }
    let state = match case.state {
        TargetState::Reached => MarginStateShown::Reached,
        TargetState::Under => MarginStateShown::Under,
        TargetState::Incomplete => MarginStateShown::Incomplete,
    };
    if shown.state != state {
        differences.push(format!("the state on {on}"));
    }
    let note = shown.note_shown.clone().unwrap_or_default();
    let target = rate_written(&case.target);
    let has_its_minimum_price = match &case.minimum_price {
        Some(price) => note.contains(&shown_amount(price)) && note.contains(&target),
        None => !note.contains("\u{E0} l'objectif") && !note.contains("Il faudrait"),
    };
    if !has_its_minimum_price {
        differences.push(format!("the minimum price on {on}"));
    }
    differences
}

/// What the operations answered of one product: its full cost with labour and without it, a
/// recipe's only, and its margins on every channel.
pub struct Answered {
    pub with_labour: Option<ShownFullCost>,
    pub without_labour: Option<ShownFullCost>,
    pub channels: Vec<ShownChannelOfAProduct>,
}

/// The figures the operations answered of a product that differ from those its reference case
/// writes: its full cost with and without labour, part by part, and its margin on each channel it
/// is sold on, none on the others.
pub fn differences_from(case: &FullCostCase, answered: &Answered) -> Vec<String> {
    let mut differences = Vec::new();
    if case.kind == ProductKind::Recipe {
        for (shown, labour) in [
            (&answered.with_labour, CountedParts::ALL),
            (
                &answered.without_labour,
                CountedParts {
                    labour: false,
                    ..CountedParts::ALL
                },
            ),
        ] {
            match shown {
                Some(shown) => differences.extend(differences_of_the_cost(case, shown, labour)),
                None => differences.push(format!("no full cost {labour:?}")),
            }
        }
    }
    for channel in &answered.channels {
        let written = case
            .channels
            .iter()
            .find(|written| written.channel == channel.name);
        match (written, &channel.margin) {
            (Some(written), Some(margin)) => {
                differences.extend(differences_of_the_margin(written, margin));
            }
            (None, None) => {}
            (Some(_), None) => differences.push(format!("not sold on {}", channel.name)),
            (None, Some(_)) => differences.push(format!("sold on {}", channel.name)),
        }
    }
    for written in &case.channels {
        if !answered
            .channels
            .iter()
            .any(|channel| channel.name == written.channel)
        {
            differences.push(format!("no channel {}", written.channel));
        }
    }
    differences
}

/// The product of a reference case, as the operations name it.
pub fn product_of_the_case(case: &FullCostCase) -> SoldProduct {
    SoldProduct {
        kind: match case.kind {
            ProductKind::Recipe => comptoir_lib::contract::ProductKind::Recipe,
            ProductKind::Article => comptoir_lib::contract::ProductKind::Article,
        },
        id: id_of_example(&case.product),
    }
}
