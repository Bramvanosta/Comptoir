//! The reference cases of the material cost: for each recipe of the set, its lines and its total,
//! written by hand in `reference-cases.md`, and their parser.

use std::fmt;

use comptoir_kernel::{Amount, Quantity, Ratio, Unit, UnitPrice};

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
    /// The cost of the batch, exact: of the lines that have a price, when one has none.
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
const CELLS_OF_A_LINE: usize = 7;
const EURO: &str = " €";
const PERCENT: &str = " %";
const PRICE_PER: &str = " / ";

/// What a shape is, for the refusal of a text that does not have it.
const A_QUANTITY: &str = "of a quantity, a number and a unit, such as 1 400 g";
const AN_AMOUNT: &str = "of an amount, a number and the euro sign, such as 0,675 €";
const A_UNIT_PRICE: &str = "of a unit price, an amount per unit, such as 9,40 € / kg";
const A_LOSS: &str = "of a loss, a number and the percent sign, such as 60 %";

fn malformed(line: usize, message: String) -> MalformedCase {
    MalformedCase { line, message }
}

fn shape_refused(text: &str, shape: &str, line: usize) -> MalformedCase {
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

fn number_of(text: &str, line: usize) -> Result<Ratio, MalformedCase> {
    Ratio::parse(text).map_err(|refusal| malformed(line, refusal.message))
}

fn unit_of(text: &str, line: usize) -> Result<Unit, MalformedCase> {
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

/// A number and a unit after its last space: `1 400 g`.
fn quantity_of(text: &str, line: usize) -> Result<Quantity, MalformedCase> {
    let Some((number, unit)) = text
        .trim()
        .rsplit_once(' ')
        .filter(|(number, unit)| is_a_figure(number) && is_a_word(unit))
    else {
        return Err(shape_refused(text, A_QUANTITY, line));
    };
    Ok(Quantity::of(number_of(number, line)?, unit_of(unit, line)?))
}

fn amount_of(text: &str, line: usize) -> Result<Amount, MalformedCase> {
    let Some(number) = text.trim().strip_suffix(EURO).filter(|n| is_a_figure(n)) else {
        return Err(shape_refused(text, AN_AMOUNT, line));
    };
    Ok(Amount::of_euros(number_of(number, line)?))
}

fn unit_price_of(text: &str, line: usize) -> Result<UnitPrice, MalformedCase> {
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
    Ok(ReferenceLine {
        component: (*component).to_string(),
        quantity: quantity_of(quantity, line)?,
        loss: optional(loss, loss_of, line)?,
        bought: quantity_of(bought, line)?,
        converted: optional(converted, quantity_of, line)?,
        unit_price: priced(unit_price, unit_price_of, line)?,
        cost: priced(cost, amount_of, line)?,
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
fn is_a_table_rule(row: &str) -> bool {
    !row.is_empty()
        && row
            .chars()
            .all(|c| c.is_whitespace() || matches!(c, '|' | ':' | '-'))
}

/// The refusal of a second line of what a case writes once, such as its total.
fn refuse_a_second(is_read: bool, what: &str, line: usize) -> Result<(), MalformedCase> {
    if is_read {
        return Err(malformed(
            line,
            format!("the case has one {what}: this line writes a second one"),
        ));
    }
    Ok(())
}

/// The amount and the unit of a line of a cost per unit, `Per unit: 0,77 € per piece, rounded to
/// the cent`, or none when the line is not one.
fn per_unit_parts(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix(PER_UNIT)
        .and_then(|rest| rest.strip_suffix(PER_UNIT_END))
        .and_then(|rest| rest.rsplit_once(PER))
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
        refuse_a_second(reading.r#yield.is_some(), "yield", line)?;
        reading.r#yield = Some(quantity_of(written, line)?);
    } else if let Some(written) = text.strip_prefix(TOTAL).filter(|rest| !rest.is_empty()) {
        refuse_a_second(reading.total.is_some(), "total", line)?;
        reading.total = Some(amount_of(written, line)?);
    } else if let Some((amount, unit)) = per_unit_parts(text) {
        refuse_a_second(reading.per_unit.is_some(), "cost per unit", line)?;
        reading.per_unit = Some(PerUnit {
            amount: amount_of(amount, line)?,
            unit: unit_of(unit, line)?,
        });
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

/// The reference cases a file of reference cases writes: each case under a heading of the second
/// level that names its recipe, with its yield, a table of its lines, its total and its cost per
/// unit of the yield. Any other line is prose for the person who reads the file. Refuses a case it
/// cannot read whole, with the number of the line.
pub fn parse_reference_cases(text: &str) -> Result<Vec<ReferenceCase>, MalformedCase> {
    let mut cases = Vec::new();
    let mut reading: Option<CaseInReading> = None;
    for (line, written) in (1..).zip(text.split('\n')) {
        if let Some(recipe) = written
            .strip_prefix(CASE_HEADING)
            .filter(|rest| !rest.is_empty())
        {
            if let Some(read) = reading.take() {
                cases.push(finished(read)?);
            }
            reading = Some(CaseInReading {
                recipe: recipe.to_string(),
                heading_line: line,
                r#yield: None,
                lines: Vec::new(),
                total: None,
                per_unit: None,
            });
        } else if let Some(case) = reading.as_mut() {
            read_line(case, written, line)?;
        }
    }
    if let Some(read) = reading {
        cases.push(finished(read)?);
    }
    Ok(cases)
}

/// The reference cases of the costs of the example data, as `reference-cases.md` writes them.
pub fn reference_cases() -> Vec<ReferenceCase> {
    parse_reference_cases(REFERENCE_CASES_FILE).unwrap_or_else(|malformed| panic!("{malformed}"))
}
