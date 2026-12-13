//! A recipe created from its draft (CPT-24.6) on SQLite, Purchasing and Recipes composed as the
//! application composes them, the unit of the creation from a photo, the journal read back.
//! Examples on the fictional lemon and poppy seed cake of the mockup.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_journal::{Actor, Source, UndoOutcome, WriteId};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    DraftCreationPorts, add_offer_inner, create_article_inner, create_recipe_from_draft_inner,
    create_recipe_inner, create_supplier_inner, list_categories_inner, list_shown_changes_inner,
    read_recipe_inner,
};
use comptoir_lib::journal::Journal;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::{IngredientsOfPurchasing, Recipes};
use comptoir_lib::undo::{UndoWriteOutcome, UndoWriteRequest, undo_write};
use comptoir_purchasing::{DeleteArticleOutcome, UndoPurchasingWriteOutcome};
use comptoir_sqlite::Database;
use serde_json::{Value, json};
use support::{NOW, arguments, id_of, json_of};
use tempfile::TempDir;

/// Purchasing and Recipes on the SQLite of a temporary folder, by the person at the station.
struct Station {
    database: Database,
    purchasing: Purchasing,
    recipes: Recipes,
    _folder: TempDir,
}

impl Station {
    async fn new() -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
        );
        Self {
            database,
            purchasing,
            recipes,
            _folder: folder,
        }
    }

    /// An ingredient dosed in the unit given: its identifier.
    async fn article(&self, name: &str, unit: &str) -> String {
        let created = create_article_inner(
            &self.purchasing.ports().await,
            arguments(json!({ "name": name, "type": "ingredient", "unit": unit })),
        )
        .await
        .expect("the article");
        json_of(created)["id"].as_str().expect("its id").to_string()
    }

    /// A recipe yielding a kilogram: its identifier.
    async fn recipe(&self, name: &str) -> String {
        let created = create_recipe_inner(
            &self.recipes.ports(),
            arguments(json!({ "name": name, "yield": { "value": "1", "unit": "kilogram" } })),
        )
        .await
        .expect("the recipe");
        created.id
    }

    /// The draft created, through a unit from a photo, as JSON, or its refusal as JSON.
    async fn create(&self, draft: Value) -> Result<Value, Value> {
        let unit = self.recipes.unit_from(Source::Photo);
        let ports = DraftCreationPorts {
            unit: &unit,
            ingredients: &IngredientsOfPurchasing,
            ids: self.recipes.ids(),
            actor: self.recipes.actor(),
        };
        create_recipe_from_draft_inner(&ports, arguments(draft))
            .await
            .map(json_of)
            .map_err(json_of)
    }

    async fn read(&self, id: &str) -> Value {
        json_of(
            read_recipe_inner(&self.recipes.ports(), id_of(id))
                .await
                .expect("the recipe"),
        )
    }

    async fn count(&self, table: &str) -> i64 {
        let statement = match table {
            "article" => "SELECT count(*) FROM article",
            "recipe" => "SELECT count(*) FROM recipe",
            _ => "SELECT count(*) FROM change_entry",
        };
        sqlx::query_scalar(statement)
            .fetch_one(self.database.pool())
            .await
            .expect("a count")
    }

    /// The changes Activité shows, the latest first, as JSON.
    async fn changes_shown(&self) -> Vec<Value> {
        let kept = self
            .database
            .kept_station()
            .await
            .expect("the station")
            .expect("a station made");
        let journal = Journal::on(
            &self.database,
            kept,
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        let ports = journal.ports().await.expect("the ports");
        let page = list_shown_changes_inner(&ports, arguments(json!({})))
            .await
            .expect("the page");
        json_of(page)["days"]
            .as_array()
            .expect("the days")
            .iter()
            .flat_map(|day| day["changes"].as_array().expect("the changes").clone())
            .collect()
    }

    /// The identifier of the latest write of the journal.
    async fn latest_write(&self) -> WriteId {
        let id: String = sqlx::query_scalar(
            "SELECT write_id FROM change_entry ORDER BY recording_number DESC LIMIT 1",
        )
        .fetch_one(self.database.pool())
        .await
        .expect("a write");
        WriteId::new(id_of(&id))
    }

    /// The write undone across the contexts by the person at the station (CPT-16.18).
    async fn undo(&self, write: WriteId) -> Result<(), UndoWriteOutcome> {
        let request = UndoWriteRequest {
            write,
            actor: Actor::Person,
        };
        undo_write(self.recipes.ports().unit, request)
            .await
            .expect("the unit")
            .map_err(|refusal| refusal.outcome)
    }

    /// Whether a row of the table has the identifier.
    async fn holds(&self, table: &str, id: &str) -> bool {
        let statement = match table {
            "article" => "SELECT count(*) FROM article WHERE id = ?",
            "recipe_component" => "SELECT count(*) FROM recipe_component WHERE id = ?",
            _ => "SELECT count(*) FROM recipe WHERE id = ?",
        };
        let count: i64 = sqlx::query_scalar(statement)
            .bind(id)
            .fetch_one(self.database.pool())
            .await
            .expect("a count");
        count == 1
    }

    /// The actor kind and the source of every entry, in their order.
    async fn journal(&self) -> Vec<(String, Option<String>)> {
        sqlx::query_as("SELECT actor_kind, source FROM change_entry ORDER BY recording_number")
            .fetch_all(self.database.pool())
            .await
            .expect("the entries")
    }
}

/// A station with five articles and a lemon curd, their identifiers in the order of the sheet.
async fn the_shop() -> (Station, Vec<String>, String) {
    let station = Station::new().await;
    let mut articles = Vec::new();
    for name in [
        "Farine T55",
        "Sucre semoule",
        "Beurre doux",
        "Oeufs entiers",
        "Lait entier",
    ] {
        let unit = if name == "Lait entier" {
            "millilitre"
        } else {
            "gram"
        };
        articles.push(station.article(name, unit).await);
    }
    let curd = station.recipe("Crème citron").await;
    (station, articles, curd)
}

fn line(content: Value, value: &str, unit: &str) -> Value {
    json!({ "content": content, "quantity": { "value": value, "unit": unit } })
}

fn article(id: &str) -> Value {
    json!({ "kind": "article", "id": id })
}

fn new_ingredient(name: &str, unit: &str) -> Value {
    json!({ "kind": "new_ingredient", "name": name, "unit": unit })
}

/// The draft of the cake: five articles, the curd, two new ingredients and three steps.
fn the_cake(articles: &[String], curd: &str) -> Value {
    json!({
        "name": "Cake citron pavot",
        "yield": { "value": "2", "unit": "piece" },
        "yieldNoun": "cakes",
        "lines": [
            line(article(&articles[0]), "250", "gram"),
            line(article(&articles[1]), "200", "gram"),
            {
                "content": article(&articles[2]),
                "quantity": { "value": "150", "unit": "gram" },
                "note": "fondu",
            },
            line(article(&articles[3]), "200", "gram"),
            line(article(&articles[4]), "10", "millilitre"),
            line(json!({ "kind": "recipe", "id": curd }), "300", "gram"),
            line(new_ingredient("Graines de pavot", "gram"), "20", "gram"),
            line(new_ingredient("Citron jaune", "piece"), "2", "piece"),
        ],
        "steps": [
            { "text": "Blanchir les oeufs et le sucre.", "workingTime": "10" },
            { "text": "Cuire à 165 °C.", "appliance": "Four ventilé", "applianceTime": "45" },
            { "text": "Imbiber de sirop de citron." },
        ],
    })
}

#[tokio::test]
async fn ac1_the_draft_is_created_with_its_components_and_steps_and_its_new_articles_named() {
    let (station, articles, curd) = the_shop().await;

    let created = station
        .create(the_cake(&articles, &curd))
        .await
        .expect("the recipe");

    let names: Vec<&str> = created["articlesCreated"]
        .as_array()
        .expect("the articles created")
        .iter()
        .map(|article| article["name"].as_str().expect("a name"))
        .collect();
    assert_eq!(names, ["Graines de pavot", "Citron jaune"]);
    assert_eq!(
        created["createdShown"],
        "Recette créée depuis la photo, avec 2 nouveaux articles sans prix\u{202F}: Graines de \
         pavot, Citron jaune."
    );
    let recipe = station.read(created["id"].as_str().expect("its id")).await;
    assert_eq!(recipe["name"], "Cake citron pavot");
    assert_eq!(recipe["yieldNoun"], "cakes");
    let components: Vec<String> = recipe["components"]
        .as_array()
        .expect("the components")
        .iter()
        .map(|component| {
            let name = component["ingredient"]["name"]
                .as_str()
                .or_else(|| component["recipe"]["name"].as_str())
                .unwrap_or_else(|| panic!("a named component: {component}"));
            format!("{name} {}", component["quantity"]["value"]["numerator"])
        })
        .collect();
    assert_eq!(
        components,
        [
            "Farine T55 \"250\"",
            "Sucre semoule \"200\"",
            "Beurre doux \"150\"",
            "Oeufs entiers \"200\"",
            "Lait entier \"10\"",
            "Crème citron \"300\"",
            "Graines de pavot \"20\"",
            "Citron jaune \"2\"",
        ]
    );
    assert_eq!(recipe["components"][2]["note"], "fondu");
    let steps: Vec<(&str, Value, Value)> = recipe["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| {
            (
                step["text"].as_str().expect("a text"),
                step["workingTime"].clone(),
                step["applianceTime"].clone(),
            )
        })
        .collect();
    assert_eq!(
        steps,
        [
            ("Blanchir les oeufs et le sucre.", json!(10), Value::Null),
            ("Cuire à 165 °C.", Value::Null, json!(45)),
            ("Imbiber de sirop de citron.", Value::Null, Value::Null),
        ]
    );
    assert_eq!(station.count("article").await, 7);
}

#[tokio::test]
async fn ac2_a_quantity_unread_or_a_name_used_is_refused_on_its_field_and_nothing_is_written() {
    let (station, articles, curd) = the_shop().await;
    let (articles_before, entries_before) = (
        station.count("article").await,
        station.count("change_entry").await,
    );
    let mut unread = the_cake(&articles, &curd);
    unread["lines"][2]["quantity"]["value"] = json!("beaucoup");
    let mut used = the_cake(&articles, &curd);
    used["name"] = json!("crème CITRON");

    let refused_unread = station.create(unread).await.expect_err("a refusal");
    let refused_used = station.create(used).await.expect_err("a refusal");

    assert_eq!(refused_unread["kind"], "invalid_input");
    assert_eq!(refused_unread["data"]["field"], "lines.2.quantity.value");
    assert_eq!(refused_used["kind"], "recipe_name_already_used");
    assert_eq!(station.count("article").await, articles_before);
    assert_eq!(station.count("recipe").await, 1);
    assert_eq!(station.count("change_entry").await, entries_before);
}

#[tokio::test]
async fn ac3_every_entry_of_the_unit_is_the_persons_from_a_photo() {
    let (station, articles, curd) = the_shop().await;
    let before = usize::try_from(station.count("change_entry").await).expect("a count");

    station
        .create(the_cake(&articles, &curd))
        .await
        .expect("the recipe");

    let journal = station.journal().await;
    assert!(journal[..before].iter().all(|entry| entry.1.is_none()));
    let of_the_unit = &journal[before..];
    // Two articles, the recipe, eight components and three steps.
    assert_eq!(of_the_unit.len(), 14);
    assert!(
        of_the_unit
            .iter()
            .all(|entry| *entry == ("person".to_string(), Some("photo".to_string()))),
        "{of_the_unit:?}"
    );
    assert_eq!(station.recipes.actor(), &Actor::Person);
}

/// CPT-16.16: the cake created from its photo with two new ingredients is one change told by the
/// recipe, recorded after the articles it creates, which it counts with its components and steps.
#[tokio::test]
async fn cpt_16_16_a_recipe_created_from_a_draft_with_new_articles_is_told_by_the_recipe() {
    let (station, articles, curd) = the_shop().await;

    station
        .create(the_cake(&articles, &curd))
        .await
        .expect("the recipe");

    let changes = station.changes_shown().await;
    let told = (
        changes[0]["said"].clone(),
        changes[0]["action"].clone(),
        changes[0]["namesShown"]["name"].clone(),
    );
    assert_eq!(
        told,
        (
            json!("recipe"),
            json!("created"),
            json!("Cake citron pavot")
        )
    );
    let detail = changes[0]["detailShown"].as_str().expect("a detail");
    assert!(
        detail.ends_with("2 articles, 8 composants, 3 \u{E9}tapes."),
        "{detail}"
    );
}

#[tokio::test]
async fn ac4_a_new_ingredient_named_as_an_article_takes_it_and_two_lines_of_one_make_one() {
    let (station, articles, curd) = the_shop().await;
    let mut draft = the_cake(&articles, &curd);
    draft["lines"][6] = line(new_ingredient("farine t55", "gram"), "20", "gram");
    draft["lines"][7] = line(new_ingredient("Citron jaune", "piece"), "2", "piece");
    draft["lines"].as_array_mut().expect("the lines").push(line(
        new_ingredient("CITRON JAUNE", "piece"),
        "1",
        "piece",
    ));

    let created = station.create(draft).await.expect("the recipe");

    let names: Vec<&str> = created["articlesCreated"]
        .as_array()
        .expect("the articles created")
        .iter()
        .map(|article| article["name"].as_str().expect("a name"))
        .collect();
    assert_eq!(names, ["Citron jaune"]);
    assert_eq!(station.count("article").await, 6);
    let recipe = station.read(created["id"].as_str().expect("its id")).await;
    assert_eq!(
        recipe["components"][6]["ingredient"]["id"],
        json!(articles[0])
    );
    assert_eq!(
        recipe["components"][7]["ingredient"]["id"],
        recipe["components"][8]["ingredient"]["id"]
    );
}

#[tokio::test]
async fn recette_rc5_entry_16_a_new_category_is_created_with_the_recipe_its_icon_and_hue_from_the_lexicon()
 {
    let (station, articles, curd) = the_shop().await;
    let before = usize::try_from(station.count("change_entry").await).expect("a count");
    let mut draft = the_cake(&articles, &curd);
    draft["newCategory"] = json!("Viennoiseries");

    let created = station.create(draft).await.expect("the recipe");

    let categories = json_of(
        list_categories_inner(&station.recipes.ports())
            .await
            .expect("the categories"),
    );
    let created_category = &categories["categories"][0];
    assert_eq!(created_category["name"], "Viennoiseries");
    assert_eq!(created_category["icon"], "croissant");
    assert_eq!(created_category["colour"], "amber");
    let recipe = station.read(created["id"].as_str().expect("its id")).await;
    assert_eq!(recipe["categoryId"], created_category["id"]);
    // The category, two articles, the recipe, eight components and three steps.
    let journal = station.journal().await;
    assert_eq!(journal.len() - before, 15);

    // A second draft proposing the same name, folded, takes the category created.
    let mut again = the_cake(&articles, &curd);
    again["name"] = json!("Brioche exemple");
    again["lines"] = json!([line(article(&articles[0]), "500", "gram")]);
    again["newCategory"] = json!("viennoiséries");
    let second = station.create(again).await.expect("the second recipe");
    let categories = json_of(
        list_categories_inner(&station.recipes.ports())
            .await
            .expect("the categories"),
    );
    assert_eq!(
        categories["categories"]
            .as_array()
            .expect("the categories")
            .len(),
        1
    );
    let second = station.read(second["id"].as_str().expect("its id")).await;
    assert_eq!(second["categoryId"], created_category["id"]);
}

#[tokio::test]
async fn recette_rc5_entry_19_a_time_of_rest_kept_in_the_draft_is_the_rest_of_its_step() {
    let (station, articles, curd) = the_shop().await;
    let mut draft = the_cake(&articles, &curd);
    draft["steps"] = json!([
        { "text": "Laisser pousser 1 h à 1 h 15 à température ambiante.", "restingTime": "75" },
    ]);

    let created = station.create(draft).await.expect("the recipe");

    let recipe = station.read(created["id"].as_str().expect("its id")).await;
    let step = &recipe["steps"][0];
    assert_eq!(step["restingTime"], json!(75));
    assert_eq!(step["appliance"], Value::Null);
    assert_eq!(step["workingTime"], Value::Null);
}

/// The draft of a tart for the undo across the contexts: one article of the shop, one new
/// ingredient and one step.
fn the_tart(articles: &[String]) -> Value {
    json!({
        "name": "Tarte exemple au pavot",
        "yield": { "value": "1", "unit": "kilogram" },
        "lines": [
            line(article(&articles[0]), "250", "gram"),
            line(new_ingredient("Graines de pavot", "gram"), "20", "gram"),
        ],
        "steps": [{ "text": "Cuire à 165 °C.", "appliance": "Four exemple", "applianceTime": "30" }],
    })
}

/// CPT-16.18 AC1: a recipe created from a draft with one new article, undone, deletes the recipe
/// and the article in one unit; the undo of that undo brings both back with their identifiers,
/// the component of the new article among them.
#[tokio::test]
async fn cpt_16_18_ac1_a_recipe_from_a_draft_undone_goes_with_its_new_article_and_comes_back() {
    let (station, articles, _) = the_shop().await;
    let created = station
        .create(the_tart(&articles))
        .await
        .expect("the recipe");
    let recipe = created["id"].as_str().expect("its id").to_string();
    let article = created["articlesCreated"][0]["id"]
        .as_str()
        .expect("the new article")
        .to_string();
    let components = station.read(&recipe).await["components"].clone();
    let write = station.latest_write().await;

    assert_eq!(station.undo(write).await, Ok(()));
    assert!(!station.holds("recipe", &recipe).await);
    assert!(!station.holds("article", &article).await);
    assert_eq!(station.count("article").await, 5);
    assert_eq!(station.count("recipe").await, 1);

    let undo = station.latest_write().await;
    assert_eq!(station.undo(undo).await, Ok(()));
    assert!(station.holds("recipe", &recipe).await);
    assert!(station.holds("article", &article).await);
    let back = station.read(&recipe).await;
    assert_eq!(back["name"], "Tarte exemple au pavot");
    assert_eq!(back["components"], components);
    assert_eq!(
        back["components"][1]["ingredient"]["name"],
        "Graines de pavot"
    );
}

/// CPT-16.18: a later write that gave the new article of the draft an offer leaves the article in
/// use, so the undo is refused by Purchasing as the deletion of an article in use is, the recipe
/// it deleted first in the unit kept with every entry: the undo never deletes a later addition,
/// nor undoes a part of the write.
#[tokio::test]
async fn cpt_16_18_a_draft_whose_new_article_has_an_offer_since_is_refused_and_nothing_is_written()
{
    let (station, articles, _) = the_shop().await;
    let created = station
        .create(the_tart(&articles))
        .await
        .expect("the recipe");
    let recipe = created["id"].as_str().expect("its id").to_string();
    let article = created["articlesCreated"][0]["id"]
        .as_str()
        .expect("the new article")
        .to_string();
    let write = station.latest_write().await;
    let ports = station.purchasing.ports().await;
    let supplier = create_supplier_inner(&ports, arguments(json!({ "name": "Épicerie exemple" })))
        .await
        .expect("the supplier");
    let addition = json!({
        "supplierId": supplier.id,
        "packSize": { "value": "500", "unit": "gram" },
    });
    add_offer_inner(&ports, id_of(&article), arguments(addition))
        .await
        .expect("the offer");
    let entries_before = station.count("change_entry").await;

    let refused = station.undo(write).await.expect_err("a refusal");

    assert!(
        matches!(
            refused,
            UndoWriteOutcome::Purchasing(UndoPurchasingWriteOutcome::ArticleNotDeleted(
                DeleteArticleOutcome::ArticleInUse { .. }
            ))
        ),
        "{refused:?}"
    );
    assert!(station.holds("recipe", &recipe).await);
    assert!(station.holds("article", &article).await);
    assert_eq!(station.count("change_entry").await, entries_before);
}

/// CPT-16.18: a write undone already has nothing left to undo, and an undo that would write
/// nothing never says it undid.
#[tokio::test]
async fn cpt_16_18_a_draft_undone_twice_has_nothing_left_to_undo() {
    let (station, articles, _) = the_shop().await;
    station
        .create(the_tart(&articles))
        .await
        .expect("the recipe");
    let write = station.latest_write().await;
    station.undo(write).await.expect("the undo");
    let entries_before = station.count("change_entry").await;

    let again = station.undo(write).await;

    assert_eq!(
        again,
        Err(UndoWriteOutcome::Undo(UndoOutcome::NothingToUndo))
    );
    assert_eq!(station.count("change_entry").await, entries_before);
}

/// CPT-16.18: the undo of a draft that created two articles deletes both in one write; the undo of
/// that undo brings every article it deleted back with its identifier, not the first alone, then
/// the recipe whose components name them.
#[tokio::test]
async fn cpt_16_18_a_draft_with_two_new_articles_undone_then_its_undo_undone_brings_both_back() {
    let (station, articles, _) = the_shop().await;
    let mut draft = the_tart(&articles);
    draft["lines"].as_array_mut().expect("the lines").push(line(
        new_ingredient("Citron jaune", "piece"),
        "2",
        "piece",
    ));
    let created = station.create(draft).await.expect("the recipe");
    let recipe = created["id"].as_str().expect("its id").to_string();
    let new_articles: Vec<String> = created["articlesCreated"]
        .as_array()
        .expect("the new articles")
        .iter()
        .map(|article| article["id"].as_str().expect("its id").to_string())
        .collect();
    assert_eq!(new_articles.len(), 2);
    let components = station.read(&recipe).await["components"].clone();
    let write = station.latest_write().await;

    assert_eq!(station.undo(write).await, Ok(()));
    for article in &new_articles {
        assert!(!station.holds("article", article).await);
    }
    assert!(!station.holds("recipe", &recipe).await);

    let undo = station.latest_write().await;
    assert_eq!(station.undo(undo).await, Ok(()));
    for article in &new_articles {
        assert!(station.holds("article", article).await);
    }
    assert!(station.holds("recipe", &recipe).await);
    assert_eq!(station.read(&recipe).await["components"], components);
    assert_eq!(station.count("article").await, 7);
}
