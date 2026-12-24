//! The station the operations of Recipes are tested on in memory, as the route tests of the
//! TypeScript kept their ports: the recipes written through the in-memory write unit, the articles
//! of Purchasing told to `InMemoryIngredients` (the example flour, box and jam, the identifiers 1,
//! 2 and 3), the objects created next under the identifiers 4, 5, 6 and so on, every write by the
//! person at the station. And what the tests of the recipes and of their components call alike.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit};
use comptoir_journal::{Actor, ActorKind, ChangeAction, ChangeRecorder, FieldChange};
use comptoir_kernel::{IdGenerator, Unit};
use comptoir_lib::commands::{add_component_inner, create_recipe_inner};
use comptoir_lib::contract::{ErrorDto, Recipe};
use comptoir_lib::recipes::RecipesPorts;
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes,
};
use comptoir_recipes::{Article, ArticleType, ReadRecipePorts};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

/// The time of these tests.
pub const NOW: &str = "2026-03-02T08:30:00Z";

/// The identifier of an example object, as the route tests wrote them:
/// `00000000-0000-4000-8000-000000000004` is `example_id(4)`.
pub fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

pub const FLOUR: u128 = 1;
pub const BOX: u128 = 2;
pub const JAM: u128 = 3;
pub const TART: u128 = 4;
pub const FIRST_CREATED: u128 = 5;
pub const SECOND_CREATED: u128 = 6;
pub const THIRD_CREATED: u128 = 7;
pub const FOURTH_CREATED: u128 = 8;
/// An identifier nothing has.
pub const UNKNOWN: u128 = 0xb9;

/// The text of an example identifier.
pub fn id(last: u128) -> String {
    example_id(last).to_string()
}

/// The identifiers the objects are given, in the order of their creations, from the one given.
pub struct IdsFrom(AtomicU64);

impl IdsFrom {
    pub fn starting_at(first: u64) -> Self {
        Self(AtomicU64::new(first))
    }
}

impl IdGenerator for IdsFrom {
    fn new_id(&self) -> Uuid {
        example_id(u128::from(self.0.fetch_add(1, Ordering::Relaxed)))
    }
}

/// Given identifiers, one after the other, as `theseIds` gave them to the route tests.
pub struct TheseIds(std::sync::Mutex<Vec<Uuid>>);

impl TheseIds {
    pub fn of(ids: &[&str]) -> Self {
        let mut ids: Vec<Uuid> = ids.iter().map(|id| id.parse().expect("a UUID")).collect();
        ids.reverse();
        Self(std::sync::Mutex::new(ids))
    }
}

impl IdGenerator for TheseIds {
    fn new_id(&self) -> Uuid {
        self.0
            .lock()
            .expect("the identifiers")
            .pop()
            .expect("an identifier is left")
    }
}

/// Recipes in memory, its articles told, every write by the person at the station.
pub struct InMemory {
    pub unit: InMemoryWriteUnit<InMemoryRecipes>,
    pub ingredients: InMemoryIngredients,
    appliances: InMemoryAppliances,
    /// Where the recipes are sold, as a test tells it: nowhere until one says so.
    pub sales: InMemoryRecipeSales,
    ids: Box<dyn IdGenerator>,
    actor: Actor,
}

/// The icon of the catalogue of the key given.
fn icon(key: &str) -> comptoir_icons::IconKey {
    comptoir_icons::IconKey::of(key).expect("the icon is in the catalogue")
}

/// The example flour, an ingredient dosed in grams.
pub fn flour() -> Article {
    Article {
        id: example_id(FLOUR).into(),
        name: "Farine exemple T55".to_string(),
        r#type: ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: icon("wheat"),
        variants: Vec::new(),
    }
}

/// The example box, which is packaging.
pub fn a_box() -> Article {
    Article {
        id: example_id(BOX).into(),
        name: "Boîte exemple".to_string(),
        r#type: ArticleType::Packaging,
        unit: Unit::Piece,
        icon: icon("package"),
        variants: Vec::new(),
    }
}

/// The example jam, resold as it is, dosed in kilograms.
pub fn jam() -> Article {
    Article {
        id: example_id(JAM).into(),
        name: "Confiture exemple".to_string(),
        r#type: ArticleType::ResoldAsItIs,
        unit: Unit::Kilogram,
        icon: icon("the"),
        variants: Vec::new(),
    }
}

/// The ports of the recipes in memory, as the operations take them.
pub type PortsInMemory<'a> = RecipesPorts<
    'a,
    InMemoryWriteUnit<InMemoryRecipes>,
    InMemoryIngredients,
    InMemoryIngredients,
    ReadRecipePorts<
        'a,
        InMemoryWriteUnit<InMemoryRecipes>,
        InMemoryIngredients,
        InMemoryAppliances,
    >,
    InMemoryAppliances,
    InMemoryRecipeSales,
>;

impl InMemory {
    /// Recipes in memory with the example flour, box and jam, and no recipe: what is created gets
    /// the identifiers 4, then 5, then 6.
    pub fn new() -> Self {
        Self::with_ids(Box::new(IdsFrom::starting_at(4)))
    }

    /// Recipes in memory with the example articles, what is created getting these identifiers.
    pub fn with_ids(ids: Box<dyn IdGenerator>) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(InMemoryRecipes::default(), recorder),
            ingredients: InMemoryIngredients::default()
                .holding_article(flour())
                .holding_article(a_box())
                .holding_article(jam()),
            appliances: InMemoryAppliances::default(),
            sales: InMemoryRecipeSales::default(),
            ids,
            actor: Actor::Person,
        }
    }

    /// These recipes, the appliances of the venue holding this one too (`InMemoryAppliances`).
    pub fn holding_appliance(mut self, appliance: comptoir_recipes::Appliance) -> Self {
        self.appliances = self.appliances.holding_appliance(appliance);
        self
    }

    /// The example articles, then the example tart, which yields 8 "parts": the identifier 4.
    pub async fn with_a_tart() -> Self {
        let station = Self::new();
        let tart = station.recipe(a_tart()).await;
        assert_eq!(tart, id(TART));
        station
    }

    pub fn ports(&self) -> PortsInMemory<'_> {
        RecipesPorts {
            unit: &self.unit,
            ingredients: &self.ingredients,
            ingredient_reading: self.ingredients.clone(),
            recipe_reading: ReadRecipePorts {
                recipes: &self.unit,
                ingredients: &self.ingredients,
                appliances: &self.appliances,
            },
            appliances: self.appliances.clone(),
            sales: &self.sales,
            ids: self.ids.as_ref(),
            actor: &self.actor,
        }
    }

    /// What an operation answers, its value or its error, as JSON.
    pub async fn call<T: Serialize>(
        &self,
        answer: impl Future<Output = Result<T, ErrorDto>>,
    ) -> Result<Value, Value> {
        as_json(answer.await)
    }

    /// The number of entries of the change journal.
    pub fn entry_count(&self) -> usize {
        self.unit.recorded().len()
    }

    /// What the change journal says of each write, in the order of their recording.
    pub fn writes(&self) -> Vec<Write> {
        self.unit
            .recorded()
            .into_iter()
            .map(|recorded| {
                let entry = recorded.entry;
                Write {
                    actor: entry.actor().kind(),
                    object_kind: entry.object_kind().to_string(),
                    object_id: entry.object_id().to_string(),
                    action: entry.action(),
                    fields: entry.fields().iter().map(field_of).collect(),
                }
            })
            .collect()
    }

    /// The recipe as `read_recipe_inner` answers it, as JSON.
    pub async fn read(&self, recipe: &str) -> Value {
        let read = comptoir_lib::commands::read_recipe_inner(&self.ports(), id_of(recipe)).await;
        json_of(read.unwrap_or_else(|e| panic!("the recipe: {e:?}")))
    }

    /// Adds a component to a recipe from the JSON of its body, and gives its identifier.
    pub async fn component(&self, recipe: &str, body: Value) -> String {
        let added = add_component_inner(&self.ports(), id_of(recipe), arguments(body)).await;
        json_of(added.unwrap_or_else(|e| panic!("the component: {e:?}")))["id"]
            .as_str()
            .expect("an identifier")
            .to_string()
    }

    /// Creates a recipe from the JSON of its body, and gives its identifier.
    pub async fn recipe(&self, body: Value) -> String {
        let created: Result<Recipe, ErrorDto> =
            create_recipe_inner(&self.ports(), arguments(body)).await;
        created.unwrap_or_else(|e| panic!("the recipe: {e:?}")).id
    }
}

/// What an entry of the change journal says: who wrote what, how, and its fields as the route
/// tests read them.
#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub actor: ActorKind,
    pub object_kind: String,
    pub object_id: String,
    pub action: ChangeAction,
    pub fields: Vec<Value>,
}

/// A field of an entry as the route tests wrote it: its name and the values it holds.
fn field_of(field: &FieldChange) -> Value {
    let mut written = json!({ "name": field.name() });
    if let Some(before) = field.before() {
        written["before"] = before.clone();
    }
    if let Some(after) = field.after() {
        written["after"] = after.clone();
    }
    written
}

/// A quantity as the routes wrote it.
pub fn quantity(numerator: &str, unit: &str) -> Value {
    quantity_over(numerator, "1", unit)
}

pub fn quantity_over(numerator: &str, denominator: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": numerator, "denominator": denominator }, "unit": unit })
}

/// A quantity as a person types it: a decimal text and its unit, as the writes take it.
pub fn typed(value: &str, unit: &str) -> Value {
    json!({ "value": value, "unit": unit })
}

/// A ratio as the routes wrote it.
pub fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The example tart: "Tarte exemple", which yields 8 "parts".
pub fn a_tart() -> Value {
    json!({ "name": "Tarte exemple", "yield": typed("8", "piece"), "yieldNoun": "parts" })
}

/// The example tart as a read answers it, its yield read.
pub fn the_tart_read() -> Value {
    json!({ "name": "Tarte exemple", "yield": quantity("8", "piece"), "yieldNoun": "parts", "icon": "tarte" })
}

/// What a read of a recipe not weighed after baking and not marked without nutrition values
/// answers of both (CPT-26.18); a listed recipe answers neither.
pub fn unweighed() -> Value {
    json!({ "pieceWeightAfterBaking": null, "withoutNutritionValues": false })
}

/// 250 g of the example flour.
pub fn of_flour() -> Value {
    json!({ "articleId": id(FLOUR), "quantity": typed("250", "gram") })
}

/// The example flour as an ingredient shows it.
pub fn the_flour() -> Value {
    json!({ "id": id(FLOUR), "name": "Farine exemple T55", "unit": "gram", "icon": "wheat" })
}

/// What a recipe without a step is answered with: no step, and totals of zero.
pub fn without_steps() -> Value {
    json!({ "steps": [], "stepTotals": { "workingTime": 0, "applianceTimes": [], "restingTime": 0 } })
}

/// The fields of `object` and those of `more`, the latter in the place of the former.
pub fn with(object: Value, more: Value) -> Value {
    let mut merged = object;
    let (Some(merged_fields), Value::Object(more)) = (merged.as_object_mut(), more) else {
        panic!("two objects are merged");
    };
    merged_fields.extend(more);
    merged
}

/// The arguments of a command, read from the JSON its route took, as the shell reads them.
pub fn arguments<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("the arguments are unreadable: {e}"))
}

/// Whether the JSON is refused as the arguments of a command, before any operation runs.
pub fn unreadable<T: DeserializeOwned>(json: Value) -> bool {
    serde_json::from_value::<T>(json).is_err()
}

/// What a command answers, as JSON.
pub fn json_of<T: Serialize>(answer: T) -> Value {
    serde_json::to_value(answer).expect("a wire type is written as JSON")
}

/// What an operation answers, its value or its error, as JSON.
pub fn as_json<T: Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer.map(json_of).map_err(json_of)
}

/// An identifier as the bindings send it.
pub fn id_of(text: &str) -> Uuid {
    arguments(Value::String(text.to_string()))
}

/// The refusal of what the arguments hold, about `field`, with the reason as a sentence.
pub fn invalid(field: &str, message: &str) -> Value {
    json!({ "kind": "invalid_input", "message": message, "data": { "field": field } })
}

/// The refusal of a text a person typed, about `field`, with why and the reason as a sentence.
pub fn refused_as(field: &str, reason: &str, message: &str) -> Value {
    json!({
        "kind": "invalid_input",
        "message": message,
        "data": { "field": field, "reason": reason },
    })
}

/// The refusal of a kind that carries no data.
pub fn refused(kind: &str, message: &str) -> Value {
    json!({ "kind": kind, "message": message })
}

/// The refusal of a recipe no one has.
pub fn unknown_recipe(last: u128) -> Value {
    refused(
        "unknown_recipe",
        &format!("No recipe has the identifier {}.", id(last)),
    )
}
