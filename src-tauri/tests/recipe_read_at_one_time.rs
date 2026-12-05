//! The read of a recipe on SQLite, outside any write unit, in one read transaction (CPT-10.3): the
//! recipe, the articles of its ingredients and the recipes it nests are read as the database was
//! at the first read of the transaction, whatever the window or the assistant writes meanwhile.

use std::sync::Arc;

use comptoir_lib::adapters::{SystemClock, UuidV7Generator, VenueTime};
use comptoir_lib::commands::{
    add_component_inner, change_article_inner, create_article_inner, create_recipe_inner,
    delete_recipe_inner, read_recipe_inner, remove_component_inner,
};
use comptoir_lib::contract::{
    ArticleChange, ArticleCreation, ArticleType, ComponentAddition, RecipeCreation, TypedQuantity,
    Unit,
};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::{Recipes, recipe_and_what_it_holds_in};
use comptoir_recipes::{RecipeId, RecipeRepository};
use comptoir_sqlite::{Database, SqliteReadUnit};
use tempfile::TempDir;
use uuid::Uuid;

fn quantity(value: &str, unit: Unit) -> TypedQuantity {
    TypedQuantity {
        value: value.to_string(),
        unit,
    }
}

fn id_of(text: &str) -> Uuid {
    Uuid::parse_str(text).expect("an identifier")
}

async fn a_recipe(recipes: &Recipes, name: &str) -> Uuid {
    let created = create_recipe_inner(
        &recipes.ports(),
        RecipeCreation {
            name: name.to_string(),
            r#yield: quantity("1", Unit::Kilogram),
            yield_noun: None,
            category_id: None,
            icon: None,
        },
    )
    .await
    .expect("the recipe is created");
    id_of(&created.id)
}

async fn a_component(recipes: &Recipes, recipe: Uuid, addition: ComponentAddition) -> Uuid {
    let added = add_component_inner(&recipes.ports(), recipe, addition)
        .await
        .expect("the component is added");
    let added = serde_json::to_value(added).expect("JSON");
    id_of(added["id"].as_str().expect("an identifier"))
}

#[tokio::test]
async fn a_recipe_is_read_as_it_was_at_the_first_read_whatever_is_written_meanwhile() {
    let folder = TempDir::new().expect("a temporary folder");
    let database = Database::open(folder.path())
        .await
        .expect("the database opens");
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
    let flour = create_article_inner(
        &purchasing.ports().await,
        ArticleCreation {
            name: "Farine exemple".to_string(),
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
    let flour = id_of(&flour.id);
    let base = a_recipe(&recipes, "Pâte exemple").await;
    let tart = a_recipe(&recipes, "Tarte exemple").await;
    let nesting = a_component(
        &recipes,
        tart,
        ComponentAddition {
            article_id: None,
            recipe_id: Some(base),
            quantity: quantity("1", Unit::Kilogram),
            note: None,
            loss: None,
            offer_id: None,
            variant_id: None,
        },
    )
    .await;
    a_component(
        &recipes,
        tart,
        ComponentAddition {
            article_id: Some(flour),
            recipe_id: None,
            quantity: quantity("2", Unit::Kilogram),
            note: None,
            loss: None,
            offer_id: None,
            variant_id: None,
        },
    )
    .await;
    let before = serde_json::to_value(
        read_recipe_inner(&recipes.ports(), tart)
            .await
            .expect("the tart"),
    )
    .expect("JSON");

    let reads = SqliteReadUnit::new(database.pool().clone());
    let read = reads
        .read(async |stores| {
            // The first read of the transaction: what it reads is the database as it is now.
            let id: RecipeId = tart.into();
            stores.find_recipe_for_change(id).await?;
            // Meanwhile, from other connections: the nested recipe taken out and deleted, the
            // flour renamed.
            remove_component_inner(&recipes.ports(), tart, nesting)
                .await
                .expect("the nesting is removed");
            delete_recipe_inner(&recipes.ports(), base)
                .await
                .expect("the base is deleted");
            change_article_inner(
                &purchasing.ports().await,
                flour,
                ArticleChange {
                    name: Some("Farine exemple renommée".to_string()),
                    article_type: None,
                    unit: None,
                    piece_weight: None,
                    litre_weight: None,
                    icon: None,
                },
            )
            .await
            .expect("the flour is renamed");
            recipe_and_what_it_holds_in(stores, id).await
        })
        .await
        .expect("the read")
        .expect("the tart");

    assert_eq!(read.recipe.components().len(), 2);
    let nested: Vec<_> = read
        .nested_recipes
        .iter()
        .map(|nested| (Uuid::from(nested.id), nested.name.value().to_string()))
        .collect();
    assert_eq!(nested, [(base, "Pâte exemple".to_string())]);
    let ingredients: Vec<_> = read
        .ingredients
        .iter()
        .map(|ingredient| (Uuid::from(ingredient.id), ingredient.name.clone()))
        .collect();
    assert_eq!(ingredients, [(flour, "Farine exemple".to_string())]);
    // Read again, the tart is as the writes left it.
    let after = serde_json::to_value(
        read_recipe_inner(&recipes.ports(), tart)
            .await
            .expect("the tart"),
    )
    .expect("JSON");
    assert_eq!(before["components"].as_array().map(Vec::len), Some(2));
    assert_eq!(after["components"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        after["components"][0]["ingredient"]["name"],
        "Farine exemple renommée"
    );
    drop((purchasing, recipes));
    database.close().await;
}
