//! The reference cases of the costs: for each recipe of the set, the lines and the total of its
//! material cost, then for each product of M2 its full cost and its margin
//! (`full_cost_cases`), then for a price that changes the costs and the margins it changes
//! (`price_change_cases`), then the forecast of the set (`forecast_cases`), then the allergens, the
//! values and the label of each recipe (`label_cases`), written by hand in `reference-cases.md`,
//! and their parser.

use std::fmt;

use comptoir_kernel::{Amount, Quantity, Ratio, Unit, UnitPrice};

use crate::forecast_cases::{ForecastCase, ForecastInReading};
use crate::full_cost_cases::{FullCostCase, FullCostInReading};
use crate::label_cases::{LabelCase, LabelInReading};
use crate::price_change_cases::{PriceChangeCase, PriceChangeInReading};

/// The file of the reference cases, beside this crate's sources.
pub const REFERENCE_CASES_FILE: &str = include_str!("../reference-cases.md");

/// One line of a reference case: a component of the recipe and what it costs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceLine {
    /// The name of the article or of the nested recipe.
    pub component: String,
    /// What goes into the recipe.
    pub quantity: Quantity,
    /// The loss of an ingredient, a percentage: 60 for 60 %.
    pub loss: Option<Ratio>,
    /// What is bought for that quantity, the loss added, in the unit of the quantity.
    pub bought: Quantity,
    /// What is bought, converted into the unit of the price, when the two differ in dimension.
    pub converted: Option<Quantity>,
    /// None for an article without a price.
    pub unit_price: Option<UnitPrice>,
    /// None for an article without a price.
    pub cost: Option<Amount>,
    /// Whether the component is offered on demand, out of the cost: its cost is written and
    /// counts in no total. Its cell of the cost ends with `, on demand`.
    pub on_demand: bool,
}

/// The cost of one unit of the yield, rounded to the cent as a screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerUnit {
    pub amount: Amount,
    pub unit: Unit,
}

/// A reference case: the material cost of a recipe of the example data, written by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceCase {
    /// The name of the recipe.
    pub recipe: String,
    pub r#yield: Quantity,
    pub lines: Vec<ReferenceLine>,
    /// The cost of the batch, exact: of the lines that have a price, when one has none, but those on
    /// demand.
    pub total: Amount,
    pub per_unit: PerUnit,
}

/// A case the parser cannot read whole, with the number of its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MalformedCase {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for MalformedCase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "reference-cases.md, line {}: {}",
            self.line, self.message
        )
    }
}

impl std::error::Error for MalformedCase {}

const CASE_HEADING: &str = "## ";
const YIELD: &str = "Yield: ";
const TOTAL: &str = "Total: ";
const PER_UNIT: &str = "Per unit: ";
const PER_UNIT_END: &str = ", rounded to the cent";
const PER: &str = " per ";
const HEADER_FIRST_CELL: &str = "Component";
const NO_PRICE: &str = "no price";
const ON_DEMAND: &str = ", on demand";
const CELLS_OF_A_LINE: usize = 7;
const EURO: &str = " €";
const PERCENT: &str = " %";
const PRICE_PER: &str = " / ";

/// What a shape is, for the refusal of a text that does not have it.
const A_QUANTITY: &str = "of a quantity, a number and a unit, such as 1 400 g";
const AN_AMOUNT: &str = "of an amount, a number and the euro sign, such as 0,675 €";
const A_UNIT_PRICE: &str = "of a unit price, an amount per unit, such as 9,40 € / kg";
const A_LOSS: &str = "of a loss, a number and the percent sign, such as 60 %";

pub(crate) fn malformed(line: usize, message: String) -> MalformedCase {
    MalformedCase { line, message }
}

pub(crate) fn shape_refused(text: &str, shape: &str, line: usize) -> MalformedCase {
    malformed(line, format!("\"{text}\" does not have the shape {shape}"))
}

/// Digits, spaces and commas, one at least: the number of a figure the file writes.
fn is_a_figure(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || c == ' ' || c == ',')
}

/// One character at least, none a space.
fn is_a_word(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(char::is_whitespace)
}

pub(crate) fn number_of(text: &str, line: usize) -> Result<Ratio, MalformedCase> {
    Ratio::parse(text).map_err(|refusal| malformed(line, refusal.message))
}

pub(crate) fn unit_of(text: &str, line: usize) -> Result<Unit, MalformedCase> {
    match text {
        "g" => Ok(Unit::Gram),
        "kg" => Ok(Unit::Kilogram),
        "ml" => Ok(Unit::Millilitre),
        "l" => Ok(Unit::Litre),
        "piece" | "pieces" => Ok(Unit::Piece),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is not a unit: expected g, kg, ml, l or piece"),
        )),
    }
}

/// A figure or a fraction of two: `1 400` or `739/12`.
fn is_a_figure_or_a_fraction(text: &str) -> bool {
    text.split_once('/').map_or_else(
        || is_a_figure(text),
        |(numerator, denominator)| is_a_figure(numerator) && is_a_figure(denominator),
    )
}

/// A number, or a fraction of two, and a unit after its last space: `1 400 g`, `739/12 g`.
pub(crate) fn quantity_of(text: &str, line: usize) -> Result<Quantity, MalformedCase> {
    let Some((number, unit)) = text
        .trim()
        .rsplit_once(' ')
        .filter(|(number, unit)| is_a_figure_or_a_fraction(number) && is_a_word(unit))
    else {
        return Err(shape_refused(text, A_QUANTITY, line));
    };
    Ok(Quantity::of(figure_of(number, line)?, unit_of(unit, line)?))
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

/// An amount, exact: `0,675 €`, `7/120 €`, `-0,225 €`.
pub(crate) fn amount_of(text: &str, line: usize) -> Result<Amount, MalformedCase> {
    let Some(number) = text.trim().strip_suffix(EURO) else {
        return Err(shape_refused(text, AN_AMOUNT, line));
    };
    Ok(Amount::of_euros(figure_of(number, line)?))
}

/// A figure and the word of its unit after its last space: `72 min`.
pub(crate) fn figure_and_unit(text: &str, line: usize) -> Result<(Ratio, &str), MalformedCase> {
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
    Ok((figure_of(number, line)?, unit))
}

/// A figure in the unit given: `25 min` in `min`.
pub(crate) fn in_unit(text: &str, unit: &str, line: usize) -> Result<Ratio, MalformedCase> {
    let (value, written) = figure_and_unit(text, line)?;
    if written != unit {
        return Err(malformed(
            line,
            format!("\"{text}\" is not in {unit}, the unit of its column"),
        ));
    }
    Ok(value)
}

/// The name a line is about, in its first cell, never empty.
pub(crate) fn named(text: &str, line: usize) -> Result<String, MalformedCase> {
    if text.is_empty() {
        return Err(malformed(
            line,
            "a line names what it is about first".to_string(),
        ));
    }
    Ok(text.to_string())
}

pub(crate) fn unit_price_of(text: &str, line: usize) -> Result<UnitPrice, MalformedCase> {
    let Some((amount, unit)) = text.trim().rsplit_once(PRICE_PER).filter(|(amount, unit)| {
        amount.strip_suffix(EURO).is_some_and(is_a_figure) && is_a_word(unit)
    }) else {
        return Err(shape_refused(text, A_UNIT_PRICE, line));
    };
    UnitPrice::of(
        &amount_of(amount, line)?,
        &Quantity::of(1, unit_of(unit, line)?),
    )
    .map_err(|refusal| malformed(line, refusal.message))
}

fn loss_of(text: &str, line: usize) -> Result<Ratio, MalformedCase> {
    let Some(number) = text.trim().strip_suffix(PERCENT).filter(|n| is_a_figure(n)) else {
        return Err(shape_refused(text, A_LOSS, line));
    };
    number_of(number, line)
}

type Reader<Value> = fn(&str, usize) -> Result<Value, MalformedCase>;

/// What a cell holds that may be empty: a loss, a converted quantity.
fn optional<Value>(
    text: &str,
    read: Reader<Value>,
    line: usize,
) -> Result<Option<Value>, MalformedCase> {
    if text.is_empty() {
        Ok(None)
    } else {
        read(text, line).map(Some)
    }
}

/// What the cell of a unit price or of a cost holds: none for an article without a price.
fn priced<Value>(
    text: &str,
    read: Reader<Value>,
    line: usize,
) -> Result<Option<Value>, MalformedCase> {
    if text == NO_PRICE {
        Ok(None)
    } else {
        read(text, line).map(Some)
    }
}

fn line_of(cells: &[&str], line: usize) -> Result<ReferenceLine, MalformedCase> {
    let [
        component,
        quantity,
        loss,
        bought,
        converted,
        unit_price,
        cost,
    ] = cells
    else {
        return Err(malformed(
            line,
            format!("a line has {CELLS_OF_A_LINE} cells, its component first"),
        ));
    };
    if component.is_empty() {
        return Err(malformed(
            line,
            format!("a line has {CELLS_OF_A_LINE} cells, its component first"),
        ));
    }
    let (cost, on_demand) = cost
        .strip_suffix(ON_DEMAND)
        .map_or((*cost, false), |cost| (cost, true));
    Ok(ReferenceLine {
        component: (*component).to_string(),
        quantity: quantity_of(quantity, line)?,
        loss: optional(loss, loss_of, line)?,
        bought: quantity_of(bought, line)?,
        converted: optional(converted, quantity_of, line)?,
        unit_price: priced(unit_price, unit_price_of, line)?,
        cost: priced(cost, amount_of, line)?,
        on_demand,
    })
}

/// What a case holds while its lines are read: each field once its line is met.
struct CaseInReading {
    recipe: String,
    heading_line: usize,
    r#yield: Option<Quantity>,
    lines: Vec<ReferenceLine>,
    total: Option<Amount>,
    per_unit: Option<PerUnit>,
}

/// A rule under the header of a table: spaces, bars, colons and hyphens alone.
pub(crate) fn is_a_table_rule(row: &str) -> bool {
    !row.is_empty()
        && row
            .chars()
            .all(|c| c.is_whitespace() || matches!(c, '|' | ':' | '-'))
}

/// The tables of a part of the file, each known by the first cell of its header.
pub(crate) trait TableOfAPart: Copy {
    /// The table a header starts, by its first cell: none for a line of a table.
    fn headed(first_cell: &str) -> Option<Self>;

    /// The cells of a line of the table, its first one the header's.
    fn cells(self) -> usize;
}

/// A row of a table, its bars taken off: the rule under a header, a header, or a line of the
/// table being read with its cells.
pub(crate) enum Row<'row, Table> {
    Rule,
    Header(Table),
    Line(Table, Vec<&'row str>),
}

/// Reads a row of a table: refuses a line before any header, and a line whose cells are not
/// those of its table, naming the line.
pub(crate) fn row_of<Table: TableOfAPart>(
    row: &str,
    table: Option<Table>,
    line: usize,
) -> Result<Row<'_, Table>, MalformedCase> {
    if is_a_table_rule(row) {
        return Ok(Row::Rule);
    }
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    if let Some(header) = cells.first().and_then(|first| Table::headed(first)) {
        return Ok(Row::Header(header));
    }
    let Some(table) = table else {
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
    Ok(Row::Line(table, cells))
}

/// Sets a field written once, refusing a second line of it.
pub(crate) fn once<Value>(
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

/// The amount and the unit of a line of a cost per unit, `Per unit: 0,77 € per piece, rounded to
/// the cent`, or none when the line is not one.
pub(crate) fn per_unit_parts(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix(PER_UNIT)
        .and_then(|rest| rest.strip_suffix(PER_UNIT_END))
        .and_then(amount_and_unit)
}

/// The amount and the unit of a cost per unit, `0,77 € per piece`, or none when the text is not
/// one.
pub(crate) fn amount_and_unit(text: &str) -> Option<(&str, &str)> {
    text.rsplit_once(PER)
        .filter(|(amount, unit)| !amount.is_empty() && is_a_word(unit))
}

fn read_line(reading: &mut CaseInReading, text: &str, line: usize) -> Result<(), MalformedCase> {
    let row = text
        .strip_prefix('|')
        .and_then(|rest| rest.strip_suffix('|'));
    if let Some(row) = row {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.first() != Some(&HEADER_FIRST_CELL) && !is_a_table_rule(row) {
            reading.lines.push(line_of(&cells, line)?);
        }
    } else if let Some(written) = text.strip_prefix(YIELD).filter(|rest| !rest.is_empty()) {
        once(
            &mut reading.r#yield,
            quantity_of(written, line)?,
            "yield",
            line,
        )?;
    } else if let Some(written) = text.strip_prefix(TOTAL).filter(|rest| !rest.is_empty()) {
        once(&mut reading.total, amount_of(written, line)?, "total", line)?;
    } else if let Some((amount, unit)) = per_unit_parts(text) {
        let per_unit = PerUnit {
            amount: amount_of(amount, line)?,
            unit: unit_of(unit, line)?,
        };
        once(&mut reading.per_unit, per_unit, "cost per unit", line)?;
    }
    Ok(())
}

fn finished(reading: CaseInReading) -> Result<ReferenceCase, MalformedCase> {
    let CaseInReading {
        recipe,
        heading_line,
        r#yield,
        lines,
        total,
        per_unit,
    } = reading;
    match (r#yield, total, per_unit) {
        (Some(r#yield), Some(total), Some(per_unit)) if !lines.is_empty() => Ok(ReferenceCase {
            recipe,
            r#yield,
            lines,
            total,
            per_unit,
        }),
        _ => Err(malformed(
            heading_line,
            format!(
                "the case of {recipe} needs a yield, a table of lines, a total and a cost per unit"
            ),
        )),
    }
}

/// The five parts of a file of reference cases: the material cost of each recipe, the full cost
/// and the margin of each product of M2, the costs and the margins a price that changes changes,
/// the forecast, and the allergens, the values and the label of each recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceFile {
    pub material_costs: Vec<ReferenceCase>,
    pub full_costs: Vec<FullCostCase>,
    pub price_changes: Vec<PriceChangeCase>,
    pub forecasts: Vec<ForecastCase>,
    pub labels: Vec<LabelCase>,
}

/// The heading of the part of the full cost and the margin, at the first level: every case after it
/// is one of the full cost.
pub const FULL_COST_PART: &str = "# Reference cases of the full cost and the margin";

/// The heading of the part of a price that changes, at the first level: every case after it is one
/// of a price that changes.
pub const PRICE_CHANGE_PART: &str = "# Reference cases of a price that changes";

/// The heading of the part of the forecast, at the first level: every case after it is one of the
/// forecast.
pub const FORECAST_PART: &str = "# Reference cases of the forecast";

/// The heading of the part of the allergens, the values and the labels, at the first level: every
/// case after it is one of a recipe's label.
pub const LABEL_PART: &str = "# Reference cases of the allergens, the values and the labels";

/// The part of the file a case is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    MaterialCost,
    FullCost,
    PriceChange,
    Forecast,
    Label,
}

impl Part {
    /// The part a heading of the first level starts: the first part for any other heading.
    fn headed(heading: &str) -> Self {
        match heading {
            FULL_COST_PART => Self::FullCost,
            PRICE_CHANGE_PART => Self::PriceChange,
            FORECAST_PART => Self::Forecast,
            LABEL_PART => Self::Label,
            _ => Self::MaterialCost,
        }
    }
}

const PART_HEADING: &str = "# ";
const CHANNEL_HEADING: &str = "### On ";

/// The case being read: one of the material cost, of the full cost, of a price that changes, of
/// the forecast or of a label.
enum InReading {
    Material(Box<CaseInReading>),
    FullCost(Box<FullCostInReading>),
    PriceChange(Box<PriceChangeInReading>),
    Forecast(Box<ForecastInReading>),
    Label(Box<LabelInReading>),
}

fn close(reading: Option<InReading>, file: &mut ReferenceFile) -> Result<(), MalformedCase> {
    match reading {
        Some(InReading::Material(case)) => file.material_costs.push(finished(*case)?),
        Some(InReading::FullCost(case)) => file.full_costs.push(case.finished()?),
        Some(InReading::PriceChange(case)) => file.price_changes.push(case.finished()?),
        Some(InReading::Forecast(case)) => file.forecasts.push(case.finished()?),
        Some(InReading::Label(case)) => file.labels.push(case.finished()?),
        None => {}
    }
    Ok(())
}

/// The reference cases a file of reference cases writes, in its five parts. In the first, each case
/// under a heading of the second level that names its recipe, with its yield, a table of its lines,
/// its total and its cost per unit of the yield. In the second, after the heading
/// `FULL_COST_PART`, each case under a heading of the second level that names its product, with
/// its kind, its yield, its tables of working times, energies, parts and what is missing, its batch
/// and its cost per unit with and without labour; then each channel it is sold on under a heading
/// `### On` and its name, with its prices, its VAT rate, a table of its costs, its full cost, its
/// margin, its rate, its target and its minimum price. In the third, after the heading
/// `PRICE_CHANGE_PART`, each case under a heading of the second level that names the change, with
/// its article, a table of its prices before and after, a table of the recipes that hold the
/// article and one of the margins of their products. In the fourth, after the heading
/// `FORECAST_PART`, each case under a heading of the second level that names it, with its figures,
/// a label and a value on a line, and its tables, each known by the first cell of its header (see
/// `forecast_cases`). In the fifth, after the heading `LABEL_PART`, each case under a heading of
/// the second level that names its recipe, with its yield, its weight after baking, its nutrition
/// values drawn or marked without, its count of allergens, its tables of allergens and of traces
/// or a line without traces, what is to complete, its table of components with its batch, the
/// energy of a batch, its table of values written, its list and the table of its parts (see
/// `label_cases`). Any other line is prose for the person who reads the file. Refuses a case it cannot read whole, with the number of the line.
pub fn parse_reference_file(text: &str) -> Result<ReferenceFile, MalformedCase> {
    let mut file = ReferenceFile {
        material_costs: Vec::new(),
        full_costs: Vec::new(),
        price_changes: Vec::new(),
        forecasts: Vec::new(),
        labels: Vec::new(),
    };
    let mut part = Part::MaterialCost;
    let mut reading: Option<InReading> = None;
    for (line, written) in (1..).zip(text.split('\n')) {
        if written.starts_with(PART_HEADING) {
            close(reading.take(), &mut file)?;
            part = Part::headed(written);
        } else if let Some(named) = written
            .strip_prefix(CASE_HEADING)
            .filter(|rest| !rest.is_empty())
        {
            close(reading.take(), &mut file)?;
            reading = Some(match part {
                Part::FullCost => InReading::FullCost(Box::new(FullCostInReading::of(named, line))),
                Part::PriceChange => {
                    InReading::PriceChange(Box::new(PriceChangeInReading::of(named, line)))
                }
                Part::Forecast => InReading::Forecast(Box::new(ForecastInReading::of(named, line))),
                Part::Label => InReading::Label(Box::new(LabelInReading::of(named, line))),
                Part::MaterialCost => InReading::Material(Box::new(CaseInReading {
                    recipe: named.to_string(),
                    heading_line: line,
                    r#yield: None,
                    lines: Vec::new(),
                    total: None,
                    per_unit: None,
                })),
            });
        } else if let Some(InReading::FullCost(case)) = reading.as_mut()
            && let Some(channel) = written
                .strip_prefix(CHANNEL_HEADING)
                .filter(|rest| !rest.is_empty())
        {
            case.on_channel(channel, line)?;
        } else {
            match reading.as_mut() {
                Some(InReading::Material(case)) => read_line(case, written, line)?,
                Some(InReading::FullCost(case)) => case.read_line(written, line)?,
                Some(InReading::PriceChange(case)) => case.read_line(written, line)?,
                Some(InReading::Forecast(case)) => case.read_line(written, line)?,
                Some(InReading::Label(case)) => case.read_line(written, line)?,
                None => {}
            }
        }
    }
    close(reading, &mut file)?;
    Ok(file)
}

/// The reference cases of the material cost a file of reference cases writes, its first part (see
/// `parse_reference_file`).
pub fn parse_reference_cases(text: &str) -> Result<Vec<ReferenceCase>, MalformedCase> {
    parse_reference_file(text).map(|file| file.material_costs)
}

fn the_file() -> ReferenceFile {
    parse_reference_file(REFERENCE_CASES_FILE).unwrap_or_else(|malformed| panic!("{malformed}"))
}

/// The reference cases of the material costs of the example data, as `reference-cases.md` writes
/// them.
pub fn reference_cases() -> Vec<ReferenceCase> {
    the_file().material_costs
}

/// The reference cases of the full cost and the margin of the products of the example data, as
/// `reference-cases.md` writes them.
pub fn full_cost_cases() -> Vec<FullCostCase> {
    the_file().full_costs
}

/// The reference cases of a price that changes, as `reference-cases.md` writes them, its third
/// part.
pub fn price_change_cases() -> Vec<PriceChangeCase> {
    the_file().price_changes
}

/// The reference cases of the forecast, as `reference-cases.md` writes them, its fourth part.
pub fn forecast_cases() -> Vec<ForecastCase> {
    the_file().forecasts
}

/// The reference cases of the allergens, the values and the labels, as `reference-cases.md` writes
/// them, its fifth part.
pub fn label_cases() -> Vec<LabelCase> {
    the_file().labels
}
