//! The PDF dossier of the forecast when a part does not fit its page (CPT-27.30), on the example
//! data of a fictional tea room, its venue made not subject to VAT, grown through the use cases:
//! twelve sales, then forty charges and four scenarios. Each dossier is read back with a reader of
//! PDF: its pages, their text, and where each run of text is drawn and in what size.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{channel_id, forecast_id};
use comptoir_lib::commands::{
    add_forecast_charge_inner, add_forecast_sale_inner, add_scenario_change_inner,
    create_scenario_inner, forecast_dossier_inner,
};
use comptoir_lib::contract::{ForecastDossierChoice, ForecastPageKey};
use comptoir_lib::example_data::LoadOptions;
use forecast_support::ForecastStation;
use forecast_support::in_memory::{as_json, given};
use std::collections::HashMap;

use lopdf::content::Content;
use lopdf::{Document, Encoding, Object};
use serde_json::json;
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// Every page of the sheet, as it opens.
const EVERY_PAGE: [ForecastPageKey; 9] = [
    ForecastPageKey::Cover,
    ForecastPageKey::Project,
    ForecastPageKey::Sales,
    ForecastPageKey::Assumptions,
    ForecastPageKey::Charges,
    ForecastPageKey::IncomeStatement,
    ForecastPageKey::CashPlan,
    ForecastPageKey::Financing,
    ForecastPageKey::Scenarios,
];

/// The eight sales added to the four of the set, fictional: a name, a channel, an amount over the
/// year and its shares of each month, January closed.
const MORE_SALES: [(&str, Uuid, &str, [u8; 12]); 8] = [
    (
        "Commandes de f\u{EA}tes",
        channel_id::SALON_DE_THE,
        "3600",
        [0, 4, 6, 14, 14, 8, 4, 2, 4, 6, 8, 30],
    ),
    (
        "Ateliers p\u{E2}tisserie",
        channel_id::SALON_DE_THE,
        "1800",
        [0, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 0],
    ),
    (
        "\u{C9}v\u{E9}nements priv\u{E9}s",
        channel_id::SALON_DE_THE,
        "4000",
        [0, 0, 0, 0, 15, 25, 20, 15, 25, 0, 0, 0],
    ),
    (
        "Go\u{FB}ters d'anniversaire",
        channel_id::SALON_DE_THE,
        "10000",
        [0, 6, 7, 7, 11, 12, 12, 12, 11, 7, 7, 8],
    ),
    (
        "Glaces de l'\u{E9}t\u{E9}",
        channel_id::MARCHE,
        "1440",
        [0, 0, 0, 10, 20, 25, 25, 15, 5, 0, 0, 0],
    ),
    (
        "Livraisons \u{E0} v\u{E9}lo",
        channel_id::SALON_DE_THE,
        "1600",
        [0, 6, 6, 6, 12, 12, 12, 12, 12, 8, 7, 7],
    ),
    (
        "Cours en visio",
        channel_id::SALON_DE_THE,
        "450",
        [0, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 0],
    ),
    (
        "Coffrets de fin d'ann\u{E9}e",
        channel_id::MARCHE,
        "1800",
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 30, 60],
    ),
];

/// The charges of each month and each year added to those of the set, to forty: fictional names,
/// one charge of each year in five, the others of each month.
const CHARGES_ADDED: usize = 33;

/// The two scenarios added to "Prudent" and "Ambitieux": a name and the level of every sale.
const MORE_SCENARIOS: [(&str, &str); 2] = [
    ("\u{C9}t\u{E9} pluvieux", "95"),
    ("Bouche \u{E0} oreille", "105"),
];

/// The example data with its forecast, twelve sales.
async fn twelve_sales() -> ForecastStation {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            for (name, channel, amount, shares) in MORE_SALES {
                let sale = json!({
                    "name": name,
                    "channelId": channel,
                    "way": {
                        "kind": "amount_over_the_year",
                        "amount": amount,
                        "shares": shares.map(|share| share.to_string()),
                        "hoursPer100Euros": "1",
                        "lastYearShares": null,
                    },
                    "source": "estimated",
                    "note": null,
                    "lastYear": null,
                });
                as_json(add_forecast_sale_inner(&ports, given(sale)).await)
                    .expect("the sale added");
            }
        }
    );
    station
}

/// Twelve sales, forty charges in "Chaque mois et chaque année" and four scenarios beside the base.
async fn twelve_sales_forty_charges_four_scenarios() -> (ForecastStation, Vec<Uuid>) {
    let station = twelve_sales().await;
    let scenarios = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            for at in 1..=CHARGES_ADDED {
                let kept = 20 + at * 5;
                let kind = if at % 5 == 0 {
                    json!({
                        "kind": "each_year", "low": kept.to_string(), "kept": kept.to_string(),
                        "high": kept.to_string(), "month": 3, "isATax": false
                    })
                } else {
                    json!({
                        "kind": "each_month", "low": kept.to_string(), "kept": kept.to_string(),
                        "high": (kept + 10).to_string()
                    })
                };
                let charge = json!({
                    "name": format!("Charge exemple {at:02}"),
                    "kind": kind,
                    "source": if at % 2 == 0 { "quote" } else { "estimated" },
                    "note": null,
                });
                as_json(add_forecast_charge_inner(&ports, given(charge)).await)
                    .expect("the charge added");
            }
            let mut scenarios = Vec::new();
            for (name, level) in MORE_SCENARIOS {
                let created = as_json(create_scenario_inner(&ports, name.to_string()).await)
                    .expect("the scenario created");
                let id: Uuid = (created["id"].as_str().expect("an id"))
                    .parse()
                    .expect("a UUID");
                let change = json!({ "of": "every_sale", "percentage": level });
                as_json(add_scenario_change_inner(&ports, id, given(change)).await)
                    .expect("the change added");
                scenarios.push(id);
            }
            scenarios
        }
    );
    (station, scenarios)
}

/// The pages chosen with the base, "Prudent", "Ambitieux" and the scenarios given.
fn the_choice(more: &[Uuid]) -> ForecastDossierChoice {
    let mut scenarios = vec![
        None,
        Some(forecast_id::scenario(1).to_string()),
        Some(forecast_id::scenario(2).to_string()),
    ];
    scenarios.extend(more.iter().map(|id| Some(id.to_string())));
    ForecastDossierChoice {
        pages: EVERY_PAGE.to_vec(),
        scenarios,
    }
}

/// The dossier of every page, written as the application composes it.
async fn the_dossier(station: &ForecastStation, more: &[Uuid]) -> Vec<u8> {
    let choice = the_choice(more);
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| forecast_dossier_inner(&ports, &choice).await
    )
    .expect("the dossier written")
    .0
}

// ---------- the dossier read back ----------

/// A point of the mockups, the unit of every length of the dossier, in PDF points.
const U: f64 = 0.7571;

/// Where the text of a page may stand across, from the left edge: the margins of the head, the
/// parts and the footer, 53 points of the mockups on either side of a page 1112 wide.
const LEFT: f64 = 53.0 * U;
const RIGHT: f64 = (1112.0 - 53.0) * U;

/// The lowest a part may reach, 20 points above the footer, and where the footer stands.
const BOTTOM: f64 = 704.0 * U;
const FOOTER: f64 = 724.0 * U;

/// The sizes of type of the mockups, in their points: the dossier writes no other.
const SIZES: [f64; 15] = [
    10.5, 11.0, 11.5, 12.0, 12.5, 13.0, 14.0, 15.0, 15.5, 16.0, 17.0, 25.0, 27.0, 28.0, 42.0,
];

/// A run of text as a page draws it, in PDF points from the top left of the page: where it starts
/// and ends across, its baseline, its size and its text, every space as a plain one.
#[derive(Debug, Clone)]
struct Run {
    left: f64,
    right: f64,
    baseline: f64,
    size: f64,
    text: String,
}

/// A page read back: its text as a reader extracts it, every space as one, and its runs.
struct Page {
    text: String,
    runs: Vec<Run>,
}

impl Page {
    /// The runs whose text is `text`.
    fn runs_of<'a>(&'a self, text: &'a str) -> impl Iterator<Item = &'a Run> + 'a {
        self.runs.iter().filter(move |run| run.text == text)
    }

    /// The only run whose text is `text`.
    fn the_run<'a>(&'a self, text: &'a str) -> &'a Run {
        let found: Vec<&Run> = self.runs_of(text).collect();
        assert_eq!(found.len(), 1, "one run {text}: {found:?}");
        found[0]
    }
}

/// A text as a test compares it: every space, the narrow ones among them, as one space.
fn normalized(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{A0}' || c == '\u{202F}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

type Matrix = [f64; 6];

/// The product of two matrices of PDF, `one` applied first.
fn then(one: Matrix, other: Matrix) -> Matrix {
    let [a, b, c, d, e, f] = one;
    let [a2, b2, c2, d2, e2, f2] = other;
    [
        a * a2 + b * c2,
        a * b2 + b * d2,
        c * a2 + d * c2,
        c * b2 + d * d2,
        e * a2 + f * c2 + e2,
        e * b2 + f * d2 + f2,
    ]
}

fn number(object: &Object) -> f64 {
    f64::from(object.as_float().expect("a number"))
}

fn matrix(operands: &[Object]) -> Matrix {
    let values: Vec<f64> = operands.iter().map(number).collect();
    [
        values[0], values[1], values[2], values[3], values[4], values[5],
    ]
}

/// A font of a page: what its codes say and how far each moves, in thousandths of its size.
struct Font<'a> {
    encoding: Encoding<'a>,
    widths: HashMap<u32, f64>,
    default: f64,
}

fn font_of<'a>(document: &'a Document, font: &'a lopdf::Dictionary) -> Font<'a> {
    let encoding = font.get_font_encoding(document).expect("an encoding");
    let descendant = (font.get(b"DescendantFonts").and_then(Object::as_array))
        .map(|fonts| fonts[0].clone())
        .expect("a font of Typst is a composite one");
    let descendant = match descendant {
        Object::Reference(id) => document.get_dictionary(id).expect("the descendant"),
        _ => panic!("a descendant font by reference"),
    };
    let default = descendant.get(b"DW").map(number).unwrap_or(1000.0);
    let mut widths = HashMap::new();
    if let Ok(list) = descendant.get(b"W").and_then(Object::as_array) {
        let mut at = 0;
        while at < list.len() {
            let first = number(&list[at]) as u32;
            match &list[at + 1] {
                Object::Array(each) => {
                    for (offset, width) in each.iter().enumerate() {
                        widths.insert(first + offset as u32, number(width));
                    }
                    at += 2;
                }
                last => {
                    let width = number(&list[at + 2]);
                    for code in first..=(number(last) as u32) {
                        widths.insert(code, width);
                    }
                    at += 3;
                }
            }
        }
    }
    Font {
        encoding,
        widths,
        default,
    }
}

/// The dossier read back by a reader of PDF: each page's text, and its runs placed as its content
/// draws them, with the advance of each glyph its font gives.
fn read_back(bytes: &[u8]) -> Vec<Page> {
    let document = Document::load_mem(bytes).expect("a PDF a reader opens");
    let mut pages = Vec::new();
    for (number_of_the_page, id) in document.get_pages() {
        let fonts: HashMap<Vec<u8>, Font<'_>> = (document.get_page_fonts(id))
            .expect("the fonts of the page")
            .into_iter()
            .map(|(name, font)| (name, font_of(&document, font)))
            .collect();
        let height = {
            let media_box = (document.get_dictionary(id))
                .and_then(|page| page.get(b"MediaBox"))
                .and_then(Object::as_array)
                .expect("a media box");
            number(&media_box[3]) - number(&media_box[1])
        };
        let content = Content::decode(&document.get_page_content(id)).expect("a content");
        let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let mut states = vec![identity];
        let mut text_matrix = identity;
        let mut line_matrix = identity;
        let mut font: Option<&Font<'_>> = None;
        let mut size = 0.0;
        let mut runs = Vec::new();
        for operation in &content.operations {
            let operands = &operation.operands;
            match operation.operator.as_str() {
                "q" => states.push(*states.last().expect("a state")),
                "Q" => {
                    states.pop();
                }
                "cm" => {
                    let current = states.last_mut().expect("a state");
                    *current = then(matrix(operands), *current);
                }
                "BT" => {
                    text_matrix = identity;
                    line_matrix = identity;
                }
                "Tf" => {
                    let name = operands[0].as_name().expect("a font name");
                    font = fonts.get(name);
                    size = number(&operands[1]);
                }
                "Tm" => {
                    text_matrix = matrix(operands);
                    line_matrix = text_matrix;
                }
                "Td" => {
                    let moved = [
                        1.0,
                        0.0,
                        0.0,
                        1.0,
                        number(&operands[0]),
                        number(&operands[1]),
                    ];
                    line_matrix = then(moved, line_matrix);
                    text_matrix = line_matrix;
                }
                "TJ" | "Tj" => {
                    let font = font.expect("a font set before its text");
                    let parts: Vec<Object> = match &operands[0] {
                        Object::Array(parts) => parts.clone(),
                        one => vec![one.clone()],
                    };
                    let mut advance = 0.0;
                    let mut text = String::new();
                    for part in &parts {
                        match part {
                            Object::String(codes, _) => {
                                for pair in codes.chunks(2) {
                                    let code = u32::from(pair[0]) << 8 | u32::from(pair[1]);
                                    let width = font.widths.get(&code).unwrap_or(&font.default);
                                    advance += width / 1000.0 * size;
                                }
                                text.push_str(
                                    &Document::decode_text(&font.encoding, codes)
                                        .expect("a text decoded"),
                                );
                            }
                            other => advance -= number(other) / 1000.0 * size,
                        }
                    }
                    let placed = then(text_matrix, *states.last().expect("a state"));
                    let at = |x: f64| {
                        (
                            x * placed[0] + placed[4],
                            height - (x * placed[1] + placed[5]),
                        )
                    };
                    let (left, baseline) = at(0.0);
                    let (right, _) = at(advance);
                    runs.push(Run {
                        left: left.min(right),
                        right: left.max(right),
                        baseline,
                        size: size * (placed[2] * placed[2] + placed[3] * placed[3]).sqrt(),
                        text: normalized(&text),
                    });
                    text_matrix[4] += advance * text_matrix[0];
                }
                _ => {}
            }
        }
        let text = normalized(
            &document
                .extract_text(&[number_of_the_page])
                .expect("the text"),
        );
        pages.push(Page { text, runs });
    }
    pages
}

/// The page whose title is `title`, its number before it.
fn titled<'a>(dossier: &'a [Page], title: &str) -> (usize, &'a Page) {
    let found: Vec<(usize, &Page)> = (dossier.iter().enumerate())
        .filter(|(at, page)| {
            let said = format!("{:02} {title}", at + 1);
            page.text.contains(&said) && !page.text.contains(&format!("{said} (suite)"))
        })
        .map(|(at, page)| (at + 1, page))
        .collect();
    assert_eq!(found.len(), 1, "one page {title}");
    found[0]
}

/// The figures of a run of text, as a number: "− 1 080" is -1080, "–" none.
fn is_a_figure(text: &str) -> bool {
    let bare: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let bare = bare.trim_start_matches('\u{2212}');
    !bare.is_empty() && bare.chars().all(|c| c.is_ascii_digit())
}

/// Nothing runs past a page: every run within the margins across, the parts above the footer, the
/// footer under them; every size of type one of the mockups'.
fn nothing_runs_past_a_page(dossier: &[Page]) {
    for (at, page) in dossier.iter().enumerate() {
        let number = at + 1;
        for run in &page.runs {
            // The cover sets its panel 40 points from the left edge.
            let left = if number == 1 { 40.0 * U } else { LEFT };
            assert!(
                run.left >= left - 0.5 && run.right <= RIGHT + 0.5,
                "page {number}: {run:?} past the margins"
            );
            if number > 1 && run.baseline > BOTTOM {
                assert!(
                    run.baseline > FOOTER
                        && (run.text.starts_with("\u{C9}tabli le")
                            || run.text == format!("{number} sur {}", dossier.len())),
                    "page {number}: {run:?} under the parts, not the footer"
                );
            }
            assert!(
                SIZES
                    .iter()
                    .any(|points| (points * U - run.size).abs() < 0.01),
                "page {number}: {run:?} of a size no mockup has"
            );
        }
    }
}

// ---------- AC1 ----------

/// The titles of the dossier of twelve sales, from page 2: "Les ventes, mois par mois" goes on.
const TITLES_OF_TWELVE_SALES: [&str; 13] = [
    "Le projet",
    "Les ventes",
    "Les ventes, mois par mois",
    "Les ventes, mois par mois (suite)",
    "Les hypoth\u{E8}ses, les ventes",
    "Les hypoth\u{E8}ses, le calendrier et les charges",
    "Les charges",
    "Compte de r\u{E9}sultat et seuil",
    "Plan de tr\u{E9}sorerie 2027",
    "Le compte en fin de mois",
    "Tr\u{E9}sorerie 2028 et 2029",
    "Financement",
    "Sc\u{E9}narios et sensibilit\u{E9}",
];

/// The twelve sales by their names, in their order.
fn twelve_names() -> Vec<&'static str> {
    let mut names = vec![
        "Salon de th\u{E9}",
        "March\u{E9} du samedi",
        "Brunch du dimanche",
        "Go\u{FB}ters d'entreprise",
    ];
    names.extend(MORE_SALES.iter().map(|(name, ..)| *name));
    names
}

/// AC1: twelve sales, "Les ventes, mois par mois" keeps its sentence and its bars on page 4, and
/// its table of the months goes whole to page 5, "Les ventes, mois par mois (suite)", without the
/// sentence: its head, its twelve rows and "Chiffre d'affaires"; every page after numbered out of
/// fourteen, the titles following.
#[tokio::test]
async fn ac1_the_table_of_the_months_goes_whole_to_the_next_page_under_suite() {
    let station = twelve_sales().await;
    let dossier = read_back(&the_dossier(&station, &[]).await);

    assert_eq!(dossier.len(), 14);
    for (at, title) in TITLES_OF_TWELVE_SALES.iter().enumerate() {
        let number = at + 2;
        let page = &dossier[number - 1];
        for said in [format!("{number:02} {title}"), format!("{number} sur 14")] {
            assert!(
                page.text.contains(&said),
                "page {number} says {said}: {}",
                page.text
            );
        }
    }

    let lead = "65 973 \u{20AC} de marge sur 79 304 \u{20AC} de ventes, soit 83 %";
    let bars = &dossier[3];
    assert!(bars.text.contains(lead), "{}", bars.text);
    assert!(
        bars.text
            .contains("Ce que rapporte chaque vente, et ce qu'il en reste")
    );
    for name in twelve_names() {
        assert_eq!(bars.runs_of(name).count(), 1, "the bar of {name}");
    }
    assert!(!bars.text.contains("Mois par mois"), "{}", bars.text);

    let months = &dossier[4];
    assert!(
        !months.text.contains(lead),
        "no sentence on the page that goes on"
    );
    let heading = months.the_run("Mois par mois");
    let title = months.the_run("Les ventes, mois par mois (suite)");
    assert!(
        heading.baseline - title.baseline < 40.0 * U,
        "the table right under the title"
    );
    let head = months.the_run("janv.");
    for month in ["f\u{E9}vr.", "juin", "d\u{E9}c.", "Total"] {
        assert!(
            (months.the_run(month).baseline - head.baseline).abs() < 0.5,
            "{month}"
        );
    }
    let mut above = head.baseline;
    for name in twelve_names() {
        let row = months.the_run(name);
        assert!(row.baseline > above, "{name} after the row before it");
        above = row.baseline;
    }
    let total = months.the_run("Chiffre d'affaires");
    assert!(total.baseline > above && total.baseline < BOTTOM);
    let year: Vec<&Run> = (months.runs.iter())
        .filter(|run| (run.baseline - total.baseline).abs() < 0.5 && is_a_figure(&run.text))
        .collect();
    assert_eq!(year.len(), 12, "eleven months open and the year: {year:?}");
    assert_eq!(year.last().map(|run| run.text.as_str()), Some("79 304"));

    nothing_runs_past_a_page(&dossier);
}

// ---------- AC2 ----------

/// The rows of "Chaque mois et chaque année" with forty charges, by their names, and what each
/// says over the year: the seven of the set, then those added.
fn forty_rows() -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = [
        ("Loyer", "4 800"),
        ("\u{C9}lectricit\u{E9} et eau", "2 160"),
        ("Assurances", "2 040"),
        ("Comptable, caisse, banque", "2 280"),
        ("Autres charges", "1 680"),
        ("CFE, en d\u{E9}cembre", "600"),
        ("Contr\u{F4}le des extincteurs, en mars", "60"),
    ]
    .iter()
    .map(|(name, year)| ((*name).to_string(), (*year).to_string()))
    .collect();
    // The charges of each month first, then those of each year, each in the order it was added.
    let yearly = rows.split_off(5);
    for at in 1..=CHARGES_ADDED {
        let kept = 20 + at * 5;
        if at % 5 != 0 {
            let year = kept * 12;
            let year = if year >= 1000 {
                format!("{} {:03}", year / 1000, year % 1000)
            } else {
                year.to_string()
            };
            rows.push((format!("Charge exemple {at:02}"), year));
        }
    }
    rows.extend(yearly);
    for at in (5..=CHARGES_ADDED).step_by(5) {
        rows.push((
            format!("Charge exemple {at:02}, en mars"),
            (20 + at * 5).to_string(),
        ));
    }
    rows
}

/// AC2: forty charges, "Les charges" breaks its table between two rows over as many pages as it
/// needs, "Les charges (suite)", each part under "Chaque mois et chaque année" (", suite" after the
/// first) and the head repeated, the total on the last part only, each row whole on its page.
#[tokio::test]
async fn ac2_forty_charges_break_between_two_rows_the_head_repeated_the_total_last() {
    let (station, scenarios) = twelve_sales_forty_charges_four_scenarios().await;
    let dossier = read_back(&the_dossier(&station, &scenarios).await);

    let (first, _) = titled(&dossier, "Les charges");
    let parts: Vec<&Page> = (dossier.iter().skip(first))
        .take_while(|page| page.text.contains("Les charges (suite)"))
        .collect();
    assert!(!parts.is_empty(), "the charges go on");
    let parts: Vec<&Page> = std::iter::once(&dossier[first - 1]).chain(parts).collect();
    assert!(
        dossier[first - 1].text.contains("Le personnel"),
        "the staff stays beside the first part"
    );

    let rows = forty_rows();
    assert_eq!(rows.len(), 40);
    let mut seen = Vec::new();
    for (at, page) in parts.iter().enumerate() {
        let heading = if at == 0 {
            "Chaque mois et chaque ann\u{E9}e"
        } else {
            "Chaque mois et chaque ann\u{E9}e, suite"
        };
        let heading = page.the_run(heading);
        let head = page.the_run("Fourchette");
        assert!(head.baseline > heading.baseline);
        for word in ["Mois", "An", "Source"] {
            assert!(
                (page.runs_of(word)).any(|run| (run.baseline - head.baseline).abs() < 0.5),
                "the head repeated: {word} on part {at}"
            );
        }
        for (name, year) in &rows {
            let Some(row) = page.runs_of(name).next() else {
                continue;
            };
            assert!(
                row.baseline > head.baseline && row.baseline < BOTTOM,
                "{name}"
            );
            assert!(
                (page.runs_of(year)).any(|run| (run.baseline - row.baseline).abs() < 0.5),
                "{name} whole with {year} on its page"
            );
            seen.push(name.clone());
        }
        let total = page.runs_of("Total").count();
        let last = at == parts.len() - 1;
        assert_eq!(total, usize::from(last), "the total on the last part only");
        if last {
            let total = page.the_run("Total");
            assert!(total.baseline > head.baseline && total.baseline < BOTTOM);
            assert!(
                page.text
                    .contains("Loyer \u{E0} 450 \u{20AC} d\u{E8}s janv. 2029.")
            );
        }
    }
    let names: Vec<String> = rows.into_iter().map(|(name, _)| name).collect();
    assert_eq!(seen, names, "each row once, in its order");

    nothing_runs_past_a_page(&dossier);
}

// ---------- AC3 ----------

/// AC3: four scenarios beside the base, the page of the scenarios gives a column each, and the
/// account of each month in a row a line under the curve, none on the lines; no text of the three
/// dossiers runs past the margins and every size of type is one of the mockups'.
#[tokio::test]
async fn ac3_four_scenarios_their_rows_under_the_curve_and_nothing_past_the_margins() {
    let (station, scenarios) = twelve_sales_forty_charges_four_scenarios().await;
    let dossier = read_back(&the_dossier(&station, &scenarios).await);

    let lines = [
        "Base",
        "Prudent",
        "Ambitieux",
        "\u{C9}t\u{E9} pluvieux",
        "Bouche \u{E0} oreille",
    ];
    let (number, page) = titled(&dossier, "Sc\u{E9}narios et sensibilit\u{E9}");
    assert!(
        page.text.contains("La base et les sc\u{E9}narios Base Prudent Ambitieux \u{C9}t\u{E9} pluvieux Bouche \u{E0} oreille"),
        "a column each: {}",
        page.text
    );
    for (name, level) in MORE_SCENARIOS {
        let said = format!("{name} : toutes les ventes \u{E0} {level} %.");
        assert!(page.text.contains(&said), "{said}");
    }

    // The curve goes on to the next page, under the title and "(suite)".
    let curve = &dossier[number];
    assert!(curve.text.contains(&format!(
        "{:02} Sc\u{E9}narios et sensibilit\u{E9} (suite)",
        number + 1
    )));
    let heading = curve.the_run("Le compte en fin de mois, sc\u{E9}nario par sc\u{E9}nario");
    let months = curve.the_run("janv.");
    let mut above = months.baseline;
    for (at, name) in lines.iter().enumerate() {
        let row = curve.the_run(name);
        assert!(row.baseline > above, "{name} under the line before it");
        if at > 0 {
            assert!(
                (row.baseline - above - 19.0 * U).abs() < 0.5,
                "a row of 19 points"
            );
        }
        above = row.baseline;
        let figures: Vec<&Run> = (curve.runs.iter())
            .filter(|run| (run.baseline - row.baseline).abs() < 0.5 && run.left > row.right)
            .collect();
        assert_eq!(figures.len(), 12, "{name}: {figures:?}");
        assert!(
            figures.iter().all(|run| is_a_figure(&run.text)),
            "{figures:?}"
        );
    }
    let on_the_lines: Vec<&Run> = (curve.runs.iter())
        .filter(|run| run.baseline > heading.baseline && run.baseline < months.baseline - 1.0)
        .collect();
    assert!(
        on_the_lines.iter().all(|run| run.text == "0"),
        "no figure on the lines: {on_the_lines:?}"
    );

    nothing_runs_past_a_page(&dossier);
    let example = ForecastStation::loaded(WITHOUT_VAT).await;
    nothing_runs_past_a_page(&read_back(&the_dossier(&example, &[]).await));
}

// ---------- AC4 ----------

/// The columns of figures of a table, found by its head row: each column's right edge, its width
/// from the edge of the column before it, and the widest of its cells and of the words of its head.
struct Column {
    head: String,
    width: f64,
    widest: f64,
    longest: usize,
}

/// The columns of the tables of a page whose head row says `heads`, right-aligned, in their order,
/// the first after the column of the labels: each table runs from its head row to the next one.
fn columns_of(page: &Page, heads: &[&str]) -> Vec<Vec<Column>> {
    let rows: Vec<f64> = (page.runs_of(heads[0]))
        .map(|run| run.baseline)
        .filter(|baseline| {
            (heads.iter())
                .all(|head| (page.runs_of(head)).any(|run| (run.baseline - baseline).abs() < 0.5))
        })
        .collect();
    assert!(!rows.is_empty(), "a table headed {heads:?}");
    let mut tables = Vec::new();
    for (at, row) in rows.iter().enumerate() {
        let end = rows.get(at + 1).copied().unwrap_or(BOTTOM);
        // A head ending with a full stop hangs past the edge of its column, as Typst sets a
        // punctuation at the end of a line: the edge is that of the figures under it.
        let in_the_table = |run: &&Run| run.baseline > row - 12.0 && run.baseline < end - 12.0;
        let cells_of: Vec<Vec<&Run>> = (heads.iter())
            .map(|head| {
                let edge = (page.runs_of(head))
                    .find(|run| (run.baseline - row).abs() < 0.5)
                    .expect("the head")
                    .right;
                (page.runs.iter())
                    .filter(in_the_table)
                    .filter(|run| (run.right - edge).abs() < 3.0)
                    .collect()
            })
            .collect();
        let edges: Vec<f64> = (cells_of.iter())
            .map(|cells| {
                (cells.iter())
                    .filter(|run| !run.text.ends_with('.'))
                    .map(|run| run.right)
                    .fold(f64::MIN, f64::max)
            })
            .collect();
        let mut columns = Vec::new();
        for j in 1..heads.len() {
            let cells: Vec<&Run> = (page.runs.iter())
                .filter(in_the_table)
                .filter(|run| {
                    (run.right - edges[j]).abs() < 0.6
                        || (run.text.ends_with('.') && (run.right - edges[j]).abs() < 3.0)
                })
                .collect();
            columns.push(Column {
                head: heads[j].to_string(),
                width: edges[j] - edges[j - 1],
                widest: cells
                    .iter()
                    .map(|run| run.right - run.left)
                    .fold(0.0, f64::max),
                longest: (cells.iter())
                    .filter(|run| (run.baseline - row).abs() > 0.5)
                    .map(|run| run.text.chars().count())
                    .max()
                    .unwrap_or(0),
            });
        }
        tables.push(columns);
    }
    tables
}

/// The months of a table of the dossier, then its total.
const MONTHS: [&str; 13] = [
    "janv.",
    "f\u{E9}vr.",
    "mars",
    "avr.",
    "mai",
    "juin",
    "juil.",
    "ao\u{FB}t",
    "sept.",
    "oct.",
    "nov.",
    "d\u{E9}c.",
    "Total",
];

/// AC4: in every table of figures of the dossier of twelve sales, the months or the years side by
/// side share one width, and a column of figures is as wide as its longest figure: never narrower
/// than it measures with its insets, never wider than the mockups count it (7.6 points a
/// character, 22 of insets) unless the words of its head need more.
#[tokio::test]
async fn ac4_the_months_or_the_years_share_one_width_a_column_as_wide_as_its_figures() {
    let station = twelve_sales().await;
    let dossier = read_back(&the_dossier(&station, &[]).await);

    let years: [&str; 3] = ["2027", "2028", "2029"];
    let tables = [
        (1, years.to_vec()),
        (3, vec!["Part", "Marge"]),
        (5, MONTHS.to_vec()),
        (9, years.to_vec()),
        (10, MONTHS.to_vec()),
        (12, MONTHS.to_vec()),
        (13, years.to_vec()),
    ];
    let mut measured = 0;
    for (number, heads) in tables {
        let page = &dossier[number - 1];
        for columns in columns_of(page, &heads) {
            let is_series =
                |column: &Column| !["Total", "Part", "Marge"].contains(&column.head.as_str());
            // What the mockups count for a column: its longest figure, or the word of its head.
            let counted = |column: &Column| {
                let figures = (column.longest as f64 * 7.6 + 22.0).ceil();
                let head = (column.head.chars().count() as f64 * 7.8 + 22.0).ceil();
                (figures.max(head) * U).max(column.widest + 20.0 * U)
            };
            let series_counted = (columns.iter())
                .filter(|column| is_series(column))
                .map(counted)
                .fold(0.0, f64::max);
            for column in &columns {
                measured += 1;
                assert!(
                    column.width >= column.widest + 20.0 * U - 0.3,
                    "page {number}, {}: {} wide for {} of text",
                    column.head,
                    column.width,
                    column.widest
                );
                let bound = if is_series(column) {
                    series_counted
                } else {
                    counted(column)
                };
                assert!(
                    column.width <= bound + 0.6,
                    "page {number}, {}: {} wide, counted {bound}",
                    column.head,
                    column.width
                );
            }
            let series: Vec<f64> = (columns.iter())
                .filter(|column| is_series(column))
                .map(|column| column.width)
                .collect();
            let low = series.iter().copied().fold(f64::MAX, f64::min);
            let high = series.iter().copied().fold(0.0, f64::max);
            if !series.is_empty() {
                assert!(high - low < 0.3, "page {number}: one width, {series:?}");
            }
        }
    }
    assert_eq!(measured, 55, "the columns of the seven tables measured");
}

// ---------- AC5 ----------

/// AC5: the dossier of the example data, its venue not subject to VAT, holds on its thirteen pages
/// what it held before this ticket, page by page, as the reader extracts it (as CPT-27.33 wrote it,
/// `tests/fixtures/dossier/example-pages.txt`, a page a line).
#[tokio::test]
async fn ac5_the_thirteen_pages_of_the_example_hold_what_they_held() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let dossier = read_back(&the_dossier(&station, &[]).await);

    let before: Vec<&str> = include_str!("fixtures/dossier/example-pages.txt")
        .lines()
        .collect();
    assert_eq!(before.len(), 13);
    assert_eq!(dossier.len(), 13);
    for (at, (page, held)) in dossier.iter().zip(before).enumerate() {
        assert_eq!(page.text, held, "page {}", at + 1);
    }
}
