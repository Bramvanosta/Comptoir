//! The reference cases of the full cost and the margin: for each product of M2, the parts of its
//! full cost with what each is made of, what is missing, and its margin on each channel it is sold
//! on, written by hand in the second part of `reference-cases.md`, and their reading, which the
//! parser of the file calls line by line.

use comptoir_kernel::{Amount, Quantity, Ratio, UnitPrice};

use crate::reference_cases::{
    MalformedCase, PerUnit, malformed, number_of, per_unit_parts, quantity_of, shape_refused,
    unit_of, unit_price_of,
};

/// Whether a figure is the figure itself, what the product costs at least, or a margin at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bound {
    /// The figure itself: the cost misses nothing.
    Equal,
    /// What the product costs at least: its cost misses something.
    AtLeast,
    /// What the margin is at most: the cost misses something.
    AtMost,
}

/// A figure and whether it is the figure itself or a bound of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bounded<Value> {
    pub value: Value,
    pub bound: Bound,
}

/// A number and the word of its unit, as a line writes it: `72 min`, `2,125 kWh`, `1 piece`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
    pub value: Ratio,
    pub unit: String,
}

/// An amount for one of a unit, as a line writes it: `20,00 € / h`, `0,25 € / kWh`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmountPer {
    pub amount: Amount,
    pub per: String,
}

/// What a product is: a recipe, or an article resold as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProductKind {
    Recipe,
    Article,
}

/// The working time one recipe brings to the product: its own steps, or a recipe it contains,
/// through the recipe that holds it when it is not the product's own component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkingTimeLine {
    pub recipe: String,
    pub through: Option<String>,
    /// What the product takes of that recipe, none for the product's own steps.
    pub taken: Option<Quantity>,
    /// The batch of that recipe, its yield.
    pub of_its_batch: Option<Quantity>,
    /// The working time of that recipe's own steps, in minutes.
    pub working_time: Ratio,
    /// What it brings to the product, in minutes.
    pub brought: Ratio,
}

/// The energy of one step using an appliance of the venue, brought to the product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyLine {
    pub appliance: String,
    pub recipe: String,
    pub through: Option<String>,
    /// The number of the step in its recipe, from 1.
    pub step: u32,
    /// In kW.
    pub power: Ratio,
    /// The time of the appliance, in minutes.
    pub time: Ratio,
    /// In percent: 60 for 60 %.
    pub utilisation: Ratio,
    pub taken: Option<Quantity>,
    pub of_its_batch: Option<Quantity>,
    /// What the product takes of it, in kWh.
    pub kwh: Ratio,
    pub cost: Amount,
}

/// A part of the full cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CostPart {
    Material,
    Labour,
    Energy,
    Workshop,
    /// The purchase price of an article resold as it is.
    PurchasePrice,
}

/// A part of the full cost, what it is computed on and at what rate, for the batch and per unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartLine {
    pub part: CostPart,
    pub basis: Option<Measure>,
    pub rate: Option<AmountPer>,
    /// Exact.
    pub batch: Bounded<Amount>,
    /// Rounded to the cent.
    pub per_unit: Bounded<Amount>,
}

/// Why the full cost misses something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MissingReason {
    /// An article without an offer, so without a price.
    NoOffer,
    /// A step whose appliance is a name without an appliance.
    NameWithoutAnAppliance,
}

/// What the full cost misses: an article or the name of an appliance, in its recipe, through the
/// recipe that holds it, at its step when it is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingLine {
    pub missing: String,
    pub recipe: String,
    pub through: Option<String>,
    pub step: Option<u32>,
    pub reason: MissingReason,
}

/// A cost of a channel for one piece: a packaging, or the flat amount of the channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelCostLine {
    /// The article of the packaging, or `Flat amount per piece`.
    pub cost: String,
    pub quantity: Option<Quantity>,
    pub unit_price: Option<UnitPrice>,
    pub amount: Amount,
}

/// The state of the margin rate against the target of the channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetState {
    Reached,
    Under,
    Incomplete,
}

/// The margin of the product on one channel; every figure but the price typed rounded as a screen
/// shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelCase {
    pub channel: String,
    pub price_including_tax: Amount,
    /// In percent.
    pub vat_rate: Ratio,
    pub price_excluding_tax: Amount,
    pub costs: Vec<ChannelCostLine>,
    pub full_cost: Bounded<Amount>,
    pub margin: Bounded<Amount>,
    /// In percent, to the tenth.
    pub margin_rate: Bounded<Ratio>,
    /// In percent.
    pub target: Ratio,
    pub state: TargetState,
    /// Rounded up to the cent; none when the cost is incomplete.
    pub minimum_price: Option<Amount>,
}

/// A reference case of the full cost: a product of the set, the parts of its full cost and what
/// they are made of, its full cost for the batch and per unit, with and without labour, and its
/// margin on each channel it is sold on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullCostCase {
    /// The name of the recipe or of the article.
    pub product: String,
    pub kind: ProductKind,
    pub r#yield: Quantity,
    pub working_times: Vec<WorkingTimeLine>,
    pub energies: Vec<EnergyLine>,
    pub parts: Vec<PartLine>,
    pub missing: Vec<MissingLine>,
    /// Exact.
    pub batch: Bounded<Amount>,
    /// Rounded to the cent.
    pub per_unit: Bounded<PerUnit>,
    pub batch_without_labour: Bounded<Amount>,
    pub per_unit_without_labour: Bounded<PerUnit>,
    pub channels: Vec<ChannelCase>,
}

const PRODUCT: &str = "Product: ";
const YIELD: &str = "Yield: ";
const BATCH: &str = "Batch: ";
const PER_UNIT: &str = "Per unit: ";
const BATCH_WITHOUT_LABOUR: &str = "Batch without labour: ";
const PER_UNIT_WITHOUT_LABOUR: &str = "Per unit without labour: ";
const PRICE_INCLUDING_TAX: &str = "Price including tax: ";
const VAT_RATE: &str = "VAT rate: ";
const PRICE_EXCLUDING_TAX: &str = "Price excluding tax: ";
const FULL_COST_ON_THE_CHANNEL: &str = "Full cost on the channel: ";
const MARGIN: &str = "Margin: ";
const MARGIN_RATE: &str = "Margin rate: ";
const TARGET: &str = "Target: ";
const MINIMUM_PRICE: &str = "Minimum price: ";
const NO_MINIMUM_PRICE: &str = "none, the cost being incomplete";
const TO_THE_CENT: &str = ", rounded to the cent";
const TO_THE_TENTH: &str = ", rounded to the tenth";
const UP_TO_THE_CENT: &str = ", rounded up to the cent";
const AT_LEAST: &str = "at least ";
const AT_MOST: &str = "at most ";
const EURO: &str = " €";
const PER: &str = " / ";
const FLAT_AMOUNT: &str = "Flat amount per piece";

/// The tables of a case, each known by the first cell of its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    WorkingTimes,
    Energies,
    Parts,
    Missing,
    ChannelCosts,
}

impl Table {
    fn headed(first_cell: &str) -> Option<Self> {
        match first_cell {
            "Recipe" => Some(Self::WorkingTimes),
            "Appliance" => Some(Self::Energies),
            "Part" => Some(Self::Parts),
            "Missing" => Some(Self::Missing),
            "Channel cost" => Some(Self::ChannelCosts),
            _ => None,
        }
    }

    /// The cells of a line of the table, its first one the header's.
    fn cells(self) -> usize {
        match self {
            Self::WorkingTimes => 6,
            Self::Energies => 11,
            Self::Parts => 5,
            Self::Missing => 5,
            Self::ChannelCosts => 4,
        }
    }
}

/// A figure the file writes: a decimal number, `2,125`, or a fraction of two, `7/30`.
pub(crate) fn figure_of(text: &str, line: usize) -> Result<Ratio, MalformedCase> {
    let Some((numerator, denominator)) = text.split_once('/') else {
        return number_of(text, line);
    };
    let (numerator, denominator) = (number_of(numerator, line)?, number_of(denominator, line)?);
    numerator.divided_by(&denominator).map_err(|refusal| {
        malformed(
            line,
            format!("\"{text}\" is no fraction: {}", refusal.message),
        )
    })
}

/// A number and a word after its last space: `72 min`.
fn measure_of(text: &str, line: usize) -> Result<Measure, MalformedCase> {
    let Some((number, unit)) = text
        .trim()
        .rsplit_once(' ')
        .filter(|(number, unit)| !number.is_empty() && !unit.is_empty())
    else {
        return Err(shape_refused(
            text,
            "of a measure, a number and its unit, such as 72 min",
            line,
        ));
    };
    Ok(Measure {
        value: figure_of(number, line)?,
        unit: unit.to_string(),
    })
}

/// A number in the unit given: `25 min` in `min`.
pub(crate) fn in_unit(text: &str, unit: &str, line: usize) -> Result<Ratio, MalformedCase> {
    let measure = measure_of(text, line)?;
    if measure.unit != unit {
        return Err(malformed(
            line,
            format!("\"{text}\" is not in {unit}, the unit of its column"),
        ));
    }
    Ok(measure.value)
}

/// An amount, exact: `0,53125 €`, `7/120 €`.
pub(crate) fn amount_of(text: &str, line: usize) -> Result<Amount, MalformedCase> {
    let Some(number) = text.trim().strip_suffix(EURO) else {
        return Err(shape_refused(
            text,
            "of an amount, a number and the euro sign, such as 0,375 €",
            line,
        ));
    };
    Ok(Amount::of_euros(figure_of(number, line)?))
}

/// An amount for one of a unit: `20,00 € / h`.
fn amount_per_of(text: &str, line: usize) -> Result<AmountPer, MalformedCase> {
    let Some((amount, per)) = text
        .trim()
        .rsplit_once(PER)
        .filter(|(_, per)| !per.is_empty() && !per.contains(' '))
    else {
        return Err(shape_refused(
            text,
            "of an amount per unit, such as 20,00 € / h",
            line,
        ));
    };
    Ok(AmountPer {
        amount: amount_of(amount, line)?,
        per: per.to_string(),
    })
}

/// A figure, after the words of its bound when it has one.
fn bounded<Value>(
    text: &str,
    line: usize,
    read: impl FnOnce(&str, usize) -> Result<Value, MalformedCase>,
) -> Result<Bounded<Value>, MalformedCase> {
    let (bound, rest) = if let Some(rest) = text.strip_prefix(AT_LEAST) {
        (Bound::AtLeast, rest)
    } else if let Some(rest) = text.strip_prefix(AT_MOST) {
        (Bound::AtMost, rest)
    } else {
        (Bound::Equal, text)
    };
    Ok(Bounded {
        value: read(rest, line)?,
        bound,
    })
}

/// A figure written rounded, the words of its rounding after it.
fn rounded<'a>(text: &'a str, rounding: &str, line: usize) -> Result<&'a str, MalformedCase> {
    text.strip_suffix(rounding)
        .ok_or_else(|| malformed(line, format!("\"{text}\" does not end with \"{rounding}\"")))
}

fn optional<Value>(
    text: &str,
    line: usize,
    read: impl FnOnce(&str, usize) -> Result<Value, MalformedCase>,
) -> Result<Option<Value>, MalformedCase> {
    if text.is_empty() {
        Ok(None)
    } else {
        read(text, line).map(Some)
    }
}

pub(crate) fn named(text: &str, line: usize) -> Result<String, MalformedCase> {
    if text.is_empty() {
        return Err(malformed(
            line,
            "a line names what it is about first".to_string(),
        ));
    }
    Ok(text.to_string())
}

fn step_of(text: &str, line: usize) -> Result<u32, MalformedCase> {
    text.parse().map_err(|_| {
        malformed(
            line,
            format!("\"{text}\" is no number of a step, such as 3"),
        )
    })
}

/// What a case holds while its lines are read: each field once its line is met.
pub(crate) struct FullCostInReading {
    product: String,
    heading_line: usize,
    kind: Option<ProductKind>,
    r#yield: Option<Quantity>,
    working_times: Vec<WorkingTimeLine>,
    energies: Vec<EnergyLine>,
    parts: Vec<PartLine>,
    missing: Vec<MissingLine>,
    batch: Option<Bounded<Amount>>,
    per_unit: Option<Bounded<PerUnit>>,
    batch_without_labour: Option<Bounded<Amount>>,
    per_unit_without_labour: Option<Bounded<PerUnit>>,
    channels: Vec<ChannelCase>,
    channel: Option<ChannelInReading>,
    table: Option<Table>,
}

struct ChannelInReading {
    channel: String,
    heading_line: usize,
    price_including_tax: Option<Amount>,
    vat_rate: Option<Ratio>,
    price_excluding_tax: Option<Amount>,
    costs: Vec<ChannelCostLine>,
    full_cost: Option<Bounded<Amount>>,
    margin: Option<Bounded<Amount>>,
    margin_rate: Option<Bounded<Ratio>>,
    target: Option<(Ratio, TargetState)>,
    minimum_price: Option<Option<Amount>>,
}

/// Sets a field written once, refusing a second line of it.
fn once<Value>(
    field: &mut Option<Value>,
    value: Value,
    what: &str,
    line: usize,
) -> Result<(), MalformedCase> {
    if field.is_some() {
        return Err(malformed(
            line,
            format!("the case has one {what}: this line writes a second one"),
        ));
    }
    *field = Some(value);
    Ok(())
}

fn per_unit_of(text: &str, line: usize) -> Result<Bounded<PerUnit>, MalformedCase> {
    let (bound, rest) = match text.strip_prefix(AT_LEAST) {
        Some(rest) => (Bound::AtLeast, rest),
        None => (Bound::Equal, text),
    };
    let written = format!("{PER_UNIT}{rest}");
    let Some((amount, unit)) = per_unit_parts(&written) else {
        return Err(shape_refused(
            text,
            "of a cost per unit, such as 3,74 € per piece, rounded to the cent",
            line,
        ));
    };
    Ok(Bounded {
        value: PerUnit {
            amount: amount_of(amount, line)?,
            unit: unit_of(unit, line)?,
        },
        bound,
    })
}

fn kind_of(text: &str, line: usize) -> Result<ProductKind, MalformedCase> {
    match text {
        "recipe" => Ok(ProductKind::Recipe),
        "article" => Ok(ProductKind::Article),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is no kind of product: expected recipe or article"),
        )),
    }
}

fn part_of(text: &str, line: usize) -> Result<CostPart, MalformedCase> {
    match text {
        "Material" => Ok(CostPart::Material),
        "Labour" => Ok(CostPart::Labour),
        "Energy" => Ok(CostPart::Energy),
        "Workshop" => Ok(CostPart::Workshop),
        "Purchase price" => Ok(CostPart::PurchasePrice),
        _ => Err(malformed(
            line,
            format!(
                "\"{text}\" is no part of the full cost: expected Material, Labour, Energy, Workshop or Purchase price"
            ),
        )),
    }
}

fn reason_of(text: &str, line: usize) -> Result<MissingReason, MalformedCase> {
    match text {
        "no offer" => Ok(MissingReason::NoOffer),
        "a name without an appliance" => Ok(MissingReason::NameWithoutAnAppliance),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is no reason: expected no offer or a name without an appliance"),
        )),
    }
}

fn target_of(text: &str, line: usize) -> Result<(Ratio, TargetState), MalformedCase> {
    let Some((rate, state)) = text.split_once(", ") else {
        return Err(shape_refused(
            text,
            "of a target and its state, such as 40 %, reached",
            line,
        ));
    };
    Ok((in_unit(rate, "%", line)?, state_of(state, line)?))
}

/// The state of a margin rate against its target: `reached`, `under it` or `incomplete`.
pub(crate) fn state_of(text: &str, line: usize) -> Result<TargetState, MalformedCase> {
    match text {
        "reached" => Ok(TargetState::Reached),
        "under it" => Ok(TargetState::Under),
        "incomplete" => Ok(TargetState::Incomplete),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is no state: expected reached, under it or incomplete"),
        )),
    }
}

impl FullCostInReading {
    pub(crate) fn of(product: &str, heading_line: usize) -> Self {
        Self {
            product: product.to_string(),
            heading_line,
            kind: None,
            r#yield: None,
            working_times: Vec::new(),
            energies: Vec::new(),
            parts: Vec::new(),
            missing: Vec::new(),
            batch: None,
            per_unit: None,
            batch_without_labour: None,
            per_unit_without_labour: None,
            channels: Vec::new(),
            channel: None,
            table: None,
        }
    }

    /// Starts the case of a channel, under a heading `### On Salon de thé`.
    pub(crate) fn on_channel(&mut self, channel: &str, line: usize) -> Result<(), MalformedCase> {
        self.close_channel()?;
        self.table = None;
        self.channel = Some(ChannelInReading {
            channel: channel.to_string(),
            heading_line: line,
            price_including_tax: None,
            vat_rate: None,
            price_excluding_tax: None,
            costs: Vec::new(),
            full_cost: None,
            margin: None,
            margin_rate: None,
            target: None,
            minimum_price: None,
        });
        Ok(())
    }

    fn close_channel(&mut self) -> Result<(), MalformedCase> {
        let Some(reading) = self.channel.take() else {
            return Ok(());
        };
        let ChannelInReading {
            channel,
            heading_line,
            price_including_tax,
            vat_rate,
            price_excluding_tax,
            costs,
            full_cost,
            margin,
            margin_rate,
            target,
            minimum_price,
        } = reading;
        let (
            Some(price_including_tax),
            Some(vat_rate),
            Some(price_excluding_tax),
            Some(full_cost),
            Some(margin),
            Some(margin_rate),
            Some((target, state)),
            Some(minimum_price),
        ) = (
            price_including_tax,
            vat_rate,
            price_excluding_tax,
            full_cost,
            margin,
            margin_rate,
            target,
            minimum_price,
        )
        else {
            return Err(malformed(
                heading_line,
                format!(
                    "the case on {channel} needs its prices, its VAT rate, its full cost, its margin, its rate, its target and its minimum price"
                ),
            ));
        };
        self.channels.push(ChannelCase {
            channel,
            price_including_tax,
            vat_rate,
            price_excluding_tax,
            costs,
            full_cost,
            margin,
            margin_rate,
            target,
            state,
            minimum_price,
        });
        Ok(())
    }

    /// Reads a line of the case: a row of one of its tables, or a figure of it.
    pub(crate) fn read_line(&mut self, text: &str, line: usize) -> Result<(), MalformedCase> {
        if let Some(row) = text
            .strip_prefix('|')
            .and_then(|rest| rest.strip_suffix('|'))
        {
            return self.read_row(row, line);
        }
        if !text.is_empty() {
            self.table = None;
        }
        if let Some(channel) = self.channel.as_mut() {
            return read_channel_line(channel, text, line);
        }
        if let Some(written) = text.strip_prefix(PRODUCT) {
            once(
                &mut self.kind,
                kind_of(written, line)?,
                "kind of product",
                line,
            )
        } else if let Some(written) = text.strip_prefix(YIELD) {
            once(
                &mut self.r#yield,
                quantity_of(written, line)?,
                "yield",
                line,
            )
        } else if let Some(written) = text.strip_prefix(BATCH) {
            once(
                &mut self.batch,
                bounded(written, line, amount_of)?,
                "batch",
                line,
            )
        } else if let Some(written) = text.strip_prefix(PER_UNIT) {
            once(
                &mut self.per_unit,
                per_unit_of(written, line)?,
                "cost per unit",
                line,
            )
        } else if let Some(written) = text.strip_prefix(BATCH_WITHOUT_LABOUR) {
            let read = bounded(written, line, amount_of)?;
            once(
                &mut self.batch_without_labour,
                read,
                "batch without labour",
                line,
            )
        } else if let Some(written) = text.strip_prefix(PER_UNIT_WITHOUT_LABOUR) {
            let read = per_unit_of(written, line)?;
            once(
                &mut self.per_unit_without_labour,
                read,
                "cost per unit without labour",
                line,
            )
        } else {
            Ok(())
        }
    }

    fn read_row(&mut self, row: &str, line: usize) -> Result<(), MalformedCase> {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if is_a_table_rule(row) {
            return Ok(());
        }
        if let Some(table) = cells.first().and_then(|first| Table::headed(first)) {
            if table == Table::ChannelCosts && self.channel.is_none() {
                return Err(malformed(
                    line,
                    "the costs of a channel are written under the heading of the channel"
                        .to_string(),
                ));
            }
            self.table = Some(table);
            return Ok(());
        }
        let Some(table) = self.table else {
            return Err(malformed(
                line,
                "a line of a table comes under its header".to_string(),
            ));
        };
        if cells.len() != table.cells() {
            return Err(malformed(
                line,
                format!("a line of this table has {} cells", table.cells()),
            ));
        }
        match table {
            Table::WorkingTimes => self.working_times.push(working_time_of(&cells, line)?),
            Table::Energies => self.energies.push(energy_of(&cells, line)?),
            Table::Parts => self.parts.push(part_line_of(&cells, line)?),
            Table::Missing => self.missing.push(missing_of(&cells, line)?),
            Table::ChannelCosts => {
                let cost = channel_cost_of(&cells, line)?;
                if let Some(channel) = self.channel.as_mut() {
                    channel.costs.push(cost);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn finished(mut self) -> Result<FullCostCase, MalformedCase> {
        self.close_channel()?;
        let Self {
            product,
            heading_line,
            kind,
            r#yield,
            working_times,
            energies,
            parts,
            missing,
            batch,
            per_unit,
            batch_without_labour,
            per_unit_without_labour,
            channels,
            ..
        } = self;
        match (
            kind,
            r#yield,
            batch,
            per_unit,
            batch_without_labour,
            per_unit_without_labour,
        ) {
            (
                Some(kind),
                Some(r#yield),
                Some(batch),
                Some(per_unit),
                Some(batch_without_labour),
                Some(per_unit_without_labour),
            ) if !parts.is_empty() && !channels.is_empty() => Ok(FullCostCase {
                product,
                kind,
                r#yield,
                working_times,
                energies,
                parts,
                missing,
                batch,
                per_unit,
                batch_without_labour,
                per_unit_without_labour,
                channels,
            }),
            _ => Err(malformed(
                heading_line,
                format!(
                    "the case of {product} needs its kind, its yield, a table of its parts, its batch and its cost per unit with and without labour, and a channel"
                ),
            )),
        }
    }
}

/// A rule under the header of a table: spaces, bars, colons and hyphens alone.
pub(crate) fn is_a_table_rule(row: &str) -> bool {
    !row.is_empty()
        && row
            .chars()
            .all(|c| c.is_whitespace() || matches!(c, '|' | ':' | '-'))
}

fn read_channel_line(
    channel: &mut ChannelInReading,
    text: &str,
    line: usize,
) -> Result<(), MalformedCase> {
    if let Some(written) = text.strip_prefix(PRICE_INCLUDING_TAX) {
        let read = amount_of(written, line)?;
        once(
            &mut channel.price_including_tax,
            read,
            "price including tax",
            line,
        )
    } else if let Some(written) = text.strip_prefix(VAT_RATE) {
        once(
            &mut channel.vat_rate,
            in_unit(written, "%", line)?,
            "VAT rate",
            line,
        )
    } else if let Some(written) = text.strip_prefix(PRICE_EXCLUDING_TAX) {
        let read = amount_of(rounded(written, TO_THE_CENT, line)?, line)?;
        once(
            &mut channel.price_excluding_tax,
            read,
            "price excluding tax",
            line,
        )
    } else if let Some(written) = text.strip_prefix(FULL_COST_ON_THE_CHANNEL) {
        let read = bounded(rounded(written, TO_THE_CENT, line)?, line, amount_of)?;
        once(
            &mut channel.full_cost,
            read,
            "full cost on the channel",
            line,
        )
    } else if let Some(written) = text.strip_prefix(MARGIN_RATE) {
        let read = bounded(rounded(written, TO_THE_TENTH, line)?, line, |text, line| {
            in_unit(text, "%", line)
        })?;
        once(&mut channel.margin_rate, read, "margin rate", line)
    } else if let Some(written) = text.strip_prefix(MARGIN) {
        let read = bounded(rounded(written, TO_THE_CENT, line)?, line, amount_of)?;
        once(&mut channel.margin, read, "margin", line)
    } else if let Some(written) = text.strip_prefix(TARGET) {
        once(
            &mut channel.target,
            target_of(written, line)?,
            "target",
            line,
        )
    } else if let Some(written) = text.strip_prefix(MINIMUM_PRICE) {
        let read = if written == NO_MINIMUM_PRICE {
            None
        } else {
            Some(amount_of(rounded(written, UP_TO_THE_CENT, line)?, line)?)
        };
        once(&mut channel.minimum_price, read, "minimum price", line)
    } else {
        Ok(())
    }
}

fn working_time_of(cells: &[&str], line: usize) -> Result<WorkingTimeLine, MalformedCase> {
    let [recipe, through, taken, of_its_batch, working_time, brought] = cells else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(WorkingTimeLine {
        recipe: named(recipe, line)?,
        through: optional(through, line, named)?,
        taken: optional(taken, line, quantity_of)?,
        of_its_batch: optional(of_its_batch, line, quantity_of)?,
        working_time: in_unit(working_time, "min", line)?,
        brought: in_unit(brought, "min", line)?,
    })
}

fn energy_of(cells: &[&str], line: usize) -> Result<EnergyLine, MalformedCase> {
    let [
        appliance,
        recipe,
        through,
        step,
        power,
        time,
        utilisation,
        taken,
        of_its_batch,
        kwh,
        cost,
    ] = cells
    else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(EnergyLine {
        appliance: named(appliance, line)?,
        recipe: named(recipe, line)?,
        through: optional(through, line, named)?,
        step: step_of(step, line)?,
        power: in_unit(power, "kW", line)?,
        time: in_unit(time, "min", line)?,
        utilisation: in_unit(utilisation, "%", line)?,
        taken: optional(taken, line, quantity_of)?,
        of_its_batch: optional(of_its_batch, line, quantity_of)?,
        kwh: in_unit(kwh, "kWh", line)?,
        cost: amount_of(cost, line)?,
    })
}

fn part_line_of(cells: &[&str], line: usize) -> Result<PartLine, MalformedCase> {
    let [part, basis, rate, batch, per_unit] = cells else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(PartLine {
        part: part_of(part, line)?,
        basis: optional(basis, line, measure_of)?,
        rate: optional(rate, line, amount_per_of)?,
        batch: bounded(batch, line, amount_of)?,
        per_unit: bounded(per_unit, line, amount_of)?,
    })
}

fn missing_of(cells: &[&str], line: usize) -> Result<MissingLine, MalformedCase> {
    let [missing, recipe, through, step, reason] = cells else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(MissingLine {
        missing: named(missing, line)?,
        recipe: named(recipe, line)?,
        through: optional(through, line, named)?,
        step: optional(step, line, step_of)?,
        reason: reason_of(reason, line)?,
    })
}

fn channel_cost_of(cells: &[&str], line: usize) -> Result<ChannelCostLine, MalformedCase> {
    let [cost, quantity, unit_price, amount] = cells else {
        unreachable!("the cells of a line are counted before it is read");
    };
    let cost = named(cost, line)?;
    let quantity = optional(quantity, line, quantity_of)?;
    let unit_price = optional(unit_price, line, unit_price_of)?;
    let is_flat = cost == FLAT_AMOUNT;
    if quantity.is_some() == is_flat || unit_price.is_some() == is_flat {
        return Err(malformed(
            line,
            format!(
                "a packaging has its quantity and its unit price, the {} alone has neither",
                FLAT_AMOUNT.to_lowercase()
            ),
        ));
    }
    Ok(ChannelCostLine {
        cost,
        quantity,
        unit_price,
        amount: amount_of(amount, line)?,
    })
}
