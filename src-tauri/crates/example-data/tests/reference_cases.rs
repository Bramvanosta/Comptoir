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

/// What the parser of the file says of a text: its refusal, or that it refuses nothing.
fn refusal_of(text: &str) -> String {
    match parse_reference_file(text) {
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
    Bound, Bounded, ChannelCase, CostPart, ExampleArticle, ExampleArticleType, ExampleChargePeriod,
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
            "Entremets framboise",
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
        let refusal = refusal_of(&text);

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
        refusal_of(&full_cost_with_line(TARGET_LINE, None)),
        format!(
            "reference-cases.md, line {CHANNEL_HEADING}: the case on Marché exemple needs its prices, its VAT rate, its full cost, its margin, its rate, its target and its minimum price"
        )
    );
    assert_eq!(
        refusal_of(&full_cost_with_line(7, None)),
        format!(
            "reference-cases.md, line {FULL_COST_HEADING}: the case of Limonade exemple needs its kind, its yield, a table of its parts, its batch and its cost per unit with and without labour, and a channel"
        )
    );
}

// CPT-15.5 AC3 and AC4: the part of a price that changes, read by the same parser: each case gives
// the butter's price before and after, the recipes that hold it at any depth with their full cost
// before and after, and the margins of their products, each line written out from the set.

use comptoir_example_data::{
    MarginChangeLine, PRICE_CHANGE_PART, PriceChangeCase, RecipeChangeLine, SidePrice,
    price_change_cases,
};

const GROSSISTE_CARTON: &str = "The butter at the unit price of Grossiste exemple's carton";
const LAST_CHANGE: &str = "The butter's last change at Laiterie exemple";
const READ_ON_EX_2041: &str = "The butter at 9,60 € read on EX-2041";
const THE_TART: &str = "Tartelette citron meringuée";
const THE_PARIS_BREST: &str = "Paris-brest individuel";
const THE_SEVEN_RECIPES: [&str; 7] = [
    "Pâte sucrée",
    "Crème citron",
    THE_TART,
    "Cookie chocolat",
    "Financier",
    THE_PARIS_BREST,
    "Formule brunch",
];

fn price_change_case(name: &str) -> PriceChangeCase {
    price_change_cases()
        .into_iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case of a price that changes named {name}"))
}

fn recipe_line<'case>(case: &'case PriceChangeCase, recipe: &str) -> &'case RecipeChangeLine {
    case.recipes
        .iter()
        .find(|line| line.recipe == recipe)
        .unwrap_or_else(|| panic!("{}: no line of {recipe}", case.name))
}

fn margin_line<'case>(
    case: &'case PriceChangeCase,
    product: &str,
    channel: &str,
) -> &'case MarginChangeLine {
    case.margins
        .iter()
        .find(|line| line.product == product && line.channel == channel)
        .unwrap_or_else(|| panic!("{}: no margin of {product} on {channel}", case.name))
}

fn recipes_of(case: &PriceChangeCase) -> Vec<&str> {
    case.recipes
        .iter()
        .map(|line| line.recipe.as_str())
        .collect()
}

fn per_piece(cents: i64) -> PerUnit {
    PerUnit {
        amount: Amount::of_cents(cents),
        unit: Unit::Piece,
    }
}

/// A rate in percent, from its tenths: `percent(403)` is 40,3 %.
fn percent(tenths: i64) -> Ratio {
    Ratio::of(tenths, TENTHS)
}

/// The margins under their target after the change that it lowered: the product, the channel, the
/// rate before and after.
fn lowered_under_the_target(case: &PriceChangeCase) -> Vec<(&str, &str, Ratio, Ratio)> {
    case.margins
        .iter()
        .filter(|line| {
            line.state_after == TargetState::Under
                && line.rate_after.compare(&line.rate_before) == Sign::Negative
        })
        .map(|line| {
            (
                line.product.as_str(),
                line.channel.as_str(),
                line.rate_before.clone(),
                line.rate_after.clone(),
            )
        })
        .collect()
}

/// The margins that reached their target before the change and are under it after.
fn fell_below_the_target(case: &PriceChangeCase) -> Vec<&MarginChangeLine> {
    case.margins
        .iter()
        .filter(|line| {
            line.state_before == TargetState::Reached && line.state_after == TargetState::Under
        })
        .collect()
}

#[test]
fn cpt_15_5_ac3_the_case_of_grossiste_exemples_carton_holds_seven_recipes_each_cheaper_the_tart_at_44_75935_euros_3_73_a_piece_after_44_92885_and_3_74_and_40_5_percent_on_salon_de_the_after_40_3()
 {
    let case = price_change_case(GROSSISTE_CARTON);
    let tart = recipe_line(&case, THE_TART);
    let salon = margin_line(&case, THE_TART, "Salon de thé");

    assert_eq!(case.article, "Beurre doux 82 %");
    assert_eq!(
        (case.before.supplier.as_str(), case.after.supplier.as_str()),
        ("Laiterie exemple", "Grossiste exemple")
    );
    assert_eq!(
        case.after.unit_price,
        UnitPrice::of(&Amount::of_cents(890), &Quantity::of(1, Unit::Kilogram))
            .expect("a unit price")
    );
    assert_eq!(recipes_of(&case), THE_SEVEN_RECIPES);
    for line in &case.recipes {
        assert_eq!(
            line.batch_after.compare(&line.batch_before),
            Sign::Negative,
            "{} is not cheaper",
            line.recipe
        );
    }
    assert_eq!(
        (&tart.batch_before, &tart.batch_after),
        (&euros("44,92885"), &euros("44,75935"))
    );
    assert_eq!(
        (&tart.per_unit_before, &tart.per_unit_after),
        (&per_piece(374), &per_piece(373))
    );
    assert_eq!(
        (&salon.rate_before, &salon.rate_after),
        (&percent(403), &percent(405))
    );
    assert_eq!(
        fell_below_the_target(&case),
        Vec::<&MarginChangeLine>::new()
    );
    assert_eq!(lowered_under_the_target(&case), []);
}

#[test]
fn cpt_15_5_ac4_the_butters_last_change_takes_no_margin_below_its_target_and_lowers_the_four_already_under_it_the_tart_at_3_74_a_piece_before_and_after()
 {
    let case = price_change_case(LAST_CHANGE);
    let per_unit = |recipe: &str| {
        let line = recipe_line(&case, recipe);
        (line.per_unit_before.clone(), line.per_unit_after.clone())
    };
    let salon = margin_line(&case, THE_TART, "Salon de thé");

    assert_eq!(case.article, "Beurre doux 82 %");
    assert_eq!(
        [&case.before, &case.after].map(|price| (
            price.supplier.as_str(),
            price.from.to_string(),
            price.amount.clone()
        )),
        [
            ("Laiterie exemple", "2026-10-02", 910),
            ("Laiterie exemple", "2026-11-12", 940),
        ]
        .map(|(supplier, from, cents)| (
            supplier,
            from.to_string(),
            Amount::of_cents(cents)
        ))
    );
    assert_eq!(recipes_of(&case), THE_SEVEN_RECIPES);
    assert_eq!(per_unit(THE_TART), (per_piece(374), per_piece(374)));
    assert_eq!(per_unit(THE_PARIS_BREST), (per_piece(286), per_piece(288)));
    assert_eq!(per_unit("Financier"), (per_piece(70), per_piece(71)));
    assert_eq!(
        fell_below_the_target(&case),
        Vec::<&MarginChangeLine>::new()
    );
    assert_eq!(
        lowered_under_the_target(&case),
        [
            (THE_TART, "Commande", 230, 228),
            (THE_TART, "Marché", 121, 119),
            (THE_PARIS_BREST, "Salon de thé", 315, 312),
            (THE_PARIS_BREST, "Commande", 309, 306),
        ]
        .map(|(product, channel, before, after)| (
            product,
            channel,
            percent(before),
            percent(after)
        ))
    );
    assert_eq!(
        (&salon.rate_before, &salon.rate_after, salon.state_after),
        (&percent(404), &percent(403), TargetState::Reached)
    );
}

/// CPT-29.11 AC3: the butter at 9,60 € the plaque from 28 November 2026, the price EX-2041 gives.
#[test]
fn cpt_29_11_ac3_the_butter_at_9_60_euros_read_on_ex_2041_makes_seven_recipes_dearer_the_tart_at_3_75_a_piece_and_no_margin_below_its_target()
 {
    let case = price_change_case(READ_ON_EX_2041);
    let per_unit = |recipe: &str| {
        let line = recipe_line(&case, recipe);
        (line.per_unit_before.clone(), line.per_unit_after.clone())
    };
    let per_kg = |cents| PerUnit {
        amount: Amount::of_cents(cents),
        unit: Unit::Kilogram,
    };
    let tart = recipe_line(&case, THE_TART);
    let salon = margin_line(&case, THE_TART, "Salon de thé");

    assert_eq!(case.article, "Beurre doux 82 %");
    assert_eq!(
        [&case.before, &case.after].map(|price| (
            price.supplier.as_str(),
            price.from.to_string(),
            price.amount.clone()
        )),
        [
            ("Laiterie exemple", "2026-11-12", 940),
            ("Laiterie exemple", "2026-11-28", 960),
        ]
        .map(|(supplier, from, cents)| (
            supplier,
            from.to_string(),
            Amount::of_cents(cents)
        ))
    );
    assert_eq!(recipes_of(&case), THE_SEVEN_RECIPES);
    for line in &case.recipes {
        assert_eq!(
            line.change,
            Amount::of_cents(20).times(&quantity_in(&line.takes, Unit::Kilogram)),
            "{} is not dearer by 0,20 € a kilogram of what it takes",
            line.recipe
        );
    }
    assert_eq!(
        (&tart.batch_before, &tart.batch_after),
        (&euros("44,92885"), &euros("44,99665"))
    );
    assert_eq!(per_unit(THE_TART), (per_piece(374), per_piece(375)));
    assert_eq!(per_unit(THE_PARIS_BREST), (per_piece(288), per_piece(289)));
    assert_eq!(per_unit("Pâte sucrée"), (per_kg(1267), per_kg(1274)));
    assert_eq!(per_unit("Crème citron"), (per_kg(2001), per_kg(2008)));
    assert_eq!(per_unit("Cookie chocolat"), (per_piece(96), per_piece(96)));
    assert_eq!(per_unit("Financier"), (per_piece(71), per_piece(71)));
    assert_eq!(
        fell_below_the_target(&case),
        Vec::<&MarginChangeLine>::new()
    );
    assert_eq!(
        lowered_under_the_target(&case),
        [
            (THE_TART, "Commande", 228, 227),
            (THE_TART, "Marché", 119, 118),
            (THE_PARIS_BREST, "Salon de thé", 312, 310),
            (THE_PARIS_BREST, "Commande", 306, 304),
        ]
        .map(|(product, channel, before, after)| (
            product,
            channel,
            percent(before),
            percent(after)
        ))
    );
    assert_eq!(
        (&salon.rate_before, &salon.rate_after, salon.state_after),
        (&percent(403), &percent(402), TargetState::Reached)
    );
}

/// The price the invoice to read gives on one side of a case, named as a side names it: its
/// supplier as the reading proposes it, the pack of the offer its line is linked to, the invoice's
/// day and the line's unit price.
fn side_read_on_the_invoice(data: &ExampleData, article: &ExampleArticle) -> Vec<PriceNamed> {
    let read = &data.invoice_to_read.as_read;
    let (day, month, year) = match read.date.split('/').collect::<Vec<_>>().as_slice() {
        [day, month, year] => (*day, *month, *year),
        _ => panic!("{} is no day as an invoice writes it", read.date),
    };
    let from = CalendarDay::parse(&format!("{year}-{month}-{day}")).expect("a day");
    read.lines
        .iter()
        .filter(|line| line.article_proposed == Some(article.name))
        .filter_map(|line| {
            let supplier = data
                .suppliers
                .iter()
                .find(|supplier| Some(supplier.name) == read.supplier_proposed)?;
            let offer = data.offers.iter().find(|offer| {
                offer.article_id == article.id
                    && offer.supplier_id == supplier.id
                    && Some(offer.pack_name) == line.pack_name
            })?;
            Some((
                supplier.name.to_string(),
                offer.pack_name.to_string(),
                offer.pack_size.clone(),
                from,
                euros(line.unit_price),
            ))
        })
        .collect()
}

/// What a batch of a recipe of the set buys of an article, in the unit given: its own lines, their
/// loss added, and what each recipe it contains buys of it, for the share of that recipe's batch
/// it takes.
fn takes_of(
    data: &ExampleData,
    recipe: &ExampleRecipe,
    article_id: uuid::Uuid,
    unit: Unit,
) -> Ratio {
    recipe
        .components
        .iter()
        .fold(Ratio::zero(), |sum, component| match component {
            ExampleComponent::Ingredient(ingredient) if ingredient.article_id == article_id => {
                let kept = ingredient.loss.as_ref().map_or_else(Ratio::one, |loss| {
                    Ratio::one().minus(&loss.times(&Ratio::of(1, HUNDRED)))
                });
                sum.plus(
                    &quantity_in(&ingredient.quantity, unit)
                        .divided_by(&kept)
                        .expect("a loss below 100 %"),
                )
            }
            ExampleComponent::Ingredient(_) => sum,
            ExampleComponent::Recipe(nested) => {
                let inside = recipe_of(data, nested.nested_recipe_id);
                let share = share(Some(&nested.quantity), Some(&inside.r#yield.quantity));
                sum.plus(&takes_of(data, inside, article_id, unit).times(&share))
            }
        })
}

/// Each recipe a recipe contains at any depth with the share of its batch taken, the recipe itself
/// first, at the share given.
fn shares_of<'set>(
    data: &'set ExampleData,
    recipe: &'set ExampleRecipe,
    share_of_it: &Ratio,
) -> Vec<(&'set ExampleRecipe, Ratio)> {
    let mut shares = vec![(recipe, share_of_it.clone())];
    for component in &recipe.components {
        if let ExampleComponent::Recipe(nested) = component {
            let inside = recipe_of(data, nested.nested_recipe_id);
            let share = share(Some(&nested.quantity), Some(&inside.r#yield.quantity));
            shares.extend(shares_of(data, inside, &share.times(share_of_it)));
        }
    }
    shares
}

/// The energy the steps of a recipe draw from the appliances of the set, in kWh.
fn own_kwh(data: &ExampleData, recipe: &ExampleRecipe) -> Ratio {
    recipe.steps.iter().fold(Ratio::zero(), |sum, step| {
        let appliance = step.appliance.and_then(|name| {
            data.appliances
                .iter()
                .find(|appliance| appliance.name == name)
        });
        match (appliance, step.appliance_time) {
            (Some(appliance), Some(minutes)) => sum.plus(
                &appliance
                    .power
                    .times(&Ratio::of(minutes, MINUTES_IN_AN_HOUR))
                    .times(&appliance.utilisation)
                    .times(&Ratio::of(1, HUNDRED)),
            ),
            _ => sum,
        }
    })
}

/// The full cost of a batch of a recipe of the set on its today, labour included, from the set
/// alone: the material its case of the first part gives, and the working time and the energy of
/// its steps and of those of each recipe it contains, for the share it takes, at the rates of the
/// venue.
fn full_batch_of(data: &ExampleData, recipe: &ExampleRecipe) -> Amount {
    let material = reference_cases()
        .into_iter()
        .find(|case| case.recipe == recipe.name)
        .unwrap_or_else(|| panic!("no material cost of {}", recipe.name))
        .total;
    let rate = on_today(
        data,
        data.target_hourly_rates
            .iter()
            .map(|rate| (&rate.date, &rate.amount)),
    );
    let kwh_price = on_today(
        data,
        data.kwh_prices
            .iter()
            .map(|price| (&price.date, &price.amount)),
    );
    let (minutes, kwh) = shares_of(data, recipe, &Ratio::one()).into_iter().fold(
        (Ratio::zero(), Ratio::zero()),
        |(minutes, kwh), (inside, share)| {
            (
                minutes.plus(&own_minutes(inside).times(&share)),
                kwh.plus(&own_kwh(data, inside).times(&share)),
            )
        },
    );
    material
        .plus(
            &rate
                .plus(&workshop_hourly_cost(data))
                .times(&minutes)
                .divided_by(&Ratio::from(MINUTES_IN_AN_HOUR))
                .expect("an hour"),
        )
        .plus(&kwh_price.times(&kwh))
}

/// A price as a side of a case names it: its supplier, its pack, its day and its amount.
type PriceNamed = (String, String, Quantity, CalendarDay, Amount);

/// The current price of the preferred offer of an article, named as a side of a case names it.
fn current_side_of(data: &ExampleData, article_id: uuid::Uuid) -> PriceNamed {
    let offer = data
        .offers
        .iter()
        .find(|offer| offer.article_id == article_id && offer.is_preferred)
        .expect("a preferred offer");
    let price = on_today(
        data,
        data.purchase_prices
            .iter()
            .filter(|price| price.offer_id == offer.id)
            .map(|price| (&price.date, price)),
    );
    let supplier = data
        .suppliers
        .iter()
        .find(|supplier| supplier.id == offer.supplier_id)
        .expect("its supplier");
    (
        supplier.name.to_string(),
        offer.pack_name.to_string(),
        offer.pack_size.clone(),
        price.date,
        price.amount.clone(),
    )
}

fn named_side(price: &SidePrice) -> PriceNamed {
    (
        price.supplier.clone(),
        price.pack_name.clone(),
        price.pack_size.clone(),
        price.from,
        price.amount.clone(),
    )
}

/// The product, the channel, the price including tax, the VAT rate, the costs of the channel for
/// one piece and the target of a margin of a case.
type MarginNamed = (String, String, Amount, Ratio, Amount, Ratio);

/// Each sale of a recipe of the set, in the order of the set, named as a case names its margin.
fn margins_of_the_set(data: &ExampleData, recipe: &ExampleRecipe) -> Vec<MarginNamed> {
    data.sales
        .iter()
        .filter(|sale| sale.product == ExampleProduct::Recipe(recipe.id))
        .map(|sale| {
            let channel = data
                .channels
                .iter()
                .find(|channel| channel.id == sale.channel_id)
                .expect("its channel");
            let packaging = sale
                .packaging
                .iter()
                .fold(Amount::zero(), |sum, packaging| {
                    sum.plus(
                        &unit_price_of(data, packaging.article_id)
                            .expect("a price")
                            .amount_for(
                                &Quantity::of(packaging.quantity_per_piece.clone(), Unit::Piece),
                                None,
                            )
                            .expect("an amount"),
                    )
                });
            let costs = channel
                .flat_amount_per_piece
                .as_ref()
                .map_or_else(|| packaging.clone(), |flat| packaging.plus(flat));
            (
                recipe.name.to_string(),
                channel.name.to_string(),
                sale.price.clone(),
                sale.vat_rate
                    .clone()
                    .or_else(|| channel.default_vat_rate.clone())
                    .expect("a VAT rate"),
                costs,
                channel.target_margin_rate.clone().expect("a target"),
            )
        })
        .collect()
}

#[test]
fn cpt_15_5_ac3_ac4_each_case_of_a_price_that_changes_names_its_prices_its_recipes_and_their_channels_from_the_set()
 {
    let data = example_data();
    let cases = price_change_cases();

    assert_eq!(
        cases
            .iter()
            .map(|case| case.name.as_str())
            .collect::<Vec<_>>(),
        [GROSSISTE_CARTON, LAST_CHANGE, READ_ON_EX_2041]
    );
    for case in &cases {
        let name = &case.name;
        let article = data
            .articles
            .iter()
            .find(|article| article.name == case.article)
            .unwrap_or_else(|| panic!("{name}: the example data has no article {}", case.article));
        for price in [&case.before, &case.after] {
            let supplier = data
                .suppliers
                .iter()
                .find(|supplier| supplier.name == price.supplier)
                .unwrap_or_else(|| panic!("{name}: no supplier {}", price.supplier));
            let offer = data
                .offers
                .iter()
                .find(|offer| {
                    offer.article_id == article.id
                        && offer.supplier_id == supplier.id
                        && offer.pack_name == price.pack_name
                        && offer.pack_size == price.pack_size
                })
                .unwrap_or_else(|| {
                    panic!("{name}: no offer {} of {}", price.pack_name, price.supplier)
                });
            let held = data.purchase_prices.iter().any(|held| {
                held.offer_id == offer.id && held.date == price.from && held.amount == price.amount
            });
            assert!(
                held || side_read_on_the_invoice(&data, article).contains(&named_side(price)),
                "{name}: no price of {} on {}, held or read on the invoice to read",
                price.supplier,
                price.from
            );
            assert_ne!(
                price.from.compare(&data.today),
                Sign::Positive,
                "{name}: a price that waits"
            );
            assert_eq!(
                price.unit_price,
                UnitPrice::of(&price.amount, &price.pack_size).expect("a unit price"),
                "{name}: {}",
                price.supplier
            );
        }
        let today = current_side_of(&data, article.id);
        assert_eq!(
            [&case.before, &case.after]
                .into_iter()
                .filter(|price| named_side(price) == today)
                .count(),
            1,
            "{name}: one side is the price of the set's today"
        );
        let holding: Vec<&ExampleRecipe> = data
            .recipes
            .iter()
            .filter(|recipe| !takes_of(&data, recipe, article.id, article.unit).is_zero())
            .collect();
        assert_eq!(
            recipes_of(case),
            holding.iter().map(|recipe| recipe.name).collect::<Vec<_>>(),
            "{name}: the recipes that hold {}",
            case.article
        );
        for recipe in &holding {
            let line = recipe_line(case, recipe.name);
            assert_eq!(
                line.r#yield, recipe.r#yield.quantity,
                "{name}: {}",
                recipe.name
            );
            assert_eq!(
                quantity_in(&line.takes, article.unit),
                takes_of(&data, recipe, article.id, article.unit),
                "{name}: what {} takes",
                recipe.name
            );
        }
        let written: Vec<MarginNamed> = case
            .margins
            .iter()
            .map(|line| {
                (
                    line.product.clone(),
                    line.channel.clone(),
                    line.price_including_tax.clone(),
                    line.vat_rate.clone(),
                    line.channel_costs.clone(),
                    line.target.clone(),
                )
            })
            .collect();
        assert_eq!(
            written,
            holding
                .iter()
                .flat_map(|recipe| margins_of_the_set(&data, recipe))
                .collect::<Vec<_>>(),
            "{name}: the channels of its products"
        );
    }
}

#[test]
fn cpt_15_5_ac3_ac4_each_case_adds_its_change_into_each_batch_and_rounds_each_figure_from_exact_values()
 {
    let data = example_data();
    let tart_of_the_second_part = full_case(&full_cost_cases(), THE_TART).batch.value.clone();
    for case in price_change_cases() {
        let name = &case.name;
        let article = data
            .articles
            .iter()
            .find(|article| article.name == case.article)
            .expect("its article");
        let before_is_today = named_side(&case.before) == current_side_of(&data, article.id);
        let difference = case
            .after
            .unit_price
            .amount()
            .minus(case.before.unit_price.amount());
        let mut per_unit_of: Vec<(&str, [Amount; 2])> = Vec::new();
        for line in &case.recipes {
            let recipe = recipe_named(&data, &line.recipe);
            let on_today = full_batch_of(&data, recipe);
            if recipe.name == THE_TART {
                assert_eq!(on_today, tart_of_the_second_part, "{name}: the tart");
            }
            assert_eq!(
                line.change,
                difference.times(&quantity_in(&line.takes, case.after.unit_price.unit())),
                "{name}: {}",
                line.recipe
            );
            let (before, after) = if before_is_today {
                (on_today.clone(), on_today.plus(&line.change))
            } else {
                (on_today.minus(&line.change), on_today)
            };
            assert_eq!(
                (&line.batch_before, &line.batch_after),
                (&before, &after),
                "{name}: {}",
                line.recipe
            );
            let exact = [&before, &after].map(|batch| {
                batch
                    .divided_by(line.r#yield.value())
                    .expect("a yield above zero")
            });
            assert_eq!(
                [&line.per_unit_before, &line.per_unit_after].map(Clone::clone),
                exact.clone().map(|amount| PerUnit {
                    amount: to_the_cent(&amount),
                    unit: line.r#yield.unit()
                }),
                "{name}: {}",
                line.recipe
            );
            per_unit_of.push((line.recipe.as_str(), exact));
        }
        for line in &case.margins {
            let (product, channel) = (&line.product, &line.channel);
            let (_, exact) = per_unit_of
                .iter()
                .find(|(recipe, _)| recipe == product)
                .unwrap_or_else(|| panic!("{name}: {product} is no recipe of the case"));
            let with_tax = Ratio::one().plus(&line.vat_rate.times(&Ratio::of(1, HUNDRED)));
            let excluding_tax = line
                .price_including_tax
                .divided_by(&with_tax)
                .expect("a rate");
            let [before, after] = exact.clone().map(|per_unit| {
                let full_cost = per_unit.plus(&line.channel_costs);
                let rate = excluding_tax
                    .minus(&full_cost)
                    .euros()
                    .divided_by(excluding_tax.euros())
                    .expect("a price above zero")
                    .times(&Ratio::from(HUNDRED));
                let state = if rate.compare(&line.target) == Sign::Negative {
                    TargetState::Under
                } else {
                    TargetState::Reached
                };
                (to_the_cent(&full_cost), rounded(&rate, TENTHS), state)
            });
            assert_eq!(
                [
                    (
                        line.full_cost_before.clone(),
                        line.rate_before.clone(),
                        line.state_before
                    ),
                    (
                        line.full_cost_after.clone(),
                        line.rate_after.clone(),
                        line.state_after
                    ),
                ],
                [before, after],
                "{name}: {product} on {channel}"
            );
        }
    }
}

// The part of a price that changes refuses what it cannot read, naming the line.

/// A case of a price that changes, valid, as the lines of a file: the tests change one line and
/// read it.
fn a_price_change_case() -> Vec<&'static str> {
    vec![
        PRICE_CHANGE_PART,
        "",
        "## Le beurre exemple",
        "",
        "Article: Beurre exemple",
        "",
        "| Price | Supplier | Pack | From | Amount | Unit price |",
        "| --- | --- | --- | --- | --- | --- |",
        "| Before | Laiterie exemple | plaque of 1 kg | 2026-11-12 | 9,40 € | 9,40 € / kg |",
        "| After | Grossiste exemple | carton of 10 kg | 2026-10-20 | 89,00 € | 8,90 € / kg |",
        "",
        "| Recipe | Yield | Takes | Change | Batch before | Batch after | Per unit before | Per unit after |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
        "| Sablé exemple | 10 pieces | 100 g | -0,05 € | 20/3 € | 6,6166 € | 0,67 € per piece | 0,66 € per piece |",
        "",
        "| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        "| Sablé exemple | Marché exemple | 1,10 € | 10 % | 0,15 € | 35 % | 0,82 € | 0,81 € | 18,2 % | 18,6 % | under it | under it |",
    ]
}

const PRICE_CHANGE_HEADING: usize = 3;
const ARTICLE_LINE: usize = 5;
const BEFORE_ROW: usize = 9;
const RECIPE_ROW: usize = 14;
const MARGIN_ROW: usize = 18;

fn price_change_with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_price_change_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

#[test]
fn reads_a_case_of_a_price_that_changes_its_prices_its_recipes_and_its_margins_after_the_heading_of_its_part()
 {
    let read = parse_reference_file(&a_price_change_case().join("\n")).expect("the case is read");

    let [case] = read.price_changes.as_slice() else {
        panic!("one case: {read:?}");
    };
    assert!(read.material_costs.is_empty() && read.full_costs.is_empty());
    assert_eq!(case.name, "Le beurre exemple");
    assert_eq!(case.article, "Beurre exemple");
    assert_eq!(
        (
            case.before.pack_name.as_str(),
            &case.before.pack_size,
            case.before.from.to_string()
        ),
        (
            "plaque",
            &Quantity::of(1, Unit::Kilogram),
            "2026-11-12".to_string()
        )
    );
    assert_eq!(case.after.amount, Amount::of_cents(8900));
    let [recipe] = case.recipes.as_slice() else {
        panic!("one recipe: {case:?}");
    };
    assert_eq!(recipe.change, Amount::of_cents(-5));
    assert_eq!(recipe.batch_before, Amount::of_euros(Ratio::of(20, 3)));
    assert_eq!(recipe.per_unit_after, per_piece(66));
    let [margin] = case.margins.as_slice() else {
        panic!("one margin: {case:?}");
    };
    assert_eq!(margin.channel_costs, Amount::of_cents(15));
    assert_eq!(
        (&margin.rate_before, &margin.rate_after, margin.state_after),
        (&percent(182), &percent(186), TargetState::Under)
    );
}

#[test]
fn refuses_each_malformed_line_of_a_price_that_changes_naming_its_line() {
    let refused = [
        (
            "a side it does not know",
            price_change_with_line(
                BEFORE_ROW,
                Some(
                    "| Then | Laiterie exemple | plaque of 1 kg | 2026-11-12 | 9,40 € | 9,40 € / kg |",
                ),
            ),
            BEFORE_ROW,
            "\"Then\" is no side of the change",
        ),
        (
            "a second price before",
            price_change_with_line(
                BEFORE_ROW + 1,
                Some(
                    "| Before | Grossiste exemple | carton of 10 kg | 2026-10-20 | 89,00 € | 8,90 € / kg |",
                ),
            ),
            BEFORE_ROW + 1,
            "the case has one price before",
        ),
        (
            "a pack without its size",
            price_change_with_line(
                BEFORE_ROW,
                Some("| Before | Laiterie exemple | plaque | 2026-11-12 | 9,40 € | 9,40 € / kg |"),
            ),
            BEFORE_ROW,
            "does not have the shape of a pack",
        ),
        (
            "a day that is none",
            price_change_with_line(
                BEFORE_ROW,
                Some(
                    "| Before | Laiterie exemple | plaque of 1 kg | 12 November | 9,40 € | 9,40 € / kg |",
                ),
            ),
            BEFORE_ROW,
            "a date is a day of the calendar",
        ),
        (
            "a line of seven cells in a table of eight",
            price_change_with_line(
                RECIPE_ROW,
                Some(
                    "| Sablé exemple | 10 pieces | 100 g | -0,05 € | 20/3 € | 6,6166 € | 0,67 € per piece |",
                ),
            ),
            RECIPE_ROW,
            "a line of this table has 8 cells",
        ),
        (
            "a cost per unit without its unit",
            price_change_with_line(
                RECIPE_ROW,
                Some(
                    "| Sablé exemple | 10 pieces | 100 g | -0,05 € | 20/3 € | 6,6166 € | 0,67 € | 0,66 € per piece |",
                ),
            ),
            RECIPE_ROW,
            "does not have the shape of a cost per unit",
        ),
        (
            "a state it does not know",
            price_change_with_line(
                MARGIN_ROW,
                Some(
                    "| Sablé exemple | Marché exemple | 1,10 € | 10 % | 0,15 € | 35 % | 0,82 € | 0,81 € | 18,2 % | 18,6 % | under it | lower |",
                ),
            ),
            MARGIN_ROW,
            "\"lower\" is no state",
        ),
        (
            "a second article",
            price_change_with_line(ARTICLE_LINE + 1, Some("Article: Farine exemple")),
            ARTICLE_LINE + 1,
            "the case has one article",
        ),
        (
            "a line of a table before its header",
            price_change_with_line(RECIPE_ROW - 2, Some("")),
            RECIPE_ROW,
            "a line of a table comes under its header",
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
fn refuses_a_case_of_a_price_that_changes_without_its_article_a_price_or_a_recipe_naming_its_heading()
 {
    let refusal = format!(
        "reference-cases.md, line {PRICE_CHANGE_HEADING}: the case Le beurre exemple needs its article, its price before and after, and a table of its recipes"
    );
    for missing in [ARTICLE_LINE, BEFORE_ROW + 1, RECIPE_ROW] {
        assert_eq!(
            refusal_of(&price_change_with_line(missing, None)),
            refusal,
            "without its line {missing}"
        );
    }
}

// CPT-27.19 AC2 to AC5: the part of the forecast, read by the same parser: each case is the
// forecast of the set worked out from the set alone (`forecast_model`), each figure the file writes
// rounded from its exact value, and the figures of the ticket as the file writes them.

mod forecast_model;

use comptoir_example_data::{
    ExampleChargeKind, ExampleMonth, ExampleSaleWay, ExampleSeason, ExampleSharedSales,
    FORECAST_PART, FigureUnit, ForecastCase, ForecastTable, ForecastValue, WrittenFigure,
    channel_id, forecast_cases, rounded as rounded_to_decimals,
};
use forecast_model::{
    AddedSale, Changes, Month, Product, Worked, break_even, cost_rate_of_the_channel,
    first_extreme, month_at, piece_of_recipe, product_on, products_of_the_channel, reached, total,
    work_out,
};

const THE_SALES: &str = "The sales of the first year";
const THE_RESULT: &str = "The result of the first year";
const THE_CASH: &str = "The loans and the cash plan of the first year";
const THE_YEARS: &str = "Years 2 and 3";
const THE_SCENARIOS: &str = "Scenarios, the sensitivity and an incomplete cost";
const NONE: &str = "none";
const TWELVE: usize = 12;

/// The sale the fifth case adds to the base, an example: 3 600 € over the year on Commande, taken
/// by the card, its shares of the twelve months those of the case's table.
const FETES: &str = "Commandes de fêtes";
const FETES_AMOUNT: i64 = 3600;
const FETES_SHARES: [i64; 12] = [0, 4, 6, 14, 14, 8, 4, 2, 4, 6, 8, 30];

fn forecast_case(name: &str) -> ForecastCase {
    forecast_cases()
        .into_iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case of the forecast {name}"))
}

fn table<'case>(case: &'case ForecastCase, first: &str) -> &'case ForecastTable {
    case.table(first)
        .unwrap_or_else(|| panic!("no table {first} in {}", case.name))
}

fn figure<'case>(case: &'case ForecastCase, label: &str) -> &'case ForecastValue {
    case.figure(label)
        .unwrap_or_else(|| panic!("no figure {label} in {}", case.name))
}

fn written<'value>(value: &'value ForecastValue, what: &str) -> &'value WrittenFigure {
    value
        .figure()
        .unwrap_or_else(|| panic!("{what} writes no figure: {value:?}"))
}

/// A figure written from an exact value, rounded to the decimals it writes, in its unit.
fn assert_rounded(value: &ForecastValue, unit: FigureUnit, exact: &Ratio, what: &str) {
    let figure = written(value, what);
    assert_eq!(figure.unit, unit, "{what}");
    assert!(
        figure.is_written_from(exact),
        "{what}: {} written, {exact} exact",
        figure.value
    );
}

/// A figure written exact, in its unit.
fn assert_exact(value: &ForecastValue, unit: FigureUnit, exact: &Ratio, what: &str) {
    let figure = written(value, what);
    assert_eq!((figure.unit, &figure.value), (unit, exact), "{what}");
}

fn euro(value: &ForecastValue, exact: &Ratio, what: &str) {
    assert_rounded(value, FigureUnit::Euro, exact, what);
}

fn hours(value: &ForecastValue, exact: &Ratio, what: &str) {
    assert_rounded(value, FigureUnit::Hour, exact, what);
}

fn text_of<'value>(value: &'value ForecastValue, what: &str) -> &'value str {
    value
        .text()
        .unwrap_or_else(|| panic!("{what} writes no text: {value:?}"))
}

/// What a figure writes, as the ticket writes it: `29 907,90` read exact.
fn reads(text: &str) -> Ratio {
    Ratio::parse(&text.replace(' ', "")).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn value_reads(value: &ForecastValue, text: &str, what: &str) {
    assert_eq!(written(value, what).value, reads(text), "{what}");
}

fn the_month(year: i32, month: u32) -> ExampleMonth {
    ExampleMonth { year, month }
}

/// The cells of a table's line, by the header of their column.
struct Line<'table> {
    table: &'table ForecastTable,
    cells: &'table [ForecastValue],
}

impl<'table> Line<'table> {
    fn at(&self, column: &str) -> &'table ForecastValue {
        self.table
            .cell(self.cells, column)
            .unwrap_or_else(|| panic!("no column {column} in {:?}", self.table.header))
    }
}

/// The line of a table whose first cells are those given: texts, or a month after a text.
fn line_of<'table>(table: &'table ForecastTable, first: &str) -> Line<'table> {
    let rows = table.rows_of(first);
    let [cells] = rows.as_slice() else {
        panic!("one line {first} in {:?}: {}", table.header, rows.len());
    };
    Line { table, cells }
}

fn line_of_the_month<'table>(
    table: &'table ForecastTable,
    first: Option<&str>,
    month: ExampleMonth,
) -> Line<'table> {
    let found: Vec<&[ForecastValue]> = table
        .rows
        .iter()
        .filter(|row| match first {
            Some(text) => row[0].text() == Some(text) && row[1].month() == Some(month),
            None => row[0].month() == Some(month),
        })
        .map(Vec::as_slice)
        .collect();
    let [cells] = found.as_slice() else {
        panic!("one line {first:?} {month:?} in {:?}", table.header);
    };
    Line { table, cells }
}

fn base() -> (ExampleData, Worked) {
    let data = example_data();
    let worked = work_out(&data, &Changes::none());
    (data, worked)
}

fn of_the_year(months: &[Month], figure: fn(&Month) -> Ratio) -> Ratio {
    total(months, figure)
}

/// A product line of a table of products, its cost exact, its bounds those of a cost that misses a
/// price or an appliance.
fn assert_product(line: &Line<'_>, product: &Product, with_rate: bool) {
    let what = format!("{} on {}", product.name, product.channel);
    let bound = if product.piece.complete {
        Bound::Equal
    } else {
        Bound::AtLeast
    };
    assert_eq!(text_of(line.at("Channel"), &what), product.channel);
    assert_exact(line.at("Price"), FigureUnit::Euro, &product.price, &what);
    for (column, exact) in [
        ("Material", &product.piece.material),
        ("Energy", &product.piece.energy),
        ("Cost", &product.cost()),
    ] {
        assert_exact(
            line.at(column),
            FigureUnit::Euro,
            exact,
            &format!("{what}, {column}"),
        );
        assert_eq!(line.at(column).bound(), bound, "{what}, {column}");
    }
    assert_exact(
        line.at("Channel costs"),
        FigureUnit::Euro,
        &product.channel_costs(),
        &what,
    );
    if with_rate {
        assert_exact(
            line.at("Cost rate"),
            FigureUnit::Percent,
            &product.cost_rate(),
            &what,
        );
        assert_eq!(line.at("Cost rate").bound(), bound, "{what}");
    } else {
        assert_eq!(line.at("Cost rate"), &ForecastValue::Empty, "{what}");
    }
    assert_exact(
        line.at("Working time"),
        FigureUnit::Minute,
        &product.piece.minutes,
        &what,
    );
}

/// The products a table of products writes, by their name and channel, in its order.
fn products_written(table: &ForecastTable) -> Vec<(String, String)> {
    table
        .rows
        .iter()
        .map(|row| {
            (
                row[0].text().unwrap_or_default().to_string(),
                row[1].text().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[test]
fn cpt_27_19_ac2_the_first_case_writes_each_product_each_unit_and_each_sale_month_by_month_as_the_set_works_them_out()
 {
    let (data, worked) = base();
    let case = forecast_case(THE_SALES);
    let year = worked.year(0);
    let forecast = &data.forecast;

    // The products: those of Salon de thé, which the amount's cost rate is the mean of, those of the
    // market, then the formula of the brunch.
    let products = table(&case, "Product");
    let salon = products_of_the_channel(&data, channel_id::SALON_DE_THE);
    let market: Vec<Product> = match &forecast.sales[1].way {
        ExampleSaleWay::ByMarket { pieces, .. } => pieces
            .iter()
            .map(|line| product_on(&data, line.product, channel_id::MARCHE))
            .collect(),
        other => panic!("the second sale is a market: {other:?}"),
    };
    let mut expected: Vec<(String, String)> = salon
        .iter()
        .chain(&market)
        .map(|product| (product.name.to_string(), product.channel.to_string()))
        .collect();
    expected.push(("Formule brunch".to_string(), String::new()));
    assert_eq!(products_written(products), expected);
    for (place, product) in salon.iter().chain(&market).enumerate() {
        let line = Line {
            table: products,
            cells: &products.rows[place],
        };
        assert_product(&line, product, place < salon.len());
    }
    let formula = piece_of_recipe(&data, recipe_named(&data, "Formule brunch"));
    let line = line_of(products, "Formule brunch");
    assert_exact(
        line.at("Material"),
        FigureUnit::Euro,
        &formula.material,
        "formula",
    );
    assert_exact(
        line.at("Energy"),
        FigureUnit::Euro,
        &formula.energy,
        "formula",
    );
    assert_exact(
        line.at("Cost"),
        FigureUnit::Euro,
        &formula.material.plus(&formula.energy),
        "formula",
    );
    let (salon_rate, complete) = cost_rate_of_the_channel(&data, channel_id::SALON_DE_THE);
    assert!(complete);
    assert_exact(
        figure(&case, "Cost rate of an amount on Salon de thé"),
        FigureUnit::Percent,
        &salon_rate,
        "the cost rate of an amount",
    );

    // The unit of each sale.
    let units = table(&case, "Sale unit");
    for sale in &worked.sales {
        let line = line_of(units, sale.name);
        let unit = &sale.unit;
        for (column, exact) in [
            ("Value", &unit.value),
            ("Cost", &unit.cost),
            ("Flat amounts", &unit.flat),
            ("Placement", &unit.placement),
        ] {
            assert_exact(
                line.at(column),
                FigureUnit::Euro,
                exact,
                &format!("{}, {column}", sale.name),
            );
        }
        match &unit.minutes {
            Some(minutes) => assert_exact(
                line.at("Working time"),
                FigureUnit::Minute,
                minutes,
                sale.name,
            ),
            None => assert_eq!(
                line.at("Working time"),
                &ForecastValue::Empty,
                "{}",
                sale.name
            ),
        }
    }
    let ExampleSaleWay::Gathering {
        hours_per_date,
        helper: Some(helper),
        ..
    } = &forecast.sales[2].way
    else {
        panic!("the third sale is a gathering with a helper");
    };
    assert_exact(
        figure(&case, "Hours of a date of the brunch"),
        FigureUnit::Hour,
        hours_per_date,
        "hours of a date",
    );
    assert_exact(
        figure(&case, "Helper of a date of the brunch"),
        FigureUnit::Euro,
        helper.cost_per_date.euros(),
        "helper of a date",
    );

    // Each sale month by month, then the months together, then the year.
    let by_month = table(&case, "Sale");
    for (place, sale) in worked.sales.iter().enumerate() {
        for month in year {
            let what = format!("{} in {:?}", sale.name, month.month);
            let line = line_of_the_month(by_month, Some(sale.name), month.month);
            let of = &month.sales[place];
            let days = &forecast.calendar[usize::try_from(month.month.month).expect("a month") - 1]
                .days_open;
            assert_exact(line.at("Days"), FigureUnit::None, days, &what);
            if sale.unit.value == Ratio::from(100) {
                assert_eq!(line.at("Units"), &ForecastValue::Empty, "{what}");
            } else {
                assert_exact(line.at("Units"), FigureUnit::None, &of.units, &what);
            }
            for (column, exact) in [
                ("Turnover", &of.turnover),
                ("Cost", &of.cost),
                ("Flat amounts", &of.flat),
                ("Placement", &of.placement),
                ("Helper", &of.helper),
            ] {
                euro(line.at(column), exact, &format!("{what}, {column}"));
            }
            hours(line.at("Hours"), &of.hours, &what);
        }
    }
    assert_eq!(by_month.rows.len(), worked.sales.len() * TWELVE);
    let months = table(&case, "Month");
    assert_eq!(months.rows.len(), TWELVE);
    for month in year {
        let what = format!("{:?}", month.month);
        let line = line_of_the_month(months, None, month.month);
        let calendar = &forecast.calendar[usize::try_from(month.month.month).expect("a month") - 1];
        assert_exact(
            line.at("Days"),
            FigureUnit::None,
            &calendar.days_open,
            &what,
        );
        assert_eq!(
            text_of(line.at("Season"), &what),
            calendar.season.map_or("closed", ExampleSeason::key)
        );
        euro(line.at("Turnover"), &month.turnover, &what);
        hours(line.at("Hours"), &month.hours, &what);
    }
    let years = table(&case, "Sale over the year");
    for (place, sale) in worked.sales.iter().enumerate() {
        let line = line_of(years, sale.name);
        let of = |figure: fn(&forecast_model::SaleMonth) -> &Ratio| {
            year.iter().fold(Ratio::zero(), |sum, month| {
                sum.plus(figure(&month.sales[place]))
            })
        };
        let units = of(|month| &month.units);
        if units.is_zero() {
            assert_eq!(line.at("Units"), &ForecastValue::Empty, "{}", sale.name);
        } else {
            assert_exact(line.at("Units"), FigureUnit::None, &units, sale.name);
        }
        let dates = of(|month| &month.dates);
        if dates.is_zero() {
            assert_eq!(line.at("Dates"), &ForecastValue::Empty, "{}", sale.name);
        } else {
            assert_exact(line.at("Dates"), FigureUnit::None, &dates, sale.name);
        }
        for (column, exact) in [
            ("Turnover", of(|month| &month.turnover)),
            ("Cost", of(|month| &month.cost)),
            ("Flat amounts", of(|month| &month.flat)),
            ("Placement", of(|month| &month.placement)),
            ("Helper", of(|month| &month.helper)),
        ] {
            euro(line.at(column), &exact, &format!("{}, {column}", sale.name));
        }
        hours(line.at("Hours"), &of(|month| &month.hours), sale.name);
    }
    let busiest = first_extreme(year, |month| month.hours.clone(), true);
    assert_exact(
        figure(&case, "Days open"),
        FigureUnit::None,
        &forecast
            .calendar
            .iter()
            .fold(Ratio::zero(), |sum, month| sum.plus(&month.days_open)),
        "days open",
    );
    assert_exact(
        figure(&case, "Months open"),
        FigureUnit::None,
        &Ratio::from(
            i64::try_from(
                forecast
                    .calendar
                    .iter()
                    .filter(|month| !month.days_open.is_zero())
                    .count(),
            )
            .expect("a count"),
        ),
        "months open",
    );
    euro(
        figure(&case, "Turnover"),
        &of_the_year(year, |month| month.turnover.clone()),
        "turnover",
    );
    hours(
        figure(&case, "Hours"),
        &of_the_year(year, |month| month.hours.clone()),
        "hours",
    );
    assert_eq!(figure(&case, "Busiest month").month(), Some(busiest.month));
    hours(
        figure(&case, "Hours of the busiest month"),
        &busiest.hours,
        "hours of the busiest month",
    );
}

#[test]
fn cpt_27_19_ac2_the_salon_sells_3_762_visitors_29_907_90_euros_the_market_44_markets_the_brunch_214_people_the_gouters_4_000_euros_at_12_94_percent_54_613_90_euros_in_all_july_the_busiest_at_56_71_h()
 {
    let case = forecast_case(THE_SALES);
    let years = table(&case, "Sale over the year");
    let expected = [
        (
            "Salon de thé",
            vec![
                ("Units", "3762"),
                ("Turnover", "29907,90"),
                ("Cost", "2247,61"),
                ("Hours", "250,80"),
            ],
        ),
        (
            "Marché du samedi",
            vec![
                ("Units", "44"),
                ("Turnover", "15356,00"),
                ("Cost", "3050,97"),
                ("Flat amounts", "752,40"),
                ("Placement", "1320,00"),
            ],
        ),
        (
            "Brunch du dimanche",
            vec![
                ("Units", "214"),
                ("Dates", "11"),
                ("Turnover", "5350,00"),
                ("Cost", "381,52"),
                ("Helper", "770,00"),
            ],
        ),
        (
            "Goûters d'entreprise",
            vec![
                ("Turnover", "4000,00"),
                ("Cost", "517,50"),
                ("Hours", "40,00"),
            ],
        ),
    ];

    for (sale, figures) in expected {
        let line = line_of(years, sale);
        for (column, text) in figures {
            value_reads(line.at(column), text, &format!("{sale}, {column}"));
        }
    }
    assert_eq!(
        rounded_to_decimals(
            &written(
                figure(&case, "Cost rate of an amount on Salon de thé"),
                "rate"
            )
            .value,
            2
        ),
        reads("12,94")
    );
    value_reads(figure(&case, "Turnover"), "54 613,90", "turnover");
    assert_eq!(
        figure(&case, "Busiest month").month(),
        Some(the_month(2027, 7))
    );
    value_reads(figure(&case, "Hours of the busiest month"), "56,71", "July");
    let months = table(&case, "Month");
    assert_eq!(
        line_of_the_month(months, None, the_month(2027, 8)).at("Hours"),
        line_of_the_month(months, None, the_month(2027, 7)).at("Hours"),
        "August as busy as July, July first"
    );
}

#[test]
fn cpt_27_19_ac3_the_second_case_writes_the_result_month_by_month_and_over_the_year_as_the_set_works_it_out()
 {
    let (data, worked) = base();
    let case = forecast_case(THE_RESULT);
    let year = worked.year(0);
    let forecast = &data.forecast;
    let months = table(&case, "Month");

    assert_eq!(months.rows.len(), TWELVE);
    for month in year {
        let what = format!("{:?}", month.month);
        let line = line_of_the_month(months, None, month.month);
        for (column, exact) in [
            ("Turnover", month.turnover.clone()),
            ("Material", month.cost.clone()),
            ("Channel fees", month.channel_fees()),
            ("Margin", month.margin()),
            ("Charges", month.charges.clone()),
            ("Staff", month.staff.clone()),
            ("Start", month.start.clone()),
            ("Depreciation", month.depreciation.clone()),
            ("Interest", month.interest.clone()),
            ("Result", month.result.clone()),
            ("Contributions", month.contributions.clone()),
            ("Left", month.left.clone()),
        ] {
            euro(line.at(column), &exact, &format!("{what}, {column}"));
        }
    }
    let shares = table(&case, "Share");
    let mut place = 0;
    for charge in &forecast.charges {
        let ExampleChargeKind::ShareOfSales { rate, sales } = &charge.kind else {
            continue;
        };
        let line = line_of(shares, charge.name);
        assert_exact(line.at("Rate"), FigureUnit::Percent, rate, charge.name);
        let on = match sales {
            ExampleSharedSales::Every => "every sale".to_string(),
            ExampleSharedSales::Named(ids) => ids
                .iter()
                .map(|id| {
                    forecast
                        .sales
                        .iter()
                        .find(|sale| sale.id == *id)
                        .expect("a sale")
                        .name
                })
                .collect::<Vec<_>>()
                .join(", "),
        };
        assert_eq!(text_of(line.at("On"), charge.name), on);
        euro(
            line.at("Year"),
            &year
                .iter()
                .fold(Ratio::zero(), |sum, month| sum.plus(&month.shares[place])),
            charge.name,
        );
        place += 1;
    }
    assert_eq!(shares.rows.len(), place);

    let of = |figure: fn(&Month) -> Ratio| of_the_year(year, figure);
    let turnover = of(|month| month.turnover.clone());
    let margin = of(Month::margin);
    let left = of(|month| month.left.clone());
    let left_a_month = left.times(&Ratio::of(1, 12));
    let pay = forecast.settings.net_pay_aimed_for.euros();
    let hours_of_the_year = forecast
        .settings
        .hours
        .iter()
        .fold(Ratio::zero(), |sum, hours| sum.plus(hours));
    let without_pay = break_even(&data, year, false);
    let with_pay = break_even(&data, year, true);
    for (label, exact) in [
        ("Turnover", turnover.clone()),
        (
            "Material, packaging and energy",
            of(|month| month.cost.clone()),
        ),
        ("Flat amounts", of(|month| month.flat.clone())),
        ("Placement", of(|month| month.placement.clone())),
        (
            "Shares of sales",
            of(|month| {
                month
                    .shares
                    .iter()
                    .fold(Ratio::zero(), |sum, share| sum.plus(share))
            }),
        ),
        ("Channel fees", of(Month::channel_fees)),
        ("Variable costs", of(|month| month.variable.clone())),
        ("Margin on variable costs", margin.clone()),
        (
            "Charges of each month and each year",
            of(|month| month.charges.clone()),
        ),
        ("Staff", of(|month| month.staff.clone())),
        ("Start", of(|month| month.start.clone())),
        ("Depreciation", of(|month| month.depreciation.clone())),
        ("Interest", of(|month| month.interest.clone())),
        ("Result", of(|month| month.result.clone())),
        ("Contributions", of(|month| month.contributions.clone())),
        ("Left", left.clone()),
        ("Left a month", left_a_month.clone()),
        ("Under the pay aimed for", pay.minus(&left_a_month)),
        (
            "Left an hour",
            left.divided_by(&hours_of_the_year).expect("hours"),
        ),
        ("Break-even without pay", without_pay.clone()),
        ("Break-even with pay", with_pay.clone()),
        (
            "Missing to the break-even with pay",
            with_pay.minus(&turnover),
        ),
    ] {
        euro(figure(&case, label), &exact, label);
    }
    assert_rounded(
        figure(&case, "Margin rate"),
        FigureUnit::Percent,
        &margin
            .divided_by(&turnover)
            .expect("a turnover")
            .times(&Ratio::from(100)),
        "margin rate",
    );
    for (label, amount) in [
        ("Reached without pay", &without_pay),
        ("Reached with pay", &with_pay),
    ] {
        match reached(year, amount) {
            Some(month) => assert_eq!(figure(&case, label).month(), Some(month), "{label}"),
            None => assert_eq!(figure(&case, label).text(), Some(NONE), "{label}"),
        }
    }
}

#[test]
fn cpt_27_19_ac3_the_first_year_has_9_503_16_euros_of_variable_costs_a_margin_of_45_110_74_euros_a_result_of_25_303_68_euros_18_203_87_euros_left_and_breaks_even_at_28_458_68_euros_in_july()
 {
    let case = forecast_case(THE_RESULT);

    for (label, text) in [
        ("Variable costs", "9 503,16"),
        ("Material, packaging and energy", "6 197,61"),
        ("Channel fees", "3 305,55"),
        ("Shares of sales", "1 233,15"),
        ("Margin on variable costs", "45 110,74"),
        ("Margin rate", "82,6"),
        ("Charges of each month and each year", "13 620,00"),
        ("Staff", "3 045,00"),
        ("Start", "250,00"),
        ("Depreciation", "2 553,33"),
        ("Interest", "338,73"),
        ("Result", "25 303,68"),
        ("Contributions", "7 099,81"),
        ("Left", "18 203,87"),
        ("Left a month", "1 516,99"),
        ("Under the pay aimed for", "283,01"),
        ("Left an hour", "13,19"),
        ("Break-even without pay", "28 458,68"),
        ("Break-even with pay", "59 493,44"),
    ] {
        value_reads(figure(&case, label), text, label);
    }
    assert_eq!(
        figure(&case, "Reached without pay").month(),
        Some(the_month(2027, 7))
    );
    assert_eq!(figure(&case, "Reached with pay").text(), Some(NONE));
}

/// The financing plan of a year: its needs and its resources, line by line.
fn financing_plan(data: &ExampleData, worked: &Worked, year: usize) -> Vec<(&'static str, Ratio)> {
    let forecast = &data.forecast;
    let months = worked.year(year);
    let of = |figure: fn(&Month) -> Ratio| total(months, figure);
    let first = year == 0;
    let only_first = |value: Ratio| if first { value } else { Ratio::zero() };
    let investments = only_first(
        forecast
            .investments
            .iter()
            .fold(Ratio::zero(), |sum, investment| {
                sum.plus(investment.estimate.kept.euros())
            }),
    );
    let deposit_and_stock = only_first(forecast.charges.iter().fold(
        Ratio::zero(),
        |sum, charge| match &charge.kind {
            ExampleChargeKind::Start {
                amount,
                is_a_charge: false,
            } => sum.plus(amount.euros()),
            _ => sum,
        },
    ));
    let capital = of(|month| month.capital.clone());
    let drawings = of(|month| month.drawings.clone());
    let own = only_first(forecast.financing.own_contribution.euros().clone());
    let loans = only_first(
        forecast
            .financing
            .loans
            .iter()
            .fold(Ratio::zero(), |sum, loan| sum.plus(loan.amount.euros())),
    );
    let aids = of(|month| month.aid.clone());
    let capacity = of(|month| month.left.plus(&month.depreciation));
    let needs = investments
        .plus(&deposit_and_stock)
        .plus(&capital)
        .plus(&drawings);
    let resources = own.plus(&loans).plus(&aids).plus(&capacity);
    vec![
        ("Investments", investments),
        ("Deposit and stock", deposit_and_stock),
        ("Capital repaid", capital),
        ("Drawings", drawings),
        ("Needs", needs.clone()),
        ("Own contribution", own),
        ("Loans", loans),
        ("Aids", aids),
        ("Self-financing capacity", capacity),
        ("Resources", resources.clone()),
        ("Change of the cash", resources.minus(&needs)),
    ]
}

#[test]
fn cpt_27_19_ac4_the_third_case_writes_each_loan_each_payment_the_cash_plan_and_the_financing_plans_as_the_set_works_them_out()
 {
    let (data, worked) = base();
    let case = forecast_case(THE_CASH);
    let forecast = &data.forecast;
    let first = forecast.settings.first_month;
    let loans = table(&case, "Loan");
    let schedules = table(&case, "Schedule");

    assert_eq!(loans.rows.len(), forecast.financing.loans.len());
    let mut payments_written = 0;
    for (loan, (payment, payments)) in forecast.financing.loans.iter().zip(&worked.loans) {
        let line = line_of(loans, loan.name);
        euro(line.at("Amount"), loan.amount.euros(), loan.name);
        assert_exact(
            line.at("Yearly rate"),
            FigureUnit::Percent,
            &loan.yearly_rate,
            loan.name,
        );
        assert_exact(
            line.at("Months"),
            FigureUnit::None,
            &Ratio::from(loan.months),
            loan.name,
        );
        assert_exact(
            line.at("Deferral"),
            FigureUnit::None,
            &Ratio::from(loan.deferral_months),
            loan.name,
        );
        euro(line.at("Payment"), payment, loan.name);
        let (first_payment, last_payment) = (
            payments.first().expect("a payment"),
            payments.last().expect("a payment"),
        );
        assert_eq!(
            line.at("First payment").month(),
            Some(month_at(first, first_payment.month)),
            "{}",
            loan.name
        );
        assert_eq!(
            line.at("Last payment").month(),
            Some(month_at(first, last_payment.month)),
            "{}",
            loan.name
        );
        euro(
            line.at("Interest"),
            &payments
                .iter()
                .fold(Ratio::zero(), |sum, paid| sum.plus(&paid.interest)),
            loan.name,
        );
        for paid in payments {
            let month = month_at(first, paid.month);
            let what = format!("{} in {month:?}", loan.name);
            let line = line_of_the_month(schedules, Some(loan.name), month);
            for (column, exact) in [
                ("Payment", &paid.payment),
                ("Interest", &paid.interest),
                ("Capital", &paid.capital),
                ("Left", &paid.left),
            ] {
                euro(line.at(column), exact, &format!("{what}, {column}"));
            }
            payments_written += 1;
        }
    }
    assert_eq!(schedules.rows.len(), payments_written);

    let year = worked.year(0);
    let cash = table(&case, "Month");
    assert_eq!(cash.rows.len(), TWELVE);
    for month in year {
        let what = format!("{:?}", month.month);
        let line = line_of_the_month(cash, None, month.month);
        for (column, exact) in [
            ("Start", &month.start_flow),
            ("Aid", &month.aid),
            ("Sales", &month.turnover),
            ("Variable costs", &month.variable),
            ("Staff", &month.staff),
            ("Charges", &month.charges_paid),
            ("Contributions", &month.contributions),
            ("Interest", &month.interest),
            ("Capital", &month.capital),
            ("Drawings", &month.drawings),
            ("Flow", &month.flow),
            ("End", &month.end),
        ] {
            euro(line.at(column), exact, &format!("{what}, {column}"));
        }
    }
    let lowest = first_extreme(year, |month| month.end.clone(), false);
    let highest = first_extreme(year, |month| month.end.clone(), true);
    euro(figure(&case, "Start"), &year[0].start_flow, "start");
    euro(figure(&case, "Lowest"), &lowest.end, "lowest");
    assert_eq!(figure(&case, "Lowest month").month(), Some(lowest.month));
    euro(figure(&case, "Highest"), &highest.end, "highest");
    assert_eq!(figure(&case, "Highest month").month(), Some(highest.month));
    euro(
        figure(&case, "End of the year"),
        &year[TWELVE - 1].end,
        "end",
    );

    let plan = table(&case, "Financing plan");
    for year in 0..3 {
        let column = format!("Year {}", year + 1);
        let lines = financing_plan(&data, &worked, year);
        assert_eq!(plan.rows.len(), lines.len());
        for (name, exact) in lines {
            euro(
                line_of(plan, name).at(&column),
                &exact,
                &format!("{name}, {column}"),
            );
        }
        let flows = total(worked.year(year), |month| month.flow.clone());
        assert_eq!(
            financing_plan(&data, &worked, year)
                .last()
                .map(|(_, change)| change.clone()),
            Some(flows),
            "the change of the cash plan over the year {column}"
        );
    }
}

#[test]
fn cpt_27_19_ac4_the_bank_loan_pays_184_17_euros_from_february_2027_the_honour_loan_83_33_euros_from_august_the_cash_is_lowest_in_march_at_5_753_90_euros_and_ends_the_year_at_8_453_41_euros()
 {
    let case = forecast_case(THE_CASH);
    let loans = table(&case, "Loan");
    let schedules = table(&case, "Schedule");
    let bank = line_of(loans, "Emprunt bancaire");
    let honour = line_of(loans, "Prêt d'honneur");
    let cash = table(&case, "Month");

    value_reads(bank.at("Payment"), "184,17", "bank");
    assert_eq!(bank.at("First payment").month(), Some(the_month(2027, 2)));
    assert_eq!(bank.at("Last payment").month(), Some(the_month(2032, 1)));
    value_reads(bank.at("Interest"), "1 049,88", "bank");
    value_reads(
        line_of_the_month(schedules, Some("Emprunt bancaire"), the_month(2027, 2)).at("Interest"),
        "33,33",
        "the first interest",
    );
    value_reads(
        line_of_the_month(schedules, Some("Emprunt bancaire"), the_month(2032, 1)).at("Payment"),
        "183,85",
        "the last payment of the bank",
    );
    value_reads(honour.at("Payment"), "83,33", "honour");
    assert_eq!(honour.at("First payment").month(), Some(the_month(2027, 8)));
    assert_eq!(honour.at("Last payment").month(), Some(the_month(2031, 7)));
    value_reads(
        line_of_the_month(schedules, Some("Prêt d'honneur"), the_month(2031, 7)).at("Payment"),
        "83,49",
        "the last payment of the honour loan",
    );
    value_reads(figure(&case, "Start"), "7 850,00", "start");
    value_reads(
        line_of_the_month(cash, None, the_month(2027, 1)).at("End"),
        "6 770,00",
        "January",
    );
    value_reads(figure(&case, "Lowest"), "5 753,90", "lowest");
    assert_eq!(
        figure(&case, "Lowest month").month(),
        Some(the_month(2027, 3))
    );
    value_reads(figure(&case, "Highest"), "10 281,15", "highest");
    assert_eq!(
        figure(&case, "Highest month").month(),
        Some(the_month(2027, 9))
    );
    value_reads(
        line_of_the_month(cash, None, the_month(2027, 11)).at("End"),
        "9 386,59",
        "November",
    );
    value_reads(figure(&case, "End of the year"), "8 453,41", "end");
    let plan = table(&case, "Financing plan");
    value_reads(line_of(plan, "Needs").at("Year 1"), "35 803,79", "needs");
    value_reads(
        line_of(plan, "Resources").at("Year 1"),
        "44 257,20",
        "resources",
    );
}

/// The line of the table of the years of a year, written `2027`.
fn line_of_the_year<'table>(table: &'table ForecastTable, year: i32) -> Line<'table> {
    let found: Vec<&[ForecastValue]> = table
        .rows
        .iter()
        .filter(|row| row[0].figure().map(|figure| &figure.value) == Some(&Ratio::from(year)))
        .map(Vec::as_slice)
        .collect();
    let [cells] = found.as_slice() else {
        panic!("one line of {year}");
    };
    Line { table, cells }
}

#[test]
fn cpt_27_19_ac5_the_fourth_case_writes_the_three_years_as_the_set_works_them_out_year_2_with_58_983_01_euros_and_year_3_with_61_932_16_euros()
 {
    let (data, worked) = base();
    let case = forecast_case(THE_YEARS);
    let years = table(&case, "Year");
    let first = data.forecast.settings.first_month;

    assert_eq!(years.rows.len(), 3);
    for year in 0..3 {
        let months = worked.year(year);
        let number = first.year + i32::try_from(year).expect("a year");
        let line = line_of_the_year(years, number);
        let of = |figure: fn(&Month) -> Ratio| total(months, figure);
        for (column, exact) in [
            ("Turnover", of(|month| month.turnover.clone())),
            ("Variable costs", of(|month| month.variable.clone())),
            ("Margin", of(Month::margin)),
            ("Charges", of(|month| month.charges.clone())),
            ("Staff", of(|month| month.staff.clone())),
            ("Depreciation", of(|month| month.depreciation.clone())),
            ("Interest", of(|month| month.interest.clone())),
            ("Result", of(|month| month.result.clone())),
            ("Contributions", of(|month| month.contributions.clone())),
            ("Left", of(|month| month.left.clone())),
            ("End", months[TWELVE - 1].end.clone()),
        ] {
            euro(line.at(column), &exact, &format!("{number}, {column}"));
        }
        let lowest = first_extreme(months, |month| month.end.clone(), false);
        euro(line.at("Lowest"), &lowest.end, &format!("{number}, lowest"));
        assert_eq!(
            line.at("Lowest month").month(),
            Some(lowest.month),
            "{number}"
        );
    }
    for (year, figures) in [
        (2028, ["58 983,01", "21 535,77", "8 030,22"]),
        (2029, ["61 932,16", "23 066,27", "9 059,62"]),
    ] {
        let line = line_of_the_year(years, year);
        for (column, text) in ["Turnover", "Left", "End"].into_iter().zip(figures) {
            value_reads(line.at(column), text, &format!("{year}, {column}"));
        }
    }
}

/// The base with "Commandes de fêtes" added.
fn with_fetes() -> Changes {
    Changes {
        added: Some(AddedSale {
            name: FETES,
            channel_id: channel_id::COMMANDE,
            amount: Ratio::from(FETES_AMOUNT),
            shares: FETES_SHARES
                .iter()
                .map(|share| Ratio::from(*share))
                .collect(),
            hours_per_100_euros: Ratio::one(),
            in_the_named_shares: true,
        }),
        ..Changes::none()
    }
}

#[test]
fn cpt_27_19_ac5_the_fifth_case_writes_each_scenario_the_sensitivity_and_the_sale_whose_cost_is_incomplete_as_the_set_works_them_out()
 {
    let data = example_data();
    let case = forecast_case(THE_SCENARIOS);

    let products = table(&case, "Product");
    let commande = products_of_the_channel(&data, channel_id::COMMANDE);
    assert_eq!(
        products_written(products),
        commande
            .iter()
            .map(|product| (product.name.to_string(), product.channel.to_string()))
            .collect::<Vec<_>>()
    );
    for (place, product) in commande.iter().enumerate() {
        assert_product(
            &Line {
                table: products,
                cells: &products.rows[place],
            },
            product,
            true,
        );
    }
    let (rate, complete) = cost_rate_of_the_channel(&data, channel_id::COMMANDE);
    assert!(!complete, "the entremets misses a price and an appliance");
    let written_rate = figure(&case, "Cost rate of an amount on Commande");
    assert_exact(
        written_rate,
        FigureUnit::Percent,
        &rate,
        "the cost rate on Commande",
    );
    assert_eq!(written_rate.bound(), Bound::AtLeast);

    let fetes = work_out(&data, &with_fetes());
    let added = fetes.sales.last().expect("the sale added");
    let months = table(&case, "Month");
    assert_eq!(months.rows.len(), TWELVE);
    for (place, month) in fetes.year(0).iter().enumerate() {
        let what = format!("{:?}", month.month);
        let line = line_of_the_month(months, None, month.month);
        assert_exact(
            line.at("Share"),
            FigureUnit::Percent,
            &Ratio::from(FETES_SHARES[place]),
            &what,
        );
        let of = &added.months[place];
        euro(line.at("Turnover"), &of.turnover, &what);
        euro(line.at("Cost"), &of.cost, &what);
        assert_eq!(line.at("Cost").bound(), Bound::AtLeast, "{what}");
        hours(line.at("Hours"), &of.hours, &what);
    }

    let scenarios = table(&case, "Scenario");
    let mut expected: Vec<(String, Changes)> = vec![("Base".to_string(), Changes::none())];
    expected.extend(
        data.forecast
            .scenarios
            .iter()
            .map(|scenario| (scenario.name.to_string(), Changes::of(scenario))),
    );
    expected.extend(
        [80, 90, 110, 120]
            .into_iter()
            .map(|percentage| (format!("Sales at {percentage} %"), Changes::at(percentage))),
    );
    expected.push((format!("With {FETES}"), with_fetes()));
    assert_eq!(
        scenarios
            .rows
            .iter()
            .map(|row| row[0].text().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    );
    for (name, changes) in &expected {
        let worked = work_out(&data, changes);
        let year = worked.year(0);
        let line = line_of(scenarios, name);
        let left = total(year, |month| month.left.clone());
        let lowest = first_extreme(year, |month| month.end.clone(), false);
        let (at_least, at_most) = if worked.complete {
            (Bound::Equal, Bound::Equal)
        } else {
            (Bound::AtLeast, Bound::AtMost)
        };
        for (column, exact, bound) in [
            (
                "Turnover",
                total(year, |month| month.turnover.clone()),
                Bound::Equal,
            ),
            (
                "Variable costs",
                total(year, |month| month.variable.clone()),
                at_least,
            ),
            (
                "Contributions",
                total(year, |month| month.contributions.clone()),
                Bound::Equal,
            ),
            ("Left", left.clone(), at_most),
            ("Left a month", left.times(&Ratio::of(1, 12)), at_most),
            ("Lowest", lowest.end.clone(), at_most),
            (
                "Break-even without pay",
                break_even(&data, year, false),
                at_least,
            ),
            (
                "Break-even with pay",
                break_even(&data, year, true),
                at_least,
            ),
        ] {
            let what = format!("{name}, {column}");
            euro(line.at(column), &exact, &what);
            assert_eq!(line.at(column).bound(), bound, "{what}");
        }
        assert_eq!(
            line.at("Lowest month").month(),
            Some(lowest.month),
            "{name}"
        );
    }
}

#[test]
fn cpt_27_19_ac5_prudent_sells_42_891_12_euros_and_leaves_835_93_euros_a_month_the_sensitivity_883_47_to_2_150_50_euros_and_commandes_de_fetes_costs_at_least_10_450_14_euros()
 {
    let case = forecast_case(THE_SCENARIOS);
    let scenarios = table(&case, "Scenario");

    let prudent = line_of(scenarios, "Prudent");
    value_reads(prudent.at("Turnover"), "42 891,12", "Prudent");
    value_reads(prudent.at("Left a month"), "835,93", "Prudent");
    value_reads(prudent.at("Lowest"), "280,73", "Prudent");
    assert_eq!(
        prudent.at("Lowest month").month(),
        Some(the_month(2027, 12))
    );
    for (percentage, text) in [
        (80, "883,47"),
        (90, "1 200,23"),
        (110, "1 833,75"),
        (120, "2 150,50"),
    ] {
        value_reads(
            line_of(scenarios, &format!("Sales at {percentage} %")).at("Left a month"),
            text,
            &format!("{percentage} %"),
        );
    }
    let fetes = line_of(scenarios, &format!("With {FETES}"));
    for (column, text, bound) in [
        ("Variable costs", "10 450,14", Bound::AtLeast),
        ("Left", "20 388,89", Bound::AtMost),
        ("Break-even without pay", "28 685,64", Bound::AtLeast),
        ("Break-even with pay", "59 967,90", Bound::AtLeast),
    ] {
        value_reads(fetes.at(column), text, column);
        assert_eq!(fetes.at(column).bound(), bound, "{column}");
    }
}

#[test]
fn cpt_27_19_the_fourth_part_writes_its_five_cases_in_their_order() {
    assert_eq!(
        forecast_cases()
            .into_iter()
            .map(|case| case.name)
            .collect::<Vec<_>>(),
        [THE_SALES, THE_RESULT, THE_CASH, THE_YEARS, THE_SCENARIOS]
    );
}

// CPT-27.19: the parser of the fourth part: a case's figures and its tables, every cell read for
// what it writes, and a refusal naming its line for each line it cannot read.

fn a_forecast_case() -> Vec<&'static str> {
    vec![
        FORECAST_PART,
        "",
        "## Une vente exemple",
        "",
        "Prose for the person who reads the file: it is not a figure.",
        "",
        "| Sale | Month | Turnover | Cost | Hours | Share |",
        "| --- | --- | --- | --- | --- | --- |",
        "| Vente exemple | July 2027 | 1 908,00 € | at least 7/120 € | 16,5 h | 4 % |",
        "| Vente exemple | August 2027 |  | at most -3,10 € | 6 min | 12 |",
        "",
        "Turnover: 54 613,90 €",
        "Busiest month: July 2027",
        "Reached with pay: none",
    ]
}

const FORECAST_HEADING: usize = 3;
const FORECAST_ROW: usize = 9;
const FORECAST_FIGURE: usize = 12;

fn forecast_with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_forecast_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

fn a_figure(value: Ratio, unit: FigureUnit, decimals: Option<u32>, bound: Bound) -> ForecastValue {
    ForecastValue::Figure(Bounded {
        value: WrittenFigure {
            value,
            unit,
            decimals,
        },
        bound,
    })
}

#[test]
fn reads_a_case_of_the_forecast_its_figures_and_its_tables_each_cell_for_what_it_writes() {
    let read = parse_reference_file(&a_forecast_case().join("\n")).expect("the case is read");

    let [case] = read.forecasts.as_slice() else {
        panic!("one case: {read:?}");
    };
    assert_eq!(case.name, "Une vente exemple");
    let sales = case.table("Sale").expect("its table");
    assert_eq!(
        sales.header,
        ["Sale", "Month", "Turnover", "Cost", "Hours", "Share"]
    );
    assert_eq!(
        sales.rows,
        [
            vec![
                ForecastValue::Text("Vente exemple".to_string()),
                ForecastValue::Month(the_month(2027, 7)),
                a_figure(reads("1908"), FigureUnit::Euro, Some(2), Bound::Equal),
                a_figure(Ratio::of(7, 120), FigureUnit::Euro, None, Bound::AtLeast),
                a_figure(reads("16,5"), FigureUnit::Hour, Some(1), Bound::Equal),
                a_figure(Ratio::from(4), FigureUnit::Percent, Some(0), Bound::Equal),
            ],
            vec![
                ForecastValue::Text("Vente exemple".to_string()),
                ForecastValue::Month(the_month(2027, 8)),
                ForecastValue::Empty,
                a_figure(reads("-3,1"), FigureUnit::Euro, Some(2), Bound::AtMost),
                a_figure(Ratio::from(6), FigureUnit::Minute, Some(0), Bound::Equal),
                a_figure(Ratio::from(12), FigureUnit::None, Some(0), Bound::Equal),
            ],
        ]
    );
    assert_eq!(
        case.figures
            .iter()
            .map(|figure| figure.label.as_str())
            .collect::<Vec<_>>(),
        ["Turnover", "Busiest month", "Reached with pay"]
    );
    assert_eq!(
        case.figure("Turnover"),
        Some(&a_figure(
            reads("54613,9"),
            FigureUnit::Euro,
            Some(2),
            Bound::Equal
        ))
    );
    assert_eq!(
        case.figure("Busiest month").and_then(ForecastValue::month),
        Some(the_month(2027, 7))
    );
    assert_eq!(
        case.figure("Reached with pay")
            .and_then(ForecastValue::text),
        Some(NONE)
    );
}

#[test]
fn a_figure_rounded_to_its_decimals_is_written_from_the_exact_values_that_round_to_it_half_away_from_zero()
 {
    let written = |text: &str, decimals: u32| WrittenFigure {
        value: reads(text),
        unit: FigureUnit::Euro,
        decimals: Some(decimals),
    };

    assert!(written("0,10", 2).is_written_from(&Ratio::of(1, 10)));
    assert!(written("0,13", 2).is_written_from(&Ratio::of(1, 8)));
    assert!(written("-0,13", 2).is_written_from(&Ratio::of(-1, 8)));
    assert!(written("0,33", 2).is_written_from(&Ratio::of(1, 3)));
    assert!(!written("0,34", 2).is_written_from(&Ratio::of(1, 3)));
    assert!(written("82,6", 1).is_written_from(&Ratio::of(826, 10)));
    assert_eq!(rounded_to_decimals(&Ratio::of(5, 2), 0), Ratio::from(3));
    assert_eq!(rounded_to_decimals(&Ratio::of(-5, 2), 0), Ratio::from(-3));
    let exact = WrittenFigure {
        value: Ratio::of(7, 120),
        unit: FigureUnit::Euro,
        decimals: None,
    };
    assert!(exact.is_written_from(&Ratio::of(7, 120)));
    assert!(!exact.is_written_from(&reads("0,06")));
}

#[test]
fn refuses_each_malformed_line_of_the_forecast_naming_its_line() {
    let cases = [
        (
            FORECAST_ROW,
            "| Vente exemple | July 2027 | 1 908,00 € | 7/0 € | 16,5 h | 4 % |",
        ),
        (
            FORECAST_ROW,
            "| Vente exemple | July 2027 | 1 908,0,0 € | 7 € | 16,5 h | 4 % |",
        ),
        (
            FORECAST_ROW,
            "| Vente exemple | July 2027 | at least beaucoup | 7 € | 16,5 h | 4 % |",
        ),
        (FORECAST_ROW, "| Vente exemple | July 2027 | 1 908,00 € |"),
        (FORECAST_FIGURE, "Turnover: 54 613,90 kg"),
        (FORECAST_FIGURE, "Busiest month: at most none"),
        (FORECAST_FIGURE + 1, "Turnover: 1 €"),
    ];

    for (line, text) in cases {
        let refusal = refusal_of(&forecast_with_line(line, Some(text)));
        assert!(
            refusal.starts_with(&format!("reference-cases.md, line {line}: ")),
            "{text}: {refusal}"
        );
    }
}

#[test]
fn refuses_a_case_of_the_forecast_without_a_figure_or_a_line_of_a_table_naming_its_heading() {
    let text = [FORECAST_PART, "", "## Une vente exemple", "", "Prose only."].join("\n");

    assert_eq!(
        refusal_of(&text),
        format!(
            "reference-cases.md, line {FORECAST_HEADING}: the case Une vente exemple needs a figure or a table of lines"
        )
    );
}

// The fifth part, the allergens, the values and the labels (CPT-26.15): the parser reads a case and
// refuses what it cannot read, naming the line; the cases of the ticket read as it writes them.

use comptoir_example_data::{
    BroughtBy, Counted, LABEL_PART, LabelCase, ListPart, Per, WrittenValues, label_cases,
};

/// A case of a label, valid, as the lines of a file: the tests change one line and read it.
fn a_label_case() -> Vec<&'static str> {
    vec![
        LABEL_PART,
        "",
        "## Sablé exemple",
        "",
        "Yield: 10 pieces",
        "",
        "Weight after baking: 20 g",
        "",
        "Nutrition values: drawn from the components",
        "",
        "Allergens: 1 of 14",
        "",
        "| Allergen | Brought by |",
        "| --- | --- |",
        "| Gluten | Farine T55, par farine T55 |",
        "",
        "Traces: none",
        "",
        "To complete: Citron vert",
        "",
        "| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        "| Farine T55 | 200 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |",
        "| Citron vert | 80 g | not typed | not typed | not typed | not typed | not typed | not typed | not typed |",
        "| Batch | 280 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |",
        "",
        "Energy of a batch: 2 876,8 kJ, 677,6 kcal",
        "",
        "| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        "| 100 g | 1 438 kJ | 339 kcal | 1,2 g | 0,2 g | 72 g | 1,5 g | 10 g | 0 g |",
        "| piece | 288 kJ | 68 kcal | < 0,5 g | < 0,1 g | 14 g | < 0,5 g | 2,0 g | 0 g |",
        "",
        "List: farine de **blé**, citron vert",
        "",
        "| Part | Within | Weight |",
        "| --- | --- | --- |",
        "| farine de blé |  | 200 g |",
        "| citron vert |  | 80 g |",
    ]
}

const LABEL_HEADING: usize = 3;
const LABEL_ALLERGEN_ROW: usize = 15;
const LABEL_COMPONENT_ROW: usize = 23;
const LABEL_BATCH_ROW: usize = 25;
const LABEL_ENERGY: usize = 27;
const LABEL_WRITTEN_ROW: usize = 31;
const LABEL_PART_ROW: usize = 39;

fn label_with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_label_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

#[test]
fn cpt_26_15_reads_a_case_of_a_label_its_allergens_its_values_and_its_list() {
    let read = parse_reference_file(&a_label_case().join("\n")).expect("the case is read");

    let [case] = read.labels.as_slice() else {
        panic!("one case: {read:?}");
    };
    assert!(read.material_costs.is_empty() && read.forecasts.is_empty());
    assert_eq!(case.recipe, "Sablé exemple");
    assert_eq!(case.r#yield, Quantity::of(10, Unit::Piece));
    assert_eq!(case.weight_after_baking, Some(Quantity::of(20, Unit::Gram)));
    assert!(!case.without_nutrition_values);
    assert_eq!(case.allergen_count, 1);
    assert_eq!(
        case.allergens,
        [BroughtBy {
            allergen: "Gluten".to_string(),
            brought_by: "Farine T55, par farine T55".to_string(),
        }]
    );
    assert!(case.traces.is_empty());
    assert_eq!(case.to_complete, ["Citron vert"]);
    let Counted::Values(flour) = &case.components[0].counted else {
        panic!("the flour counts: {case:?}");
    };
    assert_eq!(flour.fat, Ratio::of(12, 5));
    assert_eq!(flour.energy, Ratio::of(3388, 5));
    assert_eq!(case.components[1].counted, Counted::NotTyped);
    assert_eq!(
        case.batch.as_ref().map(|batch| batch.weight.clone()),
        Some(Quantity::of(280, Unit::Gram))
    );
    assert_eq!(case.batch_energy_kj, Some(Ratio::of(14384, 5)));
    assert_eq!(case.written[1].per, Per::Piece);
    assert_eq!(case.written[1].fat, "< 0,5 g");
    assert_eq!(case.list, "farine de **blé**, citron vert");
    assert_eq!(
        case.parts[1],
        ListPart {
            part: "citron vert".to_string(),
            within: None,
            weight: Some(Quantity::of(80, Unit::Gram)),
        }
    );
}

#[test]
fn cpt_26_15_refuses_each_malformed_line_of_a_label_naming_its_line() {
    let cases = [
        (LABEL_ALLERGEN_ROW, "| Gluten |"),
        (
            LABEL_COMPONENT_ROW,
            "| Farine T55 | 200 g | 2,4 kg | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |",
        ),
        (
            LABEL_COMPONENT_ROW,
            "| Farine T55 | 200 g | not typed | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |",
        ),
        (
            LABEL_BATCH_ROW,
            "| Batch | no weight | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |",
        ),
        (LABEL_ENERGY, "Energy of a batch: 2 876,8 kJ"),
        (
            LABEL_WRITTEN_ROW,
            "| 50 g | 1 438 kJ | 339 kcal | 1,2 g | 0,2 g | 72 g | 1,5 g | 10 g | 0 g |",
        ),
        (
            LABEL_WRITTEN_ROW,
            "| 100 g | 1 438 kcal | 339 kcal | 1,2 g | 0,2 g | 72 g | 1,5 g | 10 g | 0 g |",
        ),
        (LABEL_PART_ROW, "| farine de blé |  | beaucoup |"),
        (11, "Allergens: 15 of 14"),
        (9, "Nutrition values: some"),
        (18, "| Trace | Brought by |"),
    ];

    for (line, text) in cases {
        let refusal = refusal_of(&label_with_line(line, Some(text)));
        assert!(
            refusal.starts_with(&format!("reference-cases.md, line {line}: ")),
            "{text}: {refusal}"
        );
    }
}

#[test]
fn cpt_26_15_refuses_a_case_of_a_label_that_misses_a_line_or_holds_values_it_is_marked_without_naming_its_heading()
 {
    let heading = format!("reference-cases.md, line {LABEL_HEADING}: the case of Sablé exemple");
    for line in [5, 7, 9, 11, 17, 19, 34] {
        let refusal = refusal_of(&label_with_line(line, None));
        assert!(refusal.starts_with(&heading), "line {line}: {refusal}");
    }
    let marked = label_with_line(9, Some("Nutrition values: none, marked without them"));
    assert!(refusal_of(&marked).starts_with(&heading));
    let another_kcal = label_with_line(
        LABEL_ENERGY,
        Some("Energy of a batch: 2 876,8 kJ, 600 kcal"),
    );
    assert!(refusal_of(&another_kcal).starts_with(&heading));
}

/// An exact figure as the file writes it: `5 925,675`.
fn exact(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn label_case(recipe: &str) -> LabelCase {
    label_cases()
        .into_iter()
        .find(|case| case.recipe == recipe)
        .unwrap_or_else(|| panic!("reference-cases.md has no label of {recipe}"))
}

fn brought(lines: &[BroughtBy]) -> Vec<(&str, &str)> {
    lines
        .iter()
        .map(|line| (line.allergen.as_str(), line.brought_by.as_str()))
        .collect()
}

/// The values written for 100 g or a piece: energy in kJ and kcal, fat, saturates, carbohydrate,
/// sugars, protein and salt.
fn written_for(case: &LabelCase, per: Per) -> Option<[&str; 8]> {
    case.written.iter().find(|written| written.per == per).map(
        |WrittenValues {
             energy_kj,
             energy_kcal,
             fat,
             saturates,
             carbohydrate,
             sugars,
             protein,
             salt,
             ..
         }| {
            [
                energy_kj.as_str(),
                energy_kcal.as_str(),
                fat.as_str(),
                saturates.as_str(),
                carbohydrate.as_str(),
                sugars.as_str(),
                protein.as_str(),
                salt.as_str(),
            ]
        },
    )
}

fn kcal_of(case: &LabelCase, component: &str) -> Ratio {
    let line = case
        .components
        .iter()
        .find(|line| line.component == component)
        .unwrap_or_else(|| panic!("{} has no line {component}", case.recipe));
    match &line.counted {
        Counted::Values(nutrients) => nutrients.energy.clone(),
        counted => panic!("{component} counts for nothing: {counted:?}"),
    }
}

#[test]
fn cpt_26_15_ac2_the_tart_has_3_allergens_no_trace_the_citron_vert_to_type_and_2_065_kj_494_kcal_per_100_g_and_per_piece()
 {
    let tart = label_case("Tartelette citron meringuée");
    let batch = tart.batch.clone().expect("the tart's batch").nutrients;

    assert_eq!(tart.allergen_count, 3);
    assert_eq!(
        brought(&tart.allergens),
        [
            ("Gluten", "Crème citron, pâte sucrée, par farine T55"),
            (
                "Œufs",
                "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides"
            ),
            (
                "Lait",
                "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %"
            ),
        ]
    );
    assert!(tart.traces.is_empty());
    assert_eq!(tart.to_complete, ["Citron vert"]);
    assert_eq!(
        (batch.fat, batch.carbohydrate, batch.protein),
        (exact("322,493"), exact("679,649"), exact("76,1605"))
    );
    assert_eq!(batch.energy, exact("5 925,675"));
    assert_eq!(tart.batch_energy_kj, Some(exact("24 781,0025")));
    assert_eq!(
        [
            "Crème citron",
            "Pâte sucrée",
            "Meringue italienne",
            "Beurre doux 82 %"
        ]
        .map(|component| kcal_of(&tart, component)),
        ["2 622,76", "1 889,07", "1 265,125", "148,72"].map(exact)
    );
    let citron_vert = tart
        .components
        .iter()
        .find(|line| line.component == "Citron vert")
        .expect("the citron vert's line");
    assert_eq!(citron_vert.counted, Counted::NotTyped);
    let expected = [
        "2 065 kJ", "494 kcal", "27 g", "16 g", "57 g", "47 g", "6,3 g", "0,13 g",
    ];
    assert_eq!(written_for(&tart, Per::HundredGrams), Some(expected));
    assert_eq!(written_for(&tart, Per::Piece), Some(expected));
    assert_eq!(
        tart.weight_after_baking,
        Some(Quantity::of(100, Unit::Gram))
    );
}

/// The parts of a list inside a base, none for the top of the list, and their weights.
fn parts_within<'case>(case: &'case LabelCase, within: Option<&str>) -> Vec<(&'case str, Ratio)> {
    case.parts
        .iter()
        .filter(|part| part.within.as_deref() == within)
        .map(|part| {
            let weight = part.weight.as_ref().expect("a weight");
            assert_eq!(weight.unit(), Unit::Gram, "{}", part.part);
            (part.part.as_str(), weight.value().clone())
        })
        .collect()
}

fn grams(values: &[i64]) -> Vec<Ratio> {
    values.iter().map(|value| Ratio::from(*value)).collect()
}

#[test]
fn cpt_26_15_ac3_the_tarts_list_gives_each_part_by_the_weight_it_puts_into_the_bowl_each_base_with_its_own_in_brackets()
 {
    let tart = label_case("Tartelette citron meringuée");

    assert_eq!(
        tart.list,
        "crème citron (jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, \
         sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, **beurre**, sucre, \
         **œufs**), meringue italienne (sucre, **œufs**), citron vert, **beurre**"
    );
    let top = parts_within(&tart, None);
    assert_eq!(
        top.iter().map(|(part, _)| *part).collect::<Vec<_>>(),
        [
            "crème citron",
            "pâte sucrée",
            "meringue italienne",
            "citron vert",
            "beurre"
        ]
    );
    assert_eq!(
        top.into_iter()
            .map(|(_, weight)| weight)
            .collect::<Vec<_>>(),
        grams(&[600, 360, 300, 80, 20])
    );
    assert_eq!(
        parts_within(&tart, Some("crème citron"))
            .into_iter()
            .map(|(_, weight)| weight)
            .collect::<Vec<_>>(),
        grams(&[1250, 460, 400, 360, 225])
    );
}

#[test]
fn cpt_26_15_ac4_the_cookie_the_flan_and_the_entremets_read_their_allergens_their_traces_their_values_and_the_cookies_list()
 {
    let cookie = label_case("Cookie chocolat");
    let flan = label_case("Flan vanille");
    let entremets = label_case("Entremets framboise");
    let names = |case: &LabelCase| -> Vec<String> {
        case.allergens
            .iter()
            .map(|line| line.allergen.clone())
            .collect()
    };
    let traces = |case: &LabelCase| -> Vec<String> {
        case.traces
            .iter()
            .map(|line| line.allergen.clone())
            .collect()
    };

    assert_eq!(names(&cookie), ["Gluten", "Œufs", "Soja", "Lait"]);
    assert_eq!(traces(&cookie), ["Fruits à coque"]);
    assert_eq!(
        written_for(&cookie, Per::HundredGrams),
        Some([
            "2 157 kJ", "517 kcal", "33 g", "20 g", "47 g", "25 g", "7,2 g", "0,06 g"
        ])
    );
    assert_eq!(
        written_for(&cookie, Per::Piece),
        Some([
            "1 186 kJ", "285 kcal", "18 g", "11 g", "26 g", "14 g", "4,0 g", "0,03 g"
        ])
    );
    assert_eq!(
        cookie.list,
        "farine de **blé**, chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, \
         émulsifiant : lécithine de **soja**, **lait** entier en poudre), **beurre**, sucre, \
         **œufs**"
    );
    // The chocolate is 350 g of the cookie's 1 480 g: 23,6 % of it, to the tenth.
    let parts = parts_within(&cookie, None);
    let whole = parts
        .iter()
        .fold(Ratio::zero(), |sum, (_, weight)| sum.plus(weight));
    let chocolate = parts
        .iter()
        .find(|(part, _)| part.starts_with("chocolat noir 64 %"))
        .map(|(_, weight)| weight.clone())
        .expect("the chocolate's part");
    let share = chocolate
        .times(&Ratio::from(100))
        .divided_by(&whole)
        .expect("a weight");
    assert_eq!(rounded(&share, 10), exact("23,6"));

    assert_eq!(names(&flan), ["Gluten", "Œufs"]);
    assert!(flan.traces.is_empty());
    assert_eq!(
        written_for(&flan, Per::HundredGrams),
        Some([
            "1 104 kJ", "262 kcal", "8,6 g", "2,4 g", "35 g", "30 g", "12 g", "0,30 g"
        ])
    );
    assert_eq!(
        written_for(&flan, Per::Piece),
        Some([
            "1 546 kJ", "367 kcal", "12 g", "3,4 g", "49 g", "42 g", "16 g", "0,42 g"
        ])
    );

    assert_eq!(names(&entremets), ["Gluten", "Œufs", "Soja", "Lait"]);
    assert_eq!(traces(&entremets), ["Fruits à coque"]);
    assert_eq!(
        written_for(&entremets, Per::HundredGrams).map(|written| [written[0], written[1]]),
        Some(["1 399 kJ", "335 kcal"])
    );
    assert_eq!(
        written_for(&entremets, Per::Piece).map(|written| [written[0], written[1]]),
        Some(["18 183 kJ", "4 349 kcal"])
    );
    assert_eq!(
        entremets.weight_after_baking,
        Some(Quantity::of(1300, Unit::Gram))
    );
}

#[test]
fn cpt_26_15_ac5_the_paris_brest_gives_2_577_kj_and_621_kcal_a_piece_and_no_value_per_100_g_and_the_tea_lait_sur_demande_and_no_values()
 {
    let paris_brest = label_case("Paris-brest individuel");
    let tea = label_case("Thé vert sencha");

    assert_eq!(paris_brest.weight_after_baking, None);
    assert_eq!(
        written_for(&paris_brest, Per::Piece).map(|written| [written[0], written[1]]),
        Some(["2 577 kJ", "621 kcal"])
    );
    assert_eq!(written_for(&paris_brest, Per::HundredGrams), None);

    assert_eq!(
        brought(&tea.allergens),
        [("Lait", "Sur demande, par lait entier")]
    );
    assert!(tea.without_nutrition_values);
    assert!(tea.components.is_empty() && tea.batch.is_none() && tea.written.is_empty());
    assert_eq!(tea.list, "sucre, thé vert en vrac");
}

#[test]
fn cpt_26_15_the_fifth_part_writes_one_case_per_recipe_of_the_set_in_its_order() {
    let cases: Vec<String> = label_cases().into_iter().map(|case| case.recipe).collect();
    let recipes: Vec<&str> = example_data()
        .recipes
        .iter()
        .map(|recipe| recipe.name)
        .collect();

    assert_eq!(cases, recipes);
}
