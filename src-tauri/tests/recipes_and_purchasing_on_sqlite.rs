//! Recipes and Purchasing composed by the app crate on one SQLite: what uses an article holds the
//! recipes it is a component of after its offers (`WhatUsesAnArticle`), and the recipes read the
//! articles of their components through Purchasing (`IngredientsOfPurchasing`,
//! `IngredientsReadFromPurchasing`). Each case comes from the contract tests of the composition of
//! the server (removed in CPT-07.27): where PostgreSQL waited for a lock, the case runs two units
//! on two connections, the first holding the lock of writing until the second asks for it
//! (`comptoir_sqlite::testing`).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_journal::{Actor, Entries, Outcome, WriteUnit};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Quantity, Unit};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    change_article_inner, create_article_inner, create_supplier_inner, delete_article_inner,
    read_article_inner, read_article_uses_inner,
};
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::purchasing::{
    Purchasing, PurchasingPorts, WhatUsesAnArticle, WhereAnArticleIsUsed,
};
use comptoir_lib::recipes::{IngredientsOfPurchasing, IngredientsReadFromPurchasing};
use comptoir_lib::sales::SalesOfProfitability;
use comptoir_purchasing::{
    ArticleChange, ArticleType, ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, change_article, delete_article,
};
use comptoir_recipes::testing::a_component;
use comptoir_recipes::testing::contract::an_example_write;
use comptoir_recipes::{
    AddComponentOutcome, AddComponentPorts, AddComponentRequest, Article, ArticleId, Component,
    CreateRecipePorts, CreateRecipeRequest, IngredientReading, Ingredients, RecipeId,
    RecipeReading, RecipeRepository, RemoveComponentPorts, RemoveComponentRequest,
    YieldDescription, add_component, create_recipe, remove_component,
};
use comptoir_sqlite::testing::one_after_the_other;
use comptoir_sqlite::{Database, SqliteStores, SqliteWriteUnit};
use serde_json::{Value, json};
use support::{NOW, arguments, id_of, json_of, of, offer_added};
use tempfile::TempDir;
use uuid::Uuid;

/// The two contexts on the SQLite of a temporary folder, composed by the app crate, every write by
/// the person at the station, at the time of these tests.
struct Composed {
    purchasing: Purchasing,
    ids: UuidV7Generator,
    _folder: TempDir,
}

impl Composed {
    async fn new() -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let purchasing = Purchasing::on(
            &database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
            Actor::Person,
        );
        Self {
            purchasing,
            ids: UuidV7Generator,
            _folder: folder,
        }
    }

    async fn ports(
        &self,
    ) -> PurchasingPorts<
        '_,
        SqliteWriteUnit,
        WhatUsesAnArticle,
        WhereAnArticleIsUsed,
        SalesOfProfitability,
    > {
        self.purchasing.ports().await
    }

    /// The one write unit of both contexts.
    async fn unit(&self) -> &SqliteWriteUnit {
        self.ports().await.unit
    }

    /// Creates an example ingredient dosed in grams: its identifier.
    async fn ingredient(&self, name: &str) -> String {
        let creation = arguments(json!({ "name": name, "type": "ingredient", "unit": "gram" }));
        let created = create_article_inner(&self.ports().await, creation).await;
        id_in(as_json(created))
    }

    async fn supplier(&self, name: &str) -> String {
        let created =
            create_supplier_inner(&self.ports().await, arguments(json!({ "name": name }))).await;
        id_in(as_json(created))
    }

    /// Creates an example recipe yielding a kilogram: its identifier.
    async fn recipe(&self, name: &str) -> RecipeId {
        let ports = CreateRecipePorts {
            recipes: self.unit().await,
            writes: self.unit().await,
            ids: &self.ids,
        };
        let request = CreateRecipeRequest {
            name: name.to_string(),
            r#yield: YieldDescription {
                quantity: of(1, Unit::Kilogram),
                noun: None,
            },
            category_id: None,
            icon: None,
            actor: Actor::Person,
        };
        match create_recipe(ports, request).await {
            Ok(Ok(recipe)) => recipe.id(),
            Ok(Err(refusal)) => panic!("the recipe: {}", refusal.message),
            Err(e) => panic!("the recipe: {e}"),
        }
    }

    /// Adds 250 g of the article to the recipe through the write unit `writes`.
    async fn adding<U>(
        &self,
        writes: &U,
        recipe_id: RecipeId,
        article: &str,
    ) -> Result<comptoir_recipes::ComponentWithIngredient, (AddComponentOutcome, String)>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = AddComponentPorts {
            writes,
            ingredients: &IngredientsOfPurchasing,
            ids: &self.ids,
        };
        let request = AddComponentRequest {
            recipe_id,
            article_id: article_id(article),
            quantity: of(250, Unit::Gram),
            note: None,
            loss: None,
            offer_id: None,
            variant_id: None,
            actor: Actor::Person,
        };
        match add_component(ports, request).await {
            Ok(added) => added.map_err(|refusal| (refusal.outcome, refusal.message)),
            Err(e) => panic!("the addition failed: {e}"),
        }
    }

    /// Adds a component and gives its identifier, or panics: what a test arranges is not judged.
    async fn component(&self, recipe_id: RecipeId, article: &str) -> RemoveComponentRequest {
        match self.adding(self.unit().await, recipe_id, article).await {
            Ok(added) => RemoveComponentRequest {
                recipe_id,
                component_id: added.component.id(),
                actor: Actor::Person,
            },
            Err((_, message)) => panic!("the component: {message}"),
        }
    }

    async fn removed(&self, component: RemoveComponentRequest) {
        let ports = RemoveComponentPorts {
            writes: self.unit().await,
        };
        match remove_component(ports, component).await {
            Ok(Ok(())) => {}
            Ok(Err(refusal)) => panic!("the removal: {}", refusal.message),
            Err(e) => panic!("the removal: {e}"),
        }
    }

    /// The names of the ingredients of the components of a recipe, in their order: the recipe read
    /// outside any unit, then its ingredients through the composition. `read_recipe` asks for the
    /// nested recipes too, which SQLite keeps from CPT-07.30.
    async fn ingredients_of(&self, recipe_id: RecipeId) -> Vec<String> {
        let recipe = RecipeReading::find_recipe(self.unit().await, recipe_id)
            .await
            .expect("the read")
            .expect("the recipe");
        let held: Vec<ArticleId> = recipe
            .components()
            .iter()
            .filter_map(Component::article_id)
            .collect();
        let ingredients = IngredientsReadFromPurchasing::new(self.unit().await)
            .ingredients_of_components(&held)
            .await
            .expect("the ingredients");
        let name_of = |id: &ArticleId| {
            let ingredient = ingredients.iter().find(|ingredient| ingredient.id == *id);
            ingredient.expect("its ingredient").name.clone()
        };
        held.iter().map(name_of).collect()
    }

    async fn deleting<U>(&self, writes: &U, article: &str) -> Result<(), DeleteArticleOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = DeleteArticlePorts {
            writes,
            uses: &WhatUsesAnArticle,
            sales: &SalesOfProfitability,
        };
        let request = DeleteArticleRequest {
            id: id_of(article).into(),
            actor: Actor::Person,
        };
        match delete_article(ports, request).await {
            Ok(deleted) => deleted.map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the deletion failed: {e}"),
        }
    }

    async fn turning_into_packaging<U>(
        &self,
        writes: &U,
        article: &str,
    ) -> Result<ArticleType, ChangeArticleOutcome>
    where
        U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>,
    {
        let ports = ChangeArticlePorts {
            articles: self.unit().await,
            writes,
            uses: &WhatUsesAnArticle,
            sales: &SalesOfProfitability,
        };
        let request = ChangeArticleRequest {
            id: id_of(article).into(),
            change: ArticleChange {
                name: None,
                article_type: Some(ArticleType::Packaging),
                unit: None,
                piece_weight: None,
                litre_weight: None,
                icon: None,
            },
            actor: Actor::Person,
        };
        match change_article(ports, request).await {
            Ok(changed) => changed
                .map(|changing| changing.article.article_type())
                .map_err(|refusal| refusal.outcome),
            Err(e) => panic!("the change failed: {e}"),
        }
    }

    async fn type_of(&self, article: &str) -> Value {
        as_json(read_article_inner(&self.ports().await, id_of(article)).await).expect("the article")
            ["type"]
            .clone()
    }

    /// The recipe written as a use of an article.
    fn as_a_use(id: RecipeId, name: &str) -> Value {
        json!({ "kind": "recipe", "id": id.to_string(), "name": name })
    }
}

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

fn id_in(answer: Result<Value, Value>) -> String {
    match answer {
        Ok(answer) => answer["id"].as_str().expect("an identifier").to_string(),
        Err(refusal) => panic!("refused: {refusal}"),
    }
}

fn article_id(article: &str) -> ArticleId {
    id_of(article).into()
}

/// The article, the recipe and the offer of a case: "Farine exemple <case>", dosed in grams, and
/// "Tarte exemple <case>", which yields a kilogram, with "abricotier exemple <case>" beside it,
/// which comes first in the order of names although its letter is small.
struct Given {
    station: Composed,
    article: String,
    recipe: RecipeId,
    second: RecipeId,
    offer: String,
}

async fn given(case: &str) -> Given {
    let station = Composed::new().await;
    let article = station.ingredient(&format!("Farine exemple {case}")).await;
    let recipe = station.recipe(&format!("Tarte exemple {case}")).await;
    let second = station.recipe(&format!("abricotier exemple {case}")).await;
    let supplier = station.supplier(&format!("Moulin exemple {case}")).await;
    let offer = offer_added(
        &station.ports().await,
        &article,
        &supplier,
        of(1, Unit::Kilogram),
        Some("sac"),
    )
    .await;
    Given {
        station,
        article,
        recipe,
        second,
        offer,
    }
}

#[tokio::test]
async fn ac1_refuses_to_delete_an_article_recipes_use_naming_its_offers_then_the_recipes_each_once_in_the_order_of_their_names_and_no_longer_names_them_once_their_components_are_removed()
 {
    let Given {
        station,
        article,
        recipe,
        second,
        offer,
    } = given("usages").await;
    let added = [
        station.component(recipe, &article).await,
        station.component(recipe, &article).await,
        station.component(second, &article).await,
    ];

    let in_use = as_json(delete_article_inner(&station.ports().await, id_of(&article)).await);
    for component in added {
        station.removed(component).await;
    }
    let still_offered =
        as_json(delete_article_inner(&station.ports().await, id_of(&article)).await);

    let the_offer =
        json!({ "kind": "offer", "id": offer, "name": "Moulin exemple usages, sac, 1 kg" });
    assert_eq!(
        in_use,
        Err(json!({
            "kind": "article_in_use",
            "message": "The article \"Farine exemple usages\" cannot be deleted: it is used by the offer \"Moulin exemple usages, sac, 1 kg\", the recipe \"abricotier exemple usages\", the recipe \"Tarte exemple usages\".",
            "data": {
                "uses": [
                    the_offer,
                    Composed::as_a_use(second, "abricotier exemple usages"),
                    Composed::as_a_use(recipe, "Tarte exemple usages"),
                ],
                "usesShown": "l'offre «\u{202f}Moulin exemple usages, sac de 1 kg\u{202f}», la recette «\u{202f}abricotier exemple usages\u{202f}» et la recette «\u{202f}Tarte exemple usages\u{202f}»",
            },
        }))
    );
    assert_eq!(
        still_offered.expect_err("still offered")["data"],
        json!({
            "uses": [the_offer],
            "usesShown": "l'offre «\u{202f}Moulin exemple usages, sac de 1 kg\u{202f}»",
        })
    );
}

#[tokio::test]
async fn ac2_refuses_that_an_article_recipes_use_becomes_packaging_naming_the_recipes_each_once_in_the_order_of_their_names_and_never_its_offer_keeps_its_type_and_lets_it_once_their_components_are_removed()
 {
    let Given {
        station,
        article,
        recipe,
        second,
        offer: _,
    } = given("emballage").await;
    let added = [
        station.component(recipe, &article).await,
        station.component(recipe, &article).await,
        station.component(second, &article).await,
    ];
    let changing = || arguments(json!({ "type": "packaging" }));

    let refused =
        as_json(change_article_inner(&station.ports().await, id_of(&article), changing()).await);
    let kept = station.type_of(&article).await;
    for component in added {
        station.removed(component).await;
    }
    let changed =
        as_json(change_article_inner(&station.ports().await, id_of(&article), changing()).await);

    assert_eq!(
        refused,
        Err(json!({
            "kind": "article_used_as_an_ingredient",
            "message": "The article \"Farine exemple emballage\" cannot become packaging: it is used by the recipe \"abricotier exemple emballage\", the recipe \"Tarte exemple emballage\".",
            "data": { "uses": [
                Composed::as_a_use(second, "abricotier exemple emballage"),
                Composed::as_a_use(recipe, "Tarte exemple emballage"),
            ], "recipesUsingIt": "les recettes «\u{202f}abricotier exemple emballage\u{202f}» et «\u{202f}Tarte exemple emballage\u{202f}» l'utilisent" },
        }))
    );
    assert_eq!(kept, json!("ingredient"));
    assert_eq!(changed.expect("changed")["type"], json!("packaging"));
}

#[tokio::test]
async fn ac3_keeps_the_component_and_refuses_the_deletion_naming_the_recipe_when_the_addition_holds_the_article_first()
 {
    let Given {
        station,
        article,
        recipe,
        offer,
        ..
    } = given("ajout d'abord").await;

    let (addition, deletion) = one_after_the_other(
        station.unit().await,
        async |holding| station.adding(holding, recipe, &article).await,
        async || station.deleting(station.unit().await, &article).await,
    )
    .await;

    assert!(addition.is_ok(), "the addition: {addition:?}");
    assert_eq!(
        deletion,
        Err(DeleteArticleOutcome::ArticleInUse {
            uses: vec![
                comptoir_purchasing::ArticleUse::Offer {
                    id: id_of(&offer).into(),
                    name: "Moulin exemple ajout d'abord, sac, 1 kg".to_string(),
                },
                comptoir_purchasing::ArticleUse::Recipe {
                    id: Uuid::from(recipe).into(),
                    name: "Tarte exemple ajout d'abord".to_string(),
                },
            ],
        })
    );
    assert_eq!(
        station.ingredients_of(recipe).await,
        ["Farine exemple ajout d'abord"]
    );
}

#[tokio::test]
async fn ac3_keeps_the_component_and_refuses_that_the_article_becomes_packaging_naming_the_recipe_when_the_addition_holds_the_article_first()
 {
    let Given {
        station,
        article,
        recipe,
        ..
    } = given("ajout, emballage").await;

    let (addition, change) = one_after_the_other(
        station.unit().await,
        async |holding| station.adding(holding, recipe, &article).await,
        async || {
            station
                .turning_into_packaging(station.unit().await, &article)
                .await
        },
    )
    .await;

    assert!(addition.is_ok(), "the addition: {addition:?}");
    assert_eq!(
        change,
        Err(ChangeArticleOutcome::ArticleUsedAsAnIngredient {
            uses: vec![comptoir_purchasing::ArticleUse::Recipe {
                id: Uuid::from(recipe).into(),
                name: "Tarte exemple ajout, emballage".to_string(),
            }],
        })
    );
    assert_eq!(
        station.ingredients_of(recipe).await,
        ["Farine exemple ajout, emballage"]
    );
    assert_eq!(station.type_of(&article).await, json!("ingredient"));
}

#[tokio::test]
async fn ac3_turns_the_article_into_packaging_and_answers_the_addition_that_the_article_is_packaging_when_the_change_holds_the_article_first()
 {
    let Given {
        station,
        article,
        recipe,
        ..
    } = given("emballage, ajout").await;

    let (change, addition) = one_after_the_other(
        station.unit().await,
        async |holding| station.turning_into_packaging(holding, &article).await,
        async || station.adding(station.unit().await, recipe, &article).await,
    )
    .await;

    assert_eq!(change, Ok(ArticleType::Packaging));
    assert_eq!(
        addition.map(|_| ()),
        Err((
            AddComponentOutcome::ArticleIsPackaging,
            "the article \"Farine exemple emballage, ajout\" is packaging: packaging belongs to the channels, not to the components of a recipe".to_string(),
        ))
    );
    assert!(station.ingredients_of(recipe).await.is_empty());
}

#[tokio::test]
async fn ac3_deletes_the_article_and_answers_the_addition_that_no_article_has_the_identifier_never_a_failure_of_the_foreign_key_when_the_deletion_holds_the_article_first()
 {
    let station = Composed::new().await;
    let article = station
        .ingredient("Farine exemple suppression d'abord")
        .await;
    let recipe = station.recipe("Tarte exemple suppression d'abord").await;

    let (deletion, addition) = one_after_the_other(
        station.unit().await,
        async |holding| station.deleting(holding, &article).await,
        async || station.adding(station.unit().await, recipe, &article).await,
    )
    .await;

    assert_eq!(deletion, Ok(()));
    assert_eq!(
        addition.map(|_| ()),
        Err((
            AddComponentOutcome::UnknownArticle,
            format!("no article has the identifier {article}"),
        ))
    );
    assert!(station.ingredients_of(recipe).await.is_empty());
}

#[tokio::test]
async fn ac4_reads_through_the_write_unit_an_article_of_each_type_as_purchasing_keeps_it_and_none_for_an_identifier_no_article_has()
 {
    let station = Composed::new().await;
    let mut kept: Vec<Article> = Vec::new();
    for (name, word, unit, article_type) in [
        (
            "Boîte exemple",
            "packaging",
            Unit::Piece,
            comptoir_recipes::ArticleType::Packaging,
        ),
        (
            "Farine exemple",
            "ingredient",
            Unit::Gram,
            comptoir_recipes::ArticleType::Ingredient,
        ),
        (
            "Jus exemple",
            "resold_as_it_is",
            Unit::Litre,
            comptoir_recipes::ArticleType::ResoldAsItIs,
        ),
    ] {
        let creation = arguments(json!({ "name": name, "type": word, "unit": unit.name() }));
        let id = id_in(as_json(
            create_article_inner(&station.ports().await, creation).await,
        ));
        // The icon Purchasing gives an article created without one: the one its name suggests,
        // or its type's.
        let icon = comptoir_icons::suggested_for(name).unwrap_or_else(|| {
            let of_its_type = match article_type {
                comptoir_recipes::ArticleType::Ingredient => "wheat",
                comptoir_recipes::ArticleType::Packaging => "package",
                comptoir_recipes::ArticleType::ResoldAsItIs => "the",
            };
            comptoir_icons::IconKey::of(of_its_type).expect("the icon of a type is known")
        });
        kept.push(Article {
            id: article_id(&id),
            name: name.to_string(),
            r#type: article_type,
            unit,
            icon,
            variants: Vec::new(),
        });
    }
    let no_article = ArticleId::from(Uuid::from_u128(0xc9));
    let asked: Vec<ArticleId> = kept.iter().map(|article| article.id).collect();

    let read = station
        .unit()
        .await
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let mut read = Vec::new();
                for id in asked.iter().copied().chain([no_article]) {
                    read.push(
                        IngredientsOfPurchasing
                            .find_article_kept_from_deletion(stores, id)
                            .await?,
                    );
                }
                let of_a_component = IngredientsOfPurchasing
                    .article_of_component(stores, asked[0])
                    .await?;
                let of_none = IngredientsOfPurchasing
                    .article_of_component(stores, no_article)
                    .await
                    .map_err(|e| e.to_string());
                Ok(Outcome::Undo((read, of_a_component, of_none)))
            },
        )
        .await
        .expect("the reads");

    let (read, of_a_component, of_none) = read;
    let mut expected: Vec<Option<Article>> = kept.iter().cloned().map(Some).collect();
    expected.push(None);
    assert_eq!(read, expected);
    assert_eq!(of_a_component, kept[0]);
    assert_eq!(
        of_none,
        Err(format!(
            "error occurred while decoding: the article {no_article} of a component is not kept"
        ))
    );
}

#[tokio::test]
async fn reads_the_ingredients_of_components_by_their_identifiers_through_purchasing_each_once_and_fails_for_one_no_article_has()
 {
    let station = Composed::new().await;
    let flour = station.ingredient("Farine exemple lecture").await;
    let sugar = station.ingredient("Sucre exemple lecture").await;
    let reading = IngredientsReadFromPurchasing::new(station.unit().await);
    let no_article = ArticleId::from(Uuid::from_u128(0xc9));

    let mut read = reading
        .ingredients_of_components(&[article_id(&sugar), article_id(&flour), article_id(&sugar)])
        .await
        .expect("the ingredients");
    let mut with_none = Vec::new();
    for ids in [
        [article_id(&flour), no_article],
        [no_article, article_id(&flour)],
    ] {
        let read = reading.ingredients_of_components(&ids).await;
        with_none.push(read.map_err(|e| e.to_string()));
    }

    read.sort_by_key(|ingredient| ingredient.name.clone());
    let names: Vec<(String, Unit)> = read.into_iter().map(|i| (i.name, i.unit)).collect();
    assert_eq!(
        names,
        [
            ("Farine exemple lecture".to_string(), Unit::Gram),
            ("Sucre exemple lecture".to_string(), Unit::Gram)
        ]
    );
    let missing = format!(
        "error occurred while decoding: the article {no_article} of a component is not kept"
    );
    assert_eq!(with_none, [Err(missing.clone()), Err(missing)]);
}

/// CPT-07.2 AC4 of the TypeScript's use cases of the articles (removed in CPT-06.20), left by
/// CPT-06.16: the recipes among the uses of an article are Recipes' answers, on SQLite.
#[tokio::test]
async fn cpt_07_2_ac4_names_what_uses_an_article_its_offer_then_its_recipes_each_once_in_the_order_of_their_names_from_recipes_created_unsorted_and_not_one_that_holds_one_of_them()
 {
    let station = Composed::new().await;
    let flour = station.ingredient("Farine exemple").await;
    let sugar = station.ingredient("Sucre exemple").await;
    let supplier = station.supplier("Moulin exemple").await;
    let offer = offer_added(
        &station.ports().await,
        &flour,
        &supplier,
        of(500, Unit::Gram),
        Some("sachet"),
    )
    .await;
    // Kept in an order that is neither the one answered nor its reverse.
    let names = ["zeste", "Abricot", "éclair", "Mousse", "Brioche", "Kouign"];
    let mut recipes = Vec::new();
    for name in names {
        let recipe = station.recipe(&format!("{name} exemple")).await;
        station.component(recipe, &flour).await;
        recipes.push(recipe);
    }
    // The apricot holds the article twice, and the turnover holds the apricot alone.
    let apricot = recipes[1];
    station.component(apricot, &flour).await;
    let turnover = station.recipe("Chausson exemple").await;
    let nesting = a_component()
        .with_id(Uuid::now_v7().into())
        .nesting(apricot)
        .measuring(Quantity::of(1, Unit::Kilogram))
        .build();
    station
        .unit()
        .await
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                stores.add_component(turnover, &nesting).await?;
                entries.record(an_example_write());
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .expect("the nesting");

    let uses = as_json(
        read_article_uses_inner(&station.ports().await, id_of(&flour.to_uppercase())).await,
    );
    let of_the_unused =
        as_json(read_article_uses_inner(&station.ports().await, id_of(&sugar)).await);

    let as_a_recipe = |name: &str| {
        let index = names.iter().position(|n| *n == name).expect("a name");
        Composed::as_a_use(recipes[index], &format!("{name} exemple"))
    };
    let mut expected =
        vec![json!({ "kind": "offer", "id": offer, "name": "Moulin exemple, sachet, 500 g" })];
    expected.extend(["Abricot", "Brioche", "Kouign", "Mousse", "zeste", "éclair"].map(as_a_recipe));
    assert_eq!(
        uses,
        Ok(json!({ "uses": expected, "recipesShown": "6 recettes" }))
    );
    assert_eq!(
        of_the_unused,
        Ok(json!({ "uses": [], "recipesShown": "0 recette" }))
    );
}
