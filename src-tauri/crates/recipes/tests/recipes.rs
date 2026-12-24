//! The cases of the TypeScript's use cases of the recipes (removed in CPT-07.27), each kept, run on
//! the stores of Recipes in memory, written through the in-memory write unit with a fixed clock and
//! given identifiers, the articles of Purchasing told by the in-memory port of the ingredients. Who
//! writes is an example assistant, as the caller names it: each entry names it. Its steps are those
//! of `steps_use_cases.rs`, its category those of `categories.rs`.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes, RecipeBuilder,
    a_component, a_recipe, a_step, an_ingredient_article,
};
use comptoir_recipes::{
    AddComponentOutcome, AddComponentPorts, AddComponentRequest, Article, ArticleId, ArticleType,
    CategoryId, ChangeComponentOutcome, ChangeComponentPorts, ChangeComponentRequest,
    ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest, ChangedComponent, ChannelId,
    ComponentChange, ComponentField, ComponentId, ComponentRead, ComponentWithIngredient,
    CreateRecipeOutcome, CreateRecipePorts, CreateRecipeRequest, Ingredient, ListedRecipe,
    NamedChannel, OfferId, ReadRecipeOutcome, ReadRecipePorts, Recipe, RecipeChange,
    RecipeChanging, RecipeField, RecipeId, RecipeWithComponents, RemoveComponentOutcome,
    RemoveComponentPorts, RemoveComponentRequest, VariantId, YieldDescription, add_component,
    change_component, change_recipe, create_recipe, list_recipes, read_recipe, remove_component,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn butter_id() -> ArticleId {
    id(0xc2).into()
}

fn box_id() -> ArticleId {
    id(0xc3).into()
}

fn jam_id() -> ArticleId {
    id(0xc4).into()
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn cream_id() -> RecipeId {
    id(0xe2).into()
}

/// An offer of the example flour.
fn offer_of_the_flour() -> OfferId {
    id(0xd1).into()
}

/// An offer of the example butter, none of the flour.
fn offer_of_the_butter() -> OfferId {
    id(0xd2).into()
}

/// A variant of the example flour.
fn variant_of_the_flour() -> VariantId {
    id(0xd3).into()
}

/// A variant of the example butter, none of the flour.
fn variant_of_the_butter() -> VariantId {
    id(0xd4).into()
}

/// An identifier nothing has, of any kind.
fn unknown() -> Uuid {
    id(0xb9)
}

fn first() -> ComponentId {
    id(0x71).into()
}

fn second() -> ComponentId {
    id(0x72).into()
}

fn third() -> ComponentId {
    id(0x73).into()
}

fn of_the_cream() -> ComponentId {
    id(0x74).into()
}

/// The identifiers the use cases are given, for the recipes and the components they create.
fn new() -> Uuid {
    id(0x91)
}

fn next() -> Uuid {
    id(0x92)
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn eight_pieces() -> Quantity {
    Quantity::of(8, Unit::Piece)
}

fn eight_pieces_kept() -> Value {
    json!({ "value": { "numerator": "8", "denominator": "1" }, "unit": "piece" })
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn grams_kept(value: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": "gram" })
}

fn flour() -> Ingredient {
    Ingredient {
        id: flour_id(),
        name: "Farine exemple T55".to_string(),
        r#type: ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: comptoir_recipes::testing::wheat(),
        variants: Vec::new(),
    }
}

fn butter() -> Ingredient {
    Ingredient {
        id: butter_id(),
        name: "Beurre exemple".to_string(),
        r#type: ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: comptoir_recipes::testing::wheat(),
        variants: Vec::new(),
    }
}

fn article(id: ArticleId, name: &str, r#type: ArticleType, unit: Unit) -> Article {
    Article {
        id,
        name: name.to_string(),
        r#type,
        unit,
        icon: comptoir_recipes::testing::wheat(),
        variants: Vec::new(),
    }
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit.
/// Purchasing has the example flour and the example butter, dosed in grams, each with an offer and
/// a variant, an example box, which is packaging, and an example jam, resold as it is. The recipes given are kept as they are; what
/// the use cases create gets the identifiers 91 and 92, and the entries 1, 2 and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    sales: InMemoryRecipeSales,
    ids: TheseIds,
}

impl Given {
    fn with(recipes: &[Recipe]) -> Self {
        let stores = recipes
            .iter()
            .fold(InMemoryRecipes::default(), InMemoryRecipes::holding_recipe);
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let ingredients = InMemoryIngredients::default()
            .holding_article(an_ingredient_article())
            .holding_article(article(
                butter_id(),
                "Beurre exemple",
                ArticleType::Ingredient,
                Unit::Gram,
            ))
            .holding_article(article(
                box_id(),
                "Boîte exemple",
                ArticleType::Packaging,
                Unit::Piece,
            ))
            .holding_article(article(
                jam_id(),
                "Confiture exemple",
                ArticleType::ResoldAsItIs,
                Unit::Gram,
            ))
            .holding_offer(flour_id(), offer_of_the_flour())
            .holding_offer(butter_id(), offer_of_the_butter())
            .holding_variant(flour_id(), variant_of_the_flour())
            .holding_variant(butter_id(), variant_of_the_butter());
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ingredients,
            sales: InMemoryRecipeSales::default(),
            ids: TheseIds::new([new(), next()]),
        }
    }

    /// The recipes given, sold where the port of the sales says.
    fn sold(recipes: &[Recipe], sales: InMemoryRecipeSales) -> Self {
        Self {
            sales,
            ..Self::with(recipes)
        }
    }

    fn create(&self, request: CreateRecipeRequest) -> Result<Recipe, Refusal<CreateRecipeOutcome>> {
        let ports = CreateRecipePorts {
            recipes: &self.unit,
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(create_recipe(ports, request)).unwrap_or_else(|e| panic!("the creation: {e}"))
    }

    fn change_recipe(
        &self,
        id: RecipeId,
        change: RecipeChange,
    ) -> Result<RecipeChanging, Refusal<ChangeRecipeOutcome>> {
        let ports = ChangeRecipePorts {
            recipes: &self.unit,
            writes: &self.unit,
            sales: &self.sales,
        };
        let request = ChangeRecipeRequest {
            id,
            change,
            actor: an_actor(),
        };
        at_once(change_recipe(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn add(
        &self,
        request: AddComponentRequest,
    ) -> Result<ComponentWithIngredient, Refusal<AddComponentOutcome>> {
        let ports = AddComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
            ids: &self.ids,
        };
        at_once(add_component(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn change_component(
        &self,
        recipe_id: RecipeId,
        component_id: ComponentId,
        change: ComponentChange,
    ) -> Result<ChangedComponent, Refusal<ChangeComponentOutcome>> {
        let ports = ChangeComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
        };
        let request = ChangeComponentRequest {
            recipe_id,
            component_id,
            change,
            actor: an_actor(),
        };
        at_once(change_component(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn remove(
        &self,
        recipe_id: RecipeId,
        component_id: ComponentId,
    ) -> Result<(), Refusal<RemoveComponentOutcome>> {
        let ports = RemoveComponentPorts { writes: &self.unit };
        let request = RemoveComponentRequest {
            recipe_id,
            component_id,
            actor: an_actor(),
        };
        at_once(remove_component(ports, request)).unwrap_or_else(|e| panic!("the removal: {e}"))
    }

    fn read(&self, id: RecipeId) -> Result<RecipeWithComponents, Refusal<ReadRecipeOutcome>> {
        let ports = ReadRecipePorts {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            appliances: &InMemoryAppliances::default(),
        };
        at_once(read_recipe(ports, id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn list(&self) -> Vec<ListedRecipe> {
        at_once(list_recipes(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"))
    }

    /// The components of a recipe as it is read.
    fn components_read(&self, id: RecipeId) -> Vec<ComponentRead> {
        let read = self
            .read(id)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        read.components
    }

    /// What the journal keeps of each entry: who, and the change of the object.
    fn journaled(&self) -> Vec<(Actor, ObjectChange)> {
        let recorded = self.unit.recorded().into_iter();
        recorded
            .map(|r| (r.entry.actor().clone(), r.entry.object_change()))
            .collect()
    }
}

/// An entry by the example actor of the change of an object of a kind.
fn entry(
    kind: &str,
    object_id: impl ToString,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> (Actor, ObjectChange) {
    let change = ObjectChange {
        object_kind: kind.to_string(),
        object_id: object_id.to_string(),
        action,
        fields,
    };
    (an_actor(), change)
}

/// The example tart with three components, kept neither in their order nor in the reverse of it,
/// at positions that do not follow each other: the butter (5), the flour with a note (7), the
/// flour again (2).
fn a_tart_of_three() -> RecipeBuilder {
    a_recipe().with_id(tart_id()).with([
        a_component()
            .with_id(second())
            .of(butter_id())
            .measuring(grams(125))
            .at(5),
        a_component()
            .with_id(third())
            .noted("pour les moules")
            .measuring(grams(20))
            .at(7),
        a_component().with_id(first()).at(2),
    ])
}

fn the_tart() -> Recipe {
    a_recipe().with_id(tart_id()).build()
}

/// The request that adds 200 g of the example flour to the example tart.
fn of_flour() -> AddComponentRequest {
    AddComponentRequest {
        recipe_id: tart_id(),
        article_id: flour_id(),
        quantity: grams(200),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
        actor: an_actor(),
    }
}

fn ids_of(read: &[ComponentRead]) -> Vec<ComponentId> {
    read.iter().map(|read| read.component().id()).collect()
}

fn the_yield(quantity: Quantity, noun: Option<&str>) -> YieldDescription {
    YieldDescription {
        quantity,
        noun: noun.map(str::to_string),
    }
}

fn of_the_tart(name: &str, quantity: Quantity, noun: Option<&str>) -> CreateRecipeRequest {
    CreateRecipeRequest {
        name: name.to_string(),
        r#yield: the_yield(quantity, noun),
        category_id: None,
        icon: None,
        actor: an_actor(),
    }
}

fn renamed(name: &str) -> RecipeChange {
    RecipeChange {
        name: Some(name.to_string()),
        ..RecipeChange::default()
    }
}

fn yielding(quantity: Quantity, noun: Option<&str>) -> RecipeChange {
    RecipeChange {
        r#yield: Some(the_yield(quantity, noun)),
        ..RecipeChange::default()
    }
}

fn noted(note: Option<&str>) -> ComponentChange {
    ComponentChange {
        note: Some(note.map(str::to_string)),
        ..ComponentChange::default()
    }
}

fn measuring(quantity: Quantity) -> ComponentChange {
    ComponentChange {
        quantity: Some(quantity),
        ..ComponentChange::default()
    }
}

fn with_ingredient(
    component: comptoir_recipes::Component,
    ingredient: Ingredient,
) -> ComponentRead {
    ComponentRead::WithIngredient(ComponentWithIngredient {
        component,
        ingredient,
    })
}

// Creating a recipe.

#[test]
fn cpt_07_1_ac1_creates_a_recipe_with_a_name_and_a_yield_of_8_parts_which_exists_with_them_and_journals_the_value_of_every_field()
 {
    let given = Given::with(&[]);

    let result = given.create(of_the_tart("Tarte exemple", eight_pieces(), Some("parts")));

    let created = a_recipe().with_id(new().into()).build();
    assert_eq!(result, Ok(created.clone()));
    let said = (
        created.name().value(),
        created.r#yield().quantity(),
        created.r#yield().noun(),
    );
    assert_eq!(said, ("Tarte exemple", &eight_pieces(), Some("parts")));
    assert_eq!(
        given.read(new().into()),
        Ok(RecipeWithComponents {
            id: new().into(),
            name: created.name().clone(),
            r#yield: created.r#yield().clone(),
            components: vec![],
            steps: vec![],
            appliances: vec![],
            category_id: None,
            icon: created.icon(),
            piece_weight_after_baking: None,
            without_nutrition_values: false,
        })
    );
    assert_eq!(given.list(), [ListedRecipe::from(&created)]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Tarte exemple")),
                FieldChange::created("yield", eight_pieces_kept()),
                FieldChange::created("yieldNoun", json!("parts")),
                FieldChange::created("categoryId", Value::Null),
                FieldChange::created("icon", json!("tarte")),
            ],
        )]
    );
}

#[test]
fn cpt_07_1_ac1_refuses_the_name_of_a_recipe_in_another_letter_case_names_the_recipe_that_has_it_and_keeps_and_journals_nothing()
 {
    let tart = the_tart();
    let cream = a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .build();
    let given = Given::with(&[cream, tart.clone()]);

    let result = given.create(of_the_tart("TARTE Exemple", grams(900), None));

    assert_eq!(
        result,
        Err(Refusal {
            outcome: CreateRecipeOutcome::NameAlreadyUsed {
                existing: Some(Box::new(ListedRecipe::from(&tart))),
            },
            message: "the name is already used by the recipe \"Tarte exemple\"".to_string(),
        })
    );
    let ids: Vec<RecipeId> = given.list().iter().map(|recipe| recipe.id).collect();
    assert_eq!(ids, [cream_id(), tart_id()]);
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_1_ac1_refuses_a_yield_of_zero_a_yield_in_pieces_without_the_noun_of_a_piece_and_a_name_that_is_empty_and_keeps_and_journals_nothing()
 {
    let cases = [
        (
            of_the_tart("Tarte exemple", Quantity::of(0, Unit::Piece), Some("parts")),
            CreateRecipeOutcome::InvalidYield,
            "the yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg",
            RecipeField::Yield,
        ),
        (
            of_the_tart("Tarte exemple", eight_pieces(), None),
            CreateRecipeOutcome::InvalidYieldNoun,
            "the noun of a piece of a yield is required for a yield in pieces: expected 1 to 40 characters, such as \"parts\"",
            RecipeField::YieldNoun,
        ),
        (
            of_the_tart("  ", eight_pieces(), Some("parts")),
            CreateRecipeOutcome::InvalidName,
            "the name of a recipe is empty: expected 1 to 120 characters",
            RecipeField::Name,
        ),
    ];
    for (request, outcome, message, field) in cases {
        let given = Given::with(&[]);

        let result = given.create(request);

        assert_eq!(
            result
                .as_ref()
                .err()
                .and_then(|refusal| refusal.outcome.field()),
            Some(field)
        );
        let refusal = Refusal {
            outcome,
            message: message.to_string(),
        };
        assert_eq!(result, Err(refusal));
        assert_eq!(given.list(), []);
        assert_eq!(given.journaled(), []);
    }
}

// Renaming a recipe and setting its yield.

#[test]
fn renames_a_recipe_and_sets_its_yield_keeps_its_components_and_journals_the_fields_that_differ_with_their_value_before_and_after()
 {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.change_recipe(
        tart_id(),
        RecipeChange {
            name: Some("Tarte exemple aux pommes".to_string()),
            r#yield: Some(the_yield(grams(900), None)),
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        },
    );

    let renamed = a_tart_of_three()
        .named("Tarte exemple aux pommes")
        .yielding(grams(900), None)
        .build();
    assert_eq!(
        result,
        Ok(RecipeChanging {
            recipe: renamed.clone(),
            changed_fields: vec![
                RecipeField::Name,
                RecipeField::Yield,
                RecipeField::YieldNoun
            ],
        })
    );
    let read = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    assert_eq!(
        (read.name.value(), &read.r#yield),
        (renamed.name().value(), renamed.r#yield())
    );
    assert_eq!(ids_of(&read.components), [first(), second(), third()]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            tart_id(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed(
                    "name",
                    json!("Tarte exemple"),
                    json!("Tarte exemple aux pommes")
                ),
                FieldChange::changed("yield", eight_pieces_kept(), grams_kept("900")),
                FieldChange::changed("yieldNoun", json!("parts"), Value::Null),
            ],
        )]
    );
}

#[test]
fn journals_the_one_field_that_differs_when_the_yield_alone_is_set() {
    let given = Given::with(&[the_tart()]);

    given
        .change_recipe(
            tart_id(),
            yielding(Quantity::of(10, Unit::Piece), Some("parts")),
        )
        .ok();

    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            tart_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "yield",
                eight_pieces_kept(),
                json!({ "value": { "numerator": "10", "denominator": "1" }, "unit": "piece" }),
            )],
        )]
    );
}

#[test]
fn changes_the_unit_alone_of_the_yield_1000_g_to_1000_ml_which_is_kept_and_journaled_as_a_change_of_the_yield()
 {
    let given = Given::with(&[a_recipe()
        .with_id(tart_id())
        .yielding(grams(1000), None)
        .build()]);
    let millilitres = Quantity::of(1000, Unit::Millilitre);

    let result = given.change_recipe(tart_id(), yielding(millilitres.clone(), None));

    assert_eq!(
        result.map(|changing| changing.changed_fields),
        Ok(vec![RecipeField::Yield])
    );
    let read = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    assert_eq!(
        (read.r#yield.quantity(), read.r#yield.noun()),
        (&millilitres, None)
    );
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe",
            tart_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "yield",
                grams_kept("1000"),
                json!({ "value": { "numerator": "1000", "denominator": "1" }, "unit": "millilitre" }),
            )],
        )]
    );
}

#[test]
fn keeps_and_journals_nothing_when_a_change_gives_a_recipe_the_name_and_the_yield_it_has() {
    let tart = the_tart();
    let given = Given::with(std::slice::from_ref(&tart));

    let result = given.change_recipe(
        tart_id(),
        RecipeChange {
            name: Some("Tarte exemple".to_string()),
            r#yield: Some(the_yield(eight_pieces(), Some("parts"))),
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        },
    );

    assert_eq!(
        result,
        Ok(RecipeChanging {
            recipe: tart,
            changed_fields: vec![],
        })
    );
    assert_eq!(given.journaled(), []);
}

#[test]
fn renames_a_recipe_to_its_own_name_in_another_letter_case() {
    let given = Given::with(&[the_tart()]);

    let result = given.change_recipe(tart_id(), renamed("TARTE exemple"));

    assert_eq!(
        result.map(|changing| changing.changed_fields),
        Ok(vec![RecipeField::Name])
    );
}

#[test]
fn refuses_the_name_another_recipe_has_in_another_letter_case_names_that_recipe_and_keeps_and_journals_nothing()
 {
    let cream = a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .yielding(grams(500), None)
        .build();
    let given = Given::with(&[the_tart(), cream.clone()]);

    let result = given.change_recipe(
        tart_id(),
        RecipeChange {
            name: Some("CRÈME exemple".to_string()),
            r#yield: Some(the_yield(grams(900), None)),
            category_id: None,
            icon: None,
            piece_weight_after_baking: None,
            without_nutrition_values: None,
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeRecipeOutcome::NameAlreadyUsed {
                existing: Some(Box::new(ListedRecipe::from(&cream))),
            },
            message: "the name is already used by the recipe \"Crème exemple\"".to_string(),
        })
    );
    let read = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    assert_eq!(
        (read.name.value(), read.r#yield.quantity()),
        ("Tarte exemple", &eight_pieces())
    );
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_a_yield_of_zero_and_a_yield_that_is_a_mass_with_the_noun_of_a_piece_and_keeps_and_journals_nothing()
 {
    let cases = [
        (
            yielding(grams(0), None),
            ChangeRecipeOutcome::InvalidYield,
            "the yield of a recipe is a quantity above zero, such as 8 pieces or 1,2 kg",
            RecipeField::Yield,
        ),
        (
            yielding(grams(900), Some("parts")),
            ChangeRecipeOutcome::InvalidYieldNoun,
            "the noun of a piece of a yield is given for a yield in pieces only: this yield is in gram",
            RecipeField::YieldNoun,
        ),
    ];
    for (change, outcome, message, field) in cases {
        let given = Given::with(&[the_tart()]);

        let result = given.change_recipe(tart_id(), change);

        assert_eq!(
            result
                .as_ref()
                .err()
                .and_then(|refusal| refusal.outcome.field()),
            Some(field)
        );
        let refusal = Refusal {
            outcome,
            message: message.to_string(),
        };
        assert_eq!(result, Err(refusal));
        let read = given
            .read(tart_id())
            .unwrap_or_else(|r| panic!("{}", r.message));
        assert_eq!(
            (read.r#yield.quantity(), read.r#yield.noun()),
            (&eight_pieces(), Some("parts"))
        );
        assert_eq!(given.journaled(), []);
    }
}

#[test]
fn refuses_to_change_a_recipe_no_one_has() {
    let given = Given::with(&[the_tart()]);

    let result = given.change_recipe(unknown().into(), renamed("Flan exemple"));

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeRecipeOutcome::UnknownRecipe,
            message: format!("no recipe has the identifier {}", unknown()),
        })
    );
}

// Reading the recipes.

/// Beyond the TypeScript's data: "crème" comes after "Biscuit" and "Tarte" by its bytes, between
/// them whatever the case of its letters. That a listed recipe has no component the type holds:
/// `ListedRecipe` has no field for them.
#[test]
fn lists_the_recipes_by_their_names_whatever_the_case_of_their_letters_each_with_its_yield_and_no_component()
 {
    let given = Given::with(&[
        a_recipe()
            .with_id(cream_id())
            .named("crème exemple")
            .yielding(grams(500), None)
            .build(),
        a_tart_of_three().build(),
        a_recipe()
            .with_id(unknown().into())
            .named("Biscuit exemple")
            .build(),
    ]);

    let listed = given.list();

    let said: Vec<(&str, &Quantity, Option<&str>)> = listed
        .iter()
        .map(|recipe| {
            (
                recipe.name.value(),
                recipe.r#yield.quantity(),
                recipe.r#yield.noun(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            ("Biscuit exemple", &eight_pieces(), Some("parts")),
            ("crème exemple", &grams(500), None),
            ("Tarte exemple", &eight_pieces(), Some("parts")),
        ]
    );
}

#[test]
fn reads_a_recipe_with_its_components_in_their_order_each_with_the_identifier_the_name_and_the_unit_of_its_ingredient()
 {
    let tart = a_tart_of_three().build();
    let cream = a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .with([a_component().with_id(of_the_cream()).of(butter_id())])
        .build();
    let given = Given::with(&[cream, tart.clone()]);

    assert_eq!(
        given.read(tart_id()),
        Ok(RecipeWithComponents {
            id: tart_id(),
            name: tart.name().clone(),
            r#yield: tart.r#yield().clone(),
            icon: tart.icon(),
            piece_weight_after_baking: None,
            without_nutrition_values: false,
            components: vec![
                with_ingredient(a_component().with_id(first()).at(2).build(), flour()),
                with_ingredient(
                    a_component()
                        .with_id(second())
                        .of(butter_id())
                        .measuring(grams(125))
                        .at(5)
                        .build(),
                    butter(),
                ),
                with_ingredient(
                    a_component()
                        .with_id(third())
                        .noted("pour les moules")
                        .measuring(grams(20))
                        .at(7)
                        .build(),
                    flour(),
                ),
            ],
            steps: vec![],
            appliances: vec![],
            category_id: None,
        })
    );
}

#[test]
fn refuses_to_read_a_recipe_no_one_has() {
    let given = Given::with(&[a_tart_of_three().build()]);

    assert_eq!(
        given.read(unknown().into()),
        Err(Refusal {
            outcome: ReadRecipeOutcome::UnknownRecipe,
            message: format!("no recipe has the identifier {}", unknown()),
        })
    );
}

// Adding a component.

#[test]
fn cpt_07_1_ac2_adds_an_ingredient_with_a_quantity_and_a_note_which_is_kept_last_with_its_note_and_journals_the_value_of_every_field()
 {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.add(AddComponentRequest {
        article_id: butter_id(),
        note: Some("pour les moules".to_string()),
        ..of_flour()
    });

    let added = a_component()
        .with_id(new().into())
        .of(butter_id())
        .measuring(grams(200))
        .noted("pour les moules")
        .at(8)
        .build();
    assert_eq!(
        result,
        Ok(ComponentWithIngredient {
            component: added,
            ingredient: butter(),
        })
    );
    let notes: Vec<(ComponentId, Option<String>)> = given
        .components_read(tart_id())
        .iter()
        .map(|read| {
            let component = read.component();
            (component.id(), component.note().map(str::to_string))
        })
        .collect();
    let moulds = Some("pour les moules".to_string());
    assert_eq!(
        notes,
        [
            (first(), None),
            (second(), None),
            (third(), moulds.clone()),
            (new().into(), moulds),
        ]
    );
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(tart_id().to_string())),
                FieldChange::created("articleId", json!(butter_id().to_string())),
                FieldChange::created("nestedRecipeId", Value::Null),
                FieldChange::created("quantity", grams_kept("200")),
                FieldChange::created("note", json!("pour les moules")),
                FieldChange::created("loss", Value::Null),
                FieldChange::created("position", json!(8)),
            ],
        )]
    );
}

#[test]
fn cpt_07_1_ac2_refuses_a_quantity_of_zero_and_keeps_and_journals_nothing() {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        quantity: grams(0),
        ..of_flour()
    });

    assert_eq!(
        result,
        Err(Refusal {
            outcome: AddComponentOutcome::InvalidQuantity,
            message: "the quantity of a component is above zero, such as 250 g".to_string(),
        })
    );
    assert_eq!(
        AddComponentOutcome::InvalidQuantity.field(),
        Some(ComponentField::Quantity)
    );
    assert_eq!(given.components_read(tart_id()), []);
    assert_eq!(given.journaled(), []);
}

#[test]
fn adds_the_first_component_of_a_recipe_at_the_first_position_without_a_note_and_the_same_ingredient_a_second_time_after_it()
 {
    let given = Given::with(&[the_tart()]);

    given.add(of_flour()).ok();
    given
        .add(AddComponentRequest {
            quantity: grams(20),
            ..of_flour()
        })
        .ok();

    let read: Vec<_> = given
        .components_read(tart_id())
        .iter()
        .map(|read| {
            let component = read.component();
            (
                component.id(),
                component.article_id(),
                component.quantity().clone(),
                component.position(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (new().into(), Some(flour_id()), grams(200), 1),
            (next().into(), Some(flour_id()), grams(20), 2),
        ]
    );
    let journaled = given.journaled();
    let objects: Vec<_> = journaled
        .iter()
        .map(|(_, change)| {
            (
                change.object_kind.as_str(),
                change.object_id.clone(),
                change.action,
            )
        })
        .collect();
    assert_eq!(
        objects,
        [
            ("recipe-component", new().to_string(), ChangeAction::Created),
            (
                "recipe-component",
                next().to_string(),
                ChangeAction::Created
            ),
        ]
    );
    assert_eq!(
        journaled[0].1.fields[4..],
        [
            FieldChange::created("note", Value::Null),
            FieldChange::created("loss", Value::Null),
            FieldChange::created("position", json!(1)),
        ]
    );
    assert_eq!(
        journaled[1].1.fields[6],
        FieldChange::created("position", json!(2))
    );
}

#[test]
fn cpt_07_1_ac3_accepts_a_quantity_in_pieces_of_an_article_dosed_in_grams_without_the_weight_of_a_piece()
 {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        quantity: Quantity::of(3, Unit::Piece),
        ..of_flour()
    });

    let added = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(added.component.quantity(), &Quantity::of(3, Unit::Piece));
    assert_eq!(
        (added.ingredient.id, added.ingredient.unit),
        (flour_id(), Unit::Gram)
    );
    let quantities: Vec<Quantity> = given
        .components_read(tart_id())
        .iter()
        .map(|read| read.component().quantity().clone())
        .collect();
    assert_eq!(quantities, [Quantity::of(3, Unit::Piece)]);
}

#[test]
fn cpt_07_1_ac4_refuses_an_article_of_the_type_packaging_says_that_packaging_belongs_to_the_channels_and_keeps_and_journals_nothing()
 {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        article_id: box_id(),
        quantity: Quantity::of(1, Unit::Piece),
        ..of_flour()
    });

    assert_eq!(
        result,
        Err(Refusal {
            outcome: AddComponentOutcome::ArticleIsPackaging,
            message: "the article \"Boîte exemple\" is packaging: packaging belongs to the channels, not to the components of a recipe".to_string(),
        })
    );
    assert_eq!(given.components_read(tart_id()), []);
    assert_eq!(given.journaled(), []);
}

#[test]
fn accepts_an_article_resold_as_it_is() {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        article_id: jam_id(),
        ..of_flour()
    });

    let added = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        (added.ingredient.id, added.ingredient.name.as_str()),
        (jam_id(), "Confiture exemple")
    );
}

#[test]
fn refuses_to_add_to_a_recipe_no_one_has_and_an_article_no_one_has_before_it_judges_the_quantity() {
    let cases = [
        (
            AddComponentRequest {
                recipe_id: unknown().into(),
                article_id: unknown().into(),
                ..of_flour()
            },
            AddComponentOutcome::UnknownRecipe,
            format!("no recipe has the identifier {}", unknown()),
        ),
        (
            AddComponentRequest {
                article_id: unknown().into(),
                quantity: grams(0),
                ..of_flour()
            },
            AddComponentOutcome::UnknownArticle,
            format!("no article has the identifier {}", unknown()),
        ),
    ];
    for (request, outcome, message) in cases {
        let given = Given::with(&[the_tart()]);

        assert_eq!(given.add(request), Err(Refusal { outcome, message }));
        assert_eq!(given.components_read(tart_id()), []);
        assert_eq!(given.journaled(), []);
    }
}

#[test]
fn adds_after_the_last_component_left_at_a_position_no_component_has_once_one_in_the_middle_is_removed()
 {
    let given = Given::with(&[a_tart_of_three().build()]);
    given.remove(tart_id(), second()).ok();

    given.add(of_flour()).ok();

    let positions: Vec<(ComponentId, i64)> = given
        .components_read(tart_id())
        .iter()
        .map(|read| (read.component().id(), read.component().position()))
        .collect();
    assert_eq!(positions, [(first(), 2), (third(), 7), (new().into(), 8)]);
}

#[test]
fn adds_an_ingredient_pinned_on_an_offer_of_its_article_and_journals_its_creation_with_the_offer_in_one_entry()
 {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        offer_id: Some(offer_of_the_flour()),
        ..of_flour()
    });

    let added = a_component()
        .with_id(new().into())
        .measuring(grams(200))
        .pinned_on(offer_of_the_flour())
        .at(1)
        .build();
    assert_eq!(
        result,
        Ok(ComponentWithIngredient {
            component: added.clone(),
            ingredient: flour(),
        })
    );
    let read: Vec<_> = given
        .components_read(tart_id())
        .iter()
        .map(|read| read.component().clone())
        .collect();
    assert_eq!(read, [added]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(tart_id().to_string())),
                FieldChange::created("articleId", json!(flour_id().to_string())),
                FieldChange::created("nestedRecipeId", Value::Null),
                FieldChange::created("quantity", grams_kept("200")),
                FieldChange::created("note", Value::Null),
                FieldChange::created("loss", Value::Null),
                FieldChange::created("offerId", json!(offer_of_the_flour().to_string())),
                FieldChange::created("position", json!(1)),
            ],
        )]
    );
}

#[test]
fn adds_an_ingredient_asking_for_a_variant_of_its_article_and_journals_its_creation_with_the_variant_in_one_entry()
 {
    let given = Given::with(&[the_tart()]);

    let result = given.add(AddComponentRequest {
        variant_id: Some(variant_of_the_flour()),
        ..of_flour()
    });

    let added = a_component()
        .with_id(new().into())
        .measuring(grams(200))
        .asking_for(variant_of_the_flour())
        .at(1)
        .build();
    assert_eq!(
        result,
        Ok(ComponentWithIngredient {
            component: added.clone(),
            ingredient: flour(),
        })
    );
    let read: Vec<_> = given
        .components_read(tart_id())
        .iter()
        .map(|read| read.component().clone())
        .collect();
    assert_eq!(read, [added]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(tart_id().to_string())),
                FieldChange::created("articleId", json!(flour_id().to_string())),
                FieldChange::created("nestedRecipeId", Value::Null),
                FieldChange::created("quantity", grams_kept("200")),
                FieldChange::created("note", Value::Null),
                FieldChange::created("loss", Value::Null),
                FieldChange::created("variantId", json!(variant_of_the_flour().to_string())),
                FieldChange::created("position", json!(1)),
            ],
        )]
    );
}

#[test]
fn refuses_to_add_an_ingredient_pinned_on_an_offer_or_asking_for_a_variant_its_article_does_not_have_or_a_variant_beside_an_offer_and_keeps_and_journals_nothing()
 {
    let cases = [
        (
            AddComponentRequest {
                offer_id: Some(offer_of_the_butter()),
                ..of_flour()
            },
            AddComponentOutcome::UnknownOffer,
            format!(
                "the article of the ingredient has no offer {}",
                offer_of_the_butter()
            ),
        ),
        (
            AddComponentRequest {
                offer_id: Some(unknown().into()),
                ..of_flour()
            },
            AddComponentOutcome::UnknownOffer,
            format!("the article of the ingredient has no offer {}", unknown()),
        ),
        (
            AddComponentRequest {
                variant_id: Some(variant_of_the_butter()),
                ..of_flour()
            },
            AddComponentOutcome::UnknownVariant,
            format!(
                "the article of the ingredient has no variant {}",
                variant_of_the_butter()
            ),
        ),
        (
            AddComponentRequest {
                variant_id: Some(unknown().into()),
                ..of_flour()
            },
            AddComponentOutcome::UnknownVariant,
            format!("the article of the ingredient has no variant {}", unknown()),
        ),
        (
            AddComponentRequest {
                offer_id: Some(offer_of_the_flour()),
                variant_id: Some(variant_of_the_flour()),
                ..of_flour()
            },
            AddComponentOutcome::InvalidVariant,
            comptoir_recipes::VARIANT_BESIDE_AN_OFFER.to_string(),
        ),
    ];
    for (request, outcome, message) in cases {
        let given = Given::with(&[the_tart()]);

        assert_eq!(given.add(request), Err(Refusal { outcome, message }));
        assert_eq!(given.components_read(tart_id()), []);
        assert_eq!(given.journaled(), []);
    }
    assert_eq!(
        AddComponentOutcome::UnknownOffer.field(),
        Some(ComponentField::Offer)
    );
    assert_eq!(
        AddComponentOutcome::UnknownVariant.field(),
        Some(ComponentField::Variant)
    );
    assert_eq!(
        AddComponentOutcome::InvalidVariant.field(),
        Some(ComponentField::Variant)
    );
}

// Changing a component.

#[test]
fn cpt_07_1_ac5_changes_the_quantity_of_a_component_which_the_recipe_shows_where_it_was_and_journals_the_value_before_and_after()
 {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.change_component(tart_id(), second(), measuring(grams(150)));

    let kept = a_component()
        .with_id(second())
        .of(butter_id())
        .measuring(grams(150))
        .at(5)
        .build();
    assert_eq!(
        result,
        Ok(ChangedComponent {
            component: with_ingredient(kept, butter()),
            changed_fields: vec![ComponentField::Quantity],
        })
    );
    let quantities: Vec<(ComponentId, Quantity)> = given
        .components_read(tart_id())
        .iter()
        .map(|read| (read.component().id(), read.component().quantity().clone()))
        .collect();
    assert_eq!(
        quantities,
        [
            (first(), grams(250)),
            (second(), grams(150)),
            (third(), grams(20)),
        ]
    );
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            second(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "quantity",
                grams_kept("125"),
                grams_kept("150")
            )],
        )]
    );
}

#[test]
fn cpt_07_1_ac5_changes_the_quantity_alone_of_a_component_that_has_a_note_which_keeps_its_note_and_journals_the_one_field()
 {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.change_component(tart_id(), third(), measuring(grams(30)));

    let kept = a_component()
        .with_id(third())
        .noted("pour les moules")
        .measuring(grams(30))
        .at(7)
        .build();
    assert_eq!(
        result,
        Ok(ChangedComponent {
            component: with_ingredient(kept.clone(), flour()),
            changed_fields: vec![ComponentField::Quantity],
        })
    );
    let read = given.components_read(tart_id());
    assert_eq!(read.last().map(ComponentRead::component), Some(&kept));
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            third(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "quantity",
                grams_kept("20"),
                grams_kept("30")
            )],
        )]
    );
}

#[test]
fn cpt_07_1_ac5_changes_the_unit_alone_of_the_quantity_of_a_component_250_g_to_250_ml_which_is_kept_and_journaled_as_a_change_of_its_quantity()
 {
    let given = Given::with(&[a_tart_of_three().build()]);
    let millilitres = Quantity::of(250, Unit::Millilitre);

    let result = given.change_component(tart_id(), first(), measuring(millilitres.clone()));

    let changed = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let component = changed.component.component();
    assert_eq!(
        (component.id(), component.quantity()),
        (first(), &millilitres)
    );
    assert_eq!(changed.changed_fields, [ComponentField::Quantity]);
    let read = given.components_read(tart_id());
    assert_eq!(read[0].component().quantity(), &millilitres);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            first(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "quantity",
                grams_kept("250"),
                json!({ "value": { "numerator": "250", "denominator": "1" }, "unit": "millilitre" }),
            )],
        )]
    );
}

#[test]
fn cpt_07_1_ac5_sets_changes_and_removes_the_note_of_a_component_which_the_recipe_shows_and_journals_the_value_before_and_after()
 {
    let cases = [
        (second(), Some("au pinceau"), None, Some("au pinceau")),
        (
            third(),
            Some("pour le plan de travail"),
            Some("pour les moules"),
            Some("pour le plan de travail"),
        ),
        (third(), None, Some("pour les moules"), None),
    ];
    for (component_id, note, from, to) in cases {
        let given = Given::with(&[a_tart_of_three().build()]);

        let result = given.change_component(tart_id(), component_id, noted(note));

        let changed = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
        let component = changed.component.component();
        assert_eq!((component.id(), component.note()), (component_id, to));
        assert_eq!(changed.changed_fields, [ComponentField::Note]);
        let read = given.components_read(tart_id());
        assert_eq!(ids_of(&read), [first(), second(), third()]);
        let kept = read.iter().map(ComponentRead::component);
        let kept_note = kept.into_iter().find(|kept| kept.id() == component_id);
        assert_eq!(kept_note.and_then(|kept| kept.note()), to);
        assert_eq!(
            given.journaled(),
            [entry(
                "recipe-component",
                component_id,
                ChangeAction::Changed,
                vec![FieldChange::changed("note", json!(from), json!(to))],
            )]
        );
    }
}

#[test]
fn keeps_and_journals_nothing_when_a_change_gives_a_component_the_quantity_and_the_note_it_has() {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.change_component(
        tart_id(),
        third(),
        ComponentChange {
            quantity: Some(grams(20)),
            note: Some(Some(" pour les moules ".to_string())),
            loss: None,
            offer: None,
            variant: None,
            on_demand: None,
        },
    );

    assert_eq!(result.map(|changed| changed.changed_fields), Ok(vec![]));
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_a_quantity_of_zero_and_keeps_and_journals_nothing() {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.change_component(
        tart_id(),
        second(),
        ComponentChange {
            quantity: Some(grams(0)),
            note: Some(Some("au pinceau".to_string())),
            loss: None,
            offer: None,
            variant: None,
            on_demand: None,
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeComponentOutcome::InvalidQuantity,
            message: "the quantity of a component is above zero, such as 250 g".to_string(),
        })
    );
    assert_eq!(
        ChangeComponentOutcome::InvalidQuantity.field(),
        Some(ComponentField::Quantity)
    );
    let notes: Vec<Option<String>> = given
        .components_read(tart_id())
        .iter()
        .map(|read| read.component().note().map(str::to_string))
        .collect();
    assert_eq!(notes, [None, None, Some("pour les moules".to_string())]);
    assert_eq!(given.journaled(), []);
}

// Removing a component.

#[test]
fn cpt_07_1_ac5_removes_a_component_which_the_recipe_no_longer_shows_the_others_where_they_were_and_journals_the_value_every_field_had()
 {
    let given = Given::with(&[a_tart_of_three().build()]);

    let result = given.remove(tart_id(), third());

    assert_eq!(result, Ok(()));
    let positions: Vec<(ComponentId, i64)> = given
        .components_read(tart_id())
        .iter()
        .map(|read| (read.component().id(), read.component().position()))
        .collect();
    assert_eq!(positions, [(first(), 2), (second(), 5)]);
    assert_eq!(
        given.journaled(),
        [entry(
            "recipe-component",
            third(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("recipeId", json!(tart_id().to_string())),
                FieldChange::deleted("articleId", json!(flour_id().to_string())),
                FieldChange::deleted("nestedRecipeId", Value::Null),
                FieldChange::deleted("quantity", grams_kept("20")),
                FieldChange::deleted("note", json!("pour les moules")),
                FieldChange::deleted("loss", Value::Null),
                FieldChange::deleted("position", json!(7)),
            ],
        )]
    );
}

// A component of another recipe.

fn the_cream() -> Recipe {
    a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .with([a_component()
            .with_id(of_the_cream())
            .of(butter_id())
            .noted("pommade")])
        .build()
}

#[test]
fn is_unknown_under_this_one_refuses_to_change_and_to_remove_a_component_of_another_recipe_and_a_component_no_recipe_has_and_keeps_and_journals_nothing()
 {
    for component_id in [of_the_cream(), unknown().into()] {
        let given = Given::with(&[a_tart_of_three().build(), the_cream()]);
        let message = format!("the recipe has no component with the identifier {component_id}");

        let changed = given.change_component(tart_id(), component_id, noted(Some("au pinceau")));
        let removed = given.remove(tart_id(), component_id);

        assert_eq!(
            changed,
            Err(Refusal {
                outcome: ChangeComponentOutcome::UnknownComponent,
                message: message.clone(),
            })
        );
        assert_eq!(
            removed,
            Err(Refusal {
                outcome: RemoveComponentOutcome::UnknownComponent,
                message,
            })
        );
        let of_the_cream_read = given.components_read(cream_id());
        let kept: Vec<_> = of_the_cream_read
            .iter()
            .map(|read| (read.component().id(), read.component().note()))
            .collect();
        assert_eq!(kept, [(of_the_cream(), Some("pommade"))]);
        assert_eq!(given.journaled(), []);
    }
}

#[test]
fn refuses_to_change_and_to_remove_a_component_of_a_recipe_no_one_has() {
    let given = Given::with(&[the_cream()]);
    let message = format!("no recipe has the identifier {}", unknown());

    let changed =
        given.change_component(unknown().into(), of_the_cream(), noted(Some("au pinceau")));
    let removed = given.remove(unknown().into(), of_the_cream());

    assert_eq!(
        changed,
        Err(Refusal {
            outcome: ChangeComponentOutcome::UnknownRecipe,
            message: message.clone(),
        })
    );
    assert_eq!(
        removed,
        Err(Refusal {
            outcome: RemoveComponentOutcome::UnknownRecipe,
            message,
        })
    );
}

// Beyond the TypeScript: the equality written by hand of a recipe and of what a read answers, which
// compares the name as written and every other field, the category among them.

#[test]
fn a_recipe_a_listed_recipe_and_a_recipe_read_differ_from_one_of_another_category_another_yield_or_other_components()
 {
    let tart = a_tart_of_three().build();
    let listed = ListedRecipe::from(&tart);
    let of_another_yield = ListedRecipe {
        r#yield: a_recipe()
            .yielding(grams(900), None)
            .build()
            .r#yield()
            .clone(),
        ..listed.clone()
    };
    let given = Given::with(std::slice::from_ref(&tart));
    let read = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    let of_other_components = RecipeWithComponents {
        components: read.components[1..].to_vec(),
        ..read.clone()
    };
    let of_other_steps = RecipeWithComponents {
        steps: vec![a_step().build()],
        ..read.clone()
    };
    let a_category_id: CategoryId = unknown().into();
    let in_a_category = a_tart_of_three().in_category(a_category_id).build();
    let listed_in_a_category = ListedRecipe {
        category_id: Some(a_category_id),
        ..listed.clone()
    };
    let read_in_a_category = RecipeWithComponents {
        category_id: Some(a_category_id),
        ..read.clone()
    };

    assert_eq!(listed, ListedRecipe::from(&tart));
    assert_ne!(listed, of_another_yield);
    assert_eq!(
        read,
        given
            .read(tart_id())
            .unwrap_or_else(|r| panic!("{}", r.message))
    );
    assert_ne!(read, of_other_components);
    assert_ne!(read, of_other_steps);
    assert_ne!(tart, in_a_category);
    assert_ne!(listed, listed_in_a_category);
    assert_ne!(read, read_in_a_category);
}

// A recipe sold on channels (CPT-13.2).

/// The channels Profitability would answer: Marché, then Commande, neither in the order of their
/// names.
fn the_market_and_the_order() -> [NamedChannel; 2] {
    [
        NamedChannel {
            id: ChannelId::from(id(0x0c03)),
            name: "Marché".to_string(),
        },
        NamedChannel {
            id: ChannelId::from(id(0x0c02)),
            name: "Commande".to_string(),
        },
    ]
}

#[test]
fn cpt_13_2_ac5_refuses_a_yield_of_a_mass_or_a_volume_for_a_recipe_sold_on_two_channels_naming_both_and_keeps_and_journals_nothing()
 {
    let channels = the_market_and_the_order();
    let given = Given::sold(
        &[the_tart()],
        InMemoryRecipeSales::default().sold_on(tart_id(), &channels),
    );
    let before = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    let [market, order] = channels;

    for (quantity, said) in [
        (grams(900), "a mass"),
        (Quantity::of(1, Unit::Litre), "a volume"),
    ] {
        let refusal = given
            .change_recipe(tart_id(), yielding(quantity, None))
            .expect_err("a recipe sold keeps a yield in pieces");

        assert_eq!(
            refusal.outcome,
            ChangeRecipeOutcome::RecipeSold {
                channels: vec![order.clone(), market.clone()]
            }
        );
        assert_eq!(
            refusal.message,
            format!(
                "the yield of the recipe \"Tarte exemple\" cannot become {said}: it is sold on \
                 the channel \"Commande\", the channel \"Marché\""
            )
        );
    }
    let after = given
        .read(tart_id())
        .unwrap_or_else(|r| panic!("{}", r.message));
    assert_eq!(after.r#yield, before.r#yield);
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_13_2_ac5_a_recipe_sold_keeps_its_other_changes_another_number_of_pieces_and_its_name() {
    let given = Given::sold(
        &[the_tart()],
        InMemoryRecipeSales::default().sold_on(tart_id(), &the_market_and_the_order()),
    );

    let changing = given.change_recipe(
        tart_id(),
        yielding(Quantity::of(10, Unit::Piece), Some("parts")),
    );
    let renaming = given.change_recipe(tart_id(), renamed("Tarte exemple du marché"));

    assert!(changing.is_ok(), "{changing:?}");
    assert!(renaming.is_ok(), "{renaming:?}");
    assert_eq!(given.journaled().len(), 2);
}

#[test]
fn cpt_13_2_a_recipe_sold_nowhere_takes_a_yield_of_a_mass_as_in_m1() {
    let given = Given::sold(
        &[the_tart()],
        InMemoryRecipeSales::default().sold_on(cream_id(), &the_market_and_the_order()),
    );

    let changing = given.change_recipe(tart_id(), yielding(grams(900), None));

    assert!(changing.is_ok(), "{changing:?}");
}
