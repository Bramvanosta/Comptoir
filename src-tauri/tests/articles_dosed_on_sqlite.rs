//! The unit an article is dosed in changed on SQLite (CPT-6), composed by the app crate across
//! Purchasing, Recipes and Profitability in one write unit, its preview as the sheet "Doser … en …"
//! shows it, Activité's line, and its undo (`undo_write`), on the example data set loaded as the
//! application loads it. Every name and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod moves_support;

use comptoir_example_data::{article_id, offer_id};
use comptoir_journal::{UndoOutcome, WriteId};
use comptoir_lib::commands::change_article_inner;
use comptoir_lib::contract::{DoseRowFate, ErrorDto};
use comptoir_lib::undo::UndoWriteOutcome;
use moves_support::MovesOnSqlite;
use serde_json::{Value, json};
use support::arguments;
use uuid::Uuid;

/// The unit of an article as SQLite keeps it.
async fn unit_of(set: &MovesOnSqlite, article: Uuid) -> String {
    let statement = "SELECT unit FROM article WHERE id = ?";
    set.texts(statement, &[article.to_string()]).await.remove(0)
}

/// The pack of an offer as SQLite keeps it: its size and its unit.
async fn pack_of(set: &MovesOnSqlite, offer: Uuid) -> String {
    let statement = "SELECT pack_size_numerator || '/' || pack_size_denominator || ' ' || pack_size_unit FROM offer WHERE id = ?";
    set.texts(statement, &[offer.to_string()]).await.remove(0)
}

/// The quantities of the lines that hold an article, in the order of their identifiers.
async fn lines_of(set: &MovesOnSqlite, article: Uuid) -> Vec<String> {
    let statement = "SELECT quantity_numerator || '/' || quantity_denominator || ' ' || quantity_unit FROM recipe_component WHERE article_id = ? ORDER BY id";
    set.texts(statement, &[article.to_string()]).await
}

/// The quantities per piece of the packaging an article is, in the order of their identifiers.
async fn packaging_of(set: &MovesOnSqlite, article: Uuid) -> Vec<String> {
    let statement = "SELECT quantity_per_piece_numerator || '/' || quantity_per_piece_denominator FROM sale_packaging WHERE article_id = ? ORDER BY id";
    set.texts(statement, &[article.to_string()]).await
}

fn field_of(refused: &ErrorDto) -> Value {
    support::json_of(refused)["data"]["field"].clone()
}

#[tokio::test]
async fn an_article_whose_weight_converts_everything_keeps_every_row_as_typed_and_no_cost_changes()
{
    let set = MovesOnSqlite::new().await;
    let lemon = article_id::CITRON_JAUNE;

    let previewed = set
        .dose_previewed(lemon, json!({ "unit": "piece" }))
        .await
        .expect("the preview");

    assert_eq!(previewed.title, "Doser Citron jaune en pi\u{E8}ces");
    assert_eq!(previewed.action, "Doser en pi\u{E8}ces");
    assert_eq!(
        previewed.text,
        "Ce qui se convertit reste tel que tu l'as saisi."
    );
    assert_eq!(previewed.offers[0].fate, DoseRowFate::Converts);
    assert_eq!(previewed.offers[0].tag.as_deref(), Some("se convertit"));
    assert!(
        previewed.offers[0].detail.ends_with("soit 40 pi\u{E8}ces"),
        "{}",
        previewed.offers[0].detail
    );
    assert!(
        previewed
            .recipes
            .iter()
            .all(|row| matches!(row.fate, DoseRowFate::Converts | DoseRowFate::InTheUnit))
    );
    assert_eq!(
        previewed.changes_said.as_deref(),
        Some("Aucun co\u{FB}t ne change\u{202F}: chaque quantit\u{E9} garde son poids.")
    );
    assert_eq!(previewed.changes[0].label, "Prix de l'offre retenue");
    assert!(previewed.incomplete.is_none());
    assert!(previewed.can_dose);
    assert_eq!(previewed.weights[0].label, "Poids d'une pi\u{E8}ce");
    assert_eq!(
        previewed.weights[0]
            .value
            .as_ref()
            .map(|w| w.value.as_str()),
        Some("125")
    );
}

#[tokio::test]
async fn an_article_without_a_weight_says_the_rows_left_without_and_the_recipes_made_incomplete() {
    let set = MovesOnSqlite::new().await;

    let previewed = set
        .dose_previewed(article_id::OEUFS, json!({ "unit": "piece" }))
        .await
        .expect("the preview");

    assert_eq!(previewed.offers[0].fate, DoseRowFate::LeftWithout);
    assert!(previewed.recipes.iter().all(|row| row.warns));
    assert!(
        previewed.recipes[0]
            .detail
            .ends_with("rien de saisi\u{202F}: co\u{FB}t incomplet"),
        "{}",
        previewed.recipes[0].detail
    );
    assert_eq!(
        previewed.recipes[0].unit_shown.as_deref(),
        Some("pi\u{E8}ces")
    );
    let incomplete = previewed.incomplete.expect("a notice");
    assert!(
        incomplete.title.ends_with("auront un co\u{FB}t incomplet"),
        "{}",
        incomplete.title
    );
    assert_eq!(
        previewed.weights[0].hint,
        "Sans lui, donne une valeur en pi\u{E8}ces \u{E0} chaque ligne en grammes."
    );
}

#[tokio::test]
async fn an_article_sold_on_channels_is_blocked_and_its_plain_unit_change_refused() {
    let set = MovesOnSqlite::new().await;
    let lemonade = article_id::LIMONADE;

    let previewed = set
        .dose_previewed(lemonade, json!({ "unit": "gram" }))
        .await
        .expect("the preview");
    let dosed = set.dosed(lemonade, json!({ "unit": "gram" })).await;
    let plain = change_article_inner(
        &set.purchasing.ports().await,
        lemonade,
        arguments(json!({ "unit": "gram" })),
    )
    .await;

    let blocked = previewed.blocked.expect("blocked");
    assert_eq!(
        blocked.title,
        "Vendu sur les canaux Commande et March\u{E9}"
    );
    assert_eq!(
        blocked.opens_shown,
        vec!["Ouvrir Commande", "Ouvrir March\u{E9}"]
    );
    assert!(!previewed.can_dose);
    assert_eq!(
        previewed.text,
        "Ses offres et ses recettes se compteraient ensuite en grammes."
    );
    assert!(
        matches!(dosed, Err(ErrorDto::ArticleSold { .. })),
        "{dosed:?}"
    );
    let plain = plain.expect_err("refused");
    assert_eq!(field_of(&plain), json!("unit"));
    assert_eq!(unit_of(&set, lemonade).await, "piece");
}

#[tokio::test]
async fn a_packaging_takes_its_quantity_per_piece_in_the_new_unit_and_its_undo_gives_it_back() {
    let set = MovesOnSqlite::new().await;
    let the_box = article_id::BOITE_A_TARTELETTE;

    let without = set
        .dose_previewed(the_box, json!({ "unit": "gram" }))
        .await
        .expect("the preview");
    let refused = set.dosed(the_box, json!({ "unit": "gram" })).await;
    let weighing = json!({ "unit": "gram", "pieceWeight": { "value": "12", "unit": "gram" } });
    let dosed = set.dosed(the_box, weighing).await.expect("the dose");

    assert!(!without.can_dose);
    assert!(without.packaging.iter().all(|row| row.warns));
    assert_eq!(without.packaging.len(), 3);
    let refused = refused.expect_err("refused");
    assert_eq!(field_of(&refused), json!(without.packaging[0].id));
    assert_eq!(
        dosed.said,
        "Bo\u{EE}te \u{E0} tartelette se dose en grammes. 1 offre et 3 emballages ajust\u{E9}s."
    );
    assert_eq!(unit_of(&set, the_box).await, "gram");
    assert_eq!(
        pack_of(&set, offer_id::BOITE_A_TARTELETTE).await,
        "100/1 piece"
    );
    assert_eq!(packaging_of(&set, the_box).await, vec!["12/1"; 3]);

    set.undone(WriteId::new(dosed.write.parse::<Uuid>().expect("a write")))
        .await
        .expect("the undo");

    assert_eq!(unit_of(&set, the_box).await, "piece");
    assert_eq!(packaging_of(&set, the_box).await, vec!["1/1"; 3]);
}

/// Milk, dosed in millilitres, dosed in pieces: its brique of 1 l and its lines rewritten through
/// the mass, which Activité says, and which the undo gives back, refused after a later change.
#[tokio::test]
async fn pieces_from_a_volume_rewrite_offers_and_lines_through_the_mass_and_undo_whole() {
    let set = MovesOnSqlite::new().await;
    let milk = article_id::LAIT_ENTIER;
    let lines_before = lines_of(&set, milk).await;
    let weighing = json!({
        "unit": "piece",
        "pieceWeight": { "value": "250", "unit": "gram" },
        "litreWeight": { "value": "1,03", "unit": "kilogram" },
    });

    let previewed = set
        .dose_previewed(milk, weighing.clone())
        .await
        .expect("the preview");
    let dosed = set.dosed(milk, weighing).await.expect("the dose");

    assert_eq!(previewed.offers[0].fate, DoseRowFate::Rewritten);
    assert_eq!(previewed.offers[0].value.as_deref(), Some("4,12"));
    assert!(
        previewed
            .recipes
            .iter()
            .all(|row| row.fate == DoseRowFate::Rewritten)
    );
    assert_eq!(unit_of(&set, milk).await, "piece");
    assert_eq!(pack_of(&set, offer_id::LAIT_ENTIER).await, "103/25 piece");
    assert!(
        lines_of(&set, milk)
            .await
            .iter()
            .all(|line| line.ends_with("piece"))
    );
    let said = set.said().await;
    let detail = said
        .iter()
        .find_map(|change| {
            change["detailShown"]
                .as_str()
                .filter(|d| d.starts_with("Dosage"))
        })
        .expect("the line of the dose");
    assert!(
        detail.starts_with("Dosage de Lait entier\u{202F}: millilitres \u{2192} pi\u{E8}ces"),
        "{detail}"
    );

    let write = dosed.write.parse::<Uuid>().expect("a write");
    set.undone(WriteId::new(write)).await.expect("the undo");

    assert_eq!(unit_of(&set, milk).await, "millilitre");
    assert_eq!(pack_of(&set, offer_id::LAIT_ENTIER).await, "1/1 litre");
    assert_eq!(lines_of(&set, milk).await, lines_before);

    let again = set
        .dosed(milk, json!({ "unit": "piece", "pieceWeight": { "value": "250", "unit": "gram" }, "litreWeight": { "value": "1,03", "unit": "kilogram" } }))
        .await
        .expect("the dose again");
    change_article_inner(
        &set.purchasing.ports().await,
        milk,
        arguments(json!({ "name": "Lait entier bio" })),
    )
    .await
    .expect("a later change");
    let refused = set
        .undone(WriteId::new(again.write.parse::<Uuid>().expect("a write")))
        .await;

    assert!(
        matches!(
            refused,
            Err(UndoWriteOutcome::Undo(UndoOutcome::ChangedSince(_)))
        ),
        "{refused:?}"
    );
    assert_eq!(unit_of(&set, milk).await, "piece");
}
