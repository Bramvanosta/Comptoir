//! The tools of Recipes and of the material cost of the local MCP server, its real binary driven by
//! rmcp's client on a throwaway data folder: what they read, what they write and with which actor,
//! what they refuse, and what they are listed as. The data a test starts from is written before
//! the binary starts, by the person at the station, through the operations the commands call.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use std::path::Path;
use std::sync::Arc;

use comptoir_example_data::recipe_id;
use comptoir_lib::adapters::{SystemClock, UuidV7Generator, VenueTime};
use comptoir_lib::commands::{
    add_component_inner, add_offer_inner, add_purchase_price_inner, add_step_inner,
    change_recipe_inner, create_appliance_inner, create_article_inner, create_category_inner,
    create_recipe_inner, create_supplier_inner, list_recipes_inner,
    read_recipe_cost_and_its_prices_inner, read_recipe_cost_inner, read_recipe_inner,
};
use comptoir_lib::contract::{
    ApplianceCreation, ArticleCreation, ArticleType, CategoryColour, CategoryCreation,
    ComponentAddition, OfferAddition, PurchasePriceAddition, RecipeChange, RecipeCreation,
    StepAddition, SupplierCreation, TypedQuantity, Unit,
};
use comptoir_lib::profitability::CostsPorts;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::VenueSettings;
use comptoir_sqlite::Database;
use mcp_support::{
    CLIENT_NAME, DELETION_TOOLS, FORECAST_DELETION_TOOLS, RECIPES_TOOLS, actors_journaled,
    answered, called, client_on, closed, entries_journaled, json_of, refusal_of, within,
    without_rounded,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

/// The database of `folder` as the application leaves it, with Purchasing and Recipes written by
/// the person at its station, which the data of a test is written with.
struct Station {
    database: Database,
    purchasing: Purchasing,
    recipes: Recipes,
}

impl Station {
    async fn opened(folder: &Path) -> Self {
        let database = Database::open(folder).await.expect("the database opens");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station is made");
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(SystemClock),
            Arc::new(UuidV7Generator),
            Arc::new(VenueTime::reading(&database, Arc::new(SystemClock))),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(SystemClock),
            Arc::new(UuidV7Generator),
        );
        Self {
            database,
            purchasing,
            recipes,
        }
    }

    async fn closed(self) {
        drop((self.purchasing, self.recipes));
        self.database.close().await;
    }

    /// An ingredient counted in kilograms.
    async fn article(&self, name: &str) -> Uuid {
        let article = create_article_inner(
            &self.purchasing.ports().await,
            ArticleCreation {
                name: name.to_string(),
                article_type: ArticleType::Ingredient,
                unit: Unit::Kilogram,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                first_offer: None,
            },
        )
        .await
        .expect("the article is created");
        id_of(&article.id)
    }

    /// An offer of 25 kg of the article, priced 9,40 € from 2020-01-01.
    async fn priced(&self, article: Uuid) {
        let supplier = create_supplier_inner(
            &self.purchasing.ports().await,
            SupplierCreation {
                name: "Fournisseur exemple".to_string(),
                note: None,
            },
        )
        .await
        .expect("the supplier is created");
        let offer = add_offer_inner(
            &self.purchasing.ports().await,
            article,
            OfferAddition {
                supplier_id: id_of(&supplier.id),
                pack_size: TypedQuantity {
                    value: "25".to_string(),
                    unit: Unit::Kilogram,
                },
                pack_name: None,
                brand: None,
                range: None,
                label: None,
                link: None,
                note: None,
                variant_id: None,
                price: None,
            },
        )
        .await
        .expect("the offer is added");
        add_purchase_price_inner(
            &self.purchasing.ports().await,
            id_of(&offer.id),
            PurchasePriceAddition {
                date: "2020-01-01".to_string(),
                amount: "9,40".to_string(),
            },
        )
        .await
        .expect("the price is added");
    }

    async fn recipe(&self, name: &str, yielded: TypedQuantity, noun: Option<&str>) -> Uuid {
        let recipe = create_recipe_inner(
            &self.recipes.ports(),
            RecipeCreation {
                name: name.to_string(),
                r#yield: yielded,
                yield_noun: noun.map(str::to_string),
                category_id: None,
                icon: None,
            },
        )
        .await
        .expect("the recipe is created");
        id_of(&recipe.id)
    }

    async fn component(&self, recipe: Uuid, addition: ComponentAddition) {
        add_component_inner(&self.recipes.ports(), recipe, addition)
            .await
            .expect("the component is added");
    }

    async fn read(&self, recipe: Uuid) -> Value {
        json_of(
            read_recipe_inner(&self.recipes.ports(), recipe)
                .await
                .expect("the recipe"),
        )
    }

    async fn cost(&self, recipe: Uuid) -> Value {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let costs = CostsPorts::of(&purchasing, &recipes);
        json_of(
            read_recipe_cost_inner(&costs, recipe)
                .await
                .expect("the cost"),
        )
    }

    /// The purchase prices the cost of the recipe is costed at, with their age today.
    async fn prices(&self, recipe: Uuid) -> Value {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let costs = CostsPorts::of(&purchasing, &recipes);
        json_of(
            read_recipe_cost_and_its_prices_inner(&costs, recipe)
                .await
                .expect("the cost")
                .1,
        )
    }
}

fn quantity(value: &str, unit: Unit) -> TypedQuantity {
    TypedQuantity {
        value: value.to_string(),
        unit,
    }
}

fn id_of(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("an identifier")
}

fn of_article(article: Uuid, value: &str, unit: Unit) -> ComponentAddition {
    ComponentAddition {
        article_id: Some(article),
        recipe_id: None,
        quantity: quantity(value, unit),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
    }
}

fn of_recipe(recipe: Uuid, value: &str, unit: Unit) -> ComponentAddition {
    ComponentAddition {
        article_id: None,
        recipe_id: Some(recipe),
        quantity: quantity(value, unit),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
    }
}

fn named(id: Uuid, name: &str) -> Value {
    json!({"id": id, "name": name})
}

#[tokio::test]
async fn ac1_a_recipe_is_read_with_its_components_its_steps_its_material_cost_and_what_it_misses() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let flour = station.article("Farine exemple").await;
    station.priced(flour).await;
    let sugar = station.article("Sucre exemple").await;
    let base = station
        .recipe("Pâte exemple", quantity("1", Unit::Kilogram), None)
        .await;
    station
        .component(base, of_article(flour, "1", Unit::Kilogram))
        .await;
    let tart = station
        .recipe("Tarte exemple", quantity("8", Unit::Piece), Some("parts"))
        .await;
    station
        .component(tart, of_recipe(base, "2", Unit::Kilogram))
        .await;
    station
        .component(tart, of_article(sugar, "100", Unit::Gram))
        .await;
    for (text, working_time, appliance, appliance_time) in [
        ("Étaler la pâte, un exemple.", Some(10), None, None),
        ("Cuire, un exemple.", None, Some("four"), Some(30)),
    ] {
        add_step_inner(
            &station.recipes.ports(),
            tart,
            StepAddition {
                text: text.to_string(),
                working_time,
                appliance: appliance.map(str::to_string),
                appliance_id: None,
                appliance_time,
                resting_time: None,
            },
        )
        .await
        .expect("the step is added");
    }
    let expected = json!({
        "recipe": station.read(tart).await,
        "cost": station.cost(tart).await,
        "prices": station.prices(tart).await,
    });
    let mut expected_list = json_of(
        list_recipes_inner(&station.recipes.ports())
            .await
            .expect("the recipes"),
    );
    expected_list["next"] = Value::Null;
    station.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let read = answered(&client, "read_recipe", json!({"id": tart})).await;
    let listed = answered(&client, "list_recipes", json!({})).await;

    assert_eq!(without_rounded(read.clone()), expected);
    let recipe = &read["recipe"];
    assert_eq!(recipe["components"][0]["kind"], "recipe");
    assert_eq!(recipe["components"][0]["recipe"]["name"], "Pâte exemple");
    assert_eq!(
        recipe["components"][1]["ingredient"]["name"],
        "Sucre exemple"
    );
    assert_eq!(recipe["steps"].as_array().map(Vec::len), Some(2));
    assert_eq!(recipe["stepTotals"]["workingTime"], 10);
    // 2 kg of the base, 1 kg of flour a kilogram, at 9,40 € the 25 kg: 0,752 €, an at least,
    // the sugar having no price.
    let cost = &read["cost"];
    assert_eq!(
        cost["total"],
        json!({"numerator": "94", "denominator": "125", "rounded": "0,75"})
    );
    assert_eq!(cost["lines"][0]["kind"], "recipe");
    assert_eq!(cost["lines"][1]["outcome"], "missing");
    assert_eq!(
        cost["missing"],
        json!([{
            "article": named(sugar, "Sucre exemple"),
            "paths": [[named(tart, "Tarte exemple")]],
            "reason": "no_offer",
        }])
    );
    // The price of the flour, reached through the base, with its age today.
    let prices = read["prices"].as_array().expect("the prices");
    assert_eq!(prices.len(), 1, "{prices:?}");
    assert_eq!(prices[0]["article"], named(flour, "Farine exemple"));
    assert_eq!(prices[0]["through"], json!(["Pâte exemple"]));
    assert_eq!(prices[0]["date"], "2020-01-01");
    assert!(prices[0]["daysOld"].as_u64() > Some(2000), "{prices:?}");
    // The list holds both recipes, by name, without their components.
    assert_eq!(without_rounded(listed), expected_list);
    closed(client).await;
}

#[tokio::test]
async fn ac2_a_recipe_created_with_components_and_steps_is_read_by_the_operations_journaled_as_the_assistant()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let flour = station.article("Farine exemple").await;
    let category = create_category_inner(
        &station.recipes.ports(),
        CategoryCreation {
            name: "Tartes exemple".to_string(),
            colour: CategoryColour::Gold,
            icon: "cake-slice".to_string(),
        },
    )
    .await
    .expect("the category is created");
    station.closed().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let categories = answered(&client, "list_categories", json!({})).await;
    let base = answered(
        &client,
        "create_recipe",
        json!({"name": "Pâte exemple", "yield": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    let tart = answered(
        &client,
        "create_recipe",
        json!({
            "name": "Tarte exemple",
            "yield": {"value": "8", "unit": "piece"},
            "yieldNoun": "parts",
        }),
    )
    .await;
    let ingredient = answered(
        &client,
        "add_component",
        json!({
            "recipeId": tart["id"],
            "articleId": flour,
            "quantity": {"value": "0,25", "unit": "kilogram"},
            "loss": "12,5",
            "note": "Tamisée, un exemple.",
        }),
    )
    .await;
    answered(
        &client,
        "add_component",
        json!({
            "recipeId": tart["id"],
            "nestedRecipeId": base["id"],
            "quantity": {"value": "1,5", "unit": "kilogram"},
        }),
    )
    .await;
    let step = answered(
        &client,
        "add_step",
        json!({"recipeId": tart["id"], "text": "Cuire, un exemple.", "appliance": "four", "applianceTime": 30}),
    )
    .await;
    answered(
        &client,
        "add_step",
        json!({"recipeId": tart["id"], "text": "Laisser reposer, un exemple.", "restingTime": 60}),
    )
    .await;
    let changed = answered(
        &client,
        "change_recipe",
        json!({
            "id": tart["id"],
            "yield": {"value": "10", "unit": "piece"},
            "yieldNoun": "parts",
            "categoryId": category.id,
        }),
    )
    .await;
    let component = answered(
        &client,
        "change_component",
        json!({
            "recipeId": tart["id"],
            "id": ingredient["id"],
            "quantity": {"value": "300", "unit": "gram"},
            "note": null,
            "loss": null,
        }),
    )
    .await;
    answered(
        &client,
        "change_step",
        json!({"recipeId": tart["id"], "id": step["id"], "workingTime": 5}),
    )
    .await;
    let read = answered(&client, "read_recipe", json!({"id": tart["id"]})).await;
    closed(client).await;

    assert_eq!(categories["categories"][0]["id"], category.id.as_str());
    assert_eq!(
        ingredient["loss"],
        json!({"numerator": "25", "denominator": "2", "rounded": "12,50"})
    );
    assert_eq!(changed["categoryId"], category.id.as_str());
    assert_eq!(component["note"], Value::Null);
    assert_eq!(component["loss"], Value::Null);
    let station = Station::opened(folder.path()).await;
    let tart_id = id_of(tart["id"].as_str().expect("an identifier"));
    let by_the_operations = station.read(tart_id).await;
    assert_eq!(without_rounded(read["recipe"].clone()), by_the_operations);
    assert_eq!(
        by_the_operations["yield"],
        json!({"value": {"numerator": "10", "denominator": "1"}, "unit": "piece"})
    );
    assert_eq!(by_the_operations["categoryId"], category.id.as_str());
    assert_eq!(
        by_the_operations["components"][0]["quantity"],
        json!({"value": {"numerator": "300", "denominator": "1"}, "unit": "gram"})
    );
    assert_eq!(
        by_the_operations["components"][1]["recipe"]["id"],
        base["id"]
    );
    assert_eq!(
        by_the_operations["steps"][0],
        json!({
            "id": step["id"],
            "text": "Cuire, un exemple.",
            "workingTime": 5,
            "appliance": "four",
            "applianceId": null,
            "applianceTime": 30,
            "restingTime": null,
        })
    );
    assert_eq!(
        by_the_operations["steps"][1]["text"],
        "Laisser reposer, un exemple."
    );
    station.closed().await;
    let actors = actors_journaled(folder.path()).await;
    let written = &actors[seeded..];
    assert!(!written.is_empty());
    assert!(
        written
            .iter()
            .all(|actor| *actor == ("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{written:?}"
    );
    let kinds: Vec<String> = entries_journaled(folder.path()).await[seeded..]
        .iter()
        .map(|(kind, action)| format!("{kind} {action}"))
        .collect();
    assert_eq!(
        kinds,
        [
            "recipe created",
            "recipe created",
            "recipe-component created",
            "recipe-component created",
            "recipe-step created",
            "recipe-step created",
            "recipe changed",
            "recipe-component changed",
            "recipe-step changed",
        ]
    );
}

#[tokio::test]
async fn ac3_a_component_that_would_make_a_recipe_contain_itself_writes_nothing_and_names_the_path()
{
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let base = station
        .recipe("Pâte exemple", quantity("1", Unit::Kilogram), None)
        .await;
    let filling = station
        .recipe("Garniture exemple", quantity("1", Unit::Kilogram), None)
        .await;
    let tart = station
        .recipe("Tarte exemple", quantity("1", Unit::Kilogram), None)
        .await;
    station
        .component(tart, of_recipe(filling, "1", Unit::Kilogram))
        .await;
    station
        .component(filling, of_recipe(base, "1", Unit::Kilogram))
        .await;
    let before = [
        station.read(base).await,
        station.read(filling).await,
        station.read(tart).await,
    ];
    station.closed().await;
    let journaled = entries_journaled(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let answer = called(
        &client,
        "add_component",
        json!({"recipeId": base, "nestedRecipeId": tart, "quantity": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    let itself = called(
        &client,
        "add_component",
        json!({"recipeId": base, "nestedRecipeId": base, "quantity": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    closed(client).await;

    let (refusal, _) = refusal_of(&answer);
    assert_eq!(refusal["kind"], "recipe_would_contain_itself", "{refusal}");
    assert_eq!(
        refusal["data"]["path"],
        json!([
            named(base, "Pâte exemple"),
            named(tart, "Tarte exemple"),
            named(filling, "Garniture exemple"),
            named(base, "Pâte exemple"),
        ])
    );
    let (refusal, _) = refusal_of(&itself);
    assert_eq!(refusal["kind"], "recipe_would_contain_itself", "{refusal}");
    assert_eq!(
        refusal["data"]["path"],
        json!([named(base, "Pâte exemple"), named(base, "Pâte exemple")])
    );
    assert_eq!(entries_journaled(folder.path()).await, journaled);
    let station = Station::opened(folder.path()).await;
    let after = [
        station.read(base).await,
        station.read(filling).await,
        station.read(tart).await,
    ];
    assert_eq!(after, before);
    station.closed().await;
}

#[tokio::test]
async fn a_refused_write_of_recipes_writes_nothing_and_names_its_field_or_its_rule() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let flour = station.article("Farine exemple").await;
    let tart = station
        .recipe("Tarte exemple", quantity("1", Unit::Kilogram), None)
        .await;
    let before = station.read(tart).await;
    station.closed().await;
    let journaled = entries_journaled(folder.path()).await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let kilogram = json!({"value": "1", "unit": "kilogram"});

    // (tool, arguments, kind, field)
    let cases = [
        (
            "add_component",
            json!({"recipeId": tart, "articleId": flour, "nestedRecipeId": tart, "quantity": kilogram}),
            "invalid_input",
            Some("articleId"),
        ),
        (
            "add_component",
            json!({"recipeId": tart, "articleId": flour, "quantity": {"value": "douze", "unit": "gram"}}),
            "invalid_input",
            Some("quantity.value"),
        ),
        (
            "add_component",
            json!({"recipeId": tart, "articleId": flour, "quantity": kilogram, "loss": "beaucoup"}),
            "invalid_input",
            Some("loss"),
        ),
        (
            "add_component",
            json!({"recipeId": tart, "articleId": flour, "quantity": kilogram, "loss": "100"}),
            "invalid_input",
            Some("loss"),
        ),
        (
            "add_component",
            json!({"recipeId": tart, "articleId": flour, "quantity": {"value": "0", "unit": "gram"}}),
            "invalid_input",
            Some("quantity"),
        ),
        (
            "add_component",
            json!({"recipeId": tart, "articleId": Uuid::nil(), "quantity": kilogram}),
            "unknown_article",
            None,
        ),
        (
            "create_recipe",
            json!({"name": "Tarte EXEMPLE", "yield": kilogram}),
            "recipe_name_already_used",
            None,
        ),
        (
            "create_recipe",
            json!({"name": "Crème exemple", "yield": kilogram, "colour": "rouge"}),
            "invalid_input",
            Some("colour"),
        ),
        (
            "change_recipe",
            json!({"id": tart, "categoryId": Uuid::nil()}),
            "unknown_category",
            None,
        ),
        (
            "change_recipe",
            json!({"id": tart, "yieldNoun": "parts"}),
            "invalid_input",
            Some("yieldNoun"),
        ),
        (
            "add_step",
            json!({"recipeId": tart, "text": "Cuire, un exemple.", "workingTime": "dix"}),
            "invalid_input",
            Some("workingTime"),
        ),
        (
            "add_step",
            json!({"recipeId": tart, "text": "Cuire, un exemple.", "applianceTime": 30}),
            "invalid_input",
            Some("appliance"),
        ),
        (
            "change_step",
            json!({"recipeId": tart, "id": Uuid::nil(), "text": "Cuire, un exemple."}),
            "unknown_step",
            None,
        ),
        (
            "change_component",
            json!({"recipeId": tart, "id": "abc"}),
            "invalid_input",
            Some("id"),
        ),
        (
            "read_recipe",
            json!({"id": Uuid::nil()}),
            "unknown_recipe",
            None,
        ),
    ];
    for (tool, arguments, kind, field) in cases {
        let answer = called(&client, tool, arguments.clone()).await;
        let (refusal, _) = refusal_of(&answer);
        assert_eq!(refusal["kind"], kind, "{tool} {arguments}: {refusal}");
        if let Some(field) = field {
            assert_eq!(
                refusal["data"]["field"], field,
                "{tool} {arguments}: {refusal}"
            );
        }
    }
    closed(client).await;

    assert_eq!(entries_journaled(folder.path()).await, journaled);
    let station = Station::opened(folder.path()).await;
    assert_eq!(station.read(tart).await, before);
    station.closed().await;
}

#[tokio::test]
async fn ac4_the_tools_of_recipes_have_a_title_and_their_hints_and_none_deletes() {
    let folder = TempDir::new().expect("a temporary folder");
    Station::opened(folder.path()).await.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let tools = within("the tools are listed", client.list_all_tools())
        .await
        .expect("the tools are listed");
    closed(client).await;

    // (name, read only, destructive: changes an existing object)
    let expected = [
        ("add_component", false, false),
        ("add_step", false, false),
        ("change_category", false, true),
        ("change_component", false, true),
        ("change_recipe", false, true),
        ("change_step", false, true),
        ("create_category", false, false),
        ("create_recipe", false, false),
        ("duplicate_recipe", false, false),
        ("list_categories", true, false),
        ("list_recipes", true, false),
        ("move_category", false, true),
        ("move_step", false, true),
        ("read_recipe", true, false),
        ("read_recipe_label", true, false),
    ];
    assert_eq!(expected.map(|(name, _, _)| name), RECIPES_TOOLS);
    let mut listed = Vec::new();
    for tool in tools
        .iter()
        .filter(|tool| RECIPES_TOOLS.contains(&tool.name.as_ref()))
    {
        let title = tool.title.as_deref().unwrap_or_default();
        assert!(!title.is_empty(), "{} has a title", tool.name);
        let annotations = tool.annotations.as_ref().expect("annotated");
        assert_eq!(annotations.title.as_deref(), Some(title), "{}", tool.name);
        assert_eq!(annotations.open_world_hint, Some(false), "{}", tool.name);
        let read_only = annotations.read_only_hint.expect("readOnlyHint");
        assert_eq!(
            annotations.idempotent_hint,
            Some(read_only),
            "{}",
            tool.name
        );
        listed.push((
            tool.name.to_string(),
            read_only,
            annotations.destructive_hint.expect("destructiveHint"),
        ));
    }
    listed.sort();
    let expected: Vec<(String, bool, bool)> = expected
        .iter()
        .map(|(name, read_only, destructive)| (name.to_string(), *read_only, *destructive))
        .collect();
    assert_eq!(listed, expected);
    // The tools of the deletions ask them as requests (CPT-16.3): no other deletes.
    assert!(
        tools
            .iter()
            .filter(|tool| !DELETION_TOOLS.contains(&tool.name.as_ref())
                && !FORECAST_DELETION_TOOLS.contains(&tool.name.as_ref()))
            .all(|tool| !tool.name.contains("delete")
                && !tool.name.contains("remove")
                && !tool
                    .description
                    .as_deref()
                    .unwrap_or_default()
                    .contains("Deletes")),
        "no tool deletes"
    );
}

#[tokio::test]
async fn the_recipes_and_the_categories_are_read_in_pages_of_fifty() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let colours = [CategoryColour::Amber, CategoryColour::Gold];
    for number in 1..=51 {
        station
            .recipe(
                &format!("Recette exemple {number:02}"),
                quantity("1", Unit::Kilogram),
                None,
            )
            .await;
        create_category_inner(
            &station.recipes.ports(),
            CategoryCreation {
                name: format!("Catégorie exemple {number:02}"),
                colour: colours[number % 2],
                icon: "cookie".to_string(),
            },
        )
        .await
        .expect("the category is created");
    }
    station.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    for (tool, list, name) in [
        ("list_recipes", "recipes", "Recette exemple"),
        ("list_categories", "categories", "Catégorie exemple"),
    ] {
        let first = answered(&client, tool, json!({})).await;
        let last = answered(&client, tool, json!({"after": first["next"]})).await;

        let names = |page: &Value| -> Vec<String> {
            page[list]
                .as_array()
                .expect("a list")
                .iter()
                .map(|object| object["name"].as_str().expect("a name").to_string())
                .collect()
        };
        let expected: Vec<String> = (1..=50)
            .map(|number| format!("{name} {number:02}"))
            .collect();
        assert_eq!(names(&first), expected, "{tool}");
        assert_eq!(first["next"], "50", "{tool}");
        assert_eq!(names(&last), [format!("{name} 51")], "{tool}");
        assert_eq!(last["next"], Value::Null, "{tool}");
    }
    closed(client).await;
}

#[tokio::test]
async fn a_field_given_null_is_cleared_and_one_left_out_is_kept() {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let category = create_category_inner(
        &station.recipes.ports(),
        CategoryCreation {
            name: "Tartes exemple".to_string(),
            colour: CategoryColour::Rose,
            icon: "cake-slice".to_string(),
        },
    )
    .await
    .expect("the category is created");
    let tart = station
        .recipe("Tarte exemple", quantity("8", Unit::Piece), Some("parts"))
        .await;
    change_recipe_inner(
        &station.recipes.ports(),
        tart,
        RecipeChange {
            name: None,
            r#yield: None,
            yield_noun: None,
            category_id: Some(Some(id_of(&category.id))),
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        },
    )
    .await
    .expect("the tart is put in its category");
    let step = add_step_inner(
        &station.recipes.ports(),
        tart,
        StepAddition {
            text: "Cuire, un exemple.".to_string(),
            working_time: Some(10),
            appliance: Some("four".to_string()),
            appliance_id: None,
            appliance_time: Some(30),
            resting_time: Some(60),
        },
    )
    .await
    .expect("the step is added");
    station.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let out_of_its_category = answered(
        &client,
        "change_recipe",
        json!({"id": tart, "categoryId": null}),
    )
    .await;
    let in_kilograms = answered(
        &client,
        "change_recipe",
        json!({"id": tart, "yield": {"value": "1,2", "unit": "kilogram"}, "yieldNoun": null}),
    )
    .await;
    let renamed = answered(
        &client,
        "change_recipe",
        json!({"id": tart, "name": "Tarte exemple renommée"}),
    )
    .await;
    let without_appliance = answered(
        &client,
        "change_step",
        json!({"recipeId": tart, "id": step.id, "appliance": null, "applianceTime": null}),
    )
    .await;
    let without_times = answered(
        &client,
        "change_step",
        json!({"recipeId": tart, "id": step.id, "workingTime": null, "restingTime": null}),
    )
    .await;
    let read = answered(&client, "read_recipe", json!({"id": tart})).await;
    closed(client).await;

    // Each change clears what it gives as null and keeps what it leaves out.
    assert_eq!(out_of_its_category["categoryId"], Value::Null);
    assert_eq!(out_of_its_category["yieldNoun"], "parts");
    assert_eq!(in_kilograms["yieldNoun"], Value::Null);
    assert_eq!(in_kilograms["name"], "Tarte exemple");
    assert_eq!(renamed["yield"]["unit"], "kilogram");
    assert_eq!(
        without_appliance,
        json!({
            "id": step.id,
            "text": "Cuire, un exemple.",
            "workingTime": 10,
            "appliance": null,
            "applianceId": null,
            "applianceTime": null,
            "restingTime": 60,
        })
    );
    assert_eq!(without_times["workingTime"], Value::Null);
    assert_eq!(without_times["restingTime"], Value::Null);
    let station = Station::opened(folder.path()).await;
    let by_the_operations = station.read(tart).await;
    station.closed().await;
    assert_eq!(without_rounded(read["recipe"].clone()), by_the_operations);
    assert_eq!(renamed["name"], "Tarte exemple renommée");
    assert_eq!(by_the_operations["name"], "Tarte exemple renommée");
    assert_eq!(by_the_operations["categoryId"], Value::Null);
    assert_eq!(by_the_operations["yieldNoun"], Value::Null);
    assert_eq!(
        by_the_operations["yield"],
        json!({"value": {"numerator": "6", "denominator": "5"}, "unit": "kilogram"})
    );
    assert_eq!(
        by_the_operations["steps"],
        json!([{
            "id": step.id,
            "text": "Cuire, un exemple.",
            "workingTime": null,
            "appliance": null,
            "applianceId": null,
            "applianceTime": null,
            "restingTime": null,
        }])
    );
}

#[tokio::test]
async fn cpt_25_9_ac4_an_assistant_creates_a_recipe_in_a_category_and_changes_its_icon_and_a_key_outside_the_catalogue_is_refused()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let category = create_category_inner(
        &station.recipes.ports(),
        CategoryCreation {
            name: "Tartes exemple".to_string(),
            colour: CategoryColour::Gold,
            icon: "citrus".to_string(),
        },
    )
    .await
    .expect("the category is created");
    station.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let kilogram = json!({"value": "1", "unit": "kilogram"});

    let suggested = answered(
        &client,
        "create_recipe",
        json!({"name": "Tartelette citron", "yield": kilogram, "categoryId": category.id}),
    )
    .await;
    let of_its_category = answered(
        &client,
        "create_recipe",
        json!({"name": "Exemple 42", "yield": kilogram, "categoryId": category.id}),
    )
    .await;
    let given = answered(
        &client,
        "create_recipe",
        json!({"name": "Exemple 43", "yield": kilogram, "icon": "macaron"}),
    )
    .await;
    let changed = answered(
        &client,
        "change_recipe",
        json!({"id": suggested["id"], "icon": "chou"}),
    )
    .await;
    let read = answered(&client, "read_recipe", json!({"id": suggested["id"]})).await;
    let refused_creation = called(
        &client,
        "create_recipe",
        json!({"name": "Exemple 44", "yield": kilogram, "icon": "exemple"}),
    )
    .await;
    let refused_change = called(
        &client,
        "change_recipe",
        json!({"id": suggested["id"], "icon": "Chou"}),
    )
    .await;
    closed(client).await;

    assert_eq!(suggested["icon"], "tartelette");
    assert_eq!(of_its_category["icon"], "citrus");
    assert_eq!(given["icon"], "macaron");
    assert_eq!(changed["icon"], "chou");
    assert_eq!(read["recipe"]["icon"], "chou");
    for answer in [&refused_creation, &refused_change] {
        let (refusal, _) = refusal_of(answer);
        assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
        assert_eq!(refusal["data"]["field"], "icon", "{refusal}");
    }
}

#[tokio::test]
async fn an_assistant_creates_changes_and_moves_a_category_and_puts_a_recipe_in_it_journaled_with_its_name()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    create_category_inner(
        &station.recipes.ports(),
        CategoryCreation {
            name: "Tartes exemple".to_string(),
            colour: CategoryColour::Gold,
            icon: "tarte".to_string(),
        },
    )
    .await
    .expect("the category is created");
    station.closed().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let created = answered(
        &client,
        "create_category",
        json!({"name": "Viennoiseries exemple", "colour": "amber", "icon": "croissant"}),
    )
    .await;
    let changed = answered(
        &client,
        "change_category",
        json!({"id": created["id"], "name": "Viennoiseries", "colour": "copper"}),
    )
    .await;
    let moved = answered(
        &client,
        "move_category",
        json!({"id": created["id"], "position": 1}),
    )
    .await;
    let recipe = answered(
        &client,
        "create_recipe",
        json!({"name": "Croissant exemple", "yield": {"value": "12", "unit": "piece"}, "yieldNoun": "croissants"}),
    )
    .await;
    let put = answered(
        &client,
        "change_recipe",
        json!({"id": recipe["id"], "categoryId": created["id"]}),
    )
    .await;
    let used = called(
        &client,
        "create_category",
        json!({"name": "tartes EXEMPLE", "colour": "rose", "icon": "tarte"}),
    )
    .await;
    let unknown_colour = called(
        &client,
        "create_category",
        json!({"name": "Exemple", "colour": "purple", "icon": "tarte"}),
    )
    .await;
    let out_of_the_order = called(
        &client,
        "move_category",
        json!({"id": created["id"], "position": 0}),
    )
    .await;
    closed(client).await;

    assert_eq!(created["name"], "Viennoiseries exemple");
    assert_eq!(created["icon"], "croissant");
    assert_eq!(changed["name"], "Viennoiseries");
    assert_eq!(changed["colour"], "copper");
    assert_eq!(changed["icon"], "croissant");
    let order: Vec<&str> = moved["categories"]
        .as_array()
        .expect("the categories")
        .iter()
        .map(|category| category["name"].as_str().expect("a name"))
        .collect();
    assert_eq!(order, ["Viennoiseries", "Tartes exemple"]);
    assert_eq!(put["categoryId"], created["id"]);
    let (refusal, _) = refusal_of(&used);
    assert_eq!(refusal["kind"], "category_name_already_used", "{refusal}");
    let (refusal, _) = refusal_of(&unknown_colour);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    let (refusal, _) = refusal_of(&out_of_the_order);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    let actors = actors_journaled(folder.path()).await;
    let written = &actors[seeded..];
    assert!(written.len() >= 4, "{written:?}");
    assert!(
        written
            .iter()
            .all(|actor| *actor == ("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{written:?}"
    );
}

#[tokio::test]
async fn an_ingredient_pinned_on_an_offer_or_asking_for_a_variant_is_costed_there() {
    let folder = TempDir::new().expect("a temporary folder");
    Station::opened(folder.path()).await.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let supplier = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Chocolat exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;
    let mut offers = Vec::new();
    for amount in ["10", "20"] {
        let offer = answered(
            &client,
            "add_offer",
            json!({"articleId": article["id"], "supplierId": supplier["id"],
                   "packSize": {"value": "1", "unit": "kilogram"}}),
        )
        .await;
        answered(
            &client,
            "add_purchase_price",
            json!({"offerId": offer["id"], "date": "2020-01-01", "amount": amount}),
        )
        .await;
        offers.push(offer["id"].clone());
    }
    let recipe = answered(
        &client,
        "create_recipe",
        json!({"name": "Ganache exemple", "yield": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    let component = answered(
        &client,
        "add_component",
        json!({"recipeId": recipe["id"], "articleId": article["id"],
               "quantity": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    let change = |field: &str, value: Value| {
        let mut arguments = json!({"recipeId": recipe["id"], "id": component["id"]});
        arguments[field] = value;
        arguments
    };
    let total = |read: &Value| read["cost"]["total"]["rounded"].clone();

    let preferred = answered(&client, "read_recipe", json!({"id": recipe["id"]})).await;
    let pinned = answered(
        &client,
        "change_component",
        change("offerId", offers[1].clone()),
    )
    .await;
    let at_the_pinned = answered(&client, "read_recipe", json!({"id": recipe["id"]})).await;
    answered(&client, "change_component", change("offerId", Value::Null)).await;
    let back = answered(&client, "read_recipe", json!({"id": recipe["id"]})).await;
    let created = answered(
        &client,
        "create_variants",
        json!({"articleId": article["id"], "firstName": "64 %", "name": "70 %"}),
    )
    .await;
    let seventy = created["variants"]
        .as_array()
        .expect("the variants")
        .iter()
        .find(|variant| variant["name"] == "70 %")
        .expect("the variant 70 %")["id"]
        .clone();
    let offer = answered(
        &client,
        "add_offer",
        json!({"articleId": article["id"], "supplierId": supplier["id"], "variantId": seventy,
               "packSize": {"value": "1", "unit": "kilogram"}}),
    )
    .await;
    answered(
        &client,
        "add_purchase_price",
        json!({"offerId": offer["id"], "date": "2020-01-01", "amount": "30"}),
    )
    .await;
    let asking = answered(
        &client,
        "change_component",
        change("variantId", seventy.clone()),
    )
    .await;
    let at_the_variant = answered(&client, "read_recipe", json!({"id": recipe["id"]})).await;
    let unknown = called(
        &client,
        "change_component",
        change("variantId", json!(Uuid::nil())),
    )
    .await;
    answered(
        &client,
        "change_component",
        change("variantId", Value::Null),
    )
    .await;
    let any = answered(&client, "read_recipe", json!({"id": recipe["id"]})).await;
    closed(client).await;

    assert_eq!(total(&preferred), "10,00");
    assert_eq!(pinned["offerId"], offers[1]);
    assert_eq!(
        at_the_pinned["recipe"]["components"][0]["offerId"],
        offers[1]
    );
    assert_eq!(total(&at_the_pinned), "20,00");
    assert_eq!(back["recipe"]["components"][0]["offerId"], Value::Null);
    assert_eq!(total(&back), "10,00");
    assert_eq!(asking["variantId"], seventy);
    assert_eq!(
        at_the_variant["recipe"]["components"][0]["variantId"],
        seventy
    );
    assert_eq!(total(&at_the_variant), "30,00");
    let (refusal, _) = refusal_of(&unknown);
    assert_eq!(refusal["kind"], "invalid_input", "{refusal}");
    assert_eq!(refusal["data"]["field"], "variantId", "{refusal}");
    assert_eq!(any["recipe"]["components"][0]["variantId"], Value::Null);
    assert_eq!(total(&any), "10,00");
    // The price the line is costed at, with its age.
    assert_eq!(at_the_variant["prices"][0]["componentId"], component["id"]);
    assert_eq!(at_the_variant["prices"][0]["date"], "2020-01-01");
    assert!(at_the_variant["prices"][0]["daysOld"].is_u64());
    let actors = actors_journaled(folder.path()).await;
    assert!(
        actors
            .iter()
            .all(|actor| *actor == ("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{actors:?}"
    );
}

#[tokio::test]
async fn an_ingredient_added_pinned_on_an_offer_or_asking_for_a_variant_is_costed_there_journaled_as_one_creation_and_a_wrong_one_writes_nothing()
 {
    let folder = TempDir::new().expect("a temporary folder");
    Station::opened(folder.path()).await.closed().await;
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;
    let supplier = answered(
        &client,
        "create_supplier",
        json!({"name": "Fournisseur exemple"}),
    )
    .await;
    let article = answered(
        &client,
        "create_article",
        json!({"name": "Chocolat exemple", "type": "ingredient", "unit": "kilogram"}),
    )
    .await;
    let mut offers = Vec::new();
    let mut seventy = Value::Null;
    for amount in ["10", "20", "30"] {
        if amount == "30" {
            // The variants are created once the article has its first offers, which go to the
            // first variant; the last offer is one of the variant 70 %.
            let created = answered(
                &client,
                "create_variants",
                json!({"articleId": article["id"], "firstName": "64 %", "name": "70 %"}),
            )
            .await;
            seventy = created["variants"]
                .as_array()
                .expect("the variants")
                .iter()
                .find(|variant| variant["name"] == "70 %")
                .expect("the variant 70 %")["id"]
                .clone();
        }
        let mut addition = json!({"articleId": article["id"], "supplierId": supplier["id"],
                                  "packSize": {"value": "1", "unit": "kilogram"}});
        if !seventy.is_null() {
            addition["variantId"] = seventy.clone();
        }
        let offer = answered(&client, "add_offer", addition).await;
        answered(
            &client,
            "add_purchase_price",
            json!({"offerId": offer["id"], "date": "2020-01-01", "amount": amount}),
        )
        .await;
        offers.push(offer["id"].clone());
    }
    let recipe = |name: &str| json!({"name": name, "yield": {"value": "1", "unit": "kilogram"}});
    let pinned_recipe = answered(&client, "create_recipe", recipe("Ganache exemple")).await;
    let asking_recipe = answered(&client, "create_recipe", recipe("Glaçage exemple")).await;
    let kilogram = json!({"value": "1", "unit": "kilogram"});
    let journaled = entries_journaled(folder.path()).await;

    let pinned = answered(
        &client,
        "add_component",
        json!({"recipeId": pinned_recipe["id"], "articleId": article["id"],
               "quantity": kilogram, "offerId": offers[1]}),
    )
    .await;
    let asking = answered(
        &client,
        "add_component",
        json!({"recipeId": asking_recipe["id"], "articleId": article["id"],
               "quantity": kilogram, "variantId": seventy}),
    )
    .await;
    let at_the_pinned = answered(&client, "read_recipe", json!({"id": pinned_recipe["id"]})).await;
    let at_the_variant = answered(&client, "read_recipe", json!({"id": asking_recipe["id"]})).await;
    let written = entries_journaled(folder.path()).await;
    // (arguments, field)
    let cases = [
        (
            json!({"recipeId": pinned_recipe["id"], "articleId": article["id"],
                   "quantity": kilogram, "offerId": Uuid::nil()}),
            "offerId",
        ),
        (
            json!({"recipeId": pinned_recipe["id"], "articleId": article["id"],
                   "quantity": kilogram, "variantId": Uuid::nil()}),
            "variantId",
        ),
        (
            json!({"recipeId": pinned_recipe["id"], "articleId": article["id"],
                   "quantity": kilogram, "offerId": offers[2], "variantId": seventy}),
            "variantId",
        ),
        (
            json!({"recipeId": pinned_recipe["id"], "nestedRecipeId": asking_recipe["id"],
                   "quantity": kilogram, "offerId": offers[1]}),
            "offerId",
        ),
        (
            json!({"recipeId": pinned_recipe["id"], "nestedRecipeId": asking_recipe["id"],
                   "quantity": kilogram, "variantId": seventy}),
            "variantId",
        ),
    ];
    let mut refusals = Vec::new();
    for (arguments, field) in cases {
        let answer = called(&client, "add_component", arguments.clone()).await;
        let (refusal, _) = refusal_of(&answer);
        refusals.push((refusal["kind"].clone(), refusal["data"]["field"].clone()));
        assert_eq!(
            refusals.last(),
            Some(&(json!("invalid_input"), json!(field))),
            "{arguments}: {refusal}"
        );
    }
    let total = |read: &Value| read["cost"]["total"]["rounded"].clone();
    let after_the_refusals = entries_journaled(folder.path()).await;
    closed(client).await;

    assert_eq!(pinned["offerId"], offers[1]);
    assert_eq!(pinned["variantId"], Value::Null);
    assert_eq!(
        at_the_pinned["recipe"]["components"][0]["offerId"],
        offers[1]
    );
    assert_eq!(total(&at_the_pinned), "20,00");
    assert_eq!(asking["variantId"], seventy);
    assert_eq!(asking["offerId"], Value::Null);
    assert_eq!(
        at_the_variant["recipe"]["components"][0]["variantId"],
        seventy
    );
    assert_eq!(total(&at_the_variant), "30,00");
    let creation = ("recipe-component".to_string(), "created".to_string());
    assert_eq!(written[journaled.len()..], [creation.clone(), creation]);
    assert_eq!(after_the_refusals, written);
}

/// "Four ventilé" of "6 kW" used at "60 %", created by the person at the station on the database of
/// `folder` as the application composes the venue: its identifier.
async fn four_ventile_on(folder: &Path) -> Uuid {
    let database = Database::open(folder).await.expect("the database opens");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station is made");
    let venue = VenueSettings::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(SystemClock),
        Arc::new(UuidV7Generator),
        Arc::new(VenueTime::reading(&database, Arc::new(SystemClock))),
    );
    let created = create_appliance_inner(
        &venue.ports().await,
        ApplianceCreation {
            name: "Four ventil\u{E9}".to_string(),
            power: "6 kW".to_string(),
            utilisation: "60 %".to_string(),
        },
    )
    .await
    .expect("the appliance is created");
    drop(venue);
    database.close().await;
    id_of(&created.id)
}

/// CPT-11.9 AC3 and AC4: the tools of the steps take an appliance by its identifier or by a name,
/// keep a name that matches none, refuse an identifier none has on its field, name the appliance
/// in their answers, and journal each step as the assistant.
#[tokio::test]
async fn cpt_11_9_ac3_ac4_a_step_takes_its_appliance_by_its_identifier_or_by_a_name_journaled_as_the_assistant()
 {
    let folder = TempDir::new().expect("a temporary folder");
    let station = Station::opened(folder.path()).await;
    let tart = station
        .recipe("Tarte exemple", quantity("8", Unit::Piece), Some("parts"))
        .await;
    station.closed().await;
    let oven = four_ventile_on(folder.path()).await;
    let seeded = actors_journaled(folder.path()).await.len();
    let (client, _stderr) = client_on(folder.path(), CLIENT_NAME).await;

    let by_its_identifier = answered(
        &client,
        "add_step",
        json!({"recipeId": tart, "text": "Cuire les fonds.", "applianceId": oven, "applianceTime": 25}),
    )
    .await;
    let by_its_name = answered(
        &client,
        "add_step",
        json!({"recipeId": tart, "text": "Cuire la garniture.", "appliance": "four VENTILE", "applianceTime": 10}),
    )
    .await;
    let without_an_appliance = answered(
        &client,
        "add_step",
        json!({"recipeId": tart, "text": "Gratiner.", "appliance": "Four \u{E0} sole", "applianceTime": 5}),
    )
    .await;
    let changed = answered(
        &client,
        "change_step",
        json!({"recipeId": tart, "id": without_an_appliance["id"], "applianceId": oven}),
    )
    .await;
    let journaled = entries_journaled(folder.path()).await.len();
    let unknown = called(
        &client,
        "change_step",
        json!({"recipeId": tart, "id": by_its_name["id"], "applianceId": Uuid::nil()}),
    )
    .await;
    let unknown_added = called(
        &client,
        "add_step",
        json!({"recipeId": tart, "text": "Cuire.", "applianceId": Uuid::nil(), "applianceTime": 5}),
    )
    .await;
    closed(client).await;

    let oven = json!(oven.to_string());
    let uses = |step: &Value| (step["appliance"].clone(), step["applianceId"].clone());
    let as_used = (json!("Four ventil\u{E9}"), oven.clone());
    assert_eq!(uses(&by_its_identifier), as_used);
    assert_eq!(uses(&by_its_name), as_used);
    assert_eq!(
        uses(&without_an_appliance),
        (json!("Four \u{E0} sole"), Value::Null)
    );
    assert_eq!(uses(&changed), as_used);
    for answer in [&unknown, &unknown_added] {
        let (refusal, _) = refusal_of(answer);
        assert_eq!(
            (refusal["kind"].clone(), refusal["data"].clone()),
            (json!("unknown_appliance"), json!({"field": "applianceId"})),
            "{refusal}"
        );
    }
    assert_eq!(entries_journaled(folder.path()).await.len(), journaled);
    let station = Station::opened(folder.path()).await;
    let read = station.read(tart).await;
    station.closed().await;
    assert_eq!(
        read["stepTotals"]["applianceTimes"],
        json!([{"appliance": "Four ventil\u{E9}", "time": 40}])
    );
    let actors = actors_journaled(folder.path()).await;
    let written = &actors[seeded..];
    assert_eq!(written.len(), 4);
    assert!(
        written
            .iter()
            .all(|actor| *actor == ("assistant".to_string(), Some(CLIENT_NAME.to_string()))),
        "{written:?}"
    );
}

/// The actor of every write of the tools: the assistant, under the name its client declared.
fn the_assistant() -> (String, Option<String>) {
    ("assistant".to_string(), Some(CLIENT_NAME.to_string()))
}

/// The recipe as the operation of the commands reads it, on the example data.
async fn read_on_the_example(folder: &Path, id: Uuid) -> Value {
    let station = mcp_example_support::Station::opened(folder).await;
    let read = read_recipe_inner(&station.recipes.ports(), id)
        .await
        .expect("the recipe is read");
    station.closed().await;
    json_of(read)
}

/// The identifiers of the steps of a recipe read, in their order.
fn step_ids(recipe: &Value) -> Vec<Value> {
    recipe["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| step["id"].clone())
        .collect()
}

/// CPT-16.15 AC2: "Pâte sucrée" of the example data duplicated through `duplicate_recipe` is read,
/// by the tool and by the operation of the commands, as "Pâte sucrée (copie)" with its 4
/// components and its 2 steps, every entry of the call journaled with the assistant as its actor.
#[tokio::test]
async fn cpt_16_15_ac2_pate_sucree_duplicated_by_the_assistant_is_read_with_its_components_and_steps_journaled_as_the_assistant()
 {
    let folder = mcp_example_support::example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let client = mcp_example_support::client_on(folder.path()).await;

    let copy = answered(
        &client,
        "duplicate_recipe",
        json!({"id": recipe_id::PATE_SUCREE}),
    )
    .await;
    let copy_id = id_of(copy["id"].as_str().expect("an identifier"));
    let read = answered(&client, "read_recipe", json!({"id": copy_id})).await;
    closed(client).await;
    let operation = read_on_the_example(folder.path(), copy_id).await;

    assert_ne!(copy_id, recipe_id::PATE_SUCREE);
    for recipe in [&copy, &read["recipe"], &operation] {
        assert_eq!(recipe["name"], "P\u{E2}te sucr\u{E9}e (copie)", "{recipe}");
        assert_eq!(recipe["components"].as_array().map(Vec::len), Some(4));
        assert_eq!(recipe["steps"].as_array().map(Vec::len), Some(2));
    }
    assert_eq!(without_rounded(read["recipe"].clone()), operation);
    let written = actors_journaled(folder.path()).await[seeded..].to_vec();
    assert!(!written.is_empty(), "the copy is journaled");
    assert!(
        written.iter().all(|actor| *actor == the_assistant()),
        "{written:?}"
    );
}

/// CPT-16.15 AC3: the tart's second step moved to the first place through `move_step` is answered
/// first by `read_recipe`, the first after it and the others in their order, by the tool and by
/// the operation of the commands, journaled with the assistant as its actor.
#[tokio::test]
async fn cpt_16_15_ac3_the_tarts_second_step_moved_first_is_read_first_and_the_others_follow() {
    let folder = mcp_example_support::example_folder().await;
    let seeded = actors_journaled(folder.path()).await.len();
    let before = step_ids(&read_on_the_example(folder.path(), recipe_id::TARTELETTE).await);
    let client = mcp_example_support::client_on(folder.path()).await;

    let moved = answered(
        &client,
        "move_step",
        json!({"recipeId": recipe_id::TARTELETTE, "id": before[1], "position": 1}),
    )
    .await;
    let read = answered(&client, "read_recipe", json!({"id": recipe_id::TARTELETTE})).await;
    closed(client).await;

    assert!(before.len() > 2, "the tart has more than two steps");
    let mut expected = before.clone();
    expected.swap(0, 1);
    assert_eq!(step_ids(&read["recipe"]), expected);
    assert_eq!(step_ids(&moved), expected);
    assert_eq!(
        step_ids(&read_on_the_example(folder.path(), recipe_id::TARTELETTE).await),
        expected
    );
    assert_eq!(
        actors_journaled(folder.path()).await[seeded..],
        [the_assistant()]
    );
}

/// The tab Étiquette of the recipe as the operation of the commands reads it, on the example data
/// at the set's today.
async fn label_on_the_example(folder: &Path, id: Uuid) -> Value {
    use comptoir_labelling::LabellingPorts;
    use comptoir_lib::commands::read_recipe_label_inner;
    use comptoir_lib::labelling::LabellingOnSqlite;
    let station = mcp_example_support::Station::opened(folder).await;
    let read = {
        let purchasing = station.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &station.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        read_recipe_label_inner(ports, purchasing.unit, purchasing.station_time, id)
            .await
            .expect("the label is read")
    };
    station.closed().await;
    json_of(read)
}

/// The words of the tag of each allergen of a list, and what brings it.
fn brought(allergens: &Value) -> Vec<(&str, &str)> {
    (allergens.as_array().expect("allergens").iter())
        .map(|one| {
            (
                one["tag"]["shown"].as_str().expect("its words"),
                one["broughtBy"].as_str().expect("what brings it"),
            )
        })
        .collect()
}

/// A list as its runs write it, the bold words between two asterisks.
fn written(runs: &Value) -> String {
    (runs.as_array().expect("the runs").iter())
        .map(|run| {
            let text = run["text"].as_str().expect("its words");
            if run["bold"] == true {
                format!("**{text}**")
            } else {
                text.to_string()
            }
        })
        .collect()
}

/// CPT-26.14 AC2: the tartelette's label read by the assistant on the example data: gluten with
/// its cereal blé, œufs and lait with what brings each, 2 065 kJ and 494 kcal per 100 g and per
/// piece beside their exact values, the list of CPT-26.8 and the citron vert to complete; every
/// word as the operation of the commands writes it.
#[tokio::test]
async fn cpt_26_14_ac2_the_tartelettes_label_read_by_the_assistant_gives_its_allergens_its_values_and_its_list()
 {
    use comptoir_example_data::article_id;
    let folder = mcp_example_support::example_folder().await;
    let client = mcp_example_support::client_on(folder.path()).await;

    let read = answered(
        &client,
        "read_recipe_label",
        json!({"id": recipe_id::TARTELETTE}),
    )
    .await;
    closed(client).await;
    let operation = label_on_the_example(folder.path(), recipe_id::TARTELETTE).await;

    assert_eq!(
        mcp_example_support::without_exact(without_rounded(read.clone())),
        operation
    );
    assert_eq!(
        brought(&read["allergens"]),
        [
            ("Gluten (blé)", "Crème citron, pâte sucrée, par farine T55"),
            (
                "Œufs",
                "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides"
            ),
            (
                "Lait",
                "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %"
            ),
        ]
    );
    assert_eq!(read["traces"], json!([]));
    let table = &read["values"]["table"];
    assert_eq!(table["columns"], json!(["Pour 100 g", "Une pièce"]));
    assert_eq!(
        table["rows"][0],
        json!({"label": "Énergie", "values": ["494 kcal", "494 kcal"], "muted": false})
    );
    assert!(
        (read["label"]["declaration"].as_str())
            .is_some_and(|declared| declared.contains("énergie 2\u{202F}065 kJ / 494 kcal")),
        "{}",
        read["label"]
    );
    // reference-cases.md: the batch of 24 781,0025 kJ and 5 925,675 kcal divided by its 12
    // pieces of 100 g, 2 065,083541… kJ = 9 912 401 / 4 800 and 493,80625 kcal = 79 009 / 160,
    // the same per 100 g and per piece.
    for per in ["perHundredGrams", "perPiece"] {
        let exact = &read["exact"][per];
        assert_eq!(
            exact["energyKj"],
            json!({"numerator": "9912401", "denominator": "4800", "rounded": "2065,08"}),
            "{per}"
        );
        assert_eq!(
            exact["energyKcal"],
            json!({"numerator": "79009", "denominator": "160", "rounded": "493,81"}),
            "{per}"
        );
    }
    assert_eq!(
        written(&read["label"]["list"]),
        "**Ingrédients : **crème citron (jus de citron, **beurre**, sucre, crème pâtissière \
         vanille (**œufs**, sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, \
         **beurre**, sucre, **œufs**), meringue italienne (sucre, **œufs**), citron vert, \
         **beurre**."
    );
    assert_eq!(
        read["toType"],
        json!([{
            "label": "Citron vert",
            "detail": "allergènes et valeurs pas saisis",
            "opens": {"kind": "article", "articleId": article_id::CITRON_VERT.to_string()},
        }])
    );
}
