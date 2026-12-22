//! The operations of the undo of a write (CPT-16.9), `read_write_to_undo_inner` and
//! `undo_write_inner`, on the example data set on SQLite, composed as the application composes
//! them: a write read to undo, with what its undo brings back, said, and the recipes whose cost it
//! changes, then undone. The words are those of the mockups `Activite-annuler`, `Activite-annule`
//! and `Activite-plus-annulable`. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use std::sync::Arc;

use comptoir_example_data::forecast_id;
use comptoir_forecast::{ChargeId, DeletedForecastObject, FinancingId};
use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{
    add_scenario_change_inner, change_investment_inner, create_scenario_inner, delete_aid_inner,
    delete_scenario_inner, read_financing_inner, read_investment_inner,
};
use comptoir_lib::commands::{
    delete_forecast_charge_inner, list_shown_changes_inner, read_forecast_charge_inner,
    remove_charge_change_inner, undo_forecast_deletion_inner, undo_write_inner,
};
use comptoir_lib::contract::{
    ErrorDto, JournalAction, JournalSaid, ShownJournalChange, ShownValueOfAWrite, UndoReason,
    WholeObjectChange, WriteNotUndone,
};
use comptoir_lib::journal::Journal;
use serde_json::json;
use undo_support::UndoOnSqlite;
use uuid::Uuid;

/// A figure as the core writes it, its euro after a no-break space.
fn euros(figure: &str) -> String {
    format!("{figure}\u{A0}\u{20AC}")
}

/// CPT-16.9 AC1: the assistant's price of the butter read to undo, the sentence of the sheet, the
/// price before and after it, and the seven recipes that hold the butter with their cost per unit
/// now and after, as the reads of the full cost answer them.
#[tokio::test]
async fn cpt_16_9_ac1_the_assistants_price_read_to_undo_with_the_recipes_it_changes() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;
    let entries_before = set.database.recorded().await.len();

    let read = set.read_to_undo(write).await.expect("the write read");

    assert_eq!(read.write, write.to_string());
    assert_eq!(read.not_undone, None);
    assert_eq!(
        read.said.as_deref(),
        Some(
            format!(
                "Le prix de {} du 30 nov. est retir\u{E9} : {} redevient le prix actuel de Beurre doux 82 %. 7 recettes changent de co\u{FB}t.",
                euros("9,70"),
                euros("9,40")
            )
            .as_str()
        )
    );
    let [price] = read.objects.as_slice() else {
        panic!("one object: {:?}", read.objects);
    };
    assert_eq!(
        (price.said, price.action, price.names_shown.article.as_str()),
        (
            JournalSaid::PurchasePrice,
            JournalAction::Created,
            "Beurre doux 82 %"
        )
    );
    assert_eq!(price.names_shown.supplier, "Laiterie exemple");
    assert_eq!(
        price.values,
        vec![ShownValueOfAWrite {
            label: "Prix".to_string(),
            title: "Prix".to_string(),
            detail: Some("Laiterie exemple".to_string()),
            before: Some(euros("9,40")),
            after: Some(euros("9,70")),
            whole: None,
        }]
    );
    // CPT-16.13: its header and its row, as `Activite-annuler` draws them.
    assert_eq!(price.icon, None);
    assert_eq!(read.undoes, None);
    assert_eq!(read.icon.as_deref(), Some("beurre"));
    assert_eq!(read.title, "Beurre doux 82 %");
    assert!(
        read.subtitle
            .starts_with("Ajout\u{E9} par Assistant exemple aujourd'hui \u{E0} "),
        "{}",
        read.subtitle
    );
    assert_eq!(
        read.undone_shown,
        "Changement de Assistant exemple annul\u{E9}"
    );
    assert_eq!(read.recipes_shown, "7 recettes");
    let mut names: Vec<&str> = read
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        vec![
            "Cookie chocolat noisette",
            "Cr\u{E8}me citron",
            "Financier noisette",
            "Formule brunch",
            "Paris-brest individuel",
            "P\u{E2}te sucr\u{E9}e",
            "Tartelette citron meringu\u{E9}e",
        ]
    );
    let tart = read
        .recipes
        .iter()
        .find(|recipe| recipe.name == "Tartelette citron meringu\u{E9}e")
        .expect("the tart");
    assert_eq!(tart.after.as_deref(), Some(euros("3,74").as_str()));
    assert_eq!(tart.detail.as_deref(), Some("par pi\u{E8}ce"));
    // Its costs now as the full cost of each recipe reads them now.
    for recipe in &read.recipes {
        let now = set.cost_per_unit_of(&recipe.recipe_id).await;
        assert_eq!(recipe.now.as_deref(), Some(now.as_str()), "{}", recipe.name);
    }
    // Nothing is kept.
    assert_eq!(set.database.recorded().await.len(), entries_before);
}

/// CPT-16.9 AC2: the write undone, the latest change of the journal is the undo, by this
/// station, of a change of Beurre doux 82 %, and the assistant's change is marked undone by it.
#[tokio::test]
async fn cpt_16_9_ac2_the_write_undone_and_what_the_journal_says_of_it() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;

    set.undone(write).await.expect("the write undone");

    let changes = set.changes().await;
    let (undo, undone) = (&changes[0], &changes[1]);
    assert_eq!(
        serde_json::to_value(&undo.actor).expect("the actor")["nameShown"],
        "Ce poste"
    );
    assert_eq!(undo.undoes.as_deref(), Some(write.to_string().as_str()));
    assert_eq!(undo.names_shown.article, "Beurre doux 82 %");
    assert_eq!(undo.undone_by, None);
    assert_eq!(undone.write, write.to_string());
    assert_eq!(undone.undone_by.as_deref(), Some(undo.write.as_str()));
    assert_eq!(
        serde_json::to_value(&undone.actor).expect("the actor")["nameShown"],
        "Assistant exemple"
    );
    // The butter's current price is 9,40 € again: the tart costs 3,74 € a piece.
    let again = set.read_to_undo(write).await.expect("the write read again");
    assert_eq!(
        again.not_undone.map(|not| not.reason),
        Some(UndoReason::NothingToUndo)
    );
    assert_eq!(again.said, None);
}

/// CPT-16.9 AC3: the tart's Crème citron changed twice, the first change does not undo and says
/// at what time the second changed it.
#[tokio::test]
async fn cpt_16_9_ac3_a_change_changed_since_does_not_undo() {
    let set = UndoOnSqlite::new().await;
    let first = set.creme_citron_of_the_tart_at("650").await;
    set.creme_citron_of_the_tart_at("700").await;
    let second_time = set.changes().await[0].time.clone();

    let read = set.read_to_undo(first).await.expect("the write read");

    // CPT-16.13: its header and its row, as `Activite-plus-annulable` draws them.
    assert_eq!(read.title, "Tartelette citron meringu\u{E9}e");
    assert_eq!(read.icon.as_deref(), Some("tartelette"));
    assert!(
        read.subtitle
            .starts_with("Modifi\u{E9}e par ce poste aujourd'hui \u{E0} "),
        "{}",
        read.subtitle
    );
    assert_eq!(read.undone_shown, "Changement de ce poste annul\u{E9}");
    let row = &read.objects[0].values[0];
    assert_eq!(
        (row.title.as_str(), row.detail.as_deref()),
        ("Cr\u{E8}me citron", Some("quantit\u{E9}"))
    );
    assert!(read.objects[0].icon.is_some(), "{:?}", read.objects[0]);
    let not_undone = read.not_undone.expect("it does not undo");
    assert_eq!(not_undone.reason, UndoReason::ChangedSince);
    assert_eq!(
        not_undone.said,
        format!(
            "Cr\u{E8}me citron a chang\u{E9} depuis, \u{E0} {second_time}. Annule d'abord ce changement-l\u{E0}."
        )
    );
    assert_eq!(read.said, None);
    let [component] = read.objects.as_slice() else {
        panic!("one object: {:?}", read.objects);
    };
    assert_eq!(component.names_shown.component, "Cr\u{E8}me citron");
    assert_eq!(component.values.len(), 1, "{:?}", component.values);
    assert_eq!(
        (
            component.values[0].before.as_deref(),
            component.values[0].after.as_deref()
        ),
        (Some("600 g"), Some("650 g"))
    );
    // Its recipes, reached without a figure: the tart, and the formula that holds it.
    assert_eq!(read.recipes_shown, "2 recettes");
    let mut names: Vec<&str> = read
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["Formule brunch", "Tartelette citron meringu\u{E9}e"]
    );
    assert!(read.recipes.iter().all(|recipe| recipe.now.is_none()));
    // Undone, it is refused with the same reason.
    let refused = set.undone(first).await.expect_err("refused");
    assert!(
        matches!(
            refused,
            ErrorDto::WriteNotUndone {
                data: WriteNotUndone {
                    reason: UndoReason::ChangedSince,
                    ..
                },
                ..
            }
        ),
        "{refused:?}"
    );
}

/// Acceptance of 0.3.0-rc.2, CPT-34: Crème citron removed from the tart is one row, what it is with
/// its quantity, `Retiré` under it, rather than a row for its article and one for its quantity;
/// the undo that brings it back is one row too, `Ajouté`.
#[tokio::test]
async fn cpt_34_a_component_removed_or_added_is_one_row_with_its_quantity() {
    let set = UndoOnSqlite::new().await;
    let removal = set.creme_citron_removed_from_the_tart().await;

    let removed = set.read_to_undo(removal).await.expect("the removal read");
    set.undone(removal).await.expect("the removal undone");
    let undo = set.changes().await[0]
        .write
        .parse()
        .expect("the undo's write");
    let added = set.read_to_undo(undo).await.expect("the undo read");

    let row = |whole: WholeObjectChange, detail: &str| ShownValueOfAWrite {
        label: "Composant".to_string(),
        title: "Cr\u{E8}me citron, 600 g".to_string(),
        detail: Some(detail.to_string()),
        before: None,
        after: None,
        whole: Some(whole),
    };
    assert_eq!(
        (
            removed.objects[0].values.clone(),
            added.objects[0].values.clone()
        ),
        (
            vec![row(WholeObjectChange::Removed, "Retir\u{E9}")],
            vec![row(WholeObjectChange::Added, "Ajout\u{E9}")]
        )
    );
}

/// A write no journal holds is refused, `nothing_to_undo`.
#[tokio::test]
async fn an_unknown_write_is_refused() {
    let set = UndoOnSqlite::new().await;

    let refused = set
        .read_to_undo(uuid::Uuid::nil())
        .await
        .expect_err("refused");

    assert!(
        matches!(
            refused,
            ErrorDto::WriteNotUndone {
                data: WriteNotUndone {
                    reason: UndoReason::NothingToUndo,
                    ..
                },
                ..
            }
        ),
        "{refused:?}"
    );
}

/// CPT-16.9: a price corrected, which journals its amount alone, read to undo: its amount comes
/// back, and the seven recipes are costed.
#[tokio::test]
async fn a_price_corrected_read_to_undo_comes_back_to_its_amount_with_the_recipes_costed() {
    let set = UndoOnSqlite::new().await;
    let write = set.butters_price_corrected_to("9,60").await;

    let read = set.read_to_undo(write).await.expect("the write read");

    assert_eq!(
        read.said.as_deref(),
        Some(
            format!(
                "Le prix du 12 nov. revient \u{E0} {}. 7 recettes changent de co\u{FB}t.",
                euros("9,40")
            )
            .as_str()
        )
    );
    assert_eq!(read.recipes.len(), 7);
    assert!(
        read.recipes
            .iter()
            .all(|recipe| recipe.now.is_some() && recipe.after.is_some())
    );
    assert_eq!(
        read.objects[0].values,
        vec![ShownValueOfAWrite {
            label: "Prix".to_string(),
            title: "Prix".to_string(),
            detail: Some("Laiterie exemple".to_string()),
            before: Some(euros("9,40")),
            after: Some(euros("9,60")),
            whole: None,
        }]
    );
    assert!(
        read.subtitle.starts_with("Corrig\u{E9} par ce poste "),
        "{}",
        read.subtitle
    );
}

/// CPT-16.9: a price removed read to undo comes back as the current price, the seven recipes costed.
#[tokio::test]
async fn a_price_removed_read_to_undo_comes_back_as_the_current_price() {
    let set = UndoOnSqlite::new().await;
    let write = set.butters_price_removed().await;

    let read = set.read_to_undo(write).await.expect("the write read");

    assert_eq!(
        read.said.as_deref(),
        Some(
            format!(
                "Le prix de {} du 12 nov. revient : il redevient le prix actuel de Beurre doux 82 %. 7 recettes changent de co\u{FB}t.",
                euros("9,40")
            )
            .as_str()
        )
    );
    assert!(read.recipes.iter().all(|recipe| recipe.now.is_some()));
}

/// CPT-16.9: the only price of an offer read to undo leaves it without a unit price, which no
/// cost at another price can say: the recipes it reaches are named without a figure, and none is
/// said to change its cost.
#[tokio::test]
async fn the_only_price_of_an_offer_read_to_undo_names_the_recipes_without_a_figure() {
    let set = UndoOnSqlite::new().await;
    let farine = comptoir_example_data::offer_id::FARINE;
    set.price_removed(farine, "2026-11-03").await;
    let write = set.price_added(farine, "2026-11-30", "24,00").await;

    let read = set.read_to_undo(write).await.expect("the write read");

    let said = read.said.expect("it undoes");
    assert!(said.contains("n'a plus de prix actuel"), "{said}");
    assert!(said.ends_with("sont concern\u{E9}es."), "{said}");
    assert!(!read.recipes.is_empty());
    assert!(
        read.recipes
            .iter()
            .all(|recipe| recipe.now.is_none() && recipe.after.is_none()),
        "{:?}",
        read.recipes
    );
}

/// CPT-16.13: the write undone answers the write of its undo, which the journal names, and its
/// undo read to undo is an undo, said `Annulé`, whose own undo brings the price back.
#[tokio::test]
async fn cpt_16_13_the_undo_answers_its_write_which_reads_as_an_undo_and_brings_the_price_back() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;

    let undo = set.undo_of(write).await.expect("the write undone");

    let changes = set.changes().await;
    assert_eq!(undo.write, changes[0].write);
    let undo_id = uuid::Uuid::parse_str(&undo.write).expect("a write");
    let read = set.read_to_undo(undo_id).await.expect("the undo read");
    assert_eq!(read.undoes.as_deref(), Some(write.to_string().as_str()));
    assert_eq!(read.title, "Beurre doux 82 %");
    assert!(
        read.subtitle
            .starts_with("Annul\u{E9} par ce poste aujourd'hui \u{E0} "),
        "{}",
        read.subtitle
    );
    assert_eq!(read.not_undone, None);
    assert_eq!(
        (
            read.objects[0].values[0].before.as_deref(),
            read.objects[0].values[0].after.as_deref()
        ),
        (Some(euros("9,70").as_str()), Some(euros("9,40").as_str()))
    );
    // Brought back: the assistant's price stands again, undone by nothing.
    set.undone(undo_id).await.expect("the undo undone");
    let again = set.changes().await;
    let price = again
        .iter()
        .find(|change| change.write == write.to_string())
        .expect("the price");
    assert_eq!(price.undone_by, None);
}

/// CPT-16.9: a write an undo undid says it is undone already.
#[tokio::test]
async fn a_write_undone_already_says_so() {
    let set = UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;
    set.undone(write).await.expect("undone");

    let read = set.read_to_undo(write).await.expect("the write read");

    let not_undone = read.not_undone.expect("it does not undo");
    assert_eq!(not_undone.reason, UndoReason::NothingToUndo);
    assert_eq!(
        not_undone.said,
        "Ce changement est d\u{E9}j\u{E0} annul\u{E9}."
    );
}

/// CPT-16.9: a write no undo undid, what it did put back as it was outside the journal (an
/// example made by the test, a row written back), has nothing left to undo and says so.
#[tokio::test]
async fn a_write_whose_doing_is_no_longer_there_says_so() {
    let set = UndoOnSqlite::new().await;
    let pool = set.database.pool();
    let component = comptoir_example_data::component_id(5, 1).to_string();
    let (numerator, denominator): (String, String) = sqlx::query_as(
        "SELECT quantity_numerator, quantity_denominator FROM recipe_component WHERE id = ?",
    )
    .bind(&component)
    .fetch_one(pool)
    .await
    .expect("the quantity");
    let write = set.creme_citron_of_the_tart_at("650").await;
    sqlx::query(
        "UPDATE recipe_component SET quantity_numerator = ?, quantity_denominator = ? WHERE id = ?",
    )
    .bind(&numerator)
    .bind(&denominator)
    .bind(&component)
    .execute(pool)
    .await
    .expect("the quantity put back");

    let read = set.read_to_undo(write).await.expect("the write read");

    let not_undone = read.not_undone.expect("it does not undo");
    assert_eq!(not_undone.reason, UndoReason::NothingToUndo);
    assert_eq!(not_undone.said, "Ce qu'il a fait n'est plus l\u{E0}.");
}

/// The reason and the sentence of a refusal of `undo_write`.
fn refusal_of(refused: ErrorDto) -> (UndoReason, String) {
    match refused {
        ErrorDto::WriteNotUndone {
            data: WriteNotUndone { reason, said },
            ..
        } => (reason, said),
        other => panic!("not a write not undone: {other:?}"),
    }
}

/// CPT-16.9: `undo_write` refused because what the write did was put back as it was outside the
/// journal (an example made by the test, a row written back) says so, as the sheet does.
#[tokio::test]
async fn an_undo_whose_doing_is_no_longer_there_is_refused_saying_so() {
    let set = UndoOnSqlite::new().await;
    let pool = set.database.pool();
    let component = comptoir_example_data::component_id(5, 1).to_string();
    let (numerator, denominator): (String, String) = sqlx::query_as(
        "SELECT quantity_numerator, quantity_denominator FROM recipe_component WHERE id = ?",
    )
    .bind(&component)
    .fetch_one(pool)
    .await
    .expect("the quantity");
    let write = set.creme_citron_of_the_tart_at("650").await;
    sqlx::query(
        "UPDATE recipe_component SET quantity_numerator = ?, quantity_denominator = ? WHERE id = ?",
    )
    .bind(&numerator)
    .bind(&denominator)
    .bind(&component)
    .execute(pool)
    .await
    .expect("the quantity put back");

    let refused = set.undone(write).await.expect_err("refused");

    assert_eq!(
        refusal_of(refused),
        (
            UndoReason::NothingToUndo,
            "Ce qu'il a fait n'est plus l\u{E0}.".to_string()
        )
    );
}

/// CPT-16.9: `undo_write` refused `changed_since` names the later change and its time.
#[tokio::test]
async fn an_undo_changed_since_is_refused_naming_the_later_change() {
    let set = UndoOnSqlite::new().await;
    let first = set.creme_citron_of_the_tart_at("650").await;
    set.creme_citron_of_the_tart_at("700").await;
    let second_time = set.changes().await[0].time.clone();

    let refused = set.undone(first).await.expect_err("refused");

    assert_eq!(
        refusal_of(refused),
        (
            UndoReason::ChangedSince,
            format!(
                "Cr\u{E8}me citron a chang\u{E9} depuis, \u{E0} {second_time}. Annule d'abord ce changement-l\u{E0}."
            )
        )
    );
}

/// CPT-16.9: an identifier no write has is refused, read or undone, with a sentence of its own.
#[tokio::test]
async fn an_unknown_write_says_it_is_not_in_the_journal() {
    let set = UndoOnSqlite::new().await;
    let unknown = uuid::Uuid::nil();

    let read = set.read_to_undo(unknown).await.expect_err("refused");
    let undone = set.undone(unknown).await.expect_err("refused");

    let expected = (
        UndoReason::NothingToUndo,
        "Ce changement n'est pas dans le journal.".to_string(),
    );
    assert_eq!(refusal_of(read), expected);
    assert_eq!(refusal_of(undone), expected);
}

/// CPT-29.17 AC3: the recording of EX-2041 read to undo says the invoice back to review, the two
/// prices taken away and the article that goes; its undo read to undo, Rétablir, says them back.
#[tokio::test]
async fn cpt_29_17_ac3_the_undo_of_a_recording_says_its_prices_and_the_article_that_goes() {
    let set = undo_support::UndoOnSqlite::new().await;
    let write = set.ex_2041_recorded().await;

    let shown = set.read_to_undo(write).await.expect("the write read");

    assert_eq!(shown.title, "Facture EX-2041");
    assert!(
        shown
            .subtitle
            .starts_with("Enregistr\u{E9}e par ce poste aujourd'hui \u{E0} "),
        "{}",
        shown.subtitle
    );
    assert_eq!(shown.not_undone, None);
    let said = shown.said.expect("what comes back");
    assert!(
        said.starts_with(
            "La facture EX-2041 revient \u{E0} relire. 2 prix sont retir\u{E9}s : Beurre doux \
             82 % \u{E0} 9,60\u{A0}\u{20AC} du 28 nov. et Mascarpone 40 % \u{E0} \
             3,40\u{A0}\u{20AC} du 28 nov. L'article Mascarpone 40 % est supprim\u{E9}."
        ),
        "{said}"
    );

    let undone = set.undo_of(write).await.expect("the recording undone");
    let again = set
        .read_to_undo(undone.write.parse().expect("a UUID"))
        .await
        .expect("the undo read");
    let said = again.said.expect("what comes back");
    assert!(
        said.starts_with(
            "La facture EX-2041 est enregistr\u{E9}e \u{E0} nouveau. 2 prix reviennent : Beurre \
             doux 82 % \u{E0} 9,60\u{A0}\u{20AC} du 28 nov. et Mascarpone 40 % \u{E0} \
             3,40\u{A0}\u{20AC} du 28 nov. L'article Mascarpone 40 % revient."
        ),
        "{said}"
    );
}

/// CPT-29.17: the recording of an invoice without a number read to undo names it `sans numéro`,
/// as the banner does, in its title and its sentence.
#[tokio::test]
async fn cpt_29_17_the_undo_of_an_invoice_without_a_number_says_it_sans_numero() {
    let set = undo_support::UndoOnSqlite::new().await;
    let write = set.ex_2041_recorded_without_its_number().await;

    let shown = set.read_to_undo(write).await.expect("the write read");

    assert_eq!(shown.title, "Facture sans num\u{E9}ro");
    let said = shown.said.expect("what comes back");
    assert!(
        said.starts_with("La facture sans num\u{E9}ro revient \u{E0} relire."),
        "{said}"
    );
}

/// The example data with its forecast, its venue not subject to VAT, the journal read at noon of
/// the set's today (CPT-27.22).
async fn the_forecast_and_its_journal() -> (forecast_support::ForecastStation, Journal) {
    let options = comptoir_lib::example_data::LoadOptions {
        forecast: true,
        subject_to_vat: false,
    };
    let station = forecast_support::ForecastStation::loaded(options).await;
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

/// CPT-27.22 AC2: the rent's dated change removed, Activité says the rent changed by its name,
/// and its undo gives the change back under its identifier.
#[tokio::test]
async fn cpt_27_22_ac2_the_undo_of_activite_gives_the_rents_change_back() {
    let (station, journal) = the_forecast_and_its_journal().await;
    let rent = forecast_id::charge(1);
    let change = forecast_id::charge_change(1);
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            remove_charge_change_inner(&ports, rent, change)
                .await
                .expect("the change removed");
        }
    );
    let removal = changes_of(&journal).await.remove(0);
    let write: Uuid = removal.write.parse().expect("a UUID");

    let journal_ports = journal.ports().await.expect("the ports");
    let charge = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            undo_write_inner(&journal_ports, ports.unit, ports.actor, write)
                .await
                .expect("the removal undone");
            read_forecast_charge_inner(&ports, rent, None)
                .await
                .expect("the rent read")
        }
    );

    assert_eq!(
        (
            removal.said,
            removal.action,
            removal.names_shown.name.as_str()
        ),
        (JournalSaid::ForecastCharge, JournalAction::Changed, "Loyer")
    );
    let charge = support::json_of(charge);
    assert_eq!(
        charge["kind"]["changes"][0]["id"],
        json!(change.to_string()),
        "the change comes back under its identifier"
    );
    assert_eq!(
        charge["kind"]["changes"][0]["fromShown"],
        json!("janv. 2029")
    );
}

/// CPT-27.22 AC4: the rent deleted then brought back by its banner, Activité says its deletion by
/// its name, then the undo; the rent comes back with its change.
#[tokio::test]
async fn cpt_27_22_ac4_the_banner_brings_a_charge_back_and_activite_says_it() {
    let (station, journal) = the_forecast_and_its_journal().await;
    let rent = forecast_id::charge(1);
    let charge = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            delete_forecast_charge_inner(&ports, rent)
                .await
                .expect("the rent deleted");
            undo_forecast_deletion_inner(
                ports.unit,
                ports.actor,
                DeletedForecastObject::Charge(ChargeId::from(rent)),
            )
            .await
            .expect("its deletion undone");
            read_forecast_charge_inner(&ports, rent, None)
                .await
                .expect("the rent read")
        }
    );

    let said: Vec<(JournalSaid, JournalAction, String, bool)> = changes_of(&journal)
        .await
        .into_iter()
        .take(2)
        .map(|change| {
            (
                change.said,
                change.action,
                change.names_shown.name,
                change.undoes.is_some(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (
                JournalSaid::ForecastCharge,
                JournalAction::Created,
                "Loyer".to_string(),
                true
            ),
            (
                JournalSaid::ForecastCharge,
                JournalAction::Deleted,
                "Loyer".to_string(),
                false
            ),
        ]
    );
    assert_eq!(
        support::json_of(charge)["kind"]["changes"][0]["amountShown"],
        json!("450\u{A0}\u{20AC}")
    );
}

/// CPT-27.32 AC4: the coffee machine changed, Activité says the investment changed by its name,
/// and its undo gives the machine back as it was.
#[tokio::test]
async fn cpt_27_32_ac4_the_undo_of_activite_gives_an_investment_back_as_it_was() {
    let (station, journal) = the_forecast_and_its_journal().await;
    let machine = forecast_id::investment(3);
    let before = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            let before = read_investment_inner(&ports, machine, None)
                .await
                .expect("the machine read");
            let change =
                serde_json::from_value(json!({ "kept": "3000", "note": null })).expect("a change");
            change_investment_inner(&ports, machine, change)
                .await
                .expect("the machine changed");
            before
        }
    );
    let change = changes_of(&journal).await.remove(0);
    let write: Uuid = change.write.parse().expect("a UUID");

    let journal_ports = journal.ports().await.expect("the ports");
    let after = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            undo_write_inner(&journal_ports, ports.unit, ports.actor, write)
                .await
                .expect("the change undone");
            read_investment_inner(&ports, machine, None)
                .await
                .expect("the machine read")
        }
    );

    assert_eq!(
        (change.said, change.action, change.names_shown.name.as_str()),
        (
            JournalSaid::ForecastInvestment,
            JournalAction::Changed,
            "Machine \u{E0} caf\u{E9}, d'occasion"
        )
    );
    assert_eq!(after, before, "the machine comes back as it was");
}

/// CPT-27.32 AC4: the aid deleted then brought back by its banner, Activité says its deletion by
/// its name, then the undo; the aid comes back as it was.
#[tokio::test]
async fn cpt_27_32_ac4_the_banner_brings_an_aid_back_and_activite_says_it() {
    let (station, journal) = the_forecast_and_its_journal().await;
    let aid = forecast_id::aid(1);
    let (before, after) = comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            let before = read_financing_inner(&ports, None)
                .await
                .expect("the financing read");
            delete_aid_inner(&ports, aid)
                .await
                .expect("the aid deleted");
            undo_forecast_deletion_inner(
                ports.unit,
                ports.actor,
                DeletedForecastObject::Financing(FinancingId::from(aid)),
            )
            .await
            .expect("its deletion undone");
            let after = read_financing_inner(&ports, None)
                .await
                .expect("the financing read");
            (before, after)
        }
    );

    let said: Vec<(JournalSaid, JournalAction, String, bool)> = changes_of(&journal)
        .await
        .into_iter()
        .take(2)
        .map(|change| {
            (
                change.said,
                change.action,
                change.names_shown.name,
                change.undoes.is_some(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (
                JournalSaid::ForecastFinancing,
                JournalAction::Created,
                "Aide \u{E0} la cr\u{E9}ation".to_string(),
                true
            ),
            (
                JournalSaid::ForecastFinancing,
                JournalAction::Deleted,
                "Aide \u{E0} la cr\u{E9}ation".to_string(),
                false
            ),
        ]
    );
    assert_eq!(after, before, "the aid comes back as it was");
}

/// CPT-27.24 AC4: a new scenario "Sans marché" given the market's markets at 0, then deleted:
/// Activité says the scenario added, changed and deleted by its name.
#[tokio::test]
async fn cpt_27_24_ac4_activite_says_a_scenario_by_its_name() {
    let (station, journal) = the_forecast_and_its_journal().await;
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            let created = create_scenario_inner(&ports, "Sans march\u{E9}".to_string())
                .await
                .expect("the scenario created");
            let id: Uuid = created.id.parse().expect("a UUID");
            let no_market = serde_json::from_value(json!({
                "of": "sale",
                "saleId": forecast_id::sale(2),
                "value": { "of": "markets", "months": vec!["0"; 12] },
            }))
            .expect("a change");
            add_scenario_change_inner(&ports, id, no_market)
                .await
                .expect("the change added");
            delete_scenario_inner(&ports, id)
                .await
                .expect("the scenario deleted");
        }
    );

    let said: Vec<(JournalSaid, JournalAction, String)> = changes_of(&journal)
        .await
        .into_iter()
        .take(3)
        .map(|change| (change.said, change.action, change.names_shown.name))
        .collect();
    let named = |action| {
        (
            JournalSaid::ForecastScenario,
            action,
            "Sans march\u{E9}".to_string(),
        )
    };
    assert_eq!(
        said,
        [
            named(JournalAction::Deleted),
            named(JournalAction::Changed),
            named(JournalAction::Created),
        ]
    );
}
