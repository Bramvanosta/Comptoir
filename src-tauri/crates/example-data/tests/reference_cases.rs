//! A program reads the file of reference cases: each case gives its recipe, its lines and its total,
//! and a case it cannot read whole is refused naming its line. The cases of
//! `reference-cases.test.ts`, one test each.

use comptoir_example_data::{PerUnit, ReferenceCase, ReferenceLine, parse_reference_cases};
use comptoir_kernel::{Amount, Quantity, Ratio, Unit, UnitPrice};

// A case of one recipe, valid, as the lines of a file: the tests change one line and read it.
const HEADING: usize = 3;
const YIELD: usize = 5;
const FIRST_ROW: usize = 9;
const SECOND_ROW: usize = 10;
const TOTAL: usize = 12;
const PER_UNIT: usize = 14;

fn a_case() -> Vec<&'static str> {
    vec![
        "# Reference cases, an example",
        "",
        "## Meringue italienne",
        "",
        "Yield: 600 g",
        "",
        "| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |",
        "| --- | --- | --- | --- | --- | --- | --- |",
        "| Citron vert | 1 piece | 60 % | 2,5 pieces | 200 g | no price | no price |",
        "| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € |",
        "",
        "Total: 0,675 €",
        "",
        "Per unit: 1,13 € per kg, rounded to the cent",
    ]
}

/// The case with its line of a number replaced, or removed when given no text.
fn with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

/// The case with a line added after its last one.
fn with_line_added(text: &'static str) -> String {
    let mut lines = a_case();
    lines.push(text);
    lines.join("\n")
}

fn refusal_of(text: &str) -> String {
    match parse_reference_cases(text) {
        Ok(_) => "no refusal".to_string(),
        Err(malformed) => malformed.to_string(),
    }
}

#[test]
fn reads_a_case_its_recipe_its_yield_its_lines_its_total_and_its_cost_per_unit() {
    let read = parse_reference_cases(&a_case().join("\n")).expect("the case is read");

    assert_eq!(
        read,
        [ReferenceCase {
            recipe: "Meringue italienne".to_string(),
            r#yield: Quantity::of(600, Unit::Gram),
            lines: vec![
                ReferenceLine {
                    component: "Citron vert".to_string(),
                    quantity: Quantity::of(1, Unit::Piece),
                    loss: Some(Ratio::from(60)),
                    bought: Quantity::of(Ratio::of(5, 2), Unit::Piece),
                    converted: Some(Quantity::of(200, Unit::Gram)),
                    unit_price: None,
                    cost: None,
                    on_demand: false,
                },
                ReferenceLine {
                    component: "Sucre semoule".to_string(),
                    quantity: Quantity::of(500, Unit::Gram),
                    loss: None,
                    bought: Quantity::of(500, Unit::Gram),
                    converted: None,
                    unit_price: Some(
                        UnitPrice::of(&Amount::of_cents(135), &Quantity::of(1, Unit::Kilogram))
                            .expect("a unit price"),
                    ),
                    cost: Some(Amount::of_cents(675).times(&Ratio::of(1, 10))),
                    on_demand: false,
                },
            ],
            total: Amount::of_cents(675).times(&Ratio::of(1, 10)),
            per_unit: PerUnit {
                amount: Amount::of_cents(113),
                unit: Unit::Kilogram,
            },
        }]
    );
}

#[test]
fn cpt_14_14_reads_a_line_on_demand_its_cost_written_after_it() {
    let text = with_line(
        SECOND_ROW,
        Some("| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 €, on demand |"),
    );

    let cases = parse_reference_cases(&text).expect("a case");

    let sugar = &cases[0].lines[1];
    assert!(sugar.on_demand);
    assert_eq!(
        sugar.cost,
        Some(Amount::of_cents(675).times(&Ratio::of(1, 10)))
    );
    assert!(!cases[0].lines[0].on_demand);
}

#[test]
fn refuses_each_malformed_line_naming_its_line() {
    let refused = [
        (
            "a line of six cells",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a line of eight cells",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € | x |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a line without its component",
            with_line(
                SECOND_ROW,
                Some("|  | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a unit it does not know",
            with_line(YIELD, Some("Yield: 600 gr")),
            YIELD,
            "\"gr\" is not a unit: expected g, kg, ml, l or piece",
        ),
        (
            "a number that is not one",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 5,0,0 g |  | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"5,0,0\" is not a decimal number",
        ),
        (
            "an amount without its euro sign",
            with_line(TOTAL, Some("Total: 0,675")),
            TOTAL,
            "\"0,675\" does not have the shape",
        ),
        (
            "no price in the cell of a loss",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g | no price | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"no price\" does not have the shape",
        ),
        (
            "no price in the cell of a converted quantity",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g | no price | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"no price\" does not have the shape",
        ),
        (
            "a second yield",
            with_line_added("Yield: 1 kg"),
            PER_UNIT + 1,
            "the case has one yield",
        ),
        (
            "a second total",
            with_line_added("Total: 1 €"),
            PER_UNIT + 1,
            "the case has one total",
        ),
        (
            "a second cost per unit",
            with_line_added("Per unit: 1 € per kg, rounded to the cent"),
            PER_UNIT + 1,
            "the case has one cost per unit",
        ),
    ];
    for (what, text, line, message) in refused {
        let refusal = refusal_of(&text);

        assert!(
            refusal.starts_with(&format!("reference-cases.md, line {line}: ")),
            "{what}: {refusal}"
        );
        assert!(refusal.contains(message), "{what}: {refusal}");
    }
}

#[test]
fn refuses_a_case_without_a_yield_a_line_a_total_or_a_cost_per_unit_naming_its_heading() {
    let without_its_lines: String = a_case()
        .into_iter()
        .enumerate()
        .filter(|(index, _)| ![FIRST_ROW, SECOND_ROW].contains(&(index + 1)))
        .map(|(_, line)| line)
        .collect::<Vec<_>>()
        .join("\n");
    for (what, text) in [
        ("no yield", with_line(YIELD, None)),
        ("no line", without_its_lines),
        ("no total", with_line(TOTAL, None)),
        ("no cost per unit", with_line(PER_UNIT, None)),
    ] {
        assert_eq!(
            refusal_of(&text),
            format!(
                "reference-cases.md, line {HEADING}: the case of Meringue italienne needs a yield, a table of lines, a total and a cost per unit"
            ),
            "{what}"
        );
    }
}

// CPT-14.9 AC3: the part of the full cost and the margin, read by the same parser: each case gives
// its product, its channels, its lines, its full cost per piece and for the batch, and its margin,
// each line written out from the set, and names only objects of the set.

use comptoir_example_data::{
    Bound, Bounded, ChannelCase, CostPart, ExampleArticleType, ExampleChargePeriod,
    ExampleComponent, ExampleData, ExampleProduct, ExampleRecipe, FULL_COST_PART, FullCostCase,
    MissingReason, ProductKind, TargetState, example_data, full_cost_cases, parse_reference_file,
    reference_cases,
};
use comptoir_kernel::{BigInt, CalendarDay, Sign};

const MINUTES_IN_AN_HOUR: i64 = 60;
const MONTHS_IN_A_YEAR: i64 = 12;
const HUNDRED: i64 = 100;
const TENTHS: i64 = 10;
const FLAT_AMOUNT: &str = "Flat amount per piece";

fn full_case<'cases>(cases: &'cases [FullCostCase], product: &str) -> &'cases FullCostCase {
    cases
        .iter()
        .find(|case| case.product == product)
        .unwrap_or_else(|| panic!("no case of the full cost of {product}"))
}

fn on_channel<'case>(case: &'case FullCostCase, channel: &str) -> &'case ChannelCase {
    case.channels
        .iter()
        .find(|on| on.channel == channel)
        .unwrap_or_else(|| panic!("no case of {} on {channel}", case.product))
}

fn euros(text: &str) -> Amount {
    Amount::of_euros(Ratio::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message)))
}

fn equal<Value>(value: Value) -> Bounded<Value> {
    Bounded {
        value,
        bound: Bound::Equal,
    }
}

#[test]
fn cpt_14_9_ac3_the_tart_reads_3_74_euros_a_piece_44_93_euros_the_batch_and_on_salon_de_the_at_6_90_euros_a_margin_of_2_53_euros_40_3_percent_and_a_minimum_price_of_6_87_euros()
 {
    let cases = full_cost_cases();
    let tart = full_case(&cases, "Tartelette citron meringuée");
    let salon = on_channel(tart, "Salon de thé");

    assert_eq!(tart.kind, ProductKind::Recipe);
    assert_eq!(
        tart.per_unit,
        equal(PerUnit {
            amount: Amount::of_cents(374),
            unit: Unit::Piece
        })
    );
    assert_eq!(tart.batch, equal(euros("44,92885")));
    assert_eq!(tart.batch.value.rounded_to_cents(), BigInt::from(4493));
    assert_eq!(salon.price_including_tax, Amount::of_cents(690));
    assert_eq!(salon.margin, equal(Amount::of_cents(253)));
    assert_eq!(salon.margin_rate, equal(Ratio::of(403, 10)));
    assert_eq!(salon.minimum_price, Some(Amount::of_cents(687)));
    assert_eq!(salon.state, TargetState::Reached);
    assert_eq!(
        cases
            .iter()
            .map(|case| case.product.as_str())
            .collect::<Vec<_>>(),
        [
            "Tartelette citron meringuée",
            "Entremets framboise pistache",
            "Limonade 33 cl",
            "Thé vert sencha"
        ]
    );
}

/// The part of a case of the full cost, with its figure per unit.
fn part_of(case: &FullCostCase, part: CostPart) -> Amount {
    case.parts
        .iter()
        .find(|line| line.part == part)
        .unwrap_or_else(|| panic!("no part {part:?} in the case of {}", case.product))
        .per_unit
        .value
        .clone()
}

#[test]
fn cpt_14_14_ac1_boissons_holds_four_recipes_of_one_cup_and_the_tea_reads_0_16_0_33_0_02_and_0_15_euros_0_66_euros_a_cup_and_83_9_percent_on_salon_de_the_at_4_50_euros()
 {
    let data = example_data();
    let boissons = data
        .categories
        .iter()
        .find(|category| category.name == "Boissons")
        .expect("the category Boissons");
    let drinks: Vec<(&str, &Quantity, Option<&str>)> = data
        .recipes
        .iter()
        .filter(|recipe| recipe.category_id == boissons.id)
        .map(|recipe| (recipe.name, &recipe.r#yield.quantity, recipe.r#yield.noun))
        .collect();
    let cases = full_cost_cases();
    let tea = full_case(&cases, "Thé vert sencha");
    let salon = on_channel(tea, "Salon de thé");

    assert_eq!(
        (boissons.colour.key(), boissons.icon.key()),
        ("green", "tasse-the")
    );
    let one_cup = Quantity::of(1, Unit::Piece);
    assert_eq!(
        drinks,
        [
            ("Thé vert sencha", &one_cup, Some("tasse")),
            ("Café crème", &one_cup, Some("tasse")),
            ("Chocolat chaud", &one_cup, Some("tasse")),
            ("Matcha latte", &one_cup, Some("tasse")),
        ]
    );
    assert_eq!(
        [
            CostPart::Material,
            CostPart::Labour,
            CostPart::Energy,
            CostPart::Workshop
        ]
        .map(|part| part_of(tea, part)),
        [16, 33, 2, 15].map(Amount::of_cents)
    );
    assert_eq!(
        tea.per_unit,
        equal(PerUnit {
            amount: Amount::of_cents(66),
            unit: Unit::Piece
        })
    );
    assert_eq!(salon.price_including_tax, Amount::of_cents(450));
    assert_eq!(salon.margin_rate, equal(Ratio::of(839, 10)));
    assert_eq!(salon.state, TargetState::Reached);
}

// How the tests read the set: by name, as a person reads it on a screen.

fn recipe_named<'set>(data: &'set ExampleData, name: &str) -> &'set ExampleRecipe {
    data.recipes
        .iter()
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("the example data has no recipe {name}"))
}

fn recipe_of(data: &ExampleData, id: uuid::Uuid) -> &ExampleRecipe {
    data.recipes
        .iter()
        .find(|recipe| recipe.id == id)
        .unwrap_or_else(|| panic!("the example data has no recipe {id}"))
}

fn on_today<'set, T>(
    data: &ExampleData,
    dated: impl Iterator<Item = (&'set CalendarDay, &'set T)>,
) -> &'set T {
    dated
        .filter(|(date, _)| date.compare(&data.today) != Sign::Positive)
        .max_by(|first, second| first.0.compare(second.0).into())
        .map(|(_, value)| value)
        .expect("a setting on the set's today")
}

/// The unit price of an article of the set on its today, per one of its unit: the latest price of
/// its preferred offer over its pack.
fn unit_price_of(data: &ExampleData, article_id: uuid::Uuid) -> Option<UnitPrice> {
    let offer = data
        .offers
        .iter()
        .find(|offer| offer.article_id == article_id && offer.is_preferred)?;
    let price = on_today(
        data,
        data.purchase_prices
            .iter()
            .filter(|price| price.offer_id == offer.id)
            .map(|price| (&price.date, &price.amount)),
    );
    Some(UnitPrice::of(price, &offer.pack_size).expect("a unit price"))
}

/// The hourly cost of the workshop on the set's today: its fixed charges a month over its
/// production hours a month.
fn workshop_hourly_cost(data: &ExampleData) -> Amount {
    let charges = data
        .fixed_charges
        .iter()
        .fold(Amount::zero(), |sum, charge| {
            let amount = on_today(
                data,
                charge.amounts.iter().map(|amount| (&amount.date, amount)),
            );
            let months = match amount.period {
                ExampleChargePeriod::Month => 1,
                ExampleChargePeriod::Year => MONTHS_IN_A_YEAR,
            };
            sum.plus(
                &amount
                    .amount
                    .divided_by(&Ratio::from(months))
                    .expect("months"),
            )
        });
    let hours = on_today(
        data,
        data.production_hours
            .iter()
            .map(|hours| (&hours.date, hours)),
    );
    let per_month = hours
        .hours_per_week
        .times(&Ratio::from(hours.weeks_per_year))
        .divided_by(&Ratio::from(MONTHS_IN_A_YEAR))
        .expect("months");
    charges.divided_by(&per_month).expect("hours")
}

fn quantity_in(quantity: &Quantity, unit: Unit) -> Ratio {
    quantity
        .in_unit(unit, None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .value()
        .clone()
}

/// The share of a batch taken: what is taken over the batch, one when nothing is written.
fn share(taken: Option<&Quantity>, of_its_batch: Option<&Quantity>) -> Ratio {
    match (taken, of_its_batch) {
        (Some(taken), Some(batch)) => quantity_in(taken, batch.unit())
            .divided_by(batch.value())
            .expect("a batch above zero"),
        _ => Ratio::one(),
    }
}

/// What a recipe of the set takes of another through its nested recipes, in the unit of the
/// other's yield: none when it holds none of it.
fn taken_of(data: &ExampleData, holder: &ExampleRecipe, held: &ExampleRecipe) -> Option<Ratio> {
    holder.components.iter().find_map(|component| {
        let ExampleComponent::Recipe(nested) = component else {
            return None;
        };
        let inside = recipe_of(data, nested.nested_recipe_id);
        if inside.id == held.id {
            return Some(quantity_in(&nested.quantity, held.r#yield.quantity.unit()));
        }
        let share = quantity_in(&nested.quantity, inside.r#yield.quantity.unit())
            .divided_by(inside.r#yield.quantity.value())
            .expect("a yield above zero");
        taken_of(data, inside, held).map(|taken| taken.times(&share))
    })
}

fn own_minutes(recipe: &ExampleRecipe) -> Ratio {
    Ratio::from(
        recipe
            .steps
            .iter()
            .filter_map(|step| step.working_time)
            .sum::<i64>(),
    )
}

#[test]
fn cpt_14_9_ac3_each_case_names_its_product_its_channels_and_its_lines_from_the_set() {
    let data = example_data();
    let rate = on_today(
        &data,
        data.target_hourly_rates
            .iter()
            .map(|rate| (&rate.date, &rate.amount)),
    );
    let kwh_price = on_today(
        &data,
        data.kwh_prices
            .iter()
            .map(|price| (&price.date, &price.amount)),
    );
    for case in full_cost_cases() {
        let product = &case.product;
        let product_of_the_set = match case.kind {
            ProductKind::Recipe => {
                let recipe = recipe_named(&data, product);
                assert_eq!(case.r#yield, recipe.r#yield.quantity, "{product}");
                ExampleProduct::Recipe(recipe.id)
            }
            ProductKind::Article => {
                let article = data
                    .articles
                    .iter()
                    .find(|article| article.name == product)
                    .unwrap_or_else(|| panic!("the example data has no article {product}"));
                assert_eq!(
                    article.r#type,
                    ExampleArticleType::ResoldAsItIs,
                    "{product}"
                );
                assert_eq!(case.r#yield, Quantity::of(1, Unit::Piece), "{product}");
                ExampleProduct::Article(article.id)
            }
        };
        for line in &case.working_times {
            let recipe = recipe_named(&data, &line.recipe);
            assert_eq!(
                line.working_time,
                own_minutes(recipe),
                "{product}: {}",
                line.recipe
            );
            if let Some(through) = &line.through {
                recipe_named(&data, through);
            }
            if recipe.name != *product {
                let taken = taken_of(&data, recipe_named(&data, product), recipe);
                let written = line
                    .taken
                    .as_ref()
                    .map(|taken| quantity_in(taken, recipe.r#yield.quantity.unit()));
                assert_eq!(
                    written, taken,
                    "{product}: what it takes of {}",
                    line.recipe
                );
                assert_eq!(
                    line.of_its_batch.as_ref(),
                    Some(&recipe.r#yield.quantity),
                    "{product}: {}",
                    line.recipe
                );
            }
        }
        for line in &case.energies {
            let recipe = recipe_named(&data, &line.recipe);
            let appliance = data
                .appliances
                .iter()
                .find(|appliance| appliance.name == line.appliance)
                .unwrap_or_else(|| panic!("the example data has no appliance {}", line.appliance));
            let step = &recipe.steps[usize::try_from(line.step).expect("a step") - 1];
            assert_eq!(
                step.appliance,
                Some(appliance.name),
                "{product}: {}",
                line.recipe
            );
            assert_eq!(
                step.appliance_time.map(Ratio::from),
                Some(line.time.clone()),
                "{product}: {}",
                line.recipe
            );
            assert_eq!(
                (&line.power, &line.utilisation),
                (&appliance.power, &appliance.utilisation),
                "{product}: {}",
                line.appliance
            );
        }
        for missing in &case.missing {
            let recipe = recipe_named(&data, &missing.recipe);
            match missing.reason {
                MissingReason::NoOffer => {
                    let article = data
                        .articles
                        .iter()
                        .find(|article| article.name == missing.missing)
                        .unwrap_or_else(|| panic!("no article {}", missing.missing));
                    assert!(
                        data.offers
                            .iter()
                            .all(|offer| offer.article_id != article.id),
                        "{} has an offer",
                        missing.missing
                    );
                }
                MissingReason::NameWithoutAnAppliance => {
                    let step = missing.step.expect("the step of the name");
                    let step = &recipe.steps[usize::try_from(step).expect("a step") - 1];
                    assert_eq!(step.appliance, Some(missing.missing.as_str()));
                    assert!(
                        data.appliances
                            .iter()
                            .all(|appliance| appliance.name != missing.missing),
                        "{} is an appliance",
                        missing.missing
                    );
                }
            }
        }
        for part in &case.parts {
            let expected_rate = match part.part {
                CostPart::Material => None,
                CostPart::Labour => Some((rate.clone(), "h")),
                CostPart::Workshop => Some((workshop_hourly_cost(&data), "h")),
                CostPart::Energy => Some((kwh_price.clone(), "kWh")),
                CostPart::PurchasePrice => {
                    let unit_price =
                        unit_price_of(&data, product_of_the_set.id()).expect("a unit price");
                    Some((unit_price.amount().clone(), "piece"))
                }
            };
            let written = part
                .rate
                .as_ref()
                .map(|rate| (rate.amount.clone(), rate.per.as_str()));
            assert_eq!(written, expected_rate, "{product}: {:?}", part.part);
        }
        let sales: Vec<_> = data
            .sales
            .iter()
            .filter(|sale| sale.product == product_of_the_set)
            .collect();
        assert_eq!(case.channels.len(), sales.len(), "{product}: its channels");
        for on in &case.channels {
            let channel = data
                .channels
                .iter()
                .find(|channel| channel.name == on.channel)
                .unwrap_or_else(|| panic!("the example data has no channel {}", on.channel));
            let sale = sales
                .iter()
                .find(|sale| sale.channel_id == channel.id)
                .unwrap_or_else(|| panic!("{product} is not sold on {}", on.channel));
            assert_eq!(
                on.price_including_tax, sale.price,
                "{product} on {}",
                on.channel
            );
            assert_eq!(
                Some(&on.vat_rate),
                sale.vat_rate.as_ref().or(channel.default_vat_rate.as_ref()),
                "{product} on {}",
                on.channel
            );
            assert_eq!(
                Some(&on.target),
                channel.target_margin_rate.as_ref(),
                "{product} on {}",
                on.channel
            );
            let mut costs: Vec<(String, Option<UnitPrice>, Amount)> = sale
                .packaging
                .iter()
                .map(|packaging| {
                    let article = data
                        .articles
                        .iter()
                        .find(|article| article.id == packaging.article_id)
                        .expect("an article");
                    let unit_price = unit_price_of(&data, article.id).expect("a price");
                    let amount = unit_price
                        .amount_for(
                            &Quantity::of(packaging.quantity_per_piece.clone(), Unit::Piece),
                            None,
                        )
                        .expect("an amount");
                    (article.name.to_string(), Some(unit_price), amount)
                })
                .collect();
            if let Some(flat) = &channel.flat_amount_per_piece {
                costs.push((FLAT_AMOUNT.to_string(), None, flat.clone()));
            }
            let written: Vec<(String, Option<UnitPrice>, Amount)> = on
                .costs
                .iter()
                .map(|cost| {
                    (
                        cost.cost.clone(),
                        cost.unit_price.clone(),
                        cost.amount.clone(),
                    )
                })
                .collect();
            assert_eq!(written, costs, "{product} on {}", on.channel);
        }
    }
}

/// A ratio rounded to the nearest of a step, half away from zero, as a screen rounds it: to the
/// cent with 100, to the tenth with 10.
fn rounded(value: &Ratio, steps: i64) -> Ratio {
    let scaled = value.times(&Ratio::from(steps));
    let (numerator, denominator) = (scaled.numerator(), scaled.denominator());
    let two = BigInt::from(2);
    let negative = scaled.sign() == Sign::Negative;
    let magnitude = if negative {
        -numerator
    } else {
        numerator.clone()
    };
    let whole = (&two * magnitude + denominator) / (&two * denominator);
    Ratio::of(if negative { -whole } else { whole }, steps)
}

/// An amount rounded up to the cent.
fn rounded_up_to_the_cent(amount: &Amount) -> Amount {
    let cents = amount.euros().times(&Ratio::from(HUNDRED));
    let (numerator, denominator) = (cents.numerator(), cents.denominator());
    let up = (numerator + denominator - BigInt::from(1)) / denominator;
    Amount::of_cents(up)
}

fn to_the_cent(amount: &Amount) -> Amount {
    Amount::of_euros(rounded(amount.euros(), HUNDRED))
}

fn bound_of(is_complete: bool, otherwise: Bound) -> Bound {
    if is_complete { Bound::Equal } else { otherwise }
}

#[test]
fn cpt_14_9_ac3_each_case_adds_its_lines_into_its_parts_its_full_cost_and_its_margin_each_figure_rounded_from_exact_values()
 {
    for case in full_cost_cases() {
        let product = &case.product;
        let is_complete = case.missing.is_empty();
        let at_least = bound_of(is_complete, Bound::AtLeast);
        let at_most = bound_of(is_complete, Bound::AtMost);
        let units = case.r#yield.value().clone();
        let part = |of: CostPart| case.parts.iter().find(|part| part.part == of);
        let brought = case.working_times.iter().fold(Ratio::zero(), |sum, line| {
            let share = share(line.taken.as_ref(), line.of_its_batch.as_ref());
            assert_eq!(
                line.brought,
                line.working_time.times(&share),
                "{product}: {}",
                line.recipe
            );
            sum.plus(&line.brought)
        });
        let kwh = case.energies.iter().fold(Ratio::zero(), |sum, line| {
            let share = share(line.taken.as_ref(), line.of_its_batch.as_ref());
            let drawn = line
                .power
                .times(&Ratio::of(1, MINUTES_IN_AN_HOUR))
                .times(&line.time)
                .times(&line.utilisation)
                .times(&Ratio::of(1, HUNDRED))
                .times(&share);
            assert_eq!(
                line.kwh, drawn,
                "{product}: {} of {}",
                line.appliance, line.recipe
            );
            let price = part(CostPart::Energy)
                .and_then(|part| part.rate.as_ref())
                .expect("a price");
            assert_eq!(
                line.cost,
                price.amount.times(&line.kwh),
                "{product}: {}",
                line.appliance
            );
            sum.plus(&line.kwh)
        });
        for line in &case.parts {
            let basis = line
                .basis
                .as_ref()
                .map(|basis| (basis.value.clone(), basis.unit.as_str()));
            let computed = match line.part {
                CostPart::Material => {
                    let material = reference_cases()
                        .into_iter()
                        .find(|material| &material.recipe == product)
                        .expect("its material cost");
                    let priced = material.lines.iter().all(|line| line.cost.is_some());
                    assert_eq!(
                        line.batch.bound,
                        bound_of(priced, Bound::AtLeast),
                        "{product}"
                    );
                    material.total
                }
                CostPart::Labour | CostPart::Workshop => {
                    assert_eq!(
                        basis,
                        Some((brought.clone(), "min")),
                        "{product}: {:?}",
                        line.part
                    );
                    line.rate
                        .as_ref()
                        .expect("a rate")
                        .amount
                        .times(&brought)
                        .divided_by(&Ratio::from(MINUTES_IN_AN_HOUR))
                        .expect("an hour")
                }
                CostPart::Energy => {
                    assert_eq!(basis, Some((kwh.clone(), "kWh")), "{product}");
                    line.rate.as_ref().expect("a price").amount.times(&kwh)
                }
                CostPart::PurchasePrice => {
                    let (pieces, unit) = basis.expect("its pieces");
                    assert_eq!(unit, "piece", "{product}");
                    line.rate.as_ref().expect("a price").amount.times(&pieces)
                }
            };
            assert_eq!(line.batch.value, computed, "{product}: {:?}", line.part);
            let per_unit = line
                .batch
                .value
                .divided_by(&units)
                .expect("a yield above zero");
            assert_eq!(
                line.per_unit,
                Bounded {
                    value: to_the_cent(&per_unit),
                    bound: line.batch.bound
                },
                "{product}: {:?}",
                line.part
            );
        }
        let batch = case
            .parts
            .iter()
            .fold(Amount::zero(), |sum, part| sum.plus(&part.batch.value));
        let labour =
            part(CostPart::Labour).map_or_else(Amount::zero, |part| part.batch.value.clone());
        let per_unit = batch.divided_by(&units).expect("a yield above zero");
        assert_eq!(
            case.batch,
            Bounded {
                value: batch.clone(),
                bound: at_least
            },
            "{product}"
        );
        assert_eq!(
            case.per_unit,
            Bounded {
                value: PerUnit {
                    amount: to_the_cent(&per_unit),
                    unit: case.r#yield.unit()
                },
                bound: at_least
            },
            "{product}"
        );
        let without_labour = batch.minus(&labour);
        assert_eq!(
            case.batch_without_labour,
            Bounded {
                value: without_labour.clone(),
                bound: at_least
            },
            "{product}"
        );
        assert_eq!(
            case.per_unit_without_labour.value.amount,
            to_the_cent(&without_labour.divided_by(&units).expect("a yield")),
            "{product}"
        );
        for on in &case.channels {
            let channel = &on.channel;
            let with_tax = Ratio::one().plus(&on.vat_rate.times(&Ratio::of(1, HUNDRED)));
            let excluding_tax = on
                .price_including_tax
                .divided_by(&with_tax)
                .expect("a rate");
            let costs = on.costs.iter().fold(Amount::zero(), |sum, cost| {
                if let (Some(quantity), Some(unit_price)) = (&cost.quantity, &cost.unit_price) {
                    assert_eq!(
                        cost.amount,
                        unit_price.amount_for(quantity, None).expect("an amount"),
                        "{product} on {channel}: {}",
                        cost.cost
                    );
                }
                sum.plus(&cost.amount)
            });
            let full_cost = per_unit.plus(&costs);
            let margin = excluding_tax.minus(&full_cost);
            let rate = margin
                .euros()
                .divided_by(excluding_tax.euros())
                .expect("a price above zero")
                .times(&Ratio::from(HUNDRED));
            let state = if !is_complete {
                TargetState::Incomplete
            } else if rate.compare(&on.target) == Sign::Negative {
                TargetState::Under
            } else {
                TargetState::Reached
            };
            let minimum = is_complete.then(|| {
                let kept = Ratio::one().minus(&on.target.times(&Ratio::of(1, HUNDRED)));
                rounded_up_to_the_cent(
                    &full_cost
                        .divided_by(&kept)
                        .expect("a target below 100 %")
                        .times(&with_tax),
                )
            });

            assert_eq!(
                on.price_excluding_tax,
                to_the_cent(&excluding_tax),
                "{product} on {channel}"
            );
            assert_eq!(
                on.full_cost,
                Bounded {
                    value: to_the_cent(&full_cost),
                    bound: at_least
                },
                "{product} on {channel}"
            );
            assert_eq!(
                on.margin,
                Bounded {
                    value: to_the_cent(&margin),
                    bound: at_most
                },
                "{product} on {channel}"
            );
            assert_eq!(
                on.margin_rate,
                Bounded {
                    value: rounded(&rate, TENTHS),
                    bound: at_most
                },
                "{product} on {channel}"
            );
            assert_eq!(on.state, state, "{product} on {channel}");
            assert_eq!(on.minimum_price, minimum, "{product} on {channel}");
        }
    }
}

// The part of the full cost refuses what it cannot read, naming the line.

/// A case of the full cost, valid, as the lines of a file: the tests change one line and read it.
fn a_full_cost_case() -> Vec<&'static str> {
    vec![
        FULL_COST_PART,
        "",
        "## Limonade exemple",
        "",
        "Product: article",
        "",
        "Yield: 1 piece",
        "",
        "| Part | Basis | Rate | Batch | Per unit |",
        "| --- | --- | --- | --- | --- |",
        "| Purchase price | 1 piece | 1,10 € / piece | 1,10 € | 1,10 € |",
        "",
        "Batch: 1,10 €",
        "Per unit: 1,10 € per piece, rounded to the cent",
        "Batch without labour: 1,10 €",
        "Per unit without labour: 1,10 € per piece, rounded to the cent",
        "",
        "### On Marché exemple",
        "",
        "Price including tax: 3,00 €",
        "VAT rate: 5,5 %",
        "Price excluding tax: 2,84 €, rounded to the cent",
        "| Channel cost | Quantity | Unit price | Cost |",
        "| --- | --- | --- | --- |",
        "| Flat amount per piece |  |  | 0,15 € |",
        "",
        "Full cost on the channel: 1,25 €, rounded to the cent",
        "Margin: 1,59 €, rounded to the cent",
        "Margin rate: 56,0 %, rounded to the tenth",
        "Target: 35 %, reached",
        "Minimum price: 2,03 €, rounded up to the cent",
    ]
}

const FULL_COST_HEADING: usize = 3;
const PART_ROW: usize = 11;
const CHANNEL_HEADING: usize = 18;
const COST_ROW: usize = 25;
const TARGET_LINE: usize = 30;

fn full_cost_with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_full_cost_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

fn full_cost_refusal_of(text: &str) -> String {
    match parse_reference_file(text) {
        Ok(_) => "no refusal".to_string(),
        Err(malformed) => malformed.to_string(),
    }
}

#[test]
fn reads_a_case_of_the_full_cost_its_part_and_its_channel_after_the_heading_of_its_part() {
    let read = parse_reference_file(&a_full_cost_case().join("\n")).expect("the case is read");

    let [case] = read.full_costs.as_slice() else {
        panic!("one case: {read:?}");
    };
    assert!(read.material_costs.is_empty());
    assert_eq!(case.product, "Limonade exemple");
    assert_eq!(case.parts[0].part, CostPart::PurchasePrice);
    assert_eq!(case.parts[0].batch, equal(Amount::of_cents(110)));
    let [on] = case.channels.as_slice() else {
        panic!("one channel: {case:?}");
    };
    assert_eq!(on.channel, "Marché exemple");
    assert_eq!(on.costs[0].cost, FLAT_AMOUNT);
    assert_eq!(on.costs[0].amount, Amount::of_cents(15));
    assert_eq!(on.margin_rate, equal(Ratio::of(56, 1)));
    assert_eq!(on.minimum_price, Some(Amount::of_cents(203)));
}

#[test]
fn reads_a_figure_written_as_a_fraction_exact() {
    let text = full_cost_with_line(
        PART_ROW,
        Some("| Purchase price | 1 piece | 7/120 € / piece | 7/120 € | 0,06 € |"),
    );

    let read = parse_reference_file(&text).expect("the case is read");

    assert_eq!(
        read.full_costs[0].parts[0].batch.value,
        Amount::of_euros(Ratio::of(7, 120))
    );
}

#[test]
fn refuses_each_malformed_line_of_the_full_cost_naming_its_line() {
    let refused = [
        (
            "a part it does not know",
            full_cost_with_line(
                PART_ROW,
                Some("| Packaging | 1 piece | 1,10 € / piece | 1,10 € | 1,10 € |"),
            ),
            PART_ROW,
            "\"Packaging\" is no part of the full cost",
        ),
        (
            "a line of four cells in a table of five",
            full_cost_with_line(
                PART_ROW,
                Some("| Purchase price | 1 piece | 1,10 € | 1,10 € |"),
            ),
            PART_ROW,
            "a line of this table has 5 cells",
        ),
        (
            "a fraction over zero",
            full_cost_with_line(
                PART_ROW,
                Some("| Purchase price | 1 piece | 1,10 € / piece | 7/0 € | 1,10 € |"),
            ),
            PART_ROW,
            "\"7/0\" is no fraction",
        ),
        (
            "a packaging without its quantity",
            full_cost_with_line(
                COST_ROW,
                Some("| Boîte exemple |  | 0,28 € / piece | 0,28 € |"),
            ),
            COST_ROW,
            "a packaging has its quantity and its unit price",
        ),
        (
            "a state of the target it does not know",
            full_cost_with_line(TARGET_LINE, Some("Target: 35 %, almost")),
            TARGET_LINE,
            "\"almost\" is no state",
        ),
        (
            "a line of a table before its header",
            full_cost_with_line(PART_ROW - 2, Some("")),
            PART_ROW,
            "a line of a table comes under its header",
        ),
    ];
    for (what, text, line, message) in refused {
        let refusal = full_cost_refusal_of(&text);

        assert!(
            refusal.starts_with(&format!("reference-cases.md, line {line}: ")),
            "{what}: {refusal}"
        );
        assert!(refusal.contains(message), "{what}: {refusal}");
    }
}

#[test]
fn refuses_a_case_of_the_full_cost_or_of_a_channel_that_misses_a_figure_naming_its_heading() {
    assert_eq!(
        full_cost_refusal_of(&full_cost_with_line(TARGET_LINE, None)),
        format!(
            "reference-cases.md, line {CHANNEL_HEADING}: the case on Marché exemple needs its prices, its VAT rate, its full cost, its margin, its rate, its target and its minimum price"
        )
    );
    assert_eq!(
        full_cost_refusal_of(&full_cost_with_line(7, None)),
        format!(
            "reference-cases.md, line {FULL_COST_HEADING}: the case of Limonade exemple needs its kind, its yield, a table of its parts, its batch and its cost per unit with and without labour, and a channel"
        )
    );
}
