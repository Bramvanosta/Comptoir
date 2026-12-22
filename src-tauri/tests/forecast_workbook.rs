//! The workbook of the forecast (CPT-27.15) on the example data of a fictional tea room, its venue
//! made not subject to VAT as the reference cases read it, written by the core then read back with
//! calamine: its sheets in the order of the mockups, its figures to the cent as the core computes
//! them (AC1); every formula's result as written equal to what a small evaluator of sums,
//! additions and subtractions of cells computes again, every value typed in the blue of the
//! inputs (AC2); its layout and each assumption with its source and its note (AC3); a cost missing
//! said on the sheet and in a note of each sheet it reaches (AC4); and the file written where the
//! save dialog says, or nothing when it is cancelled (AC5).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::sync::Mutex;

use calamine::{Data, Range, Reader, Style, Xlsx};
use comptoir_example_data::{channel_id, forecast_id};
use comptoir_lib::commands::{
    add_forecast_sale_inner, change_forecast_charge_inner, export_forecast_workbook_inner,
    forecast_workbook_inner, read_forecast_export_inner,
};
use comptoir_lib::contract::{ForecastExportChoice, ForecastExported, ForecastPartKey};
use comptoir_lib::example_data::LoadOptions;
use comptoir_lib::export::{ExportDialogs, ExportSaid, SavedFile, THE_FORECAST_WORKBOOK};
use comptoir_workbook::{HEAD_TINT, INPUT_BLUE, TOTAL_TINT, TROUBLE_RED};
use forecast_support::ForecastStation;
use forecast_support::in_memory::{as_json, given, on_both, the_same, the_two_stations};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// Every part but the full costs, as the sheet opens.
const THE_PARTS_CHECKED: [ForecastPartKey; 8] = [
    ForecastPartKey::Summary,
    ForecastPartKey::Assumptions,
    ForecastPartKey::IncomeStatement,
    ForecastPartKey::CashPlan,
    ForecastPartKey::FinancingPlan,
    ForecastPartKey::BreakEven,
    ForecastPartKey::Investments,
    ForecastPartKey::Loans,
];

/// The ten sheets of the mockups, in their order.
const THE_TEN_SHEETS: [&str; 10] = [
    "Synth\u{E8}se",
    "Hypoth\u{E8}ses",
    "Compte de r\u{E9}sultat",
    "Tr\u{E9}sorerie 2027",
    "Tr\u{E9}sorerie 2028",
    "Tr\u{E9}sorerie 2029",
    "Plan de financement",
    "Seuil",
    "Investissements",
    "Pr\u{EA}ts",
];

fn the_choice(parts: &[ForecastPartKey], scenarios: Vec<Option<String>>) -> ForecastExportChoice {
    ForecastExportChoice {
        parts: parts.to_vec(),
        scenarios,
    }
}

/// The workbook of the choice, written on SQLite as the application composes it.
async fn written(station: &ForecastStation, choice: &ForecastExportChoice) -> (Vec<u8>, String) {
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| forecast_workbook_inner(&ports, choice).await
    )
    .expect("the workbook written")
}

/// The sheet "Exporter le prévisionnel" as the application reads it.
async fn the_export_sheet(station: &ForecastStation) -> Value {
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| as_json(read_forecast_export_inner(&ports).await)
    )
    .expect("the export sheet read")
}

// ---------- the workbook read back ----------

/// A workbook read back: each sheet's values, formulas and styles.
struct ReadBack {
    names: Vec<String>,
    values: HashMap<String, Range<Data>>,
    formulas: HashMap<String, Range<String>>,
    styles: HashMap<String, calamine::StyleRange>,
    bytes: Vec<u8>,
}

fn read_back(bytes: &[u8]) -> ReadBack {
    let mut workbook: Xlsx<_> =
        Xlsx::new(Cursor::new(bytes.to_vec())).expect("the workbook read back");
    let names = workbook.sheet_names();
    let mut values = HashMap::new();
    let mut formulas = HashMap::new();
    let mut styles = HashMap::new();
    for name in &names {
        values.insert(
            name.clone(),
            workbook.worksheet_range(name).expect("the values"),
        );
        formulas.insert(
            name.clone(),
            workbook.worksheet_formula(name).expect("the formulas"),
        );
        styles.insert(
            name.clone(),
            workbook.worksheet_style(name).expect("the styles"),
        );
    }
    ReadBack {
        names,
        values,
        formulas,
        styles,
        bytes: bytes.to_vec(),
    }
}

impl ReadBack {
    fn value(&self, sheet: &str, row: u32, column: u32) -> Option<&Data> {
        self.values[sheet].get_value((row, column))
    }

    fn text(&self, sheet: &str, row: u32, column: u32) -> String {
        match self.value(sheet, row, column) {
            Some(Data::String(text)) => text.clone(),
            _ => String::new(),
        }
    }

    fn number(&self, sheet: &str, row: u32, column: u32) -> f64 {
        match self.value(sheet, row, column) {
            Some(Data::Float(value)) => *value,
            Some(Data::Int(value)) => *value as f64,
            other => panic!("{sheet} ({row}, {column}) holds {other:?}"),
        }
    }

    fn formula(&self, sheet: &str, row: u32, column: u32) -> Option<&String> {
        self.formulas[sheet]
            .get_value((row, column))
            .filter(|formula| !formula.is_empty())
    }

    fn style(&self, sheet: &str, row: u32, column: u32) -> Option<&Style> {
        self.styles[sheet].get((row, column))
    }

    /// The rows of a sheet whose first cell is `label`, from the top.
    fn rows_labelled(&self, sheet: &str, label: &str) -> Vec<u32> {
        let (height, _) = self.values[sheet].end().unwrap_or((0, 0));
        (0..=height)
            .filter(|row| self.text(sheet, *row, 0) == label)
            .collect()
    }

    fn row_labelled(&self, sheet: &str, label: &str) -> u32 {
        *self
            .rows_labelled(sheet, label)
            .first()
            .unwrap_or_else(|| panic!("{label} on {sheet}"))
    }

    /// Every text of a sheet.
    fn texts(&self, sheet: &str) -> Vec<String> {
        (self.values[sheet].used_cells())
            .filter_map(|(_, _, data)| match data {
                Data::String(text) => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// The XML of a part of the file.
    fn part(&self, name: &str) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(&self.bytes)).expect("a zip");
        let mut file = archive.by_name(name).expect("the part");
        let mut text = String::new();
        file.read_to_string(&mut text).expect("text");
        text
    }

    // ---------- a small evaluator ----------

    /// What a cell holds once computed: its formula evaluated again, or its value.
    fn computed(&self, sheet: &str, row: u32, column: u32) -> f64 {
        match self.formula(sheet, row, column) {
            Some(formula) => self.evaluated(sheet, formula),
            None => match self.value(sheet, row, column) {
                Some(Data::Float(value)) => *value,
                Some(Data::Int(value)) => *value as f64,
                _ => 0.0,
            },
        }
    }

    /// A formula of sums, additions and subtractions of cells, of this sheet or another.
    fn evaluated(&self, sheet: &str, formula: &str) -> f64 {
        let formula = formula.trim_start_matches('=');
        let mut total = 0.0;
        let mut sign = 1.0;
        let mut term = String::new();
        let mut depth = 0;
        let mut quoted = false;
        for c in formula.chars().chain(std::iter::once('+')) {
            match c {
                '\'' => {
                    quoted = !quoted;
                    term.push(c);
                }
                '(' if !quoted => {
                    depth += 1;
                    term.push(c);
                }
                ')' if !quoted => {
                    depth -= 1;
                    term.push(c);
                }
                '+' | '-' if depth == 0 && !quoted => {
                    if !term.is_empty() {
                        total += sign * self.term(sheet, &term);
                        term.clear();
                    }
                    sign = if c == '-' { -1.0 } else { 1.0 };
                }
                _ => term.push(c),
            }
        }
        total
    }

    fn term(&self, sheet: &str, term: &str) -> f64 {
        if let Some(range) = term.strip_prefix("SUM(").and_then(|t| t.strip_suffix(')')) {
            let (sheet, range) = self.sheet_of(sheet, range);
            let (from, to) = range.split_once(':').expect("a range");
            let ((r1, c1), (r2, c2)) = (position(from), position(to));
            let mut total = 0.0;
            for row in r1..=r2 {
                for column in c1..=c2 {
                    total += self.computed(&sheet, row, column);
                }
            }
            return total;
        }
        let (sheet, cell) = self.sheet_of(sheet, term);
        let (row, column) = position(&cell);
        self.computed(&sheet, row, column)
    }

    /// The sheet a reference names, `'Trésorerie 2027'!M14` or `Investissements!C13`, this one
    /// when it names none, and the cell.
    fn sheet_of(&self, sheet: &str, reference: &str) -> (String, String) {
        match reference.rsplit_once('!') {
            Some((named, cell)) => (
                named.trim_matches('\'').replace("''", "'"),
                cell.to_string(),
            ),
            None => (sheet.to_string(), reference.to_string()),
        }
    }
}

/// The row and the column from 0 of a cell named `M14`.
fn position(cell: &str) -> (u32, u32) {
    let letters: String = cell.chars().take_while(char::is_ascii_alphabetic).collect();
    let digits = &cell[letters.len()..];
    let column = letters.chars().fold(0_u32, |column, letter| {
        column * 26 + (letter as u32 - 'A' as u32 + 1)
    });
    (digits.parse::<u32>().expect("a row") - 1, column - 1)
}

/// A figure rounded to the cent, as the core says it.
fn to_the_cent(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn font_colour(style: Option<&Style>) -> Option<u32> {
    let colour = style?.font.as_ref()?.color?;
    Some(colour.to_argb() & 0x00FF_FFFF)
}

fn fill_colour(style: Option<&Style>) -> Option<u32> {
    let fill = style?.fill.as_ref()?;
    fill.is_visible().then_some(())?;
    Some(fill.get_color()?.to_argb() & 0x00FF_FFFF)
}

fn is_right(style: Option<&Style>) -> bool {
    style
        .and_then(|style| style.alignment.as_ref())
        .is_some_and(|alignment| alignment.horizontal == calamine::HorizontalAlignment::Right)
}

// ---------- AC1 ----------

/// AC1: the ten sheets in the order of the mockups, the eleventh only when its part is checked;
/// the summary's title and what it says of the VAT; the figures of the first year to the cent.
#[tokio::test]
async fn ac1_the_sheets_in_their_order_and_the_figures_to_the_cent() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;

    let (bytes, file_name) = written(&station, &the_choice(&THE_PARTS_CHECKED, vec![None])).await;
    let workbook = read_back(&bytes);

    assert_eq!(workbook.names, THE_TEN_SHEETS);
    assert_eq!(
        file_name,
        "Pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.xlsx"
    );
    let summary = "Synth\u{E8}se";
    assert_eq!(
        workbook.text(summary, 0, 0),
        "Pr\u{E9}visionnel 2027 \u{E0} 2029, P\u{E2}tisserie exemple"
    );
    assert!(
        workbook
            .text(summary, 1, 0)
            .ends_with("sc\u{E9}nario de base. Sans TVA (franchise en base)."),
        "{}",
        workbook.text(summary, 1, 0)
    );
    let first_year = |label: &str| {
        to_the_cent(workbook.number(summary, workbook.row_labelled(summary, label), 1))
    };
    assert_eq!(first_year("Chiffre d'affaires"), 54_613.90);
    assert_eq!(
        first_year("R\u{E9}sultat apr\u{E8}s cotisations"),
        18_203.87
    );
    assert_eq!(first_year("Capacit\u{E9} d'autofinancement"), 20_757.20);
    assert_eq!(first_year("Tr\u{E9}sorerie en fin d'ann\u{E9}e"), 8_453.41);

    let mut every_part = THE_PARTS_CHECKED.to_vec();
    every_part.push(ForecastPartKey::FullCosts);
    let (bytes, _) = written(&station, &the_choice(&every_part, vec![None])).await;
    let workbook = read_back(&bytes);
    assert_eq!(workbook.names.len(), 11);
    assert_eq!(workbook.names[10], "Co\u{FB}ts complets des recettes");
    let full_costs = "Co\u{FB}ts complets des recettes";
    let row = workbook.row_labelled(full_costs, "Produit");
    assert_eq!(
        workbook.text(full_costs, row, 6),
        "Co\u{FB}t d'une pi\u{E8}ce"
    );
}

/// AC1: each scenario chosen its column in "Les scénarios" of the summary, the base first.
#[tokio::test]
async fn ac1_each_scenario_chosen_its_column_of_the_summary() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let sheet = the_export_sheet(&station).await;
    let scenarios: Vec<Option<String>> = (sheet["scenarios"].as_array().expect("the scenarios"))
        .iter()
        .map(|scenario| scenario["id"].as_str().map(str::to_string))
        .collect();
    assert_eq!(scenarios.len(), 3, "{sheet}");

    let (bytes, _) = written(
        &station,
        &the_choice(&[ForecastPartKey::Summary], scenarios),
    )
    .await;
    let workbook = read_back(&bytes);

    let summary = "Synth\u{E8}se";
    let head = workbook.row_labelled(summary, "Les sc\u{E9}narios");
    let names: Vec<String> = (1..4)
        .map(|column| workbook.text(summary, head, column))
        .collect();
    assert_eq!(names, ["Base", "Prudent", "Ambitieux"]);
    assert_eq!(
        to_the_cent(workbook.number(summary, head + 1, 1)),
        54_613.90
    );
    assert!(workbook.number(summary, head + 1, 2) < workbook.number(summary, head + 1, 1));
    assert!(workbook.number(summary, head + 1, 3) > workbook.number(summary, head + 1, 1));
    // The summary alone takes the figures of the other sheets as values.
    let row = workbook.row_labelled(summary, "Chiffre d'affaires");
    assert_eq!(workbook.formula(summary, row, 1), None);
}

// ---------- AC2 ----------

/// AC2: every formula's result as written is the core's figure, which a small evaluator of sums,
/// additions and subtractions computes again from the cells; the summary takes the other sheets'
/// figures as formulas; every value typed is in the blue of the inputs.
#[tokio::test]
async fn ac2_every_formula_holds_the_core_figure_and_every_typed_value_is_blue() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = written(&station, &the_choice(&THE_PARTS_CHECKED, vec![None])).await;
    let workbook = read_back(&bytes);

    let mut formulas = 0;
    for sheet in &workbook.names {
        let cells: Vec<(usize, usize, String)> = (workbook.formulas[sheet].used_cells())
            .filter(|(_, _, formula)| !formula.is_empty())
            .map(|(row, column, formula)| (row, column, formula.clone()))
            .collect();
        let (start_row, start_column) = workbook.formulas[sheet].start().unwrap_or((0, 0));
        for (row, column, formula) in cells {
            let (row, column) = (row as u32 + start_row, column as u32 + start_column);
            let written = workbook.number(sheet, row, column);
            let computed = workbook.evaluated(sheet, &formula);
            assert_eq!(
                to_the_cent(written),
                to_the_cent(computed),
                "{sheet} ({row}, {column}): ={formula}"
            );
            formulas += 1;
        }
    }
    assert!(formulas > 100, "{formulas} formulas");

    let summary = "Synth\u{E8}se";
    let row = workbook.row_labelled(summary, "Chiffre d'affaires");
    assert_eq!(
        workbook.formula(summary, row, 1).map(String::as_str),
        Some("'Compte de r\u{E9}sultat'!B8")
    );
    let row = workbook.row_labelled(summary, "Tr\u{E9}sorerie en fin d'ann\u{E9}e");
    assert!(
        (workbook.formula(summary, row, 3).expect("a formula"))
            .starts_with("'Tr\u{E9}sorerie 2029'!M"),
    );

    let assumptions = "Hypoth\u{E8}ses";
    for typed in [
        "Clients par jour, hiver",
        "Loyer",
        "Apport",
        "Emprunt bancaire",
        "Cotisations",
        "R\u{E9}mun\u{E9}ration vis\u{E9}e",
    ] {
        let row = workbook.row_labelled(assumptions, typed);
        assert_eq!(
            font_colour(workbook.style(assumptions, row, 1)),
            Some(INPUT_BLUE),
            "{typed}"
        );
    }
    for computed in ["Panier moyen", "Jours ouverts"] {
        let row = workbook.row_labelled(assumptions, computed);
        assert_ne!(
            font_colour(workbook.style(assumptions, row, 1)),
            Some(INPUT_BLUE),
            "{computed}"
        );
    }
    let row = workbook.row_labelled(summary, "Apport");
    assert_eq!(
        font_colour(workbook.style(summary, row, 1)),
        Some(INPUT_BLUE)
    );
    let row = workbook.row_labelled(summary, "Chiffre d'affaires");
    assert_ne!(
        font_colour(workbook.style(summary, row, 1)),
        Some(INPUT_BLUE)
    );
}

// ---------- AC3 ----------

/// The figures of trouble in red, each red below zero alone: the end of each month, and the lowest
/// cash of each scenario.
fn reds_of_the_trouble(workbook: &ReadBack) -> usize {
    let mut trouble: Vec<(&str, u32, u32)> = Vec::new();
    for cash in [
        "Tr\u{E9}sorerie 2027",
        "Tr\u{E9}sorerie 2028",
        "Tr\u{E9}sorerie 2029",
    ] {
        let end = workbook.row_labelled(cash, "Fin du mois");
        trouble.extend((1..13).map(|column| (cash, end, column)));
    }
    let summary = "Synth\u{E8}se";
    if let Some(lowest) = (workbook.rows_labelled(summary, "Tr\u{E9}sorerie au plus bas")).first() {
        trouble.extend(
            (1..4)
                .filter(|column| {
                    matches!(
                        workbook.value(summary, *lowest, *column),
                        Some(Data::Float(_))
                    )
                })
                .map(|column| (summary, *lowest, column)),
        );
    }
    let mut below = 0;
    for (sheet, row, column) in trouble {
        let value = workbook.number(sheet, row, column);
        let red = font_colour(workbook.style(sheet, row, column)) == Some(TROUBLE_RED);
        assert_eq!(
            red,
            value.round() < 0.0,
            "{sheet} ({row}, {column}): {value}"
        );
        below += usize::from(red);
    }
    below
}

/// AC3: no gridlines; the heads and the totals tinted; the figures aligned right; the cash below
/// zero in the red of trouble; each assumption with its source and its note, the salon's
/// "Sondage" with its sentence.
#[tokio::test]
async fn ac3_the_layout_and_each_assumption_with_its_source_and_its_note() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let sheet = the_export_sheet(&station).await;
    let scenarios: Vec<Option<String>> = (sheet["scenarios"].as_array().expect("the scenarios"))
        .iter()
        .map(|scenario| scenario["id"].as_str().map(str::to_string))
        .collect();
    let (bytes, _) = written(&station, &the_choice(&THE_PARTS_CHECKED, scenarios)).await;
    let workbook = read_back(&bytes);

    for at in 1..=workbook.names.len() {
        let sheet = workbook.part(&format!("xl/worksheets/sheet{at}.xml"));
        assert!(sheet.contains("showGridLines=\"0\""), "sheet {at}");
    }
    let income = "Compte de r\u{E9}sultat";
    assert_eq!(fill_colour(workbook.style(income, 2, 1)), Some(HEAD_TINT));
    assert!(is_right(workbook.style(income, 2, 1)));
    let total = workbook.row_labelled(income, "Chiffre d'affaires");
    assert_eq!(
        fill_colour(workbook.style(income, total, 0)),
        Some(TOTAL_TINT)
    );
    for column in 1..7 {
        assert!(is_right(workbook.style(income, total, column)), "{column}");
    }

    // Each figure of trouble is red below zero alone; at a venue subject to VAT the cash of the
    // example goes below zero.
    let mut below = reds_of_the_trouble(&workbook);
    let with_vat = ForecastStation::loaded(LoadOptions {
        forecast: true,
        subject_to_vat: true,
    })
    .await;
    let (bytes, _) = written(&with_vat, &the_choice(&THE_PARTS_CHECKED, vec![None])).await;
    below += reds_of_the_trouble(&read_back(&bytes));
    assert!(below > 0, "a cash below zero in red");

    let assumptions = "Hypoth\u{E8}ses";
    let head = workbook.row_labelled(assumptions, "Hypoth\u{E8}se");
    let heads: Vec<String> = (0..5)
        .map(|column| workbook.text(assumptions, head, column))
        .collect();
    assert_eq!(
        heads,
        ["Hypoth\u{E8}se", "Valeur", "Unit\u{E9}", "Source", "Note"]
    );
    let salon = workbook.row_labelled(assumptions, "Salon de th\u{E9}");
    assert_eq!(workbook.text(assumptions, salon, 3), "Sondage");
    assert!(
        !workbook.text(assumptions, salon + 1, 4).is_empty(),
        "the salon's note on its first row"
    );
    let rent = workbook.row_labelled(assumptions, "Loyer");
    assert!(
        !workbook.text(assumptions, rent, 3).is_empty(),
        "the rent's source"
    );
}

// ---------- AC4 ----------

/// "Commandes de fêtes" as CPT-27.9 adds it: 3 600 € over the year on Commande, its cost leaving
/// the purée de framboise and the oven out.
fn commandes_de_fetes() -> Value {
    json!({
        "name": "Commandes de f\u{EA}tes",
        "channelId": channel_id::COMMANDE,
        "way": {
            "kind": "amount_over_the_year",
            "amount": "3600",
            "shares": ["0", "4", "6", "14", "14", "8", "4", "2", "4", "6", "8", "30"],
            "hoursPer100Euros": "1",
            "lastYearShares": null,
        },
        "source": "estimated",
        "note": null,
        "lastYear": null,
    })
}

/// AC4: with "Commandes de fêtes" added, the sheet says "Un coût manque" and names the purée with
/// "Donner un prix"; the workbook says it in a note of the summary and of each sheet the sale
/// reaches, each bound with "au moins" or "au plus".
#[tokio::test]
async fn ac4_a_cost_missing_is_said_on_the_sheet_and_in_a_note_of_each_sheet_it_reaches() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let sheet = the_same(on_both!(on_sqlite, in_memory, |ports| {
        as_json(add_forecast_sale_inner(&ports, given(commandes_de_fetes())).await)
            .expect("the sale added");
        as_json(read_forecast_export_inner(&ports).await)
    }))
    .expect("the export sheet read");

    let callout = &sheet["incomplete"];
    assert_eq!(callout["title"], json!("Un co\u{FB}t manque"));
    assert!(
        (callout["text"].as_str().expect("a text")).contains("Commandes de f\u{EA}tes"),
        "{callout}"
    );
    let first = &callout["missing"][0];
    assert_eq!(
        (first["label"].clone(), first["action"].clone()),
        (json!("Pur\u{E9}e de framboise"), json!("Donner un prix"))
    );

    let (bytes, _) = written(&on_sqlite, &the_choice(&THE_PARTS_CHECKED, vec![None])).await;
    let workbook = read_back(&bytes);
    let summary = workbook.texts("Synth\u{E8}se").join("\n");
    for said in [
        "Un co\u{FB}t manque",
        "Commandes de f\u{EA}tes",
        "Pur\u{E9}e de framboise",
        "au moins",
        "au plus",
    ] {
        assert!(summary.contains(said), "the summary says {said}: {summary}");
    }
    for reached in [
        "Compte de r\u{E9}sultat",
        "Tr\u{E9}sorerie 2027",
        "Tr\u{E9}sorerie 2028",
        "Tr\u{E9}sorerie 2029",
        "Plan de financement",
        "Seuil",
        "Hypoth\u{E8}ses",
    ] {
        let texts = workbook.texts(reached).join("\n");
        assert!(texts.contains("Un co\u{FB}t manque"), "{reached}: {texts}");
        assert!(
            texts.contains("au moins") || texts.contains("au plus"),
            "{reached}: {texts}"
        );
    }
    for not_reached in ["Investissements", "Pr\u{EA}ts"] {
        let texts = workbook.texts(not_reached).join("\n");
        assert!(!texts.contains("Un co\u{FB}t manque"), "{not_reached}");
    }
}

/// AC4: the card taken on the sale added too, the workbook's formulas still hold the core's
/// figures.
#[tokio::test]
async fn ac4_with_a_cost_missing_every_formula_still_holds_the_core_figure() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            let added = as_json(add_forecast_sale_inner(&ports, given(commandes_de_fetes())).await)
                .expect("the sale added");
            let card = json!({
                "kind": {
                    "kind": "share_of_sales",
                    "rate": "1,75",
                    "sales": {
                        "kind": "named",
                        "sales": [
                            forecast_id::sale(1),
                            forecast_id::sale(3),
                            forecast_id::sale(4),
                            added["sale"]["id"],
                        ],
                    },
                },
            });
            as_json(
                change_forecast_charge_inner(&ports, forecast_id::charge(8), given(card)).await,
            )
            .expect("the card taken on it");
        }
    );
    let (bytes, _) = written(&station, &the_choice(&THE_PARTS_CHECKED, vec![None])).await;
    let workbook = read_back(&bytes);
    for sheet in &workbook.names {
        let (start_row, start_column) = workbook.formulas[sheet].start().unwrap_or((0, 0));
        for (row, column, formula) in workbook.formulas[sheet].used_cells() {
            if formula.is_empty() {
                continue;
            }
            let (row, column) = (row as u32 + start_row, column as u32 + start_column);
            assert_eq!(
                to_the_cent(workbook.number(sheet, row, column)),
                to_the_cent(workbook.evaluated(sheet, formula)),
                "{sheet} ({row}, {column}): ={formula}"
            );
        }
    }
}

// ---------- AC5 ----------

/// The dialogs as a person would answer them: the save dialog gives `answer`.
struct DialogsStandIn {
    answer: Option<PathBuf>,
    asked: Mutex<Vec<(SavedFile, String)>>,
    said: Mutex<Vec<(SavedFile, ExportSaid)>>,
}

impl DialogsStandIn {
    fn answering(answer: Option<PathBuf>) -> Self {
        Self {
            answer,
            asked: Mutex::new(Vec::new()),
            said: Mutex::new(Vec::new()),
        }
    }
}

impl ExportDialogs for DialogsStandIn {
    async fn ask_destination(&self, file: &SavedFile, suggested: &str) -> Option<PathBuf> {
        (self.asked.lock().expect("asked")).push((*file, suggested.to_string()));
        self.answer.clone()
    }

    fn say(&self, file: &SavedFile, said: &ExportSaid) {
        (self.said.lock().expect("said")).push((*file, said.clone()));
    }
}

async fn exported(station: &ForecastStation, dialogs: &DialogsStandIn) -> ForecastExported {
    let choice = the_choice(&THE_PARTS_CHECKED, vec![None]);
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| export_forecast_workbook_inner(&ports, dialogs, &choice).await
    )
    .expect("the export run")
}

/// AC5: the save dialog offers "Prévisionnel 2027, Pâtisserie exemple.xlsx"; a folder chosen, the
/// workbook is written there and the dialog says it; cancelled, nothing is written nor said.
#[tokio::test]
async fn ac5_the_workbook_is_written_where_the_save_dialog_says_or_nothing_when_cancelled() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let folder = TempDir::new().expect("a folder");
    let destination = folder
        .path()
        .join("Pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.xlsx");

    let dialogs = DialogsStandIn::answering(Some(destination.clone()));
    let outcome = exported(&station, &dialogs).await;

    assert_eq!(
        outcome,
        ForecastExported::Written {
            file: destination.to_string_lossy().into_owned()
        }
    );
    assert_eq!(
        *dialogs.asked.lock().expect("asked"),
        [(
            THE_FORECAST_WORKBOOK,
            "Pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.xlsx".to_string()
        )]
    );
    assert_eq!(
        *dialogs.said.lock().expect("said"),
        [(
            THE_FORECAST_WORKBOOK,
            ExportSaid::Done {
                destination: destination.clone()
            }
        )]
    );
    let bytes = std::fs::read(&destination).expect("the file written");
    assert_eq!(read_back(&bytes).names, THE_TEN_SHEETS);
    let left: Vec<_> = std::fs::read_dir(folder.path())
        .expect("the folder")
        .collect();
    assert_eq!(left.len(), 1, "the workbook alone, no file beside it");

    let elsewhere = TempDir::new().expect("a folder");
    let cancelled = DialogsStandIn::answering(None);
    assert_eq!(
        exported(&station, &cancelled).await,
        ForecastExported::Cancelled
    );
    assert!(cancelled.said.lock().expect("said").is_empty());
    assert_eq!(
        std::fs::read_dir(elsewhere.path())
            .expect("the folder")
            .count(),
        0
    );
}

/// AC5: the sheet offers the parts checked but the full costs, the base and each scenario checked,
/// the same on SQLite and in memory.
#[tokio::test]
async fn ac5_the_sheet_offers_the_parts_and_the_scenarios() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let sheet = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_export_inner(&ports).await
    )))
    .expect("the export sheet read");

    let parts: Vec<(Value, Value, Value)> = (sheet["parts"].as_array().expect("the parts").iter())
        .map(|part| {
            (
                part["label"].clone(),
                part["detail"].clone(),
                part["checked"].clone(),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            (json!("Synth\u{E8}se"), json!(null), json!(true)),
            (
                json!("Hypoth\u{E8}ses et leurs notes"),
                json!("ventes, calendrier, charges"),
                json!(true)
            ),
            (
                json!("Compte de r\u{E9}sultat"),
                json!("3 ans"),
                json!(true)
            ),
            (
                json!("Plan de tr\u{E9}sorerie"),
                json!("les 12 mois de 2027"),
                json!(true)
            ),
            (json!("Plan de financement"), json!("3 ans"), json!(true)),
            (json!("Seuil de rentabilit\u{E9}"), json!(null), json!(true)),
            (
                json!("Investissements et amortissements"),
                json!(null),
                json!(true)
            ),
            (
                json!("Pr\u{EA}ts"),
                json!("les \u{E9}ch\u{E9}anciers"),
                json!(true)
            ),
            (
                json!("Co\u{FB}ts complets des recettes"),
                json!("le d\u{E9}tail de chaque recette"),
                json!(false)
            ),
        ]
    );
    let scenarios: Vec<(Value, Value)> = (sheet["scenarios"].as_array().expect("the scenarios"))
        .iter()
        .map(|scenario| (scenario["name"].clone(), scenario["checked"].clone()))
        .collect();
    assert_eq!(
        scenarios,
        [
            (json!("Base"), json!(true)),
            (json!("Prudent"), json!(true)),
            (json!("Ambitieux"), json!(true)),
        ]
    );
    assert_eq!(sheet["incomplete"], json!(null));
}
