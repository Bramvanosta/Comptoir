//! A workbook written then read back with calamine, its values, its formulas and their results and
//! its layout, and with the zip of the file for what calamine does not read: whether a sheet shows
//! its gridlines and the width of its columns (CPT-27.15 AC1 to AC3). Examples of a fictional tea
//! room.

use std::io::{Cursor, Read};

use calamine::{Data, Reader, Style, Xlsx};
use comptoir_workbook::{
    Cell, Day, Figure, GREY, HEAD_TINT, INK, INPUT_BLUE, Row, Sheet, TOTAL_TINT, TROUBLE_RED,
    Workbook, cell_name, in_the_sheet, write,
};

const CREATED: Day = Day {
    year: 2026,
    month: 11,
    day: 30,
};

/// A sheet of the example: a head, two rows of figures, a total as a formula, a row of trouble and
/// a note.
fn the_example() -> Workbook {
    let mut result =
        Sheet::new("Compte de résultat", "Compte de résultat").with_subtitle("En euros, exemple.");
    result.push(Row::head(vec![
        Cell::empty(),
        Cell::text("2027"),
        Cell::text("%"),
        Cell::text("Lecture"),
    ]));
    let first = result.push(Row::line(vec![
        Cell::text("Salon de thé"),
        Cell::number(29_907.9, Figure::Amount),
        Cell::number(0.5476, Figure::Share),
        Cell::text("une vente de l'exemple"),
    ]));
    let last = result.push(Row::line(vec![
        Cell::text("Marché du samedi"),
        Cell::number(14_706.0, Figure::Amount).typed(),
        Cell::number(0.2693, Figure::Share),
    ]));
    result.push(Row::total(vec![
        Cell::text("Chiffre d'affaires"),
        Cell::formula(
            format!("=SUM({}:{})", cell_name(1, first), cell_name(1, last)),
            44_613.9,
            Figure::Amount,
        ),
        Cell::number(1.0, Figure::Share),
    ]));
    result.push(Row::line(vec![
        Cell::text("Trésorerie au plus bas"),
        Cell::number(-467.2, Figure::Amount).trouble(),
        Cell::empty(),
    ]));
    result.push(Row::line(vec![
        Cell::text("Trésorerie en fin d'année"),
        Cell::number(536.0, Figure::Amount).trouble(),
    ]));
    result.push(Row::note("Une note de l'exemple, sous le tableau."));

    let mut summary = Sheet::new("Synthèse", "Synthèse de l'exemple");
    summary.push(Row::head(vec![Cell::text("En bref"), Cell::text("2027")]));
    summary.push(Row::line(vec![
        Cell::text("Chiffre d'affaires"),
        Cell::formula(
            format!("={}", in_the_sheet("Compte de résultat", "B6")),
            44_613.9,
            Figure::Amount,
        ),
    ]));
    summary.push(Row::gap());
    summary.push(Row::line(vec![
        Cell::text("Panier moyen"),
        Cell::number(7.95, Figure::Cents).typed(),
    ]));

    Workbook {
        sheets: vec![summary, result],
        created: CREATED,
    }
}

fn read_back(bytes: &[u8]) -> Xlsx<Cursor<Vec<u8>>> {
    Xlsx::new(Cursor::new(bytes.to_vec())).expect("the workbook read back")
}

/// The XML of a part of the file.
fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("the file is a zip");
    let mut file = archive.by_name(name).expect("the part is in the file");
    let mut text = String::new();
    file.read_to_string(&mut text).expect("the part is text");
    text
}

fn rgb(style: Option<&Style>, of: fn(&Style) -> Option<u32>) -> Option<u32> {
    style.and_then(of)
}

fn font_colour(style: &Style) -> Option<u32> {
    let colour = style.font.as_ref()?.color?;
    Some(colour.to_argb() & 0x00FF_FFFF)
}

fn fill_colour(style: &Style) -> Option<u32> {
    let fill = style.fill.as_ref()?;
    fill.is_visible().then_some(())?;
    Some(fill.get_color()?.to_argb() & 0x00FF_FFFF)
}

fn is_bold(style: Option<&Style>) -> bool {
    style
        .and_then(|style| style.font.as_ref())
        .is_some_and(calamine::Font::is_bold)
}

fn is_right(style: Option<&Style>) -> bool {
    style
        .and_then(|style| style.alignment.as_ref())
        .is_some_and(|alignment| alignment.horizontal == calamine::HorizontalAlignment::Right)
}

#[test]
fn names_a_cell_and_a_cell_of_another_sheet_as_a_formula_does() {
    assert_eq!(cell_name(0, 1), "A1");
    assert_eq!(cell_name(1, 4), "B4");
    assert_eq!(cell_name(13, 14), "N14");
    assert_eq!(cell_name(26, 2), "AA2");
    assert_eq!(
        in_the_sheet("Investissements", "C13"),
        "Investissements!C13"
    );
    assert_eq!(
        in_the_sheet("Trésorerie 2027", "M14"),
        "'Trésorerie 2027'!M14"
    );
    assert_eq!(in_the_sheet("L'exemple", "A1"), "'L''exemple'!A1");
}

#[test]
fn numbers_each_row_pushed_as_a_formula_names_it() {
    let mut sheet = Sheet::new("Exemple", "Exemple");
    assert_eq!(sheet.next_row(), 2);
    let mut subtitled = Sheet::new("Exemple", "Exemple").with_subtitle("Sous-titre");
    assert_eq!(subtitled.push(Row::head(vec![Cell::text("Tête")])), 3);
    assert_eq!(subtitled.push(Row::line(vec![Cell::text("Ligne")])), 4);
    assert_eq!(sheet.push(Row::gap()), 2);
}

/// AC1: the sheets in their order, their titles, and each figure read back as written.
#[test]
fn ac1_the_sheets_their_titles_and_their_figures_read_back() {
    let bytes = write(&the_example()).expect("the workbook written");
    let mut workbook = read_back(&bytes);

    assert_eq!(workbook.sheet_names(), ["Synthèse", "Compte de résultat"]);
    let result = workbook
        .worksheet_range("Compte de résultat")
        .expect("the sheet read");
    assert_eq!(
        result.get_value((0, 0)),
        Some(&Data::String("Compte de résultat".into()))
    );
    assert_eq!(
        result.get_value((1, 0)),
        Some(&Data::String("En euros, exemple.".into()))
    );
    assert_eq!(result.get_value((2, 1)), Some(&Data::String("2027".into())));
    assert_eq!(result.get_value((3, 1)), Some(&Data::Float(29_907.9)));
    assert_eq!(result.get_value((3, 2)), Some(&Data::Float(0.5476)));
    assert_eq!(result.get_value((6, 1)), Some(&Data::Float(-467.2)));
    assert_eq!(
        result.get_value((8, 0)),
        Some(&Data::String(
            "Une note de l'exemple, sous le tableau.".into()
        ))
    );
}

/// AC2: a formula is written with its result, read back before any recalculation; a value the
/// person typed is in the blue of the inputs.
#[test]
fn ac2_a_formula_holds_its_result_and_a_typed_value_is_blue() {
    let bytes = write(&the_example()).expect("the workbook written");
    let mut workbook = read_back(&bytes);

    let formulas = workbook
        .worksheet_formula("Compte de résultat")
        .expect("the formulas read");
    assert_eq!(formulas.get_value((5, 1)), Some(&"SUM(B4:B5)".to_string()));
    let values = workbook
        .worksheet_range("Compte de résultat")
        .expect("the sheet read");
    assert_eq!(values.get_value((5, 1)), Some(&Data::Float(44_613.9)));
    let summary = workbook
        .worksheet_formula("Synthèse")
        .expect("the formulas read");
    assert_eq!(
        summary.get_value((2, 1)),
        Some(&"'Compte de résultat'!B6".to_string())
    );

    let styles = workbook
        .worksheet_style("Compte de résultat")
        .expect("the styles read");
    assert_eq!(rgb(styles.get((4, 1)), font_colour), Some(INPUT_BLUE));
    assert_ne!(rgb(styles.get((3, 1)), font_colour), Some(INPUT_BLUE));
    let summary_styles = workbook
        .worksheet_style("Synthèse")
        .expect("the styles read");
    assert_eq!(
        rgb(summary_styles.get((4, 1)), font_colour),
        Some(INPUT_BLUE)
    );
}

/// AC3: no gridlines; the head tinted and in bold, the total tinted and in bold; every figure
/// aligned right with the head of its column; a figure of trouble in red below zero alone; the
/// subtitle and the notes in grey; each column as wide as its longest content.
#[test]
fn ac3_the_layout_reads_as_it_opens() {
    let bytes = write(&the_example()).expect("the workbook written");
    for sheet in ["xl/worksheets/sheet1.xml", "xl/worksheets/sheet2.xml"] {
        assert!(
            part(&bytes, sheet).contains("showGridLines=\"0\""),
            "{sheet} shows no gridlines"
        );
    }
    let mut workbook = read_back(&bytes);
    let styles = workbook
        .worksheet_style("Compte de résultat")
        .expect("the styles read");

    assert!(is_bold(styles.get((0, 0))));
    assert_eq!(rgb(styles.get((0, 0)), font_colour), Some(INK));
    assert_eq!(rgb(styles.get((1, 0)), font_colour), Some(GREY));
    for column in 0..4 {
        assert_eq!(rgb(styles.get((2, column)), fill_colour), Some(HEAD_TINT));
        assert!(is_bold(styles.get((2, column))));
        assert_eq!(rgb(styles.get((5, column)), fill_colour), Some(TOTAL_TINT));
        assert!(is_bold(styles.get((5, column))));
    }
    assert!(is_right(styles.get((2, 1))), "the head of the figures");
    assert!(is_right(styles.get((2, 2))), "the head of the shares");
    assert!(!is_right(styles.get((2, 3))), "the head of a text");
    for (row, column) in [(3, 1), (3, 2), (4, 1), (5, 1), (6, 1), (7, 1)] {
        assert!(is_right(styles.get((row, column))), "{row}, {column}");
    }
    assert!(!is_right(styles.get((3, 3))), "a text");
    assert_eq!(rgb(styles.get((6, 1)), font_colour), Some(TROUBLE_RED));
    assert_ne!(rgb(styles.get((7, 1)), font_colour), Some(TROUBLE_RED));
    assert_eq!(rgb(styles.get((8, 0)), font_colour), Some(GREY));
    assert!(
        styles
            .get((8, 0))
            .and_then(|style| style.font.as_ref())
            .is_some_and(calamine::Font::is_italic)
    );

    let sheet = part(&bytes, "xl/worksheets/sheet2.xml");
    let widths: Vec<f64> = sheet
        .split("<col ")
        .skip(1)
        .filter_map(|col| {
            let width = col.split("width=\"").nth(1)?.split('"').next()?;
            width.parse().ok()
        })
        .collect();
    assert_eq!(widths.len(), 4, "a width for each column: {widths:?}");
    // "Trésorerie en fin d'année" is the longest of the first column, the note left aside; the
    // shares are the narrowest; the reading as wide as its sentence.
    assert!(widths[0] > widths[1] && widths[3] > widths[2], "{widths:?}");
}
