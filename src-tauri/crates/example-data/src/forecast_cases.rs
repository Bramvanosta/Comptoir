//! The reference cases of the forecast: the forecast of the set worked out line by line, its sales
//! month by month, its result, its loans and its cash plan, its years 2 and 3, its scenarios and its
//! sensitivity, written by hand in the fourth part of `reference-cases.md`, and their reading, which
//! the parser of the file calls line by line.
//!
//! A case is its figures, each on a line of its own, `Turnover: 54 613,90 €`, and its tables, each
//! known by the first cell of its header, every cell read for what it writes: a figure with its
//! unit (`€`, `%`, `h`, `min`) or without one, after `at least ` or `at most ` when it is a bound,
//! a month (`July 2027`), or a text. A figure keeps how it is written: exact, or rounded to the
//! decimals it writes, so that a figure computed exact is compared with it as it was rounded.

use comptoir_kernel::{BigInt, Ratio, Sign};

use crate::full_cost_cases::{Bound, Bounded};
use crate::reference_cases::{MalformedCase, figure_of, is_a_table_rule, malformed};
use crate::shapes::ExampleMonth;

/// The unit a figure is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FigureUnit {
    Euro,
    Percent,
    Hour,
    Minute,
    /// A count or a number of days, written without a unit.
    None,
}

/// A figure as the file writes it: its value, its unit, and the decimals it is rounded to, none
/// for a figure written exact (a fraction, or a decimal said exact by its table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFigure {
    pub value: Ratio,
    pub unit: FigureUnit,
    /// The decimals written; none for a fraction.
    pub decimals: Option<u32>,
}

impl WrittenFigure {
    /// Whether an exact figure, rounded half away from zero to the decimals written, is this one; a
    /// fraction is compared exact.
    pub fn is_written_from(&self, exact: &Ratio) -> bool {
        match self.decimals {
            None => &self.value == exact,
            Some(decimals) => rounded(exact, decimals) == self.value,
        }
    }
}

/// A ratio rounded half away from zero to a number of decimals, as a screen rounds it.
pub fn rounded(value: &Ratio, decimals: u32) -> Ratio {
    let scale = BigInt::from(DECIMAL_BASE).pow(decimals);
    let scaled = value.times(&Ratio::from(scale.clone()));
    let (numerator, denominator) = (scaled.numerator(), scaled.denominator());
    let negative = value.sign() == Sign::Negative;
    let magnitude = if negative {
        -numerator
    } else {
        numerator.clone()
    };
    // Half up on the magnitude: floor((2n + d) / 2d) is floor(n / d + 1/2).
    let two = BigInt::from(2);
    let whole = (&two * magnitude + denominator) / (&two * denominator);
    Ratio::of(if negative { -whole } else { whole }, scale)
}

/// What a cell or a figure writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForecastValue {
    Empty,
    Figure(Bounded<WrittenFigure>),
    Month(ExampleMonth),
    Text(String),
}

impl ForecastValue {
    /// The figure written, whatever its bound.
    pub fn figure(&self) -> Option<&WrittenFigure> {
        match self {
            Self::Figure(bounded) => Some(&bounded.value),
            Self::Empty | Self::Month(_) | Self::Text(_) => None,
        }
    }

    /// The bound of a figure, `Equal` for any other value.
    pub fn bound(&self) -> Bound {
        match self {
            Self::Figure(bounded) => bounded.bound,
            Self::Empty | Self::Month(_) | Self::Text(_) => Bound::Equal,
        }
    }

    pub fn month(&self) -> Option<ExampleMonth> {
        match self {
            Self::Month(month) => Some(*month),
            Self::Empty | Self::Figure(_) | Self::Text(_) => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Empty | Self::Figure(_) | Self::Month(_) => None,
        }
    }
}

/// A figure of a case: its label and what it writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastFigure {
    pub label: String,
    pub value: ForecastValue,
}

/// A table of a case: its header and its lines, each with as many cells as its header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<ForecastValue>>,
}

impl ForecastTable {
    /// The place of a column, by its header.
    pub fn column(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|cell| cell == name)
    }

    /// The cell of a line in a column, by its header.
    pub fn cell<'table>(
        &'table self,
        row: &'table [ForecastValue],
        name: &str,
    ) -> Option<&'table ForecastValue> {
        self.column(name).and_then(|place| row.get(place))
    }

    /// The lines whose first cell is a text, that text.
    pub fn rows_of(&self, first: &str) -> Vec<&[ForecastValue]> {
        self.rows
            .iter()
            .filter(|row| row.first().and_then(ForecastValue::text) == Some(first))
            .map(Vec::as_slice)
            .collect()
    }
}

/// A reference case of the forecast: its figures and its tables, in the order the file writes
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastCase {
    /// The heading of the case.
    pub name: String,
    pub figures: Vec<ForecastFigure>,
    pub tables: Vec<ForecastTable>,
}

impl ForecastCase {
    /// What a figure of the case writes, by its label.
    pub fn figure(&self, label: &str) -> Option<&ForecastValue> {
        self.figures
            .iter()
            .find(|figure| figure.label == label)
            .map(|figure| &figure.value)
    }

    /// A table of the case, by the first cell of its header.
    pub fn table(&self, first: &str) -> Option<&ForecastTable> {
        self.tables
            .iter()
            .find(|table| table.header.first().map(String::as_str) == Some(first))
    }
}

const DECIMAL_BASE: u32 = 10;
const AT_LEAST: &str = "at least ";
const AT_MOST: &str = "at most ";
const FIGURE_SEPARATOR: &str = ": ";
const DECIMAL_COMMA: char = ',';
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const UNITS: [(&str, FigureUnit); 4] = [
    (" €", FigureUnit::Euro),
    (" %", FigureUnit::Percent),
    (" h", FigureUnit::Hour),
    (" min", FigureUnit::Minute),
];

/// A month as the file writes it, `July 2027`, or none when the text is not one.
fn month_of(text: &str) -> Option<ExampleMonth> {
    let (name, year) = text.split_once(' ')?;
    let month = MONTHS.iter().position(|month| *month == name)?;
    let year: i32 = year
        .parse()
        .ok()
        .filter(|_| year.chars().all(|c| c.is_ascii_digit()))?;
    Some(ExampleMonth {
        year,
        month: u32::try_from(month).ok()? + 1,
    })
}

/// Whether a text starts as a figure does: a digit, or a minus sign and a digit.
fn starts_as_a_figure(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    digits.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// A number the file writes, exact: a decimal, its decimals counted, or a fraction.
fn number_written(
    text: &str,
    unit: FigureUnit,
    line: usize,
) -> Result<WrittenFigure, MalformedCase> {
    let decimals = if text.contains('/') {
        None
    } else {
        let written = text.split_once(DECIMAL_COMMA).map_or(0, |(_, decimals)| {
            decimals.chars().filter(char::is_ascii_digit).count()
        });
        Some(
            u32::try_from(written)
                .map_err(|_| malformed(line, format!("\"{text}\" writes too many decimals")))?,
        )
    };
    Ok(WrittenFigure {
        value: figure_of(text, line)?,
        unit,
        decimals,
    })
}

/// What a cell or a figure writes; refuses a figure it cannot read, naming the line.
fn value_of(text: &str, line: usize) -> Result<ForecastValue, MalformedCase> {
    if text.is_empty() {
        return Ok(ForecastValue::Empty);
    }
    if let Some(month) = month_of(text) {
        return Ok(ForecastValue::Month(month));
    }
    let (bound, rest) = if let Some(rest) = text.strip_prefix(AT_LEAST) {
        (Bound::AtLeast, rest)
    } else if let Some(rest) = text.strip_prefix(AT_MOST) {
        (Bound::AtMost, rest)
    } else {
        (Bound::Equal, text)
    };
    if !starts_as_a_figure(rest) {
        if bound != Bound::Equal {
            return Err(malformed(
                line,
                format!("\"{text}\" bounds no figure: a bound is followed by a figure"),
            ));
        }
        return Ok(ForecastValue::Text(text.to_string()));
    }
    let (number, unit) = UNITS
        .iter()
        .find_map(|(suffix, unit)| rest.strip_suffix(suffix).map(|number| (number, *unit)))
        .unwrap_or((rest, FigureUnit::None));
    Ok(ForecastValue::Figure(Bounded {
        value: number_written(number, unit, line)?,
        bound,
    }))
}

/// What a case holds while its lines are read.
pub(crate) struct ForecastInReading {
    name: String,
    heading_line: usize,
    figures: Vec<ForecastFigure>,
    tables: Vec<ForecastTable>,
    /// Whether a table is being read: its header met, its lines coming.
    in_a_table: bool,
}

impl ForecastInReading {
    pub(crate) fn of(name: &str, heading_line: usize) -> Self {
        Self {
            name: name.to_string(),
            heading_line,
            figures: Vec::new(),
            tables: Vec::new(),
            in_a_table: false,
        }
    }

    /// Reads a line of the case: a row of a table, a figure, or prose for the person who reads
    /// the file. A line `Label: value` is a figure when its value is a figure, a month or `none`.
    pub(crate) fn read_line(&mut self, text: &str, line: usize) -> Result<(), MalformedCase> {
        if let Some(row) = text
            .strip_prefix('|')
            .and_then(|rest| rest.strip_suffix('|'))
        {
            return self.read_row(row, line);
        }
        // A line out of a table ends it, an empty one too.
        self.in_a_table = false;
        let Some((label, written)) = text.split_once(FIGURE_SEPARATOR) else {
            return Ok(());
        };
        let value = value_of(written.trim(), line)?;
        let is_a_figure = match &value {
            ForecastValue::Figure(_) | ForecastValue::Month(_) => true,
            ForecastValue::Text(text) => text == "none",
            ForecastValue::Empty => false,
        };
        if !is_a_figure || label.is_empty() {
            return Ok(());
        }
        if self.figures.iter().any(|figure| figure.label == label) {
            return Err(malformed(
                line,
                format!("the case has one figure \"{label}\": this line writes a second one"),
            ));
        }
        self.figures.push(ForecastFigure {
            label: label.to_string(),
            value,
        });
        Ok(())
    }

    fn read_row(&mut self, row: &str, line: usize) -> Result<(), MalformedCase> {
        if is_a_table_rule(row) {
            return Ok(());
        }
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if !self.in_a_table {
            let first = cells.first().copied().unwrap_or_default();
            if self
                .tables
                .iter()
                .any(|table| table.header.first().map(String::as_str) == Some(first))
            {
                return Err(malformed(
                    line,
                    format!("the case has one table \"{first}\": this line heads a second one"),
                ));
            }
            self.tables.push(ForecastTable {
                header: cells.iter().map(|cell| (*cell).to_string()).collect(),
                rows: Vec::new(),
            });
            self.in_a_table = true;
            return Ok(());
        }
        let table = self
            .tables
            .last_mut()
            .expect("a table is being read once its header is met");
        if cells.len() != table.header.len() {
            return Err(malformed(
                line,
                format!("a line of this table has {} cells", table.header.len()),
            ));
        }
        let values = cells
            .iter()
            .map(|cell| value_of(cell, line))
            .collect::<Result<Vec<_>, _>>()?;
        table.rows.push(values);
        Ok(())
    }

    pub(crate) fn finished(self) -> Result<ForecastCase, MalformedCase> {
        let Self {
            name,
            heading_line,
            figures,
            tables,
            ..
        } = self;
        if figures.is_empty() && tables.iter().all(|table| table.rows.is_empty()) {
            return Err(malformed(
                heading_line,
                format!("the case {name} needs a figure or a table of lines"),
            ));
        }
        Ok(ForecastCase {
            name,
            figures,
            tables,
        })
    }
}
