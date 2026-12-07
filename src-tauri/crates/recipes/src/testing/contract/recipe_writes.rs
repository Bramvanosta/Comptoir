//! The contract of the writes of a recipe and of its components with their entries (the TypeScript,
//! removed in CPT-07.27), each through its use case on the stores of the harness, its entries read
//! back from the store: but for the category, the steps, the duplication and the deletion
//! (CPT-07.20), and the nested recipes (`nesting_writes`). A case of PostgreSQL where a second
//! write waited for the lock of the first is a case at the same time when both orders give one
//! answer; where the order changes the answer, the SQLite crate proves it on two connections.

use comptoir_journal::WriteUnit;
use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure};
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use futures_util::future::join_all;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{ArticlesOfACase, RecipesHarness, an_actor, articles_of, example_id, read, recorder};
use crate::testing::{InMemoryRecipeSales, a_recipe};
use crate::{
    AddComponentOutcome, AddComponentPorts, AddComponentRequest, ArticleId, ChangeComponentOutcome,
    ChangeComponentPorts, ChangeComponentRequest, ChangeRecipeOutcome, ChangeRecipePorts,
    ChangeRecipeRequest, ComponentChange, ComponentId, ComponentWithIngredient,
    CreateRecipeOutcome, CreateRecipePorts, CreateRecipeRequest, Ingredient, ListedRecipe, Recipe,
    RecipeChange, RecipeChanging, RecipeId, RecipeReading, RecipeRepository,
    RemoveComponentOutcome, RemoveComponentPorts, RemoveComponentRequest, YieldDescription,
    add_component, change_component, change_recipe, create_recipe, remove_component,
};

/// How many components the case of the additions at the same time adds.
const SAME_TIME_ADDITIONS: u32 = 8;

pub(super) fn recipe_id(case: u32, number: u32) -> RecipeId {
    example_id('e', case, number).into()
}

pub(super) fn component_id(case: u32, number: u32) -> ComponentId {
    example_id('7', case, number).into()
}

pub(super) fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

pub(super) fn pieces(value: i64) -> Quantity {
    Quantity::of(value, Unit::Piece)
}

/// A quantity as the journal keeps it.
pub(super) fn kept(numerator: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": numerator, "denominator": "1" }, "unit": unit })
}

/// A ratio as the journal keeps it.
pub(super) fn ratio_kept(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

fn eight_parts() -> YieldDescription {
    YieldDescription {
        quantity: pieces(8),
        noun: Some("parts".to_string()),
    }
}

/// The identifiers the components of a case get, 1 then 2 and so on.
pub(super) fn component_ids(case: u32, count: u32) -> TheseIds {
    TheseIds::new((1..=count).map(|number| example_id('7', case, number)))
}

pub(super) async fn find<H: RecipesHarness>(harness: &H, id: RecipeId) -> Option<Recipe> {
    read(harness.unit().find_recipe(id).await, "the recipe")
}

pub(super) async fn create<H: RecipesHarness>(
    harness: &H,
    id: RecipeId,
    name: &str,
    r#yield: YieldDescription,
) -> Result<Recipe, Refusal<CreateRecipeOutcome>> {
    let ids = TheseIds::new([Uuid::from(id)]);
    let ports = CreateRecipePorts {
        recipes: harness.unit(),
        writes: harness.unit(),
        ids: &ids,
    };
    let request = CreateRecipeRequest {
        name: name.to_string(),
        r#yield,
        category_id: None,
        icon: None,
        actor: an_actor(),
    };
    read(create_recipe(ports, request).await, "the creation")
}

pub(super) async fn change<H: RecipesHarness>(
    harness: &H,
    id: RecipeId,
    change: RecipeChange,
) -> Result<RecipeChanging, Refusal<ChangeRecipeOutcome>> {
    let ports = ChangeRecipePorts {
        recipes: harness.unit(),
        writes: harness.unit(),
        sales: &InMemoryRecipeSales::default(),
    };
    let request = ChangeRecipeRequest {
        id,
        change,
        actor: an_actor(),
    };
    read(change_recipe(ports, request).await, "the change")
}

/// The articles of a case, and its tart created: "Tarte exemple <case>", 8 "parts", under the
/// identifier 1 of the case.
pub(super) async fn given_a_tart<H: RecipesHarness>(harness: &H, case: u32) -> ArticlesOfACase<H> {
    let articles = articles_of(harness, case).await;
    let name = format!("Tarte exemple {case}");
    let created = create(harness, recipe_id(case, 1), &name, eight_parts()).await;
    created.unwrap_or_else(|refusal| panic!("the tart: {}", refusal.message));
    articles
}

/// The request that adds a quantity of the flour of a case to its tart, with a note.
fn adding(
    case: u32,
    flour: ArticleId,
    quantity: Quantity,
    note: Option<&str>,
) -> AddComponentRequest {
    AddComponentRequest {
        recipe_id: recipe_id(case, 1),
        article_id: flour,
        quantity,
        note: note.map(str::to_string),
        loss: None,
        offer_id: None,
        variant_id: None,
        actor: an_actor(),
    }
}

async fn add<H: RecipesHarness>(
    harness: &H,
    articles: &ArticlesOfACase<H>,
    ids: &TheseIds,
    request: AddComponentRequest,
) -> Result<ComponentWithIngredient, Refusal<AddComponentOutcome>> {
    let ports = AddComponentPorts {
        writes: harness.unit(),
        ingredients: &articles.ingredients,
        ids,
    };
    read(add_component(ports, request).await, "the addition")
}

async fn change_a_component<H: RecipesHarness>(
    harness: &H,
    articles: &ArticlesOfACase<H>,
    (recipe_id, component_id): (RecipeId, ComponentId),
    change: ComponentChange,
) -> Result<(), Refusal<ChangeComponentOutcome>> {
    let ports = ChangeComponentPorts {
        writes: harness.unit(),
        ingredients: &articles.ingredients,
    };
    let request = ChangeComponentRequest {
        recipe_id,
        component_id,
        change,
        actor: an_actor(),
    };
    let changed = read(change_component(ports, request).await, "the change");
    changed.map(|_| ())
}

async fn remove<H: RecipesHarness>(
    harness: &H,
    recipe_id: RecipeId,
    component_id: ComponentId,
) -> Result<(), Refusal<RemoveComponentOutcome>> {
    let ports = RemoveComponentPorts {
        writes: harness.unit(),
    };
    let request = RemoveComponentRequest {
        recipe_id,
        component_id,
        actor: an_actor(),
    };
    read(remove_component(ports, request).await, "the removal")
}

/// The entries kept of the object, each its kind, its action and its fields, in the order of their
/// recording.
pub(super) async fn journaled<H: RecipesHarness>(
    harness: &H,
    object_id: impl ToString,
) -> Vec<(String, ChangeAction, Vec<FieldChange>)> {
    let object_id = object_id.to_string();
    let recorded = harness.recorded().await;
    let of_the_object = recorded
        .into_iter()
        .filter(|r| r.entry.object_id() == object_id);
    of_the_object
        .map(|r| {
            let entry = r.entry;
            let kind = entry.object_kind().to_string();
            (kind, entry.action(), entry.fields().to_vec())
        })
        .collect()
}

/// The changes of one field the journal keeps for an object, each its value before and after, in
/// the order recorded.
pub(super) async fn changes_journaled<H: RecipesHarness>(
    harness: &H,
    object_id: impl ToString,
    field: &str,
) -> Vec<(Option<Value>, Option<Value>)> {
    let entries = journaled(harness, object_id).await;
    let changed = entries
        .into_iter()
        .filter(|(_, action, _)| *action == ChangeAction::Changed);
    changed
        .flat_map(|(_, _, fields)| fields)
        .filter(|one| one.name() == field)
        .map(|one| (one.before().cloned(), one.after().cloned()))
        .collect()
}

pub(super) fn entry(
    kind: &str,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (String, ChangeAction, Vec<FieldChange>) {
    (kind.to_string(), action, fields)
}

/// Keeps neither the row of a recipe nor an entry written through its stores when its work fails
/// after both.
pub async fn keeps_neither_the_recipe_nor_an_entry_when_the_work_fails_after_both<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let recipe = a_recipe()
        .with_id(recipe_id(1, 1))
        .named("Défaite exemple 1")
        .build();
    let failure = H::failure("an example of a failure after the two writes".to_string());
    let failure_said = failure.to_string();

    let unit = harness
        .unit()
        .run(
            &an_actor(),
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_recipe(&recipe).await?;
                entries.record(ObjectChange {
                    object_kind: "recipe".to_string(),
                    object_id: recipe.id().to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("name", json!("Défaite exemple 1"))],
                });
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    match unit {
        Err(WriteFailure::Failed(e)) => assert_eq!(e.to_string(), failure_said),
        other => panic!("the unit did not fail with the failure of its work: {other:?}"),
    }
    assert_eq!(find(&harness, recipe.id()).await, None);
    assert_eq!(harness.recorded().await, []);
}

/// CPT-07.1 AC1: keeps the row of a recipe and the entry of each write together: created with a
/// yield of 8 "parts", renamed, its yield set to 1 kg without a noun, then renamed to the name it
/// has, which journals nothing.
pub async fn keeps_the_recipe_and_the_entry_of_each_write_together_created_renamed_weighed<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let id = recipe_id(2, 1);
    let renaming = || RecipeChange {
        name: Some("Tarte aux pommes exemple 2".to_string()),
        ..RecipeChange::default()
    };

    let created = create(&harness, id, "Tarte exemple 2", eight_parts()).await;
    let renamed = change(&harness, id, renaming()).await;
    let one_kilogram = YieldDescription {
        quantity: Quantity::of(1, Unit::Kilogram),
        noun: None,
    };
    let weighed = RecipeChange {
        r#yield: Some(one_kilogram),
        ..RecipeChange::default()
    };
    let weighed = change(&harness, id, weighed).await;
    let unchanged = change(&harness, id, renaming()).await;

    assert!(created.is_ok(), "the creation: {created:?}");
    let changed_fields = [renamed, weighed, unchanged].map(|changing| {
        let changing = changing.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        changing.changed_fields.len()
    });
    assert_eq!(changed_fields, [1, 2, 0]);
    let read = find(&harness, id).await.map(|recipe| {
        let quantity = recipe.r#yield().quantity().clone();
        let noun = recipe.r#yield().noun().map(str::to_string);
        (recipe.name().value().to_string(), quantity, noun)
    });
    assert_eq!(
        read,
        Some((
            "Tarte aux pommes exemple 2".to_string(),
            Quantity::of(1, Unit::Kilogram),
            None
        ))
    );
    assert_eq!(
        journaled(&harness, id).await,
        [
            entry(
                "recipe",
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Tarte exemple 2")),
                    FieldChange::created("yield", kept("8", "piece")),
                    FieldChange::created("yieldNoun", json!("parts")),
                    FieldChange::created("categoryId", Value::Null),
                    FieldChange::created("icon", json!("tarte")),
                ],
            ),
            entry(
                "recipe",
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "name",
                    json!("Tarte exemple 2"),
                    json!("Tarte aux pommes exemple 2"),
                )],
            ),
            entry(
                "recipe",
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("yield", kept("8", "piece"), kept("1", "kilogram")),
                    FieldChange::changed("yieldNoun", json!("parts"), Value::Null),
                ],
            ),
        ]
    );
}

/// CPT-07.1 AC1: refuses the name of a recipe in another letter case with that recipe, and a yield
/// of zero, each unit ending, and journals nothing.
pub async fn refuses_the_name_of_a_recipe_in_another_letter_case_and_a_yield_of_zero<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    given_a_tart(&harness, 3).await;
    let second = recipe_id(4, 1);

    let same_name = create(&harness, second, "TARTE exemple 3", eight_parts()).await;
    let zero = YieldDescription {
        quantity: pieces(0),
        noun: Some("parts".to_string()),
    };
    let without_yield = create(&harness, second, "Flan exemple 4", zero).await;

    let first = find(&harness, recipe_id(3, 1)).await.expect("the tart");
    assert_eq!(
        same_name,
        Err(Refusal {
            outcome: CreateRecipeOutcome::NameAlreadyUsed {
                existing: Some(Box::new(ListedRecipe::from(&first))),
            },
            message: "the name is already used by the recipe \"Tarte exemple 3\"".to_string(),
        })
    );
    assert_eq!(
        without_yield.map_err(|refusal| refusal.outcome),
        Err(CreateRecipeOutcome::InvalidYield)
    );
    assert_eq!(journaled(&harness, second).await, []);
    assert_eq!(find(&harness, second).await, None);
}

/// The fields of the entry of a component of the tart of a case, before or after.
fn component_fields(
    case: u32,
    flour: ArticleId,
    (quantity, note, position): (Value, Value, i64),
    field: fn(&str, Value) -> FieldChange,
) -> Vec<FieldChange> {
    vec![
        field("recipeId", json!(recipe_id(case, 1).to_string())),
        field("articleId", json!(flour.to_string())),
        field("nestedRecipeId", Value::Null),
        field("quantity", quantity),
        field("note", note),
        field("loss", Value::Null),
        field("position", json!(position)),
    ]
}

/// CPT-07.1 AC2, AC5: keeps the rows of the components of a recipe and the entry of each write
/// together: one added with the note "pour les moules", another kept last, the first changed in
/// quantity and note with the values before and after, then removed.
pub async fn keeps_the_components_and_the_entry_of_each_write_together_added_changed_removed<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 5).await;
    let flour = articles.flour.id;
    let ids = component_ids(5, 2);
    let (first, second) = (component_id(5, 1), component_id(5, 2));
    let tart = recipe_id(5, 1);

    let added = add(
        &harness,
        &articles,
        &ids,
        adding(5, flour, grams(20), Some("pour les moules")),
    )
    .await;
    let last = add(
        &harness,
        &articles,
        &ids,
        adding(5, flour, grams(250), None),
    )
    .await;
    let requantified = ComponentChange {
        quantity: Some(grams(30)),
        note: Some(None),
        loss: None,
        offer: None,
        variant: None,
        on_demand: None,
    };
    let requantified = change_a_component(&harness, &articles, (tart, first), requantified).await;
    let between = find(&harness, tart).await;
    let removed = remove(&harness, tart, first).await;

    let added = added.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert!(last.is_ok(), "the second addition: {last:?}");
    assert_eq!((requantified, removed), (Ok(()), Ok(())));
    let what_was_added = (
        added.component.id(),
        added.component.note().map(str::to_string),
        added.component.position(),
    );
    assert_eq!(
        what_was_added,
        (first, Some("pour les moules".to_string()), 1)
    );
    assert_eq!(added.ingredient, Ingredient::from(&articles.flour));
    let between: Vec<(ComponentId, Quantity, Option<String>)> = between
        .map(|recipe| {
            let components = recipe.components().iter();
            let read =
                components.map(|c| (c.id(), c.quantity().clone(), c.note().map(str::to_string)));
            read.collect()
        })
        .unwrap_or_default();
    assert_eq!(
        between,
        [(first, grams(30), None), (second, grams(250), None)]
    );
    let at_the_end = find(&harness, tart).await;
    let ids_at_the_end: Option<Vec<ComponentId>> =
        at_the_end.map(|recipe| recipe.components().iter().map(|c| c.id()).collect());
    assert_eq!(ids_at_the_end, Some(vec![second]));
    let kind = "recipe-component";
    assert_eq!(
        journaled(&harness, first).await,
        [
            entry(
                kind,
                ChangeAction::Created,
                component_fields(
                    5,
                    flour,
                    (kept("20", "gram"), json!("pour les moules"), 1),
                    FieldChange::created
                ),
            ),
            entry(
                kind,
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("quantity", kept("20", "gram"), kept("30", "gram")),
                    FieldChange::changed("note", json!("pour les moules"), Value::Null),
                ],
            ),
            entry(
                kind,
                ChangeAction::Deleted,
                component_fields(
                    5,
                    flour,
                    (kept("30", "gram"), Value::Null, 1),
                    FieldChange::deleted
                ),
            ),
        ]
    );
    assert_eq!(
        journaled(&harness, second).await,
        [entry(
            kind,
            ChangeAction::Created,
            component_fields(
                5,
                flour,
                (kept("250", "gram"), Value::Null, 2),
                FieldChange::created
            ),
        )]
    );
}

/// CPT-07.1 AC2, AC3, AC4: refuses a quantity of zero, an unknown recipe and an unknown article as
/// values, every unit ending, journals nothing, and then keeps a quantity in pieces of the article
/// dosed in grams.
pub async fn refuses_a_quantity_of_zero_an_unknown_recipe_and_an_unknown_article_then_keeps_pieces<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 6).await;
    let flour = articles.flour.id;
    let ids = component_ids(6, 4);
    let of_flour = || adding(6, flour, grams(250), None);

    let mut refusals = Vec::new();
    for request in [
        adding(6, flour, grams(0), None),
        AddComponentRequest {
            recipe_id: recipe_id(6, 9),
            ..of_flour()
        },
        AddComponentRequest {
            article_id: example_id('a', 6, 9).into(),
            ..of_flour()
        },
    ] {
        let refused = add(&harness, &articles, &ids, request).await;
        refusals.push(refused.map(|_| ()).map_err(|refusal| refusal.outcome));
    }
    let in_pieces = add(&harness, &articles, &ids, adding(6, flour, pieces(3), None)).await;

    assert_eq!(
        refusals,
        [
            Err(AddComponentOutcome::InvalidQuantity),
            Err(AddComponentOutcome::UnknownRecipe),
            Err(AddComponentOutcome::UnknownArticle),
        ]
    );
    let in_pieces = in_pieces.map(|added| added.ingredient.unit);
    assert_eq!(in_pieces, Ok(Unit::Gram));
    for refused in 1..=3 {
        assert_eq!(journaled(&harness, component_id(6, refused)).await, []);
    }
    let units: Option<Vec<Unit>> = find(&harness, recipe_id(6, 1)).await.map(|recipe| {
        recipe
            .components()
            .iter()
            .map(|c| c.quantity().unit())
            .collect()
    });
    assert_eq!(units, Some(vec![Unit::Piece]));
}

/// CPT-07.1 AC2: keeps every component added to one recipe at the same time, in one order, their
/// positions without a hole nor one taken twice.
pub async fn keeps_every_component_added_to_one_recipe_at_the_same_time_in_one_order<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 10).await;
    let flour = articles.flour.id;
    let ids = component_ids(10, SAME_TIME_ADDITIONS);

    let additions = join_all((1..=SAME_TIME_ADDITIONS).map(|grams_of| {
        let request = adding(10, flour, grams(i64::from(grams_of)), None);
        add(&harness, &articles, &ids, request)
    }))
    .await;

    let mut answered: Vec<i64> = additions
        .iter()
        .map(|addition| match addition {
            Ok(added) => added.component.position(),
            Err(refusal) => panic!("an addition was refused: {}", refusal.message),
        })
        .collect();
    let read = find(&harness, recipe_id(10, 1)).await.expect("the tart");
    let positions: Vec<i64> = read.components().iter().map(|c| c.position()).collect();
    assert_eq!(
        positions,
        (1..=i64::from(SAME_TIME_ADDITIONS)).collect::<Vec<_>>()
    );
    let mut kept_ids: Vec<String> = read
        .components()
        .iter()
        .map(|c| c.id().to_string())
        .collect();
    kept_ids.sort();
    let mut given: Vec<String> = (1..=SAME_TIME_ADDITIONS)
        .map(|number| component_id(10, number).to_string())
        .collect();
    given.sort();
    assert_eq!(kept_ids, given);
    answered.sort_unstable();
    assert_eq!(answered, positions);
}

/// CPT-07.1 AC2: applies two additions of a component to one recipe made at the same time one
/// after the other: each is kept at a position of its own, the one it was answered (on PostgreSQL
/// the second waited for the lock of the first; the SQLite crate proves the order on two
/// connections).
pub async fn applies_two_additions_of_a_component_to_one_recipe_one_after_the_other<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 11).await;
    let flour = articles.flour.id;
    let ids = component_ids(11, 2);

    let additions = join_all([100, 200].map(|quantity| {
        add(
            &harness,
            &articles,
            &ids,
            adding(11, flour, grams(quantity), None),
        )
    }))
    .await;

    let mut answered: Vec<(ComponentId, i64)> = additions
        .iter()
        .map(|addition| match addition {
            Ok(added) => (added.component.id(), added.component.position()),
            Err(refusal) => panic!("an addition was refused: {}", refusal.message),
        })
        .collect();
    answered.sort_by_key(|(_, position)| *position);
    let read = find(&harness, recipe_id(11, 1)).await.expect("the tart");
    let kept: Vec<(ComponentId, i64)> = read
        .components()
        .iter()
        .map(|c| (c.id(), c.position()))
        .collect();
    assert_eq!(kept, answered);
    let positions: Vec<i64> = kept.iter().map(|(_, position)| *position).collect();
    assert_eq!(positions, [1, 2]);
}

/// Whether the changes journaled chain from the first value through the two others, in either
/// order: the entry of the second holds as its value before the value the first kept.
pub(super) fn chain(
    changes: &[(Option<Value>, Option<Value>)],
    from: &Value,
    first: &Value,
    second: &Value,
) -> bool {
    let through = |a: &Value, b: &Value| {
        changes
            == [
                (Some(from.clone()), Some(a.clone())),
                (Some(a.clone()), Some(b.clone())),
            ]
    };
    through(first, second) || through(second, first)
}

/// CPT-07.1 AC5: applies two changes of one component made at the same time one after the other:
/// the entry of the second holds as its value before the value the first kept, which the component
/// keeps.
pub async fn applies_two_changes_of_one_component_one_after_the_other<H: RecipesHarness>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 12).await;
    let ids = component_ids(12, 1);
    let added = add(
        &harness,
        &articles,
        &ids,
        adding(12, articles.flour.id, grams(250), None),
    )
    .await;
    assert!(added.is_ok(), "the addition: {added:?}");
    let component = (recipe_id(12, 1), component_id(12, 1));

    let changes = join_all([300, 400].map(|quantity| {
        let change = ComponentChange {
            quantity: Some(grams(quantity)),
            ..ComponentChange::default()
        };
        change_a_component(&harness, &articles, component, change)
    }))
    .await;

    assert_eq!(changes, [Ok(()), Ok(())]);
    let journaled = changes_journaled(&harness, component.1, "quantity").await;
    let (from, three, four) = (
        kept("250", "gram"),
        kept("300", "gram"),
        kept("400", "gram"),
    );
    assert!(
        chain(&journaled, &from, &three, &four),
        "the entries do not chain: {journaled:?}"
    );
    let last_kept = journaled.last().and_then(|(_, after)| after.clone());
    let read = find(&harness, component.0).await.expect("the tart");
    let quantity = read.components().first().map(|c| c.quantity().clone());
    let in_grams = if last_kept == Some(three) { 300 } else { 400 };
    assert_eq!(quantity, Some(grams(in_grams)));
}

/// CPT-07.1 AC1: applies two changes of the yield of one recipe made at the same time one after
/// the other: the entry of the second holds as its value before the value the first kept.
pub async fn applies_two_changes_of_the_yield_of_one_recipe_one_after_the_other<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    given_a_tart(&harness, 14).await;
    let id = recipe_id(14, 1);

    let changes = join_all([10, 12].map(|count| {
        let r#yield = YieldDescription {
            quantity: pieces(count),
            noun: Some("parts".to_string()),
        };
        let yielding = RecipeChange {
            r#yield: Some(r#yield),
            ..RecipeChange::default()
        };
        change(&harness, id, yielding)
    }))
    .await;

    for changed in &changes {
        assert!(changed.is_ok(), "a change: {changed:?}");
    }
    let journaled = changes_journaled(&harness, id, "yield").await;
    let (from, ten, twelve) = (kept("8", "piece"), kept("10", "piece"), kept("12", "piece"));
    assert!(
        chain(&journaled, &from, &ten, &twelve),
        "the entries do not chain: {journaled:?}"
    );
}

/// CPT-07.3 AC2: keeps the loss of 60 % set on a component and the entry of its change together,
/// the loss in the wire form of a ratio, then its removal with its entry.
pub async fn keeps_the_loss_set_on_a_component_and_the_entry_of_its_change_together<
    H: RecipesHarness,
>() {
    let harness = H::new(recorder(IdsInOrder::default())).await;
    let articles = given_a_tart(&harness, 15).await;
    let flour = articles.flour.id;
    let ids = component_ids(15, 2);
    let (first, second) = (component_id(15, 1), component_id(15, 2));
    let tart = recipe_id(15, 1);
    let with_a_note = adding(15, flour, grams(80), Some("pour les moules"));
    let with_a_loss = AddComponentRequest {
        loss: Some(Ratio::of(25, 2)),
        ..adding(15, flour, grams(30), None)
    };
    for request in [with_a_note, with_a_loss] {
        let added = add(&harness, &articles, &ids, request).await;
        assert!(added.is_ok(), "an addition: {added:?}");
    }
    let losing = |loss: Option<Ratio>| ComponentChange {
        loss: Some(loss),
        ..ComponentChange::default()
    };

    let set = change_a_component(
        &harness,
        &articles,
        (tart, first),
        losing(Some(Ratio::from(60))),
    )
    .await;
    let losses_set: Option<Vec<(Option<String>, Option<Ratio>)>> =
        find(&harness, tart).await.map(|recipe| {
            let components = recipe.components().iter();
            let read = components.map(|c| {
                let loss = c.loss().map(|loss| loss.percentage().clone());
                (c.note().map(str::to_string), loss)
            });
            read.collect()
        });
    let removed = change_a_component(&harness, &articles, (tart, first), losing(None)).await;

    assert_eq!((set, removed), (Ok(()), Ok(())));
    assert_eq!(
        losses_set,
        Some(vec![
            (Some("pour les moules".to_string()), Some(Ratio::from(60))),
            (None, Some(Ratio::of(25, 2))),
        ])
    );
    let first_entries = journaled(&harness, first).await;
    let actions: Vec<ChangeAction> = first_entries.iter().map(|(_, action, _)| *action).collect();
    assert_eq!(
        actions,
        [
            ChangeAction::Created,
            ChangeAction::Changed,
            ChangeAction::Changed
        ]
    );
    let changed: Vec<Vec<FieldChange>> = first_entries
        .into_iter()
        .skip(1)
        .map(|(_, _, fields)| fields)
        .collect();
    assert_eq!(
        changed,
        [
            vec![FieldChange::changed(
                "loss",
                Value::Null,
                ratio_kept("60", "1")
            )],
            vec![FieldChange::changed(
                "loss",
                ratio_kept("60", "1"),
                Value::Null
            )],
        ]
    );
    let second_entries = journaled(&harness, second).await;
    let loss_created = second_entries
        .iter()
        .flat_map(|(_, _, fields)| fields)
        .find(|field| field.name() == "loss")
        .cloned();
    assert_eq!(
        loss_created,
        Some(FieldChange::created("loss", ratio_kept("25", "2")))
    );
}

/// The tests of every case of this suite for a harness: `recipe_writes_contract!(Harness, #[test]
/// with at_once)` or `recipe_writes_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! recipe_writes_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(recipe_writes; [$($form)*];
            keeps_neither_the_recipe_nor_an_entry_when_the_work_fails_after_both,
            keeps_the_recipe_and_the_entry_of_each_write_together_created_renamed_weighed,
            refuses_the_name_of_a_recipe_in_another_letter_case_and_a_yield_of_zero,
            keeps_the_components_and_the_entry_of_each_write_together_added_changed_removed,
            refuses_a_quantity_of_zero_an_unknown_recipe_and_an_unknown_article_then_keeps_pieces,
            keeps_every_component_added_to_one_recipe_at_the_same_time_in_one_order,
            applies_two_additions_of_a_component_to_one_recipe_one_after_the_other,
            applies_two_changes_of_one_component_one_after_the_other,
            applies_two_changes_of_the_yield_of_one_recipe_one_after_the_other,
            keeps_the_loss_set_on_a_component_and_the_entry_of_its_change_together,
        );
    };
}
