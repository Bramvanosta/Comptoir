//! The reference cases of the allergens, the values and the labels: for each recipe of the set,
//! its allergens with what brings each, its traces, what is to complete, its values for a batch
//! component by component, its energy by Annex XIV of Regulation (EU) 1169/2011, its values per
//! 100 g and per piece as the rules write them, and its list of ingredients with the weight of each
//! part, written by hand in the fifth part of `reference-cases.md`, and their reading, which the
//! parser of the file calls line by line.

use comptoir_kernel::{Quantity, Ratio};

use crate::reference_cases::{
    MalformedCase, Row, TableOfAPart, figure_of, in_unit, malformed, named, once, quantity_of,
    row_of, shape_refused,
};

/// An allergen of the recipe, or a trace, and what brings it, as the detail of the allergens
/// writes it: `Crème citron, pâte sucrée, par farine T55` through a base, `Farine T55` for an own
/// ingredient alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BroughtBy {
    /// Its name, as Annex II writes it: `Œufs`.
    pub allergen: String,
    pub brought_by: String,
}

/// What a component brings to a batch, or the batch itself, exact: six values in grams and the
/// energy in kcal by Annex XIV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nutrients {
    pub fat: Ratio,
    pub saturates: Ratio,
    pub carbohydrate: Ratio,
    pub sugars: Ratio,
    pub protein: Ratio,
    pub salt: Ratio,
    /// In kcal.
    pub energy: Ratio,
}

/// How a component counts in the values of its recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted {
    /// What it brings to a batch.
    Values(Box<Nutrients>),
    /// For nothing: its article has no values typed. Its cells write `not typed`.
    NotTyped,
    /// For nothing: its quantity, in millilitres or in pieces, has no weight. Its cells write `no
    /// weight`.
    NoWeight,
    /// For nothing: the recipe it is is marked without nutrition values. Its cells write `without
    /// values`.
    WithoutValues,
}

/// A line of the values of a batch: a component, the weight it puts into the bowl, none when it
/// has no weight, and how it counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValuesLine {
    pub component: String,
    pub weight: Option<Quantity>,
    pub counted: Counted,
}

/// What the values written are for: 100 g, or one piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Per {
    HundredGrams,
    Piece,
}

/// The values of 100 g or of a piece as a screen and a label write them, rounded by table 4 of the
/// guidance of the Commission of December 2012, half up: `2 065 kJ`, `494 kcal`, `6,3 g`,
/// `< 0,5 g`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenValues {
    pub per: Per,
    pub energy_kj: String,
    pub energy_kcal: String,
    pub fat: String,
    pub saturates: String,
    pub carbohydrate: String,
    pub sugars: String,
    pub protein: String,
    pub salt: String,
}

/// A part of the list of ingredients: its text as the list writes it, without its emphasis, the
/// base it is inside, none at the top of the list, and the weight it puts into the bowl of that
/// base, none when it has no weight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPart {
    pub part: String,
    pub within: Option<String>,
    pub weight: Option<Quantity>,
}

/// The weight of a batch, its components' that have one, and its values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchValues {
    pub weight: Quantity,
    pub nutrients: Nutrients,
}

/// A reference case of the allergens, the values and the label of a recipe of the example data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelCase {
    /// The name of the recipe.
    pub recipe: String,
    pub r#yield: Quantity,
    /// What a piece weighs after baking, none until it is weighed or for a yield in a mass.
    pub weight_after_baking: Option<Quantity>,
    pub without_nutrition_values: bool,
    /// How many of the fourteen it contains.
    pub allergen_count: u32,
    /// In the order of Annex II.
    pub allergens: Vec<BroughtBy>,
    /// In the order of Annex II.
    pub traces: Vec<BroughtBy>,
    /// The articles it reaches whose allergens are not typed.
    pub to_complete: Vec<String>,
    /// In the order of the recipe, a component on demand left out; none for a recipe marked
    /// without values.
    pub components: Vec<ValuesLine>,
    pub batch: Option<BatchValues>,
    /// The energy of a batch in kJ by Annex XIV.
    pub batch_energy_kj: Option<Ratio>,
    /// Per 100 g, then per piece.
    pub written: Vec<WrittenValues>,
    /// The list of ingredients, its emphasis between double asterisks.
    pub list: String,
    /// In the order of the list, each base followed by its own parts.
    pub parts: Vec<ListPart>,
}

const YIELD: &str = "Yield: ";
const WEIGHT_AFTER_BAKING: &str = "Weight after baking: ";
const NUTRITION_VALUES: &str = "Nutrition values: ";
const DRAWN: &str = "drawn from the components";
const MARKED_WITHOUT: &str = "none, marked without them";
const ALLERGENS: &str = "Allergens: ";
const OF_FOURTEEN: &str = " of 14";
const NO_TRACES: &str = "Traces: none";
const TO_COMPLETE: &str = "To complete: ";
const ENERGY_OF_A_BATCH: &str = "Energy of a batch: ";
const KJ_THEN_KCAL: &str = " kJ, ";
const LIST: &str = "List: ";
const NONE: &str = "none";
const NOT_TYPED: &str = "not typed";
const NO_WEIGHT: &str = "no weight";
const WITHOUT_VALUES: &str = "without values";
const BATCH: &str = "Batch";

/// The tables of a case, each known by the first cell of its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    Allergens,
    Traces,
    Components,
    Written,
    Parts,
}

impl TableOfAPart for Table {
    fn headed(first_cell: &str) -> Option<Self> {
        match first_cell {
            "Allergen" => Some(Self::Allergens),
            "Trace" => Some(Self::Traces),
            "Component" => Some(Self::Components),
            "Per" => Some(Self::Written),
            "Part" => Some(Self::Parts),
            _ => None,
        }
    }

    fn cells(self) -> usize {
        match self {
            Self::Allergens | Self::Traces => 2,
            Self::Parts => 3,
            Self::Components | Self::Written => 9,
        }
    }
}

/// What a case holds while its lines are read: each field once its line is met.
pub(crate) struct LabelInReading {
    recipe: String,
    heading_line: usize,
    r#yield: Option<Quantity>,
    weight_after_baking: Option<Option<Quantity>>,
    without_nutrition_values: Option<bool>,
    allergen_count: Option<u32>,
    allergens: Vec<BroughtBy>,
    traces: Vec<BroughtBy>,
    /// Whether the case says it has no trace, or gives a table of them.
    traces_said: bool,
    to_complete: Option<Vec<String>>,
    components: Vec<ValuesLine>,
    batch: Option<BatchValues>,
    batch_energy: Option<(Ratio, Ratio)>,
    written: Vec<WrittenValues>,
    list: Option<String>,
    parts: Vec<ListPart>,
    table: Option<Table>,
}

fn grams_of(text: &str, line: usize) -> Result<Ratio, MalformedCase> {
    in_unit(text, "g", line)
}

/// The six values of a line and its energy, or what it writes in their place in all seven.
fn counted_of(cells: &[&str], line: usize) -> Result<Counted, MalformedCase> {
    let [fat, saturates, carbohydrate, sugars, protein, salt, energy] = cells else {
        unreachable!("the cells of a line are counted before it is read");
    };
    for (word, counted) in [
        (NOT_TYPED, Counted::NotTyped),
        (NO_WEIGHT, Counted::NoWeight),
        (WITHOUT_VALUES, Counted::WithoutValues),
    ] {
        if *fat == word {
            if cells.iter().any(|cell| *cell != word) {
                return Err(malformed(
                    line,
                    format!("a line that counts for nothing writes \"{word}\" in its seven cells"),
                ));
            }
            return Ok(counted);
        }
    }
    Ok(Counted::Values(Box::new(nutrients_of(
        [fat, saturates, carbohydrate, sugars, protein, salt, energy],
        line,
    )?)))
}

fn nutrients_of(cells: [&str; 7], line: usize) -> Result<Nutrients, MalformedCase> {
    let [fat, saturates, carbohydrate, sugars, protein, salt, energy] = cells;
    Ok(Nutrients {
        fat: grams_of(fat, line)?,
        saturates: grams_of(saturates, line)?,
        carbohydrate: grams_of(carbohydrate, line)?,
        sugars: grams_of(sugars, line)?,
        protein: grams_of(protein, line)?,
        salt: grams_of(salt, line)?,
        energy: in_unit(energy, "kcal", line)?,
    })
}

/// A weight, or none where the cell writes `no weight`.
fn weight_of(text: &str, line: usize) -> Result<Option<Quantity>, MalformedCase> {
    if text == NO_WEIGHT {
        Ok(None)
    } else {
        quantity_of(text, line).map(Some)
    }
}

/// A value as a screen writes it, in the unit of its column: `6,3 g`, `< 0,5 g`, `494 kcal`.
fn written_in(text: &str, unit: &str, line: usize) -> Result<String, MalformedCase> {
    let figure = text
        .strip_suffix(unit)
        .and_then(|rest| rest.strip_suffix(' '));
    let figure = figure.map(|figure| figure.strip_prefix("< ").unwrap_or(figure));
    if figure.is_none_or(|figure| figure_of(figure, line).is_err()) {
        return Err(shape_refused(
            text,
            &format!("of a value written in {unit}, such as 6,3 {unit} or < 0,5 {unit}"),
            line,
        ));
    }
    Ok(text.to_string())
}

fn per_of(text: &str, line: usize) -> Result<Per, MalformedCase> {
    match text {
        "100 g" => Ok(Per::HundredGrams),
        "piece" => Ok(Per::Piece),
        _ => Err(malformed(
            line,
            format!("\"{text}\" is not what values are written for: expected 100 g or piece"),
        )),
    }
}

impl LabelInReading {
    pub(crate) fn of(recipe: &str, heading_line: usize) -> Self {
        Self {
            recipe: recipe.to_string(),
            heading_line,
            r#yield: None,
            weight_after_baking: None,
            without_nutrition_values: None,
            allergen_count: None,
            allergens: Vec::new(),
            traces: Vec::new(),
            traces_said: false,
            to_complete: None,
            components: Vec::new(),
            batch: None,
            batch_energy: None,
            written: Vec::new(),
            list: None,
            parts: Vec::new(),
            table: None,
        }
    }

    /// Reads a line of the case: a row of one of its tables, or one of its figures.
    pub(crate) fn read_line(&mut self, text: &str, line: usize) -> Result<(), MalformedCase> {
        if let Some(row) = text
            .strip_prefix('|')
            .and_then(|rest| rest.strip_suffix('|'))
        {
            return self.read_row(row, line);
        }
        // A line out of a table ends it, an empty one too.
        self.table = None;
        if let Some(written) = text.strip_prefix(YIELD) {
            once(
                &mut self.r#yield,
                quantity_of(written, line)?,
                "yield",
                line,
            )
        } else if let Some(written) = text.strip_prefix(WEIGHT_AFTER_BAKING) {
            let weight = if written == NONE {
                None
            } else {
                Some(quantity_of(written, line)?)
            };
            once(
                &mut self.weight_after_baking,
                weight,
                "weight after baking",
                line,
            )
        } else if let Some(written) = text.strip_prefix(NUTRITION_VALUES) {
            let without = match written {
                DRAWN => false,
                MARKED_WITHOUT => true,
                _ => {
                    return Err(malformed(
                        line,
                        format!("\"{written}\" says neither \"{DRAWN}\" nor \"{MARKED_WITHOUT}\""),
                    ));
                }
            };
            once(
                &mut self.without_nutrition_values,
                without,
                "line of its nutrition values",
                line,
            )
        } else if let Some(written) = text.strip_prefix(ALLERGENS) {
            let count = written
                .strip_suffix(OF_FOURTEEN)
                .and_then(|count| count.parse::<u32>().ok())
                .filter(|count| *count <= 14)
                .ok_or_else(|| {
                    shape_refused(written, "of a count of the fourteen, such as 3 of 14", line)
                })?;
            once(&mut self.allergen_count, count, "count of allergens", line)
        } else if text == NO_TRACES {
            if self.traces_said {
                return Err(malformed(
                    line,
                    "the case says its traces once: this line says them again".to_string(),
                ));
            }
            self.traces_said = true;
            Ok(())
        } else if let Some(written) = text.strip_prefix(TO_COMPLETE) {
            let articles = if written == NONE {
                Vec::new()
            } else {
                written.split(", ").map(str::to_string).collect()
            };
            once(&mut self.to_complete, articles, "line to complete", line)
        } else if let Some(written) = text.strip_prefix(ENERGY_OF_A_BATCH) {
            let Some((kj, kcal)) = written.split_once(KJ_THEN_KCAL) else {
                return Err(shape_refused(
                    written,
                    "of an energy in kJ and in kcal, such as 24 781,0025 kJ, 5 925,675 kcal",
                    line,
                ));
            };
            let energy = (figure_of(kj, line)?, in_unit(kcal, "kcal", line)?);
            once(&mut self.batch_energy, energy, "energy of a batch", line)
        } else if let Some(written) = text.strip_prefix(LIST) {
            once(&mut self.list, named(written, line)?, "list", line)
        } else {
            Ok(())
        }
    }

    fn read_row(&mut self, row: &str, line: usize) -> Result<(), MalformedCase> {
        let (table, cells) = match row_of(row, self.table, line)? {
            Row::Rule => return Ok(()),
            Row::Header(table) => {
                if table == Table::Traces {
                    if self.traces_said {
                        return Err(malformed(
                            line,
                            "the case says its traces once: this table says them again".to_string(),
                        ));
                    }
                    self.traces_said = true;
                }
                self.table = Some(table);
                return Ok(());
            }
            Row::Line(table, cells) => (table, cells),
        };
        match table {
            Table::Allergens | Table::Traces => {
                let [allergen, brought_by] = cells[..] else {
                    unreachable!("the cells of a line are counted before it is read");
                };
                let brought = BroughtBy {
                    allergen: named(allergen, line)?,
                    brought_by: named(brought_by, line)?,
                };
                if table == Table::Allergens {
                    self.allergens.push(brought);
                } else {
                    self.traces.push(brought);
                }
                Ok(())
            }
            Table::Components => self.read_component(&cells, line),
            Table::Written => {
                let [
                    per,
                    energy_kj,
                    energy_kcal,
                    fat,
                    saturates,
                    carbohydrate,
                    sugars,
                    protein,
                    salt,
                ] = cells[..]
                else {
                    unreachable!("the cells of a line are counted before it is read");
                };
                self.written.push(WrittenValues {
                    per: per_of(per, line)?,
                    energy_kj: written_in(energy_kj, "kJ", line)?,
                    energy_kcal: written_in(energy_kcal, "kcal", line)?,
                    fat: written_in(fat, "g", line)?,
                    saturates: written_in(saturates, "g", line)?,
                    carbohydrate: written_in(carbohydrate, "g", line)?,
                    sugars: written_in(sugars, "g", line)?,
                    protein: written_in(protein, "g", line)?,
                    salt: written_in(salt, "g", line)?,
                });
                Ok(())
            }
            Table::Parts => {
                let [part, within, weight] = cells[..] else {
                    unreachable!("the cells of a line are counted before it is read");
                };
                self.parts.push(ListPart {
                    part: named(part, line)?,
                    within: (!within.is_empty()).then(|| within.to_string()),
                    weight: weight_of(weight, line)?,
                });
                Ok(())
            }
        }
    }

    fn read_component(&mut self, cells: &[&str], line: usize) -> Result<(), MalformedCase> {
        let [component, weight, values @ ..] = cells else {
            unreachable!("the cells of a line are counted before it is read");
        };
        if *component == BATCH {
            let Some(weight) = weight_of(weight, line)? else {
                return Err(malformed(
                    line,
                    "the batch weighs what its components weigh".to_string(),
                ));
            };
            let [fat, saturates, carbohydrate, sugars, protein, salt, energy] = values else {
                unreachable!("the cells of a line are counted before it is read");
            };
            let nutrients = nutrients_of(
                [fat, saturates, carbohydrate, sugars, protein, salt, energy],
                line,
            )?;
            return once(
                &mut self.batch,
                BatchValues { weight, nutrients },
                "batch",
                line,
            );
        }
        self.components.push(ValuesLine {
            component: named(component, line)?,
            weight: weight_of(weight, line)?,
            counted: counted_of(values, line)?,
        });
        Ok(())
    }

    pub(crate) fn finished(self) -> Result<LabelCase, MalformedCase> {
        let Self {
            recipe,
            heading_line,
            r#yield,
            weight_after_baking,
            without_nutrition_values,
            allergen_count,
            allergens,
            traces,
            traces_said,
            to_complete,
            components,
            batch,
            batch_energy,
            written,
            list,
            parts,
            ..
        } = self;
        let refused =
            |what: &str| malformed(heading_line, format!("the case of {recipe} needs {what}"));
        let (
            Some(r#yield),
            Some(weight_after_baking),
            Some(without_nutrition_values),
            Some(allergen_count),
            Some(to_complete),
            Some(list),
            true,
        ) = (
            r#yield,
            weight_after_baking,
            without_nutrition_values,
            allergen_count,
            to_complete,
            list,
            traces_said,
        )
        else {
            return Err(refused(
                "its yield, its weight after baking, its nutrition values, its count of \
                 allergens, its traces, what is to complete and its list",
            ));
        };
        if parts.is_empty() {
            return Err(refused("a table of the parts of its list"));
        }
        let values_given = !components.is_empty()
            || batch.is_some()
            || batch_energy.is_some()
            || !written.is_empty();
        if without_nutrition_values && values_given {
            return Err(refused("no values, marked without them"));
        }
        if !without_nutrition_values
            && (components.is_empty()
                || batch.is_none()
                || batch_energy.is_none()
                || written.is_empty())
        {
            return Err(refused(
                "a table of its components with its batch, the energy of a batch and its values \
                 written",
            ));
        }
        if let (Some(batch), Some((_, kcal))) = (&batch, &batch_energy)
            && &batch.nutrients.energy != kcal
        {
            return Err(refused("the energy of a batch in kcal its batch writes"));
        }
        Ok(LabelCase {
            recipe,
            r#yield,
            weight_after_baking,
            without_nutrition_values,
            allergen_count,
            allergens,
            traces,
            to_complete,
            components,
            batch,
            batch_energy_kj: batch_energy.map(|(kj, _)| kj),
            written,
            list,
            parts,
        })
    }
}
