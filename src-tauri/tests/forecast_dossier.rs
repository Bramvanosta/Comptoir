//! The PDF dossier of the forecast (CPT-27.16) on the example data of a fictional tea room, its
//! venue made not subject to VAT as the reference cases read it. Step 1: what the dossier says of
//! the project, the presentation and the four facts typed on the tab "Dossier PDF" of the export
//! sheet, kept with the forecast, read on the sheet with what the dossier writes without them,
//! said on Activité and undone, the same on SQLite and in memory.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{
    change_forecast_inner, list_shown_changes_inner, read_forecast_export_inner, undo_write_inner,
};
use comptoir_lib::contract::{JournalAction, JournalSaid, ShownJournalChange};
use comptoir_lib::example_data::LoadOptions;
use comptoir_lib::journal::Journal;
use forecast_support::ForecastStation;
use forecast_support::in_memory::{as_json, given, on_both, the_same, the_two_stations};
use serde_json::{Value, json};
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
