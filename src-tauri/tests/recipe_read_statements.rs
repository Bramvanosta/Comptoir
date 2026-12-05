//! A recipe read at one time on SQLite (`RecipeReadAtOneTime`, CPT-10.3) asks as many statements
//! whatever the number of its ingredients and of the recipes it nests. The statements are counted
//! by `comptoir_sqlite::testing::statements`, this test alone in its binary.

use std::sync::Arc;

use comptoir_lib::adapters::{SystemClock, UuidV7Generator, VenueTime};
use comptoir_lib::commands::{add_component_inner, create_article_inner, create_recipe_inner};
use comptoir_lib::contract::{
    ArticleCreation, ArticleType, ComponentAddition, RecipeCreation, TypedQuantity, Unit,
};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::{RecipeReadAtOneTime, Recipes};
use comptoir_recipes::RecipeAndWhatItHoldsReading;
use comptoir_sqlite::Database;
use tempfile::TempDir;
use uuid::Uuid;

fn kilogram() -> TypedQuantity {
    TypedQuantity {
        value: "1".to_string(),
        unit: Unit::Kilogram,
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
            r#yield: kilogram(),
            yield_noun: None,
            category_id: None,
            icon: None,
        },
    )
    .await
    .expect("the recipe is created");
    id_of(&created.id)
}

async fn holding(recipes: &Recipes, recipe: Uuid, article: Option<Uuid>, nested: Option<Uuid>) {
    add_component_inner(
        &recipes.ports(),
        recipe,
        ComponentAddition {
            article_id: article,
            recipe_id: nested,
            quantity: kilogram(),
            note: None,
            loss: None,
            offer_id: None,
            variant_id: None,
        },
    )
    .await
    .expect("the component is added");
}

#[tokio::test]
async fn a_recipe_read_at_one_time_asks_as_many_statements_with_one_ingredient_and_one_nested_recipe_as_with_ten_of_each()
 {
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
    let mut articles = Vec::new();
    let mut bases = Vec::new();
    for number in 1..=10 {
        let article = create_article_inner(
            &purchasing.ports().await,
            ArticleCreation {
                name: format!("Article exemple {number:02}"),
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
        articles.push(id_of(&article.id));
        bases.push(a_recipe(&recipes, &format!("Base exemple {number:02}")).await);
    }
    let one = a_recipe(&recipes, "Recette exemple à un de chaque").await;
    holding(&recipes, one, Some(articles[0]), None).await;
    holding(&recipes, one, None, Some(bases[0])).await;
    let ten = a_recipe(&recipes, "Recette exemple à dix de chaque").await;
    for (&article, &base) in articles.iter().zip(&bases) {
        holding(&recipes, ten, Some(article), None).await;
        holding(&recipes, ten, None, Some(base)).await;
    }
    holding(&recipes, ten, Some(articles[0]), None).await;
    let reading = RecipeReadAtOneTime::on(&database);
    let asked = async |id: Uuid| {
        let read = async || {
            let read = reading
                .find_recipe_and_what_it_holds(id.into())
                .await
                .expect("the read")
                .expect("the recipe");
            (
                read.recipe.components().len(),
                read.ingredients.len(),
                read.nested_recipes.len(),
            )
        };
        read().await;
        comptoir_sqlite::testing::statements::counted(read).await
    };

    let (of_one, asked_for_one) = asked(one).await;
    let (of_ten, asked_for_ten) = asked(ten).await;

    assert_eq!((of_one, of_ten), ((2, 1, 1), (21, 10, 10)), "what was read");
    // The recipe with its components, its steps, the articles of its ingredients and their
    // variants, the recipes it nests.
    assert_eq!(asked_for_one, 5, "the statements asked for one of each");
    assert_eq!(asked_for_ten, asked_for_one, "the statements asked");
    drop((purchasing, recipes, reading));
    database.close().await;
}
