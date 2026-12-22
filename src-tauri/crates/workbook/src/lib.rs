//! A workbook laid out to be read as it opens, written as the bytes of an .xlsx file with
//! `rust_xlsxwriter`. Each sheet has a title, a subtitle and rows of a kind: a head, a section, a
//! row, a total, a note, or a gap between two tables. A cell is a text, a figure, or a formula
//! written with its result, so that the file reads right before any recalculation; a figure or a
//! text the person typed is in the blue of the inputs, and a figure that tells of trouble is in red
//! when it shows below zero.
//!
//! The layout is the one of a designed workbook: no gridlines, only the rules of its tables; a
//! tinted head over a strong rule, tinted sections and totals, a light rule under each row; the
//! figures aligned right under a head aligned right, each in the format of its kind (an amount to
//! the unit with a dash for nothing, euros and cents, a share with one decimal, a number or a
//! percentage with the decimals given); a title in bold, a subtitle and the notes in grey, which
//! spill over the empty cells beside them; and each column as wide as its longest content, the
//! titles, the subtitles and the notes aside.
//!
//! It names nothing of a domain: what a sheet says is its owner's. No file read, no network, no
//! clock: the day the workbook is created is given.

use rust_xlsxwriter::{
    DocProperties, ExcelDateTime, Format, FormatAlign, FormatBorder, Formula, Workbook as Xlsx,
    Worksheet,
};

/// The ink of the titles, the heads and the strong rules.
pub const INK: u32 = 0x3D_2338;
/// The tint of a head.
pub const HEAD_TINT: u32 = 0xEF_E7EC;
/// The tint of a section and of a total.
pub const TOTAL_TINT: u32 = 0xF8_F4F7;
/// The light rule under a row.
pub const RULE: u32 = 0xEB_E6EA;
/// The grey of a subtitle and of a note.
pub const GREY: u32 = 0x6B_6670;
/// The blue of a value the person typed.
pub const INPUT_BLUE: u32 = 0x1F_4FB4;
/// The red of trouble.
pub const TROUBLE_RED: u32 = 0xB3_261E;

/// The size of a title, in points.
const TITLE_SIZE: f64 = 14.0;
/// The width of a column at least, in characters.
const NARROWEST: f64 = 6.0;
/// What a column has beside its longest content, in characters.
const PADDING: f64 = 2.0;
/// How much wider a text in bold is.
const BOLD_WIDENS: f64 = 1.1;
/// The width of a column at most, as Excel allows it.
const WIDEST: f64 = 255.0;

/// The day the workbook is created, which its properties keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

/// The kind of a figure, which gives its format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Figure {
    /// An amount to the unit, its thousands apart, a dash for nothing: `59 678`, `−1 286`, `–`.
    Amount,
    /// Euros and cents with their symbol: `7,80 €`.
    Cents,
    /// A share in percent to one decimal, the value a fraction: `0.492` shows `49,2 %`.
    Share,
    /// A number with the decimals given: `251`, `0,5`.
    Number { decimals: u8 },
    /// A percentage with the decimals given, the value a fraction: `0.0175` shows `1,75 %`.
    Percent { decimals: u8 },
}

impl Figure {
    /// The format of the figure, the minus typographic.
    fn format(self) -> String {
        match self {
            Self::Amount => "#,##0;\"\u{2212}\"#,##0;\"\u{2013}\"".to_string(),
            Self::Cents => {
                "#,##0.00\\ \"\u{20AC}\";\"\u{2212}\"#,##0.00\\ \"\u{20AC}\"".to_string()
            }
            Self::Share => "0.0\\ %;\"\u{2212}\"0.0\\ %".to_string(),
            Self::Number { decimals } => {
                let shown = format!("#,##0{}", decimals_of(decimals));
                format!("{shown};\"\u{2212}\"{shown}")
            }
            Self::Percent { decimals } => {
                let shown = format!("0{}\\ %", decimals_of(decimals));
                format!("{shown};\"\u{2212}\"{shown}")
            }
        }
    }

    /// The decimals it shows of its value, a share and a percentage being a hundredth.
    fn decimals_shown(self) -> i32 {
        match self {
            Self::Amount => 0,
            Self::Cents => 2,
            Self::Share => 3,
            Self::Number { decimals } => i32::from(decimals),
            Self::Percent { decimals } => i32::from(decimals) + 2,
        }
    }

    /// Whether a value shows below zero once rounded as the figure shows it.
    fn shows_below_zero(self, value: f64) -> bool {
        let scale = 10_f64.powi(self.decimals_shown());
        (value * scale).round() < 0.0
    }

    /// The characters the figure takes once shown, about.
    fn width_of(self, value: f64) -> usize {
        let decimals = usize::try_from(self.decimals_shown()).unwrap_or(0);
        let whole = match self {
            Self::Share | Self::Percent { .. } => (value * 100.0).abs().trunc(),
            _ => value.abs().trunc(),
        };
        let digits = whole_digits(whole);
        let separators = (digits - 1) / 3;
        let sign = usize::from(value < 0.0);
        let (fraction, symbol) = match self {
            Self::Amount => (0, 0),
            Self::Cents => (3, 2),
            Self::Share => (2, 2),
            Self::Number { .. } => (if decimals == 0 { 0 } else { decimals + 1 }, 0),
            Self::Percent { decimals } => (
                if decimals == 0 {
                    0
                } else {
                    usize::from(decimals) + 1
                },
                2,
            ),
        };
        sign + digits + separators + fraction + symbol
    }
}

fn decimals_of(decimals: u8) -> String {
    match decimals {
        0 => String::new(),
        _ => format!(".{}", "0".repeat(usize::from(decimals))),
    }
}

/// The digits of a whole number, one at least.
fn whole_digits(whole: f64) -> usize {
    let mut digits = 1;
    let mut left = whole;
    while left >= 10.0 {
        left /= 10.0;
        digits += 1;
    }
    digits
}

/// What a cell holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Empty,
    Text(String),
    Number {
        value: f64,
        figure: Figure,
    },
    /// A formula in the English of the file (`=SUM(B4:B9)`), which a spreadsheet shows in its own
    /// language, and the result written with it.
    Formula {
        formula: String,
        result: f64,
        figure: Figure,
    },
}

/// A cell of a row: what it holds, whether the person typed it, and whether it tells of trouble
/// when it shows below zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub content: Content,
    pub typed: bool,
    pub trouble: bool,
}

impl Cell {
    fn of(content: Content) -> Self {
        Self {
            content,
            typed: false,
            trouble: false,
        }
    }

    pub fn empty() -> Self {
        Self::of(Content::Empty)
    }

    pub fn text(text: impl Into<String>) -> Self {
        Self::of(Content::Text(text.into()))
    }

    pub fn number(value: f64, figure: Figure) -> Self {
        Self::of(Content::Number { value, figure })
    }

    /// A formula and its result: `formula` starts with `=`.
    pub fn formula(formula: impl Into<String>, result: f64, figure: Figure) -> Self {
        Self::of(Content::Formula {
            formula: formula.into(),
            result,
            figure,
        })
    }

    /// This cell as a value the person typed, in the blue of the inputs.
    pub fn typed(self) -> Self {
        Self {
            typed: true,
            ..self
        }
    }

    /// This cell as a figure of trouble, in red when it shows below zero.
    pub fn trouble(self) -> Self {
        Self {
            trouble: true,
            ..self
        }
    }

    /// Whether it holds a figure, a number or a formula.
    pub fn is_a_figure(&self) -> bool {
        matches!(
            self.content,
            Content::Number { .. } | Content::Formula { .. }
        )
    }

    /// The figure it holds and its value, none for a text or nothing.
    fn figure(&self) -> Option<(f64, Figure)> {
        match &self.content {
            Content::Number { value, figure } => Some((*value, *figure)),
            Content::Formula { result, figure, .. } => Some((*result, *figure)),
            Content::Empty | Content::Text(_) => None,
        }
    }

    /// Whether it shows in the red of trouble.
    fn is_in_red(&self) -> bool {
        self.trouble
            && self
                .figure()
                .is_some_and(|(value, figure)| figure.shows_below_zero(value))
    }

    /// The characters it takes once shown, about.
    fn width(&self) -> usize {
        match &self.content {
            Content::Empty => 0,
            Content::Text(text) => text.chars().count(),
            Content::Number { value, figure } => figure.width_of(*value),
            Content::Formula { result, figure, .. } => figure.width_of(*result),
        }
    }
}

/// The kind of a row, which gives its look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// The head of a table, tinted over a strong rule, its cells in bold.
    Head,
    /// A section of a table, tinted, in bold.
    Section,
    /// A line of a table, a light rule under it.
    Line,
    /// A total, tinted between a rule of ink and a light one, in bold.
    Total,
    /// A note under a table, in grey italics, spilling over the cells beside it.
    Note,
    /// A gap between two tables.
    Gap,
}

/// A row of a sheet: its kind and its cells from the first column.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    pub cells: Vec<Cell>,
}

impl Row {
    pub fn head(cells: Vec<Cell>) -> Self {
        Self {
            kind: RowKind::Head,
            cells,
        }
    }

    pub fn section(cells: Vec<Cell>) -> Self {
        Self {
            kind: RowKind::Section,
            cells,
        }
    }

    pub fn line(cells: Vec<Cell>) -> Self {
        Self {
            kind: RowKind::Line,
            cells,
        }
    }

    pub fn total(cells: Vec<Cell>) -> Self {
        Self {
            kind: RowKind::Total,
            cells,
        }
    }

    pub fn note(text: impl Into<String>) -> Self {
        Self {
            kind: RowKind::Note,
            cells: vec![Cell::text(text)],
        }
    }

    pub fn gap() -> Self {
        Self {
            kind: RowKind::Gap,
            cells: Vec::new(),
        }
    }

    fn is_bold(&self) -> bool {
        matches!(self.kind, RowKind::Head | RowKind::Section | RowKind::Total)
    }

    /// Whether it belongs to a table, whose width it takes.
    fn is_of_a_table(&self) -> bool {
        matches!(
            self.kind,
            RowKind::Head | RowKind::Section | RowKind::Line | RowKind::Total
        )
    }
}

/// A sheet: its name on its tab, its title, its subtitle and its rows, the first under the
/// subtitle.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub rows: Vec<Row>,
}

impl Sheet {
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            subtitle: None,
            rows: Vec::new(),
        }
    }

    pub fn with_subtitle(self, subtitle: impl Into<String>) -> Self {
        Self {
            subtitle: Some(subtitle.into()),
            ..self
        }
    }

    /// The number of the row the next row pushed takes in the sheet, from 1 for the title, as a
    /// formula names it.
    pub fn next_row(&self) -> u32 {
        let above = 1 + u32::from(self.subtitle.is_some());
        above + u32::try_from(self.rows.len()).unwrap_or(u32::MAX) + 1
    }

    /// Adds a row under the others and answers its number, as a formula names it.
    pub fn push(&mut self, row: Row) -> u32 {
        let number = self.next_row();
        self.rows.push(row);
        number
    }

    /// The index of the first row of the rows, from 0.
    fn first_row(&self) -> u32 {
        1 + u32::from(self.subtitle.is_some())
    }

    /// The columns of its tables: as many as its widest row of a table.
    fn width(&self) -> usize {
        (self.rows.iter())
            .filter(|row| row.is_of_a_table())
            .map(|row| row.cells.len())
            .max()
            .unwrap_or(1)
    }

    /// Whether a column holds figures in a row of a table, so that its head is aligned right.
    fn holds_figures(&self, column: usize) -> bool {
        (self.rows.iter())
            .filter(|row| row.is_of_a_table() && row.kind != RowKind::Head)
            .any(|row| row.cells.get(column).is_some_and(Cell::is_a_figure))
    }

    /// The width of a column in characters: its longest content, the notes aside.
    fn column_width(&self, column: usize) -> f64 {
        let longest = (self.rows.iter())
            .filter(|row| row.is_of_a_table())
            .filter_map(|row| {
                let cell = row.cells.get(column)?;
                let width = f64::from(u32::try_from(cell.width()).unwrap_or(u32::MAX));
                Some(if row.is_bold() {
                    width * BOLD_WIDENS
                } else {
                    width
                })
            })
            .fold(0.0, f64::max);
        (longest + PADDING).clamp(NARROWEST, WIDEST)
    }
}

/// A workbook: its sheets in the order of their tabs, the first open, and the day it is created.
#[derive(Debug, Clone, PartialEq)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub created: Day,
}

/// Why a workbook could not be written: the writer's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbookError(pub String);

impl std::fmt::Display for WorkbookError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WorkbookError {}

impl From<rust_xlsxwriter::XlsxError> for WorkbookError {
    fn from(error: rust_xlsxwriter::XlsxError) -> Self {
        Self(error.to_string())
    }
}

/// The name of a cell as a formula writes it, its column from 0 and its row from 1: `B4`.
pub fn cell_name(column: usize, row: u32) -> String {
    let mut letters = String::new();
    let mut left = column + 1;
    while left > 0 {
        let rest = (left - 1) % 26;
        letters.insert(0, char::from(b'A' + u8::try_from(rest).unwrap_or(0)));
        left = (left - 1) / 26;
    }
    format!("{letters}{row}")
}

/// A cell or a range of another sheet as a formula writes it, the name of the sheet quoted when it
/// holds anything but letters and digits: `'Trésorerie 2027'!M14`, `Investissements!C13`.
pub fn in_the_sheet(sheet: &str, cell: &str) -> String {
    if sheet.chars().all(char::is_alphanumeric) {
        format!("{sheet}!{cell}")
    } else {
        format!("'{}'!{cell}", sheet.replace('\'', "''"))
    }
}

/// The workbook written as the bytes of an .xlsx file.
pub fn write(workbook: &Workbook) -> Result<Vec<u8>, WorkbookError> {
    let mut xlsx = Xlsx::new();
    let created = ExcelDateTime::from_ymd(
        workbook.created.year,
        workbook.created.month,
        workbook.created.day,
    )?;
    xlsx.set_properties(&DocProperties::new().set_creation_datetime(&created));
    for sheet in &workbook.sheets {
        let worksheet = xlsx.add_worksheet();
        write_sheet(worksheet, sheet)?;
    }
    Ok(xlsx.save_to_buffer()?)
}

fn write_sheet(worksheet: &mut Worksheet, sheet: &Sheet) -> Result<(), WorkbookError> {
    worksheet.set_name(&sheet.name)?;
    worksheet.set_screen_gridlines(false);
    let title = Format::new()
        .set_bold()
        .set_font_size(TITLE_SIZE)
        .set_font_color(INK);
    worksheet.write_string_with_format(0, 0, &sheet.title, &title)?;
    if let Some(subtitle) = &sheet.subtitle {
        let grey = Format::new().set_font_color(GREY);
        worksheet.write_string_with_format(1, 0, subtitle, &grey)?;
    }
    let width = sheet.width();
    let figures: Vec<bool> = (0..width)
        .map(|column| sheet.holds_figures(column))
        .collect();
    for (at, row) in (sheet.first_row()..).zip(&sheet.rows) {
        write_row(worksheet, at, row, width, &figures)?;
    }
    for column in 0..width {
        let index = u16::try_from(column).map_err(|_| WorkbookError("too many columns".into()))?;
        worksheet.set_column_width(index, sheet.column_width(column))?;
    }
    Ok(())
}

/// The look of a row's cells, before what each holds.
fn format_of_the_row(kind: RowKind) -> Format {
    match kind {
        RowKind::Head => Format::new()
            .set_bold()
            .set_font_color(INK)
            .set_background_color(HEAD_TINT)
            .set_border_bottom(FormatBorder::Medium)
            .set_border_bottom_color(INK),
        RowKind::Section => Format::new()
            .set_bold()
            .set_font_color(INK)
            .set_background_color(TOTAL_TINT)
            .set_border_bottom(FormatBorder::Thin)
            .set_border_bottom_color(RULE),
        RowKind::Line => Format::new()
            .set_border_bottom(FormatBorder::Thin)
            .set_border_bottom_color(RULE),
        RowKind::Total => Format::new()
            .set_bold()
            .set_background_color(TOTAL_TINT)
            .set_border_top(FormatBorder::Thin)
            .set_border_top_color(INK)
            .set_border_bottom(FormatBorder::Thin)
            .set_border_bottom_color(RULE),
        RowKind::Note => Format::new().set_italic().set_font_color(GREY),
        RowKind::Gap => Format::new(),
    }
}

fn write_row(
    worksheet: &mut Worksheet,
    at: u32,
    row: &Row,
    width: usize,
    figures: &[bool],
) -> Result<(), WorkbookError> {
    let look = format_of_the_row(row.kind);
    let columns = match row.kind {
        RowKind::Gap => 0,
        RowKind::Note => row.cells.len(),
        RowKind::Head | RowKind::Section | RowKind::Line | RowKind::Total => width,
    };
    let empty = Cell::empty();
    for column in 0..columns {
        let cell = row.cells.get(column).unwrap_or(&empty);
        let index = u16::try_from(column).map_err(|_| WorkbookError("too many columns".into()))?;
        let mut format = look.clone();
        if cell.typed {
            format = format.set_font_color(INPUT_BLUE);
        }
        if cell.is_in_red() {
            format = format.set_font_color(TROUBLE_RED);
        }
        match &cell.content {
            Content::Empty => {
                worksheet.write_blank(at, index, &format)?;
            }
            Content::Text(text) => {
                let column_of_figures = figures.get(column).copied().unwrap_or(false);
                if row.kind == RowKind::Head && column > 0 && column_of_figures {
                    format = format.set_align(FormatAlign::Right);
                }
                worksheet.write_string_with_format(at, index, text, &format)?;
            }
            Content::Number { value, figure } => {
                let format = format
                    .set_num_format(figure.format())
                    .set_align(FormatAlign::Right);
                worksheet.write_number_with_format(at, index, *value, &format)?;
            }
            Content::Formula {
                formula,
                result,
                figure,
            } => {
                let format = format
                    .set_num_format(figure.format())
                    .set_align(FormatAlign::Right);
                let written = Formula::new(formula).set_result(result.to_string());
                worksheet.write_formula_with_format(at, index, written, &format)?;
            }
        }
    }
    Ok(())
}
