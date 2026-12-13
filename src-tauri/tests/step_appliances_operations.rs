//! The appliances and the steps composed (CPT-11.9 AC1 and AC2): an appliance created or renamed
//! links the steps of its name in its unit, and a name without an appliance is linked to an
//! appliance (`create_appliance_inner`, `rename_appliance_inner`, `link_name_to_appliance_inner`),
//! on SQLite as the application composes Recipes and Profitability, and in memory, where a write of
//! a step that fails keeps nothing of the appliance. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::InMemoryFailure;
use comptoir_journal::{
    Actor, ActorKind, ChangeAction, Entries, FieldChange, RecordedEntry, Source, WriteId,
};
use comptoir_lib::commands::{
    DraftCreationPorts, create_appliance_inner, create_recipe_from_draft_inner,
    link_name_to_appliance_inner, list_appliances_inner, rename_appliance_inner,
};
use comptoir_lib::recipes::IngredientsOfPurchasing;
use comptoir_lib::undo::{UndoWriteRequest, undo_write};
use comptoir_lib::venue::StepsNamingAnAppliance;
use comptoir_profitability::Appliance;
use comptoir_profitability::testing::InMemoryVenueSettings;
use serde_json::{Value, json};
use support::{
    FIRST_OF_DECEMBER, RecipesAndVenueOnSqlite, VenueInMemory, arguments, id_of, json_of,
};
use uuid::Uuid;

const FOUR_VENTILE: &str = "Four ventil\u{E9}";
const FOUR_A_SOLE: &str = "Four \u{E0} sole";

/// A step that bakes with the appliance named, for the minutes given.
fn baking(text: &str, appliance: &str, minutes: u32) -> Value {
    json!({ "text": text, "appliance": appliance, "applianceTime": minutes })
}

/// The appliance a step answers, by its name and its identifier.
fn appliance_of(step: &Value) -> (Value, Value) {
    (step["appliance"].clone(), step["applianceId"].clone())
}

/// The appliance of each step of a recipe read, by its name and its identifier, in their order.
async fn appliances_read(station: &RecipesAndVenueOnSqlite, recipe: Uuid) -> Vec<(Value, Value)> {
    let read = station.read(recipe).await;
    read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(appliance_of)
        .collect()
}

/// What an entry says: who made it, of what, how, and its fields.
fn said(recorded: &RecordedEntry) -> (ActorKind, String, String, ChangeAction, Vec<FieldChange>) {
    let entry = &recorded.entry;
    (
        entry.actor().kind(),
        entry.object_kind().to_string(),
        entry.object_id().to_string(),
        entry.action(),
        entry.fields().to_vec(),
    )
}

/// The entry of a step linked: its name before, the appliance after.
fn step_linked(
    step: &Value,
    name: &str,
    appliance: Uuid,
) -> (ActorKind, String, String, ChangeAction, Vec<FieldChange>) {
    (
        ActorKind::Person,
        "recipe-step".to_string(),
        step["id"].as_str().expect("its identifier").to_string(),
        ChangeAction::Changed,
        vec![
            FieldChange::changed("appliance", json!(name), Value::Null),
            FieldChange::changed("applianceId", Value::Null, json!(appliance.to_string())),
        ],
    )
}

#[tokio::test]
async fn ac1_four_ventile_created_links_the_steps_naming_it_in_one_unit_journaled_by_the_person() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let choux = station.recipe("Choux exemple").await;
    let baked = station
        .step(tart, baking("Cuire les fonds.", "four ventil\u{E9}", 25))
        .await;
    let other = station
        .step(tart, baking("Cuire la garniture.", FOUR_A_SOLE, 35))
        .await;
    let puffed = station
        .step(choux, baking("Cuire les choux.", "FOUR VENTILE", 30))
        .await;
    assert_eq!(
        appliance_of(&baked),
        (json!("four ventil\u{E9}"), Value::Null)
    );

    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;

    let as_used = (json!(FOUR_VENTILE), json!(oven.to_string()));
    assert_eq!(
        appliances_read(&station, tart).await,
        [as_used.clone(), (json!(FOUR_A_SOLE), Value::Null)]
    );
    assert_eq!(appliances_read(&station, choux).await, [as_used]);
    let journaled: Vec<_> = station.latest_entries(3).await.iter().map(said).collect();
    let (actor, kind, id, action, fields) = &journaled[0];
    assert_eq!(
        (*actor, kind.as_str(), id.as_str(), *action, fields.len()),
        (
            ActorKind::Person,
            "appliance",
            oven.to_string().as_str(),
            ChangeAction::Created,
            3
        ),
        "the appliance created with its three fields"
    );
    assert_eq!(
        journaled[1..],
        [
            step_linked(&puffed, "FOUR VENTILE", oven),
            step_linked(&baked, "four ventil\u{E9}", oven),
        ],
        "each step linked, in the order of the names of their recipes"
    );
    assert_eq!(appliance_of(&other), (json!(FOUR_A_SOLE), Value::Null));
}

/// The steps of the recipes in memory beside the venue, whose write fails once the unit holds the
/// appliance and an entry of a step.
struct AStepWriteFails;

impl StepsNamingAnAppliance<InMemoryVenueSettings> for AStepWriteFails {
    type Error = InMemoryFailure;

    async fn link_steps_named_as(
        &self,
        _: &mut InMemoryVenueSettings,
        entries: &mut Entries,
        appliance: &Appliance,
    ) -> Result<(), InMemoryFailure> {
        entries.record(comptoir_journal::ObjectChange {
            object_kind: "recipe-step".to_string(),
            object_id: "00000000-0000-4000-8000-0000000000ba".to_string(),
            action: ChangeAction::Changed,
            fields: vec![FieldChange::changed(
                "applianceId",
                Value::Null,
                json!(appliance.id().to_string()),
            )],
        });
        Err(InMemoryFailure(
            "Example: a step that cannot be written.".to_string(),
        ))
    }
}

#[tokio::test]
async fn ac1_when_a_write_of_a_step_fails_neither_the_appliance_nor_an_entry_is_kept() {
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let entries = venue.entries().len();

    let created = create_appliance_inner(
        &venue.ports_with(&AStepWriteFails),
        arguments(json!({ "name": FOUR_VENTILE, "power": "6 kW", "utilisation": "60 %" })),
    )
    .await;

    assert_eq!(
        json_of(created.expect_err("the creation fails"))["kind"],
        "database"
    );
    let listed = list_appliances_inner(&venue.ports())
        .await
        .expect("the list");
    assert!(listed.is_empty(), "{listed:?}");
    assert_eq!(venue.entries().len(), entries);
}

#[tokio::test]
async fn ac1_on_sqlite_when_a_write_of_a_step_fails_neither_the_appliance_nor_an_entry_is_kept() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    station
        .step(tart, baking("Cuire les fonds.", "four ventil\u{E9}", 25))
        .await;
    let entries = station.on.entries().await;
    sqlx::query(
        "CREATE TRIGGER example_step_refused BEFORE UPDATE ON recipe_step \
         BEGIN SELECT RAISE(ABORT, 'Example: a step that cannot be written.'); END",
    )
    .execute(station.on.database.pool())
    .await
    .expect("the trigger");

    let created = create_appliance_inner(
        &station.venue().await,
        arguments(json!({ "name": FOUR_VENTILE, "power": "6 kW", "utilisation": "60 %" })),
    )
    .await;

    assert_eq!(
        json_of(created.expect_err("the creation fails"))["kind"],
        "database"
    );
    let listed = list_appliances_inner(&station.venue().await)
        .await
        .expect("the list");
    assert!(listed.is_empty(), "{listed:?}");
    assert_eq!(station.on.entries().await, entries);
    assert_eq!(
        appliances_read(&station, tart).await,
        [(json!("four ventil\u{E9}"), Value::Null)]
    );
}

#[tokio::test]
async fn ac2_four_a_sole_linked_to_four_ventile_uses_it_in_every_step_of_that_name() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let entremets = station.recipe("Entremets exemple").await;
    station
        .step(
            tart,
            json!({ "text": "Foncer les cercles.", "workingTime": 10 }),
        )
        .await;
    let baked = station
        .step(tart, baking("Cuire les fonds.", FOUR_A_SOLE, 35))
        .await;
    let base = station
        .step(entremets, baking("Cuire le biscuit.", "four a SOLE", 20))
        .await;
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;

    let linked = link_name_to_appliance_inner(
        &station.recipes.ports(),
        arguments(json!({ "name": "Four \u{E0} sole", "applianceId": oven })),
    )
    .await;

    assert_eq!(
        linked.map(json_of),
        Ok(json!({
            "appliance": FOUR_VENTILE,
            "steps": [
                {
                    "recipeId": entremets.to_string(),
                    "recipe": "Entremets exemple",
                    "id": base["id"],
                    "number": "1",
                },
                {
                    "recipeId": tart.to_string(),
                    "recipe": "Tartelette exemple",
                    "id": baked["id"],
                    "number": "2",
                },
            ],
        }))
    );
    let as_used = (json!(FOUR_VENTILE), json!(oven.to_string()));
    assert_eq!(
        appliances_read(&station, tart).await,
        [(Value::Null, Value::Null), as_used.clone()]
    );
    assert_eq!(appliances_read(&station, entremets).await, [as_used]);
    let journaled: Vec<_> = station.latest_entries(2).await.iter().map(said).collect();
    assert_eq!(
        journaled,
        [
            step_linked(&base, "four a SOLE", oven),
            step_linked(&baked, FOUR_A_SOLE, oven),
        ]
    );
}

#[tokio::test]
async fn ac2_an_appliance_renamed_four_a_sole_is_used_by_every_step_of_that_name() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let entremets = station.recipe("Entremets exemple").await;
    let hob = station.appliance("Plaque exemple", "3,5 kW", "").await;
    let heated = station
        .step(
            tart,
            baking("Chauffer la cr\u{E8}me.", "Plaque exemple", 10),
        )
        .await;
    let baked = station
        .step(tart, baking("Cuire les fonds.", FOUR_A_SOLE, 35))
        .await;
    let base = station
        .step(
            entremets,
            baking("Cuire le biscuit.", "four \u{E0} sole", 20),
        )
        .await;

    let renamed = rename_appliance_inner(
        &station.venue().await,
        hob,
        arguments(json!({ "name": FOUR_A_SOLE })),
    )
    .await;

    assert_eq!(
        json_of(renamed.expect("the appliance renamed"))["name"],
        FOUR_A_SOLE
    );
    let as_used = (json!(FOUR_A_SOLE), json!(hob.to_string()));
    assert_eq!(
        appliances_read(&station, tart).await,
        [as_used.clone(), as_used.clone()],
        "the step that used it says its new name, the step of that name uses it"
    );
    assert_eq!(appliances_read(&station, entremets).await, [as_used]);
    let journaled: Vec<_> = station.latest_entries(3).await.iter().map(said).collect();
    assert_eq!(
        (journaled[0].1.as_str(), journaled[0].3),
        ("appliance", ChangeAction::Changed)
    );
    assert_eq!(
        journaled[1..],
        [
            step_linked(&base, "four \u{E0} sole", hob),
            step_linked(&baked, FOUR_A_SOLE, hob),
        ]
    );
    assert_eq!(appliance_of(&heated).1, json!(hob.to_string()));
}

/// The brioche of CPT-11.11 read from a photo (an example), its three bakings on the appliance
/// chosen in the menu, on the appliance created from the draft, and on a name kept without an
/// appliance.
#[tokio::test]
async fn cpt_11_11_ac3_a_draft_creates_its_steps_on_the_appliance_chosen_or_created_or_on_the_name_kept()
 {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;
    let deck = station.appliance(FOUR_A_SOLE, "9 kW", "100 %").await;
    let journaled: Vec<_> = station.latest_entries(1).await.iter().map(said).collect();
    let (actor, kind, id, action, _) = &journaled[0];
    assert_eq!(
        (*actor, kind.as_str(), id.as_str(), *action),
        (
            ActorKind::Person,
            "appliance",
            deck.to_string().as_str(),
            ChangeAction::Created
        ),
        "the appliance created from the draft, journaled"
    );
    let draft = json!({
        "name": "Brioche",
        "yield": { "value": "2", "unit": "piece" },
        "yieldNoun": "moules",
        "lines": [],
        "steps": [
            { "text": "Cuire 20 min.", "applianceId": oven, "applianceTime": "20" },
            { "text": "Cuire encore 20 min.", "applianceId": deck, "applianceTime": "20" },
            { "text": "Cuire enfin 20 min.", "appliance": "Four \u{E0} bois", "applianceTime": "20" },
        ],
    });
    let unit = station.recipes.unit_from(Source::Photo);
    let ports = DraftCreationPorts {
        unit: &unit,
        ingredients: &IngredientsOfPurchasing,
        ids: station.recipes.ids(),
        actor: station.recipes.actor(),
    };

    let created = create_recipe_from_draft_inner(&ports, arguments(draft))
        .await
        .unwrap_or_else(|e| panic!("the brioche: {e:?}"));

    assert_eq!(
        appliances_read(&station, created.id.parse().expect("an identifier")).await,
        [
            (json!(FOUR_VENTILE), json!(oven.to_string())),
            (json!(FOUR_A_SOLE), json!(deck.to_string())),
            (json!("Four \u{E0} bois"), Value::Null),
        ]
    );
}

/// The latest write of the journal of the station.
async fn latest_write(station: &RecipesAndVenueOnSqlite) -> WriteId {
    let id: String = sqlx::query_scalar(
        "SELECT write_id FROM change_entry ORDER BY recording_number DESC LIMIT 1",
    )
    .fetch_one(station.on.database.pool())
    .await
    .expect("a write");
    WriteId::new(id_of(&id))
}

/// Whether the venue has the appliance.
async fn holds_the_appliance(station: &RecipesAndVenueOnSqlite, id: Uuid) -> bool {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM appliance WHERE id = ?")
        .bind(id.to_string())
        .fetch_one(station.on.database.pool())
        .await
        .expect("a count");
    count == 1
}

/// CPT-16.18: an appliance created with the steps of its name is one write across Profitability
/// and Recipes; undone, the steps hold their name again without an appliance and the appliance is
/// gone; the undo of that undo brings the appliance back under its identifier, the steps on it.
#[tokio::test]
async fn cpt_16_18_an_appliance_created_with_the_steps_of_its_name_undone_then_its_undo_undone() {
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let tart = station.recipe("Tartelette exemple").await;
    let choux = station.recipe("Choux exemple").await;
    station
        .step(tart, baking("Cuire les fonds.", "four ventil\u{E9}", 25))
        .await;
    station
        .step(tart, baking("Cuire la garniture.", FOUR_A_SOLE, 35))
        .await;
    station
        .step(choux, baking("Cuire les choux.", "FOUR VENTILE", 30))
        .await;
    let named = (
        appliances_read(&station, tart).await,
        appliances_read(&station, choux).await,
    );
    let oven = station.appliance(FOUR_VENTILE, "6 kW", "60 %").await;
    let linked = (
        appliances_read(&station, tart).await,
        appliances_read(&station, choux).await,
    );
    assert_ne!(linked, named);
    let undo = |write| {
        let request = UndoWriteRequest {
            write,
            actor: Actor::Person,
        };
        undo_write(station.recipes.ports().unit, request)
    };

    let created = latest_write(&station).await;
    let undone = undo(created).await.expect("the unit");

    assert_eq!(undone.map_err(|refusal| refusal.outcome), Ok(()));
    assert!(!holds_the_appliance(&station, oven).await);
    assert_eq!(
        (
            appliances_read(&station, tart).await,
            appliances_read(&station, choux).await,
        ),
        named
    );

    let its_undo = latest_write(&station).await;
    let redone = undo(its_undo).await.expect("the unit");

    assert_eq!(redone.map_err(|refusal| refusal.outcome), Ok(()));
    assert!(holds_the_appliance(&station, oven).await);
    assert_eq!(
        (
            appliances_read(&station, tart).await,
            appliances_read(&station, choux).await,
        ),
        linked
    );
}
