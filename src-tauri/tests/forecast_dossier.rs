//! The PDF dossier of the forecast (CPT-27.16) on the example data of a fictional tea room, its
//! venue made not subject to VAT as the reference cases read it. Step 1: what the dossier says of
//! the project, the presentation and the four facts typed on the tab "Dossier PDF" of the export
//! sheet, kept with the forecast, read on the sheet with what the dossier writes without them,
//! said on Activité and undone, the same on SQLite and in memory. Steps 2 and 3: the dossier
//! written, then read back with a reader of PDF: its pages, A4 landscape, their head, sentence and
//! footer (AC1); their text, in the third person, every figure the screens' (AC2); their colours
//! (AC3); the pages left out and a cost missing (AC4); the file written where the save dialog says,
//! the same bytes for the same day (AC5). CPT-27.33: the six last pages, from the income
//! statement to the scenarios, read back the same way.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use comptoir_example_data::{channel_id, forecast_id};
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{
    add_forecast_sale_inner, change_forecast_inner, export_forecast_dossier_inner,
    forecast_dossier_inner, list_shown_changes_inner, read_forecast_cash_inner,
    read_forecast_export_inner, read_forecast_summary_inner, read_forecast_year_inner,
    undo_write_inner,
};
use comptoir_lib::contract::{
    ForecastDossierChoice, ForecastExported, ForecastPageKey, JournalAction, JournalSaid,
    ShownJournalChange,
};
use comptoir_lib::example_data::LoadOptions;
use comptoir_lib::export::{ExportDialogs, ExportSaid, SavedFile, THE_FORECAST_DOSSIER};
use comptoir_lib::journal::Journal;
use forecast_support::ForecastStation;
use forecast_support::in_memory::{
    InMemoryStation, as_json, given, on_both, the_same, the_two_stations,
};
use std::collections::BTreeMap;

use lopdf::{Document, Encoding, Object};
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The presentation and the four facts as typed on the sheet, fictional: with spaces at either
/// end, the presentation on two lines.
fn the_project_typed() -> Value {
    json!({
        "presentation": "  Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi. ",
        "activity": "salon de th\u{E9} et p\u{E2}tisserie ",
        "place": " un local de 40 m\u{B2} en centre-ville, exemple",
        "opening": "f\u{E9}vrier 2027",
        "status": "entreprise individuelle, micro-entreprise",
    })
}

/// The project of the export sheet, as kept once typed, with what the dossier writes without the
/// activity and the opening: the four sales of the set, its first month open.
fn the_project_kept() -> Value {
    json!({
        "presentation": "Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi.",
        "activity": "salon de th\u{E9} et p\u{E2}tisserie",
        "activityByDefault": THE_SALES,
        "place": "un local de 40 m\u{B2} en centre-ville, exemple",
        "opening": "f\u{E9}vrier 2027",
        "openingByDefault": "f\u{E9}vrier 2027",
        "status": "entreprise individuelle, micro-entreprise",
    })
}

/// The four sales of the set, in their order, as the dossier names its activity without one.
const THE_SALES: &str =
    "salon de th\u{E9}, march\u{E9} du samedi, brunch du dimanche, go\u{FB}ters d'entreprise";

/// The example data with its forecast, the journal read at noon of the set's today.
async fn the_forecast_and_its_journal() -> (ForecastStation, Journal) {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let journal = Journal::on(
        &station.database,
        station.station,
        Arc::new(FixedStationTime::at(
            time(forecast_support::in_memory::NOON),
            1,
        )),
    );
    (station, journal)
}

/// The changes Activité shows on the journal, the latest first.
async fn changes_of(journal: &Journal) -> Vec<ShownJournalChange> {
    let ports = journal.ports().await.expect("the ports");
    let page = list_shown_changes_inner(&ports, support::arguments(json!({})))
        .await
        .expect("the page");
    page.days.into_iter().flat_map(|day| day.changes).collect()
}

/// The project of the export sheet as the application reads it.
async fn the_project_on_the_sheet(station: &ForecastStation) -> Value {
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| as_json(read_forecast_export_inner(&ports).await)
    )
    .expect("the export sheet read")["project"]
        .clone()
}

/// Step 1: before anything is typed, the sheet holds no presentation and no fact, and says what
/// the dossier writes without the activity and the opening; typed, each is kept without the
/// spaces at either end, the lines of the presentation kept; a fact given empty is taken away.
/// The same on SQLite and in memory.
#[tokio::test]
async fn step_1_the_presentation_and_the_four_facts_are_kept_and_read_on_the_sheet() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let (before, typed, emptied) = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let before = as_json(read_forecast_export_inner(&ports).await);
        as_json(change_forecast_inner(&ports, given(the_project_typed())).await)
            .expect("the project typed");
        let typed = as_json(read_forecast_export_inner(&ports).await);
        as_json(change_forecast_inner(&ports, given(json!({"opening": " "}))).await)
            .expect("the opening emptied");
        let emptied = as_json(read_forecast_export_inner(&ports).await);
        (before, typed, emptied)
    }));

    assert_eq!(
        before.expect("the sheet read")["project"],
        json!({
            "presentation": null,
            "activity": null,
            "activityByDefault": THE_SALES,
            "place": null,
            "opening": null,
            "openingByDefault": "f\u{E9}vrier 2027",
            "status": null,
        })
    );
    assert_eq!(
        typed.expect("the sheet read")["project"],
        the_project_kept()
    );
    let mut without_the_opening = the_project_kept();
    without_the_opening["opening"] = Value::Null;
    assert_eq!(
        emptied.expect("the sheet read")["project"],
        without_the_opening
    );
}

/// Step 1: the project typed, Activité says the change of the forecast with each fact, and its
/// undo takes them away.
#[tokio::test]
async fn step_1_activite_says_the_facts_typed_and_their_undo_takes_them_away() {
    let (station, journal) = the_forecast_and_its_journal().await;
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            change_forecast_inner(&ports, given(the_project_typed()))
                .await
                .expect("the project typed");
        }
    );

    let typed = changes_of(&journal).await.remove(0);

    assert_eq!(
        (typed.said, typed.action),
        (JournalSaid::Forecast, JournalAction::Changed)
    );
    let detail = typed.detail_shown.clone().unwrap_or_default();
    for said in [
        "Activit\u{E9}",
        "salon de th\u{E9} et p\u{E2}tisserie",
        "Lieu",
        "Ouverture",
        "f\u{E9}vrier 2027",
        "Statut",
    ] {
        assert!(detail.contains(said), "{said} in {detail}");
    }

    let write: Uuid = typed.write.parse().expect("a UUID");
    let journal_ports = journal.ports().await.expect("the ports");
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            undo_write_inner(&journal_ports, ports.unit, ports.actor, write)
                .await
                .expect("the project undone");
        }
    );

    let project = the_project_on_the_sheet(&station).await;
    for field in ["presentation", "activity", "place", "opening", "status"] {
        assert_eq!(project[field], Value::Null, "{field}");
    }
}

// ---------- the dossier read back ----------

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

/// The pages of the dossier with every page checked.
const PAGES: usize = 13;

/// The footer of every page but the cover, on the set's today.
const FOOTER: &str = "\u{C9}tabli le 30 nov. 2026, sc\u{E9}nario de base, sans TVA";

/// The pages chosen with the base, "Prudent" and "Ambitieux", as the sheet opens.
fn the_choice(pages: &[ForecastPageKey]) -> ForecastDossierChoice {
    ForecastDossierChoice {
        pages: pages.to_vec(),
        scenarios: vec![
            None,
            Some(forecast_id::scenario(1).to_string()),
            Some(forecast_id::scenario(2).to_string()),
        ],
    }
}

/// The dossier of the pages chosen, written on SQLite as the application composes it, and the
/// name the save dialog offers.
async fn the_dossier(station: &ForecastStation, pages: &[ForecastPageKey]) -> (Vec<u8>, String) {
    let choice = the_choice(pages);
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| forecast_dossier_inner(&ports, &choice).await
    )
    .expect("the dossier written")
}

/// The dossier of every page written in memory.
async fn the_dossier_in_memory(station: &InMemoryStation) -> Vec<u8> {
    let ports = station.ports();
    forecast_dossier_inner(&ports, &the_choice(&EVERY_PAGE))
        .await
        .expect("the dossier written")
        .0
}

/// A text as a test compares it: every space, the narrow ones among them, as one space.
fn normalized(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{A0}' || c == '\u{202F}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The dossier read back: the size of each page in millimetres, its text, and the colours every
/// content of the document is drawn in.
struct ReadBack {
    sizes: Vec<(f64, f64)>,
    texts: Vec<String>,
    colours: Vec<[f64; 3]>,
}

impl ReadBack {
    fn page(&self, number: usize) -> &str {
        &self.texts[number - 1]
    }
}

fn read_back(bytes: &[u8]) -> ReadBack {
    let document = Document::load_mem(bytes).expect("a PDF a reader opens");
    let pages: Vec<(u32, lopdf::ObjectId)> = document.get_pages().into_iter().collect();
    let sizes = (pages.iter())
        .map(|(_, page)| {
            let media_box = document
                .get_dictionary(*page)
                .and_then(|page| page.get(b"MediaBox"))
                .and_then(Object::as_array)
                .expect("a page with its media box");
            let points = |at: usize| f64::from(media_box[at].as_float().expect("a number"));
            let mm = |points: f64| (points * 25.4 / 72.0).round();
            (mm(points(2) - points(0)), mm(points(3) - points(1)))
        })
        .collect();
    let texts = (pages.iter())
        .map(|(number, _)| normalized(&document.extract_text(&[*number]).expect("the text")))
        .collect();
    let mut colours = Vec::new();
    for object in document.objects.values() {
        let Object::Stream(stream) = object else {
            continue;
        };
        let subtype = stream.dict.get(b"Subtype").and_then(Object::as_name).ok();
        let is_drawn = match subtype {
            Some(name) => name == b"Form",
            None => stream.dict.get(b"Length1").is_err() && stream.dict.get(b"N").is_err(),
        };
        if !is_drawn {
            continue;
        }
        let content = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        let text = String::from_utf8_lossy(&content);
        let tokens: Vec<&str> = text.split_whitespace().collect();
        for (at, token) in tokens.iter().enumerate() {
            if at >= 3 && ["scn", "SCN", "rg", "RG", "sc", "SC"].contains(token) {
                let channel = |back: usize| tokens[at - back].parse::<f64>().ok();
                if let (Some(r), Some(g), Some(b)) = (channel(3), channel(2), channel(1)) {
                    colours.push([r, g, b]);
                }
            }
        }
    }
    ReadBack {
        sizes,
        texts,
        colours,
    }
}

/// The venue's plum, `#5b2350`, as a PDF writes it.
fn is_plum(colour: &[f64; 3]) -> bool {
    let plum = [0x5b, 0x23, 0x50].map(|channel| f64::from(channel) / 255.0);
    (colour.iter().zip(plum)).all(|(one, other)| (one - other).abs() < 0.01)
}

/// A colour whose green leads: none is drawn.
fn is_green(colour: &[f64; 3]) -> bool {
    let [r, g, b] = *colour;
    g > r + 0.05 && g > b + 0.05
}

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

// ---------- AC1 ----------

/// AC1: every page chosen, the dossier holds its pages in A4 landscape, each but the cover with the
/// head, its title and the footer with its number out of all; the cover says the venue, the years
/// and the figures of the example as the screens write them, and names every part.
#[tokio::test]
async fn ac1_the_pages_their_frame_and_the_figures_of_the_cover() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    assert_eq!(dossier.sizes, vec![(297.0, 210.0); PAGES]);
    let titles = [
        "02 Le projet",
        "03 Les ventes",
        "04 Les ventes, mois par mois",
        "05 Les hypoth\u{E8}ses, les ventes",
        "06 Les hypoth\u{E8}ses, le calendrier et les charges",
        "07 Les charges",
        "08 Compte de r\u{E9}sultat et seuil",
        "09 Plan de tr\u{E9}sorerie 2027",
        "10 Le compte en fin de mois",
        "11 Tr\u{E9}sorerie 2028 et 2029",
        "12 Financement",
        "13 Sc\u{E9}narios et sensibilit\u{E9}",
    ];
    for (at, title) in titles.iter().enumerate() {
        let number = at + 2;
        let page = dossier.page(number);
        for said in [
            "P\u{E2}tisserie exemple",
            "Dossier pr\u{E9}visionnel 2027 \u{E0} 2029",
            title,
            FOOTER,
            &format!("{number} sur {PAGES}"),
        ] {
            assert!(page.contains(said), "page {number} says {said}: {page}");
        }
    }
    for number in [3, 4, 5, 6, 7] {
        let page = dossier.page(number);
        let lead = match number {
            3 => {
                "Salon de th\u{E9} fait 55 % du chiffre d'affaires ; 7 % des ventes sont mesur\u{E9}es sur l'an pass\u{E9}."
            }
            4 => {
                "45 111 \u{20AC} de marge sur 54 614 \u{20AC} de ventes, soit 83 % ; mai \u{E0} septembre font 56 % de l'ann\u{E9}e."
            }
            5 => {
                "Chaque chiffre dit d'o\u{F9} il vient : 1 vente mesur\u{E9}e, 1 vente d'apr\u{E8}s un sondage, 2 ventes estim\u{E9}es."
            }
            6 => {
                "251 jours ouverts sur l'ann\u{E9}e ; cotisations \u{E0} 13 % du chiffre d'affaires et 1 800 \u{20AC} de r\u{E9}mun\u{E9}ration vis\u{E9}e par mois."
            }
            _ => "1 080 \u{20AC} de charges chaque mois, dont 3 sur 5 sur devis ou contrat.",
        };
        assert!(
            page.contains(lead),
            "page {number} opens with {lead}: {page}"
        );
    }

    let cover = dossier.page(1);
    for said in [
        "DOSSIER PR\u{C9}VISIONNEL",
        "P\u{E2}tisserie exemple",
        "2027 \u{E0} 2029",
        "\u{C9}tabli le 30 nov. 2026",
        "Chiffre d'affaires 2027 54 614 \u{20AC} 4 ventes, 251 jours ouverts",
        "R\u{E9}mun\u{E9}ration, par mois 1 517 \u{20AC} apr\u{E8}s cotisations, 1 800 \u{20AC} vis\u{E9}s",
        "Besoins au d\u{E9}part 14 150 \u{20AC} apport 8 000 \u{20AC}, pr\u{EA}ts 14 000 \u{20AC}",
        "Tr\u{E9}sorerie au plus bas 5 754 \u{20AC} fin mars 2027",
        "7 % des ventes mesur\u{E9}es sur l'an pass\u{E9}",
        "81 % des d\u{E9}penses sur devis ou contrat",
        "28 459 \u{20AC} de seuil de rentabilit\u{E9}, 59 493 \u{20AC} avec la r\u{E9}mun\u{E9}ration vis\u{E9}e",
        "Chiffre d'affaires 54 614 58 983 61 932",
        "Sommaire : le projet, les ventes, les hypoth\u{E8}ses, les charges, le compte de r\u{E9}sultat, la tr\u{E9}sorerie, le financement, les sc\u{E9}narios.",
    ] {
        assert!(cover.contains(said), "the cover says {said}: {cover}");
    }
    assert!(!cover.contains(FOOTER), "the cover has no footer: {cover}");
}

// ---------- AC2 ----------

/// AC2: the dossier speaks of the venue in the third person and does not name the application;
/// "Le projet" holds the presentation and the four facts typed; the sales say each sale's turnover
/// and what it keeps, as Synthèse writes them, and the months as L'année writes them.
#[tokio::test]
async fn ac2_the_third_person_the_project_typed_and_the_figures_of_the_screens() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (summary, year) = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            change_forecast_inner(&ports, given(the_project_typed()))
                .await
                .expect("the project typed");
            (
                read_forecast_summary_inner(&ports, None)
                    .await
                    .expect("Synth\u{E8}se read"),
                read_forecast_year_inner(&ports, None)
                    .await
                    .expect("L'ann\u{E9}e read"),
            )
        }
    );
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    for (at, page) in dossier.texts.iter().enumerate() {
        // "Comptoir et rangements" is an investment of the set, a counter, not the application.
        let words: Vec<String> = (page.replace("Comptoir et rangements", ""))
            .split(|c: char| !c.is_alphabetic())
            .map(str::to_lowercase)
            .collect();
        for word in ["tu", "ton", "ta", "tes", "comptoir"] {
            assert!(
                !words.iter().any(|one| one == word),
                "page {} says {word}: {page}",
                at + 1
            );
        }
    }

    // A line broken after a hyphen extracts as "micro- entreprise": joined back.
    let project = dossier.page(2).replace("- ", "-");
    for said in [
        "Un salon de th\u{E9} de quartier, exemple.",
        "Un march\u{E9} le samedi.",
        "Activit\u{E9} salon de th\u{E9} et p\u{E2}tisserie",
        "Lieu un local de 40 m\u{B2} en centre-ville, exemple",
        "Ouverture f\u{E9}vrier 2027",
        "Statut entreprise individuelle, micro-entreprise",
        "TVA franchise en base, sans TVA",
        "Jours ouverts 251 par an, janvier ferm\u{E9}",
        "R\u{E9}mun\u{E9}ration vis\u{E9}e 1 800 \u{20AC} net par mois",
        "Le chiffre d'affaires de 2027, mois par mois",
    ] {
        assert!(project.contains(said), "Le projet says {said}: {project}");
    }

    let sales = dossier.page(3);
    for row in &summary.sales.rows {
        let turnover = normalized(row.turnover.trim_end_matches('\u{20AC}'));
        let said = format!("{} ", row.name);
        assert!(sales.contains(&said), "{said}: {sales}");
        assert!(sales.contains(turnover.trim()), "{turnover}: {sales}");
        assert!(
            sales.contains(&normalized(&row.margin_rate)),
            "{}: {sales}",
            row.margin_rate
        );
    }
    let months = dossier.page(4);
    let total = (year.table.rows.iter())
        .find(|row| row.total && row.label == "Chiffre d'affaires")
        .expect("the turnover of the months");
    let written: Vec<String> = total
        .cells
        .iter()
        .map(|cell| normalized(&cell.text))
        .collect();
    assert!(
        months.contains(&format!("Chiffre d'affaires {} 54 614", written.join(" "))),
        "{written:?}: {months}"
    );
    for said in [
        "29 908 \u{20AC}, dont 26 838 \u{20AC} de marge",
        "15 356 \u{20AC}, dont 10 079 \u{20AC} de marge",
    ] {
        assert!(months.contains(said), "{said}: {months}");
    }
    let charges = dossier.page(7);
    for said in [
        "Loyer 400 4 800 Contrat",
        "\u{C9}lectricit\u{E9} et eau 120 \u{E0} 240 180 2 160 \u{C0} estimer",
        "Total 1 080 13 620",
        "Loyer \u{E0} 450 \u{20AC} d\u{E8}s janv. 2029.",
        "Carte bancaire 1,75 %",
        "D\u{E9}p\u{F4}t de garantie 800",
    ] {
        assert!(charges.contains(said), "Les charges say {said}: {charges}");
    }
}

// ---------- AC3 ----------

/// AC3: the cover, the rule and the charts are the venue's plum and nothing is green; the venue
/// without a logo, every head shows the first letter of its name, and the dossier draws no image.
#[tokio::test]
async fn ac3_the_plum_of_the_venue_nothing_green_and_the_first_letter_without_a_logo() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(&on_sqlite, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    let plum = dossier
        .colours
        .iter()
        .filter(|colour| is_plum(colour))
        .count();
    assert!(
        plum >= 7,
        "the cover, the rules and the charts in plum: {plum}"
    );
    let green: Vec<_> = dossier
        .colours
        .iter()
        .filter(|colour| is_green(colour))
        .collect();
    assert!(green.is_empty(), "nothing green: {green:?}");
    assert_eq!(the_dossier_in_memory(&in_memory).await, bytes);

    let without = read_back(&the_dossier_in_memory(&in_memory.without_a_logo()).await);
    assert_eq!(without.texts.len(), PAGES);
    for number in 2..=PAGES {
        let page = without.page(number);
        assert!(
            page.contains("P P\u{E2}tisserie exemple") || page.starts_with("P "),
            "page {number} heads with its letter: {page}"
        );
    }
    assert!(without.page(1).starts_with("P "), "{}", without.page(1));
    assert!(without.colours.iter().any(is_plum));
    assert!(!without.colours.iter().any(is_green));
}

// ---------- AC4 ----------

/// AC4: "Le projet" and "Les charges" left out, the dossier holds two pages fewer, the others
/// renumbered.
#[tokio::test]
async fn ac4_the_pages_left_out_and_the_others_renumbered() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(
        &station,
        &[
            ForecastPageKey::Cover,
            ForecastPageKey::Sales,
            ForecastPageKey::Assumptions,
        ],
    )
    .await;
    let dossier = read_back(&bytes);

    assert_eq!(dossier.texts.len(), 5);
    for (number, title) in [
        (2, "02 Les ventes"),
        (3, "03 Les ventes, mois par mois"),
        (4, "04 Les hypoth\u{E8}ses, les ventes"),
        (5, "05 Les hypoth\u{E8}ses, le calendrier et les charges"),
    ] {
        let page = dossier.page(number);
        assert!(page.contains(title), "{title}: {page}");
        assert!(page.contains(&format!("{number} sur 5")), "{page}");
    }
    assert!(
        dossier
            .page(1)
            .contains("Sommaire : les ventes, les hypoth\u{E8}ses.")
    );
    let refused = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| as_json(forecast_dossier_inner(&ports, &the_choice(&[])).await)
    );
    assert_eq!(
        refused.expect_err("no page")["kind"],
        json!("invalid_input")
    );
}

/// AC4: with "Commandes de fêtes" added, the sheet says "Un coût manque" for the dossier, and the
/// cover and each page its sale reaches carry the note, the charges not. With its note, the page of
/// the scenarios no longer fits: its curve goes on to page 14 with the note (CPT-27.30).
#[tokio::test]
async fn ac4_a_cost_missing_is_said_on_the_cover_and_on_each_page_it_reaches() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let sheet = the_same(on_both!(on_sqlite, in_memory, |ports| {
        as_json(add_forecast_sale_inner(&ports, given(commandes_de_fetes())).await)
            .expect("the sale added");
        as_json(read_forecast_export_inner(&ports).await)
    }))
    .expect("the export sheet read");
    let callout = &sheet["incompleteInTheDossier"];
    assert_eq!(callout["title"], json!("Un co\u{FB}t manque"));
    assert!(
        (callout["text"].as_str().expect("a text")).contains(
            "Le dossier le dit en note de la couverture et de chaque chiffre qu'il touche."
        ),
        "{callout}"
    );
    assert_eq!(callout["missing"][0]["action"], json!("Donner un prix"));

    let (bytes, _) = the_dossier(&on_sqlite, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);
    let note = "Un co\u{FB}t manque : le co\u{FB}t de \u{AB} Commandes de f\u{EA}tes \u{BB} est compt\u{E9} sans";
    assert_eq!(dossier.texts.len(), 14);
    assert!(
        (dossier.page(14)).contains("14 Sc\u{E9}narios et sensibilit\u{E9} (suite)"),
        "{}",
        dossier.page(14)
    );
    for number in [1, 3, 4, 5, 8, 9, 10, 11, 12, 14] {
        let page = dossier.page(number);
        assert!(page.contains(note), "page {number}: {page}");
        assert!(page.contains("au plus"), "page {number}: {page}");
    }
    for number in [2, 6, 7] {
        assert!(
            !dossier.page(number).contains("Un co\u{FB}t manque"),
            "page {number}"
        );
    }
}

// ---------- AC5 ----------

/// The dialogs as a person would answer them: the save dialog gives `answer`.
struct DialogsStandIn {
    answer: Option<PathBuf>,
    asked: Mutex<Vec<(SavedFile, String)>>,
    said: Mutex<Vec<(SavedFile, ExportSaid)>>,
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

/// AC5: the save dialog offers "Dossier prévisionnel 2027, Pâtisserie exemple.pdf"; a folder
/// chosen, the dossier is written there and the dialog says it; cancelled, nothing is written; the
/// same forecast on the same day gives the same bytes.
#[tokio::test]
async fn ac5_the_dossier_is_written_where_the_save_dialog_says_the_same_bytes_each_time() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let folder = TempDir::new().expect("a folder");
    let name = "Dossier pr\u{E9}visionnel 2027, P\u{E2}tisserie exemple.pdf";
    let destination = folder.path().join(name);
    let dialogs = DialogsStandIn {
        answer: Some(destination.clone()),
        asked: Mutex::new(Vec::new()),
        said: Mutex::new(Vec::new()),
    };
    let choice = the_choice(&EVERY_PAGE);
    let outcome = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| export_forecast_dossier_inner(&ports, &dialogs, &choice).await
    )
    .expect("the export run");

    assert_eq!(
        outcome,
        ForecastExported::Written {
            file: destination.to_string_lossy().into_owned()
        }
    );
    assert_eq!(
        *dialogs.asked.lock().expect("asked"),
        [(THE_FORECAST_DOSSIER, name.to_string())]
    );
    assert_eq!(
        *dialogs.said.lock().expect("said"),
        [(
            THE_FORECAST_DOSSIER,
            ExportSaid::Done {
                destination: destination.clone()
            }
        )]
    );
    let written = std::fs::read(&destination).expect("the file written");
    assert_eq!(
        std::fs::read_dir(folder.path())
            .expect("the folder")
            .count(),
        1
    );
    let (again, suggested) = the_dossier(&station, &EVERY_PAGE).await;
    assert_eq!(suggested, name);
    assert_eq!(
        again, written,
        "the same bytes for the same forecast and day"
    );

    let cancelled = DialogsStandIn {
        answer: None,
        asked: Mutex::new(Vec::new()),
        said: Mutex::new(Vec::new()),
    };
    let outcome = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| export_forecast_dossier_inner(&ports, &cancelled, &choice).await
    )
    .expect("the export run");
    assert_eq!(outcome, ForecastExported::Cancelled);
    assert!(cancelled.said.lock().expect("said").is_empty());
}

// ---------- CPT-27.33 ----------

/// The cells of a row of a screen's table as the dossier writes them, one after the other.
fn written_row(row: &comptoir_lib::contract::FigureRow) -> String {
    (row.cells.iter())
        .map(|cell| normalized(cell.text.trim_end_matches('\u{20AC}')))
        .collect::<Vec<_>>()
        .join(" ")
}

/// CPT-27.33 AC1: page 8 gives the income statement over the three years, its result and its
/// self-financing capacity, then the break-even without pay and with the pay aimed for.
#[tokio::test]
async fn cpt_27_33_ac1_the_income_statement_and_the_break_even() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let page = read_back(&bytes).page(8).to_string();

    for said in [
        "08 Compte de r\u{E9}sultat et seuil",
        "1 517 \u{20AC} de r\u{E9}mun\u{E9}ration par mois la premi\u{E8}re ann\u{E9}e, 1 922 \u{20AC} la troisi\u{E8}me ; sans r\u{E9}mun\u{E9}ration, le seuil est atteint fin juillet.",
        "2027 2028 2029 Chiffre d'affaires 54 614 58 983 61 932",
        "Achats consomm\u{E9}s \u{2212} 6 198",
        "Cotisations de l'exploitant \u{2212} 7 100",
        "Exc\u{E9}dent brut d'exploitation 21 096",
        "R\u{E9}sultat de l'exercice 18 204 21 536 23 066",
        "Par mois 1 517 1 795 1 922",
        "Capacit\u{E9} d'autofinancement 20 757 24 089 25 620",
        "Seuil sans r\u{E9}mun\u{E9}ration 28 459 \u{20AC} atteint fin juillet 2027",
        "Seuil avec 1 800 \u{20AC} par mois 59 493 \u{20AC} il manque 4 880 \u{20AC}",
        "Taux de marge 69,6 % cotisations d\u{E9}duites",
    ] {
        assert!(page.contains(said), "page 8 says {said}: {page}");
    }
}

/// CPT-27.33 AC2: page 9 ends the months as Trésorerie writes them, from 6 770 to 8 453; page 10
/// says the lowest point, the highest and the year end of the curve.
#[tokio::test]
async fn cpt_27_33_ac2_the_cash_plan_and_the_curve_of_the_account() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let cash = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| read_forecast_cash_inner(&ports, None).await
    )
    .expect("Tr\u{E9}sorerie read");
    let ends = (cash.table.rows.iter())
        .find(|row| row.label == "Fin du mois")
        .map(written_row)
        .expect("the end of each month");
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    assert!(
        ends.starts_with("6 770 ") && ends.ends_with(" 8 453"),
        "{ends}"
    );
    let plan = dossier.page(9);
    for said in [
        "Le compte ne passe jamais sous z\u{E9}ro ; au plus bas, 5 754 \u{20AC} fin mars.",
        "janv. f\u{E9}vr. mars avr. mai juin juil. ao\u{FB}t sept. oct. nov. d\u{E9}c. Total",
        "D\u{E9}marrage 7 850",
        "Pr\u{E9}l\u{E8}vements \u{2013} \u{2212} 1 800",
        &format!("Fin du mois {ends}"),
    ] {
        assert!(plan.contains(said), "page 9 says {said}: {plan}");
    }
    let curve = dossier.page(10);
    for said in [
        "10 Le compte en fin de mois",
        "De 5 754 \u{20AC} au plus bas \u{E0} 10 281 \u{20AC} au plus haut",
        &format!("0 {ends} janv."),
        "Au plus bas 5 754 \u{20AC} fin mars 2027",
        "Au plus haut 10 281 \u{20AC} fin septembre 2027",
        "En fin d'ann\u{E9}e 8 453 \u{20AC} apr\u{E8}s 19 800 \u{20AC} de pr\u{E9}l\u{E8}vements",
    ] {
        assert!(curve.contains(said), "page 10 says {said}: {curve}");
    }
}

/// The text of a page as it is drawn, run by run, each with the colour it is filled with; and the
/// dash of each line it strokes, as the lengths of its dashes and gaps.
struct Drawn {
    runs: Vec<([f64; 3], String)>,
    dashes: Vec<Vec<f64>>,
}

fn drawn(bytes: &[u8], number: u32) -> Drawn {
    let document = Document::load_mem(bytes).expect("a PDF a reader opens");
    let page = document.get_pages()[&number];
    let encodings: BTreeMap<Vec<u8>, Encoding> = (document.get_page_fonts(page))
        .expect("the fonts of the page")
        .into_iter()
        .filter_map(|(name, font)| Some((name, font.get_font_encoding(&document).ok()?)))
        .collect();
    let content = document
        .get_and_decode_page_content(page)
        .expect("the content of the page");
    let (mut fill, mut saved) = ([0.0; 3], Vec::new());
    let mut encoding = None;
    let (mut runs, mut dashes) = (Vec::new(), Vec::new());
    for operation in &content.operations {
        let operands = &operation.operands;
        match operation.operator.as_str() {
            "q" => saved.push(fill),
            "Q" => fill = saved.pop().unwrap_or(fill),
            "rg" | "sc" | "scn" if operands.len() == 3 => {
                let channel = |at: usize| operands[at].as_float_f64().unwrap_or(0.0);
                fill = [channel(0), channel(1), channel(2)];
            }
            "Tf" => {
                encoding = (operands.first())
                    .and_then(|name| name.as_name().ok())
                    .and_then(|name| encodings.get(name));
            }
            "Tj" | "TJ" => {
                let Some(encoding) = encoding else { continue };
                let mut text = String::new();
                let mut add = |object: &Object| {
                    if let Object::String(bytes, _) = object {
                        text.push_str(&Document::decode_text(encoding, bytes).unwrap_or_default());
                    }
                };
                for operand in operands {
                    match operand {
                        Object::Array(items) => items.iter().for_each(&mut add),
                        other => add(other),
                    }
                }
                runs.push((fill, normalized(&text)));
            }
            "d" => {
                if let Some(Object::Array(lengths)) = operands.first() {
                    dashes.push(
                        (lengths.iter())
                            .filter_map(|length| length.as_float_f64().ok())
                            .collect(),
                    );
                }
            }
            _ => {}
        }
    }
    Drawn { runs, dashes }
}

/// The red of a figure of trouble, `#b3261e`, as a PDF writes it.
fn is_red(colour: &[f64; 3]) -> bool {
    let red = [0xb3, 0x26, 0x1e].map(|channel| f64::from(channel) / 255.0);
    (colour.iter().zip(red)).all(|(one, other)| (one - other).abs() < 0.01)
}

/// CPT-27.33 AC1: pages 8 to 13 are the six of this ticket, in the order of the mockups, every one
/// carrying the note of a cost missing when one is (in `ac4_a_cost_missing_is_said_…`); page 12
/// gives the plan of financing, the terms of each loan and the investments.
#[tokio::test]
async fn cpt_27_33_ac1_the_last_pages_in_their_order_and_the_financing() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    for (number, title) in [
        (8, "08 Compte de r\u{E9}sultat et seuil"),
        (9, "09 Plan de tr\u{E9}sorerie 2027"),
        (10, "10 Le compte en fin de mois"),
        (11, "11 Tr\u{E9}sorerie 2028 et 2029"),
        (12, "12 Financement"),
        (13, "13 Sc\u{E9}narios et sensibilit\u{E9}"),
    ] {
        let page = dossier.page(number);
        assert!(page.contains(title), "page {number} is {title}: {page}");
    }
    let financing = dossier.page(12);
    for said in [
        "14 150 \u{20AC} de besoins au d\u{E9}part, couverts par 8 000 \u{20AC} d'apport et 14 000 \u{20AC} de pr\u{EA}ts, puis 1 500 \u{20AC} d'aide.",
        "Plan de financement 2027 2028 2029 Investissements",
        "Capacit\u{E9} d'autofinancement 20 757 24 089 25 620",
        "Tr\u{E9}sorerie en fin d'ann\u{E9}e 8 453 8 030 9 060",
        "Investissements Retenu Amorti",
    ] {
        assert!(financing.contains(said), "page 12 says {said}: {financing}");
    }
}

/// CPT-27.33 AC2: page 11 gives the years after the first in brief, ending at 8 030 € and
/// 9 060 €, and no page of the six speaks to the person nor names the application.
#[tokio::test]
async fn cpt_27_33_ac2_the_following_years_and_the_third_person() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    let years = dossier.page(11);
    for said in [
        "8 030 \u{20AC} sur le compte fin 2028, 9 060 \u{20AC} fin 2029",
        "2028 janv.",
        "2029 janv.",
        "Encaissements",
        "D\u{E9}caissements",
        "Le d\u{E9}tail de chaque ligne, mois par mois, est dans le classeur Excel, une feuille par ann\u{E9}e.",
    ] {
        assert!(years.contains(said), "page 11 says {said}: {years}");
    }
    let ends: Vec<&str> = years.split("Fin du mois ").skip(1).collect();
    assert_eq!(ends.len(), 2, "{years}");
    assert!(ends[0].contains(" 8 030"), "{years}");
    assert!(ends[1].contains(" 9 060"), "{years}");
    for number in 8..=13 {
        let page = dossier.page(number);
        // "Comptoir et rangements" is an investment of the set, a counter, not the application.
        let words: Vec<String> = (page.replace("Comptoir et rangements", ""))
            .split(|c: char| !c.is_alphabetic())
            .map(str::to_lowercase)
            .collect();
        for word in ["tu", "ton", "ta", "tes", "comptoir"] {
            assert!(
                !words.iter().any(|one| one == word),
                "page {number} says {word}"
            );
        }
    }
}

/// CPT-27.33 AC3: with "Prudent" and "Ambitieux" chosen, the page of the scenarios holds a column
/// each beside the base, the base's line solid, "Prudent" dashed and "Ambitieux" dotted, the
/// figures of each month in a row a line under the curve as Trésorerie writes them in each, and
/// the sensitivity with the base and the sales at 80, 90, 110 and 120 %.
#[tokio::test]
async fn cpt_27_33_ac3_the_scenarios_their_lines_and_the_sensitivity() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let mut ends = Vec::new();
    for scenario in [
        None,
        Some(forecast_id::scenario(1)),
        Some(forecast_id::scenario(2)),
    ] {
        let cash = comptoir_lib::forecast_ports!(
            station.purchasing,
            station.recipes,
            station.venue,
            station.forecast,
            |ports| read_forecast_cash_inner(&ports, scenario).await
        )
        .expect("Tr\u{E9}sorerie read");
        ends.push(
            (cash.table.rows.iter())
                .find(|row| row.label == "Fin du mois")
                .map(written_row)
                .expect("the end of each month"),
        );
    }
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let page = read_back(&bytes).page(13).to_string();

    for said in [
        "La base et les sc\u{E9}narios Base Prudent Ambitieux Chiffre d'affaires 54 614",
        "R\u{E9}mun\u{E9}ration par mois 1 517",
        "Prudent : toutes les ventes \u{E0} 80 %, go\u{FB}ters d'entreprise \u{E0} 3 000 \u{20AC}.",
        "Ambitieux : toutes les ventes \u{E0} 115 %.",
        "Si les ventes varient Ventes Chiffre d'affaires R\u{E9}mun\u{E9}ration par mois Tr\u{E9}sorerie au plus bas",
        "Clients, volumes, participants et montants varient ensemble ; les charges restent les m\u{EA}mes.",
        "Le compte en fin de mois, sc\u{E9}nario par sc\u{E9}nario",
        &format!("Base {}", ends[0]),
        &format!("Prudent {}", ends[1]),
        &format!("Ambitieux {}", ends[2]),
    ] {
        assert!(page.contains(said), "page 13 says {said}: {page}");
    }
    for (label, pay) in [
        ("\u{2212} 20 %", "883"),
        ("\u{2212} 10 %", "1 200"),
        ("+ 10 %", "1 834"),
        ("+ 20 %", "2 151"),
    ] {
        let row = page.split(&format!("{label} ")).nth(1).expect("the row");
        let figures = row.split(" %").next().unwrap_or_default();
        assert!(
            figures.contains(&format!(" {pay} ")),
            "{label} gives {pay} a month: {figures}"
        );
    }
    assert!(page.contains("Base 54 614 1 517 5 754"), "{page}");

    let lines = drawn(&bytes, 13).dashes;
    let is = |dash: &Vec<f64>, dashes: f64, gaps: f64| {
        dash.len() == 2 && ((dash[0] / dash[1]) - dashes / gaps).abs() < 0.01
    };
    assert!(
        lines.iter().any(|dash| is(dash, 7.0, 5.0)),
        "Prudent dashed: {lines:?}"
    );
    assert!(
        lines.iter().any(|dash| is(dash, 2.0, 4.0)),
        "Ambitieux dotted: {lines:?}"
    );
    assert!(
        !lines.iter().any(|dash| dash.len() == 4),
        "no fourth line, no dash and dot: {lines:?}"
    );
}

/// CPT-27.33 AC4: with a pay of 3 000 € a month, the cash goes under zero: each figure of the cash
/// under zero is red with its minus sign, each charge black with its own, and nothing is green.
#[tokio::test]
async fn cpt_27_33_ac4_the_cash_under_zero_in_red_the_charges_black_nothing_green() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            change_forecast_inner(&ports, given(json!({ "netPayAimedFor": "3000" })))
                .await
                .expect("the pay changed");
        }
    );
    let (bytes, _) = the_dossier(&station, &EVERY_PAGE).await;
    let dossier = read_back(&bytes);

    assert!(
        dossier
            .page(9)
            .contains("Le compte passe sous z\u{E9}ro fin"),
        "{}",
        dossier.page(9)
    );
    for number in 8..=13 {
        let runs = drawn(&bytes, u32::try_from(number).expect("a page")).runs;
        let red: Vec<&String> = (runs.iter())
            .filter(|(colour, _)| is_red(colour))
            .map(|(_, text)| text)
            .collect();
        for text in &red {
            assert!(text.starts_with('\u{2212}'), "page {number}: red {text}");
        }
        if [9, 10, 11, 13].contains(&number) {
            assert!(
                !red.is_empty(),
                "page {number} has the cash under zero in red"
            );
        }
        if number == 9 {
            assert!(
                (runs.iter()).any(|(colour, text)| {
                    !is_red(colour) && text.starts_with("\u{2212} 1 080")
                }),
                "the charges paid black: {runs:?}"
            );
        }
    }
    let read = read_back(&bytes);
    let green: Vec<_> = read
        .colours
        .iter()
        .filter(|colour| is_green(colour))
        .collect();
    assert!(green.is_empty(), "nothing green: {green:?}");
}
