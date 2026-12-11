//! The reference cases of a price that changes: for an article whose unit price goes from one
//! price to another, the recipes that hold it at any depth with their full cost before and after,
//! and the margin rate of each of their products on each channel it is sold on, before and after,
//! written by hand in the third part of `reference-cases.md`, and their reading, which the parser
//! of the file calls line by line.

use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, UnitPrice};

use crate::full_cost_cases::{TargetState, state_of};
use crate::reference_cases::{
    MalformedCase, PerUnit, amount_of, in_unit, is_a_table_rule, malformed, named, quantity_of,
    shape_refused, unit_of, unit_price_of,
};

/// Which side of the change a price is: the one it goes from, or the one it goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Before,
    After,
}

/// A price of the article on one side of the change: the offer it is a price of, named by its
/// supplier and its pack, the day it counts from, the amount of the pack and the unit price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPrice {
    pub supplier: String,
    /// The name of the pack: `plaque`, `carton`.
    pub pack_name: String,
    pub pack_size: Quantity,
    /// The day the price counts from.
    pub from: CalendarDay,
    /// The amount of the pack.
    pub amount: Amount,
    pub unit_price: UnitPrice,
}

/// A recipe that holds the article at any depth: what its batch takes of it, the change of its
/// batch, its full cost before and after, exact, and per unit of its yield, rounded to the cent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeChangeLine {
    pub recipe: String,
    pub r#yield: Quantity,
    /// What the batch takes of the article, its own components and the recipes it contains.
    pub takes: Quantity,
    /// What the batch costs more, below zero when it costs less: exact.
    pub change: Amount,
    /// Exact.
    pub batch_before: Amount,
    /// Exact.
    pub batch_after: Amount,
    /// Rounded to the cent.
    pub per_unit_before: PerUnit,
    /// Rounded to the cent.
    pub per_unit_after: PerUnit,
}

/// The margin of a product of one of those recipes on one channel, before and after the change;
/// every figure but the price typed rounded as a screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginChangeLine {
    pub product: String,
    pub channel: String,
    pub price_including_tax: Amount,
    /// In percent.
    pub vat_rate: Ratio,
    /// The packaging a piece takes and the flat amount of the channel, for one piece: exact.
    pub channel_costs: Amount,
    /// In percent.
    pub target: Ratio,
    /// The full cost on the channel, rounded to the cent.
    pub full_cost_before: Amount,
    pub full_cost_after: Amount,
    /// In percent, to the tenth.
    pub rate_before: Ratio,
    pub rate_after: Ratio,
    pub state_before: TargetState,
    pub state_after: TargetState,
}

/// A reference case of a price that changes: the article, its price before and after, the recipes
/// that hold it and the margins of their products.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceChangeCase {
    /// The heading of the case.
    pub name: String,
    pub article: String,
    pub before: ChangedPrice,
    pub after: ChangedPrice,
    pub recipes: Vec<RecipeChangeLine>,
    pub margins: Vec<MarginChangeLine>,
}

const ARTICLE: &str = "Article: ";
const PACK_OF: &str = " of ";
const PER: &str = " / ";

/// The tables of a case, each known by the first cell of its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    Prices,
    Recipes,
    Margins,
}

impl Table {
    fn headed(first_cell: &str) -> Option<Self> {
        match first_cell {
            "Price" => Some(Self::Prices),
            "Recipe" => Some(Self::Recipes),
            "Product" => Some(Self::Margins),
            _ => None,
        }
    }

    fn cells(self) -> usize {
        match self {
            Self::Prices => 6,
            Self::Recipes => 8,
            Self::Margins => 12,
        }
    }
}

/// What a case holds while its lines are read: each field once its line is met.
pub(crate) struct PriceChangeInReading {
    name: String,
    heading_line: usize,
    article: Option<String>,
    before: Option<ChangedPrice>,
    after: Option<ChangedPrice>,
    recipes: Vec<RecipeChangeLine>,
    margins: Vec<MarginChangeLine>,
    table: Option<Table>,
}

fn side_of(text: &str, line: usize) -> Result<Side, MalformedCase> {
    match text {
        "Before" => Ok(Side::Before),
        "After" => Ok(Side::After),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is no side of the change: expected Before or After"),
        )),
    }
}

/// A pack, its name and its size: `plaque of 1 kg`.
fn pack_of(text: &str, line: usize) -> Result<(String, Quantity), MalformedCase> {
    let Some((name, size)) = text
        .split_once(PACK_OF)
        .filter(|(name, _)| !name.is_empty())
    else {
        return Err(shape_refused(
            text,
            "of a pack, its name and its size, such as plaque of 1 kg",
            line,
        ));
    };
    Ok((name.to_string(), quantity_of(size, line)?))
}

fn day_of(text: &str, line: usize) -> Result<CalendarDay, MalformedCase> {
    CalendarDay::parse(text).map_err(|refusal| malformed(line, refusal.message))
}

/// A cost per unit of a yield, rounded to the cent: `3,74 € / piece`.
fn per_unit_of(text: &str, line: usize) -> Result<PerUnit, MalformedCase> {
    let Some((amount, unit)) = text.rsplit_once(PER).filter(|(_, unit)| !unit.is_empty()) else {
        return Err(shape_refused(
            text,
            "of a cost per unit, such as 3,74 € / piece",
            line,
        ));
    };
    Ok(PerUnit {
        amount: amount_of(amount, line)?,
        unit: unit_of(unit, line)?,
    })
}

impl PriceChangeInReading {
    pub(crate) fn of(name: &str, heading_line: usize) -> Self {
        Self {
            name: name.to_string(),
            heading_line,
            article: None,
            before: None,
            after: None,
            recipes: Vec::new(),
            margins: Vec::new(),
            table: None,
        }
    }

    /// Reads a line of the case: a row of one of its tables, or its article.
    pub(crate) fn read_line(&mut self, text: &str, line: usize) -> Result<(), MalformedCase> {
        if let Some(row) = text
            .strip_prefix('|')
            .and_then(|rest| rest.strip_suffix('|'))
        {
            return self.read_row(row, line);
        }
        // A line out of a table ends it, an empty one too.
        self.table = None;
        if let Some(written) = text.strip_prefix(ARTICLE) {
            if self.article.is_some() {
                return Err(malformed(
                    line,
                    "the case has one article: this line writes a second one".to_string(),
                ));
            }
            self.article = Some(named(written, line)?);
        }
        Ok(())
    }

    fn read_row(&mut self, row: &str, line: usize) -> Result<(), MalformedCase> {
        if is_a_table_rule(row) {
            return Ok(());
        }
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if let Some(table) = cells.first().and_then(|first| Table::headed(first)) {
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
            Table::Prices => self.read_price(&cells, line),
            Table::Recipes => {
                self.recipes.push(recipe_line_of(&cells, line)?);
                Ok(())
            }
            Table::Margins => {
                self.margins.push(margin_line_of(&cells, line)?);
                Ok(())
            }
        }
    }

    fn read_price(&mut self, cells: &[&str], line: usize) -> Result<(), MalformedCase> {
        let [side, supplier, pack, from, amount, unit_price] = cells else {
            unreachable!("the cells of a line are counted before it is read");
        };
        let (pack_name, pack_size) = pack_of(pack, line)?;
        let price = ChangedPrice {
            supplier: named(supplier, line)?,
            pack_name,
            pack_size,
            from: day_of(from, line)?,
            amount: amount_of(amount, line)?,
            unit_price: unit_price_of(unit_price, line)?,
        };
        let (field, what) = match side_of(side, line)? {
            Side::Before => (&mut self.before, "price before"),
            Side::After => (&mut self.after, "price after"),
        };
        if field.is_some() {
            return Err(malformed(
                line,
                format!("the case has one {what}: this line writes a second one"),
            ));
        }
        *field = Some(price);
        Ok(())
    }

    pub(crate) fn finished(self) -> Result<PriceChangeCase, MalformedCase> {
        let Self {
            name,
            heading_line,
            article,
            before,
            after,
            recipes,
            margins,
            ..
        } = self;
        match (article, before, after) {
            (Some(article), Some(before), Some(after)) if !recipes.is_empty() => {
                Ok(PriceChangeCase {
                    name,
                    article,
                    before,
                    after,
                    recipes,
                    margins,
                })
            }
            _ => Err(malformed(
                heading_line,
                format!(
                    "the case {name} needs its article, its price before and after, and a table of its recipes"
                ),
            )),
        }
    }
}

fn recipe_line_of(cells: &[&str], line: usize) -> Result<RecipeChangeLine, MalformedCase> {
    let [
        recipe,
        r#yield,
        takes,
        change,
        batch_before,
        batch_after,
        per_unit_before,
        per_unit_after,
    ] = cells
    else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(RecipeChangeLine {
        recipe: named(recipe, line)?,
        r#yield: quantity_of(r#yield, line)?,
        takes: quantity_of(takes, line)?,
        change: amount_of(change, line)?,
        batch_before: amount_of(batch_before, line)?,
        batch_after: amount_of(batch_after, line)?,
        per_unit_before: per_unit_of(per_unit_before, line)?,
        per_unit_after: per_unit_of(per_unit_after, line)?,
    })
}

fn margin_line_of(cells: &[&str], line: usize) -> Result<MarginChangeLine, MalformedCase> {
    let [
        product,
        channel,
        price_including_tax,
        vat_rate,
        channel_costs,
        target,
        full_cost_before,
        full_cost_after,
        rate_before,
        rate_after,
        state_before,
        state_after,
    ] = cells
    else {
        unreachable!("the cells of a line are counted before it is read");
    };
    Ok(MarginChangeLine {
        product: named(product, line)?,
        channel: named(channel, line)?,
        price_including_tax: amount_of(price_including_tax, line)?,
        vat_rate: in_unit(vat_rate, "%", line)?,
        channel_costs: amount_of(channel_costs, line)?,
        target: in_unit(target, "%", line)?,
        full_cost_before: amount_of(full_cost_before, line)?,
        full_cost_after: amount_of(full_cost_after, line)?,
        rate_before: in_unit(rate_before, "%", line)?,
        rate_after: in_unit(rate_after, "%", line)?,
        state_before: state_of(state_before, line)?,
        state_after: state_of(state_after, line)?,
    })
}
