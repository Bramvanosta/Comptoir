//! The cases of the TypeScript's nested recipes (removed in CPT-07.27), each kept, run on the
//! stores of Recipes in memory, written through the in-memory write unit with a fixed clock and
//! given identifiers, the articles of Purchasing told by the in-memory port of the ingredients. Who
//! writes is an example assistant, as the caller names it: each entry names it. Then what the
//! TypeScript tests elsewhere, on the same stores: two additions that would close a cycle between
//! them run one after the other, as SQLite runs two units; the recipes a recipe may nest (the
//! proposals of a component); every recipe read expanded and the recipes that use an article (its
//! contract tests).

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Name, Quantity, Ratio, Refusal, Unit};
use comptoir_recipes::testing::{
    ComponentBuilder, InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales,
    InMemoryRecipes, RecipeBuilder, a_component, a_recipe, an_ingredient_article,
};
use comptoir_recipes::{
    AddNestedRecipeOutcome, AddNestedRecipePorts, AddNestedRecipeRequest, Article, ArticleId,
    ArticleType, ChangeComponentOutcome, ChangeComponentPorts, ChangeComponentRequest,
    ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest, ChangedComponent, Component,
    ComponentChange, ComponentField, ComponentId, ComponentRead, ComponentWithIngredient,
    ComponentWithNestedRecipe, ComponentWithNestedRecipeId, ExpandedComponent, ExpandedRecipe,
    Ingredient, ListedRecipe, NamedRecipe, NestedRecipe, ReadRecipeOutcome, ReadRecipePorts,
    Recipe, RecipeAmongExpanded, RecipeChange, RecipeChanging, RecipeField, RecipeId,
    RecipeReading, RecipeRepository, RemoveComponentPorts, RemoveComponentRequest, StepOfARecipe,
    YieldDescription, add_nested_recipe, change_component, change_recipe, list_expanded_recipes,
    read_expanded_recipe, read_recipe, read_recipe_uses, recipes_nestable_in, remove_component,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
const PASTRY: &str = "Pâte sucrée exemple";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn butter_id() -> ArticleId {
    id(0xc2).into()
}

// The identifiers hold a letter, so that one compared in another case would not be found.
fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn cream_id() -> RecipeId {
    id(0xe2).into()
}

fn pastry_id() -> RecipeId {
    id(0xe3).into()
}

fn syrup_id() -> RecipeId {
    id(0xe4).into()
}

/// An identifier nothing has, of any kind.
fn unknown() -> Uuid {
    id(0xb9)
}

fn first() -> ComponentId {
    id(0x7a).into()
}

fn second() -> ComponentId {
    id(0x7b).into()
}

fn third() -> ComponentId {
    id(0x7c).into()
}

/// The identifiers the use cases are given, for the components they create.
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

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn kilograms(value: impl Into<Ratio>) -> Quantity {
    Quantity::of(value, Unit::Kilogram)
}

fn litres(value: i64) -> Quantity {
    Quantity::of(value, Unit::Litre)
}

fn kept(value: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": unit })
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

/// The example tart, which yields 8 "parts".
fn a_tart() -> RecipeBuilder {
    a_recipe().with_id(tart_id())
}

/// The example pastry, which yields 1,2 kg.
fn a_pastry() -> RecipeBuilder {
    a_recipe()
        .with_id(pastry_id())
        .named(PASTRY)
        .yielding(kilograms(Ratio::of(6, 5)), None)
}

/// The example cream, which yields 2 l.
fn a_cream() -> RecipeBuilder {
    a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .yielding(litres(2), None)
}

/// The example syrup, which yields 1 l.
fn a_syrup() -> RecipeBuilder {
    a_recipe()
        .with_id(syrup_id())
        .named("Sirop exemple")
        .yielding(litres(1), None)
}

/// A recipe as a recipe reads it before it holds it.
fn listed(recipe: &Recipe) -> NestedRecipe {
    NestedRecipe {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
    }
}

fn named(id: impl Into<RecipeId>, name: &str) -> NamedRecipe {
    NamedRecipe {
        id: id.into(),
        name: name.to_string(),
    }
}

/// A component that nests a recipe, in a quantity.
fn nesting(component_id: ComponentId, recipe_id: RecipeId, quantity: Quantity) -> ComponentBuilder {
    a_component()
        .with_id(component_id)
        .nesting(recipe_id)
        .measuring(quantity)
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit.
/// Purchasing has the example flour and the example butter. The recipes given are kept as they
/// are; the components the use cases create get the identifiers 91 and 92, and the entries 1, 2
/// and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    appliances: InMemoryAppliances,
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
        let butter = Article {
            id: butter_id(),
            name: "Beurre exemple".to_string(),
            r#type: ArticleType::Ingredient,
            unit: Unit::Gram,
            icon: comptoir_recipes::testing::wheat(),
            variants: Vec::new(),
        };
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            appliances: InMemoryAppliances::default(),
            ingredients: InMemoryIngredients::default()
                .holding_article(an_ingredient_article())
                .holding_article(butter),
            ids: TheseIds::new([new(), next()]),
        }
    }

    fn add(
        &self,
        request: AddNestedRecipeRequest,
    ) -> Result<ComponentWithNestedRecipe, Refusal<AddNestedRecipeOutcome>> {
        let ports = AddNestedRecipePorts {
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(add_nested_recipe(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn change_recipe(
        &self,
        id: RecipeId,
        change: RecipeChange,
    ) -> Result<RecipeChanging, Refusal<ChangeRecipeOutcome>> {
        let ports = ChangeRecipePorts {
            recipes: &self.unit,
            writes: &self.unit,
            sales: &InMemoryRecipeSales::default(),
        };
        let request = ChangeRecipeRequest {
            id,
            change,
            actor: an_actor(),
        };
        at_once(change_recipe(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    /// Changes a component of the example tart.
    fn change_component(
        &self,
        component_id: ComponentId,
        change: ComponentChange,
    ) -> Result<ChangedComponent, Refusal<ChangeComponentOutcome>> {
        let ports = ChangeComponentPorts {
            writes: &self.unit,
            ingredients: &self.ingredients,
        };
        let request = ChangeComponentRequest {
            recipe_id: tart_id(),
            component_id,
            change,
            actor: an_actor(),
        };
        at_once(change_component(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    /// Removes a component of the example tart.
    fn remove(&self, component_id: ComponentId) {
        let ports = RemoveComponentPorts { writes: &self.unit };
        let request = RemoveComponentRequest {
            recipe_id: tart_id(),
            component_id,
            actor: an_actor(),
        };
        at_once(remove_component(ports, request))
            .unwrap_or_else(|e| panic!("the removal: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    }

    fn read_ports(
        &self,
    ) -> ReadRecipePorts<
        '_,
        InMemoryWriteUnit<InMemoryRecipes>,
        InMemoryIngredients,
        InMemoryAppliances,
    > {
        ReadRecipePorts {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            appliances: &self.appliances,
        }
    }

    /// The components of a recipe as it is read, none when no recipe has the identifier.
    fn components_read(&self, id: RecipeId) -> Vec<ComponentRead> {
        let read = at_once(read_recipe(self.read_ports(), id));
        let read = read.unwrap_or_else(|e| panic!("the read: {e}"));
        read.map_or_else(|_| Vec::new(), |recipe| recipe.components)
    }

    fn expanded(
        &self,
        id: impl Into<RecipeId>,
    ) -> Result<ExpandedRecipe, Refusal<ReadRecipeOutcome>> {
        let read = at_once(read_expanded_recipe(self.read_ports(), id.into()));
        read.unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn every_expanded(&self) -> Vec<RecipeAmongExpanded> {
        let read = at_once(list_expanded_recipes(self.read_ports()));
        read.unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn uses(
        &self,
        id: impl Into<RecipeId>,
    ) -> Result<Vec<NamedRecipe>, Refusal<ReadRecipeOutcome>> {
        let read = at_once(read_recipe_uses(&self.unit, id.into()));
        read.unwrap_or_else(|e| panic!("the read: {e}"))
    }

    /// What the journal keeps of each entry: who, and the change of the object.
    fn journaled(&self) -> Vec<(Actor, ObjectChange)> {
        let recorded = self.unit.recorded().into_iter();
        recorded
            .map(|r| (r.entry.actor().clone(), r.entry.object_change()))
            .collect()
    }
}

/// The request that adds 300 g of the example pastry to the example tart.
fn of_pastry() -> AddNestedRecipeRequest {
    AddNestedRecipeRequest {
        recipe_id: tart_id(),
        nested_recipe_id: pastry_id(),
        quantity: grams(300),
        note: None,
        actor: an_actor(),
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

fn with_ingredient(component: &Component, ingredient: Ingredient) -> ComponentRead {
    ComponentRead::WithIngredient(ComponentWithIngredient {
        component: component.clone(),
        ingredient,
    })
}

fn with_nested_recipe(component: &Component, nested_recipe: NestedRecipe) -> ComponentRead {
    ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
        component: component.clone(),
        nested_recipe,
    })
}

fn expanded_with_ingredient(component: &Component, ingredient: Ingredient) -> ExpandedComponent {
    ExpandedComponent::WithIngredient(ComponentWithIngredient {
        component: component.clone(),
        ingredient,
    })
}

fn expanded_nesting(component: &Component, nested_recipe_id: RecipeId) -> ExpandedComponent {
    ExpandedComponent::WithNestedRecipeId(ComponentWithNestedRecipeId {
        component: component.clone(),
        nested_recipe_id,
    })
}

/// A recipe as an expanded read holds it, with these components.
fn among(recipe: &Recipe, components: Vec<ExpandedComponent>) -> RecipeAmongExpanded {
    RecipeAmongExpanded {
        id: recipe.id(),
        name: recipe.name().clone(),
        r#yield: recipe.r#yield().clone(),
        category_id: recipe.category_id(),
        icon: recipe.icon(),
        piece_weight_after_baking: recipe.piece_weight_after_baking().cloned(),
        without_nutrition_values: recipe.without_nutrition_values(),
        components,
        steps: recipe.steps().to_vec(),
    }
}

/// What a component of an expanded read is a quantity of: its article or its nested recipe.
fn what_of(component: &ExpandedComponent) -> Uuid {
    match component {
        ExpandedComponent::WithIngredient(read) => read.ingredient.id.into(),
        ExpandedComponent::WithNestedRecipeId(read) => read.nested_recipe_id.into(),
    }
}

fn changing_yield(quantity: Quantity, noun: Option<&str>) -> RecipeChange {
    RecipeChange {
        r#yield: Some(YieldDescription {
            quantity,
            noun: noun.map(str::to_string),
        }),
        ..RecipeChange::default()
    }
}

fn in_pieces() -> RecipeChange {
    changing_yield(Quantity::of(4, Unit::Piece), Some("abaisses"))
}

// Adding a recipe to another.

#[test]
fn cpt_07_2_ac1_adds_a_recipe_whose_yield_is_a_mass_with_a_quantity_in_grams_which_is_kept_last_with_that_recipe_and_journals_the_value_of_every_field_its_article_being_none()
 {
    let tart = a_tart()
        .with([a_component().with_id(first()).at(4)])
        .build();
    let given = Given::with(&[tart.clone(), a_pastry().build()]);

    let result = given.add(AddNestedRecipeRequest {
        note: Some("abaisse".to_string()),
        ..of_pastry()
    });

    let added = nesting(new().into(), pastry_id(), grams(300))
        .noted("abaisse")
        .at(5)
        .build();
    let nested_recipe = listed(&a_pastry().build());
    assert_eq!(
        result,
        Ok(ComponentWithNestedRecipe {
            component: added.clone(),
            nested_recipe: nested_recipe.clone(),
        })
    );
    assert_eq!(
        given.components_read(tart_id()),
        vec![
            with_ingredient(&tart.components()[0], flour()),
            with_nested_recipe(&added, nested_recipe),
        ]
    );
    assert_eq!(
        given.journaled(),
        vec![entry(
            "recipe-component",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("recipeId", json!(tart_id().to_string())),
                FieldChange::created("articleId", Value::Null),
                FieldChange::created("nestedRecipeId", json!(pastry_id().to_string())),
                FieldChange::created("quantity", kept("300", "gram")),
                FieldChange::created("note", json!("abaisse")),
                FieldChange::created("loss", Value::Null),
                FieldChange::created("position", json!(5)),
            ],
        )]
    );
}

#[test]
fn adds_the_same_recipe_a_second_time_in_kilograms_the_other_unit_of_the_dimension_of_its_yield() {
    let given = Given::with(&[a_tart().build(), a_pastry().build()]);

    let _ = given.add(of_pastry());
    let second = given.add(AddNestedRecipeRequest {
        quantity: kilograms(300),
        ..of_pastry()
    });

    assert!(second.is_ok(), "{second:?}");
    let lines: Vec<(ComponentId, Option<RecipeId>, Quantity, i64)> = given
        .components_read(tart_id())
        .iter()
        .map(ComponentRead::component)
        .map(|c| {
            (
                c.id(),
                c.nested_recipe_id(),
                c.quantity().clone(),
                c.position(),
            )
        })
        .collect();
    assert_eq!(
        lines,
        vec![
            (new().into(), Some(pastry_id()), grams(300), 1),
            (next().into(), Some(pastry_id()), kilograms(300), 2),
        ]
    );
}

#[test]
fn refuses_a_quantity_of_another_dimension_than_the_yield_of_the_nested_recipe_names_that_yield_and_keeps_and_journals_nothing()
 {
    let given = Given::with(&[a_tart().build(), a_pastry().build()]);

    let result = given.add(AddNestedRecipeRequest {
        quantity: Quantity::of(300, Unit::Millilitre),
        ..of_pastry()
    });

    let refusal = result.expect_err("a quantity of another dimension");
    assert_eq!(
        refusal,
        Refusal {
            outcome: AddNestedRecipeOutcome::InvalidQuantity,
            message: "the quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in millilitre".to_string(),
        }
    );
    assert_eq!(refusal.outcome.field(), Some(ComponentField::Quantity));
    assert_eq!(given.components_read(tart_id()), Vec::new());
    assert_eq!(given.journaled(), Vec::new());
}

#[test]
fn judges_the_quantity_by_the_yield_the_nested_recipe_has_when_it_is_added_grams_are_refused_once_the_pastry_yields_pieces()
 {
    let given = Given::with(&[a_tart().build(), a_pastry().build()]);
    let changed = given.change_recipe(pastry_id(), in_pieces());
    assert!(changed.is_ok(), "{changed:?}");

    let refusal = given.add(of_pastry()).expect_err("grams of pieces");
    assert_eq!(refusal.outcome, AddNestedRecipeOutcome::InvalidQuantity);
    assert!(
        refusal
            .message
            .contains("is a number of pieces, as its yield"),
        "{}",
        refusal.message
    );
    let in_pieces = given.add(AddNestedRecipeRequest {
        quantity: Quantity::of(1, Unit::Piece),
        ..of_pastry()
    });
    assert!(in_pieces.is_ok(), "{in_pieces:?}");
}

#[test]
fn cpt_07_2_ac2_refuses_to_add_a_to_b_when_a_contains_b_names_the_path_from_b_back_to_b_and_keeps_and_journals_nothing()
 {
    let tart = a_tart()
        .with([nesting(first(), pastry_id(), grams(300))])
        .build();
    let given = Given::with(&[tart, a_pastry().build()]);

    let result = given.add(AddNestedRecipeRequest {
        recipe_id: pastry_id(),
        nested_recipe_id: tart_id(),
        quantity: grams(1),
        ..of_pastry()
    });

    assert_eq!(
        result,
        Err(Refusal {
            outcome: AddNestedRecipeOutcome::RecipeWouldContainItself {
                path: vec![
                    named(pastry_id(), PASTRY),
                    named(tart_id(), "Tarte exemple"),
                    named(pastry_id(), PASTRY),
                ],
            },
            message: "the recipe \"Pâte sucrée exemple\" would contain itself: \"Pâte sucrée exemple\" would hold \"Tarte exemple\", which holds \"Pâte sucrée exemple\"".to_string(),
        })
    );
    assert_eq!(given.components_read(pastry_id()), Vec::new());
    assert_eq!(given.journaled(), Vec::new());
}

#[test]
fn cpt_07_2_ac2_refuses_to_add_a_to_a_recipe_that_b_contains_when_a_contains_b_and_names_every_recipe_on_the_way()
 {
    // The tart holds the cream, twice, and the pastry; the cream holds the syrup.
    let tart = a_tart()
        .with([
            nesting(first(), pastry_id(), grams(300)),
            nesting(second(), cream_id(), litres(1)).at(2),
            nesting(third(), cream_id(), litres(1)).at(3),
        ])
        .build();
    let cream = a_cream()
        .with([nesting(next().into(), syrup_id(), litres(1))])
        .build();
    let given = Given::with(&[tart, a_pastry().build(), cream, a_syrup().build()]);

    let result = given.add(AddNestedRecipeRequest {
        recipe_id: syrup_id(),
        nested_recipe_id: tart_id(),
        quantity: Quantity::of(1, Unit::Piece),
        ..of_pastry()
    });

    assert_eq!(
        result,
        Err(Refusal {
            outcome: AddNestedRecipeOutcome::RecipeWouldContainItself {
                path: vec![
                    named(syrup_id(), "Sirop exemple"),
                    named(tart_id(), "Tarte exemple"),
                    named(cream_id(), "Crème exemple"),
                    named(syrup_id(), "Sirop exemple"),
                ],
            },
            message: "the recipe \"Sirop exemple\" would contain itself: \"Sirop exemple\" would hold \"Tarte exemple\", which holds \"Crème exemple\", which holds \"Sirop exemple\"".to_string(),
        })
    );
    assert_eq!(given.components_read(syrup_id()), Vec::new());
    assert_eq!(given.journaled(), Vec::new());
}

#[test]
fn cpt_07_2_ac2_refuses_a_recipe_as_a_component_of_itself() {
    let given = Given::with(&[a_pastry().build()]);

    let result = given.add(AddNestedRecipeRequest {
        recipe_id: pastry_id(),
        ..of_pastry()
    });

    assert_eq!(
        result,
        Err(Refusal {
            outcome: AddNestedRecipeOutcome::RecipeWouldContainItself {
                path: vec![named(pastry_id(), PASTRY), named(pastry_id(), PASTRY)],
            },
            message: "the recipe \"Pâte sucrée exemple\" would contain itself: \"Pâte sucrée exemple\" would hold \"Pâte sucrée exemple\"".to_string(),
        })
    );
}

#[test]
fn accepts_a_recipe_that_the_recipe_already_holds_further_down_the_tart_takes_the_syrup_its_cream_holds()
 {
    let tart = a_tart()
        .with([nesting(first(), cream_id(), litres(1))])
        .build();
    let cream = a_cream()
        .with([nesting(second(), syrup_id(), litres(1))])
        .build();
    let given = Given::with(&[tart, cream, a_syrup().build()]);

    let result = given.add(AddNestedRecipeRequest {
        nested_recipe_id: syrup_id(),
        quantity: Quantity::of(50, Unit::Millilitre),
        ..of_pastry()
    });

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn refuses_and_keeps_and_journals_nothing() {
    let unknown_message = format!("no recipe has the identifier {}", unknown());
    let above_zero = "the quantity of a component is above zero, such as 250 g";
    let two_lines = || Some("abaisse\nfine".to_string());
    // What is refused, the request, then the outcome, its field and its message when they are
    // checked.
    let cases: Vec<(
        &str,
        AddNestedRecipeRequest,
        AddNestedRecipeOutcome,
        Option<&str>,
    )> = vec![
        (
            "an unknown recipe, before the path and whatever it would nest",
            AddNestedRecipeRequest {
                recipe_id: unknown().into(),
                nested_recipe_id: unknown().into(),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::UnknownRecipe,
            Some(&unknown_message),
        ),
        (
            "an unknown nested recipe, before its quantity",
            AddNestedRecipeRequest {
                nested_recipe_id: unknown().into(),
                quantity: grams(0),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::UnknownRecipe,
            Some(&unknown_message),
        ),
        (
            "a recipe that would contain itself, before its quantity and its note",
            AddNestedRecipeRequest {
                nested_recipe_id: tart_id(),
                quantity: grams(0),
                note: two_lines(),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::RecipeWouldContainItself {
                path: vec![
                    named(tart_id(), "Tarte exemple"),
                    named(tart_id(), "Tarte exemple"),
                ],
            },
            None,
        ),
        (
            "a quantity of zero, before its note",
            AddNestedRecipeRequest {
                quantity: grams(0),
                note: two_lines(),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::InvalidQuantity,
            Some(above_zero),
        ),
        (
            "a quantity below zero",
            AddNestedRecipeRequest {
                quantity: grams(-1),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::InvalidQuantity,
            Some(above_zero),
        ),
        (
            "a note of two lines",
            AddNestedRecipeRequest {
                note: two_lines(),
                ..of_pastry()
            },
            AddNestedRecipeOutcome::InvalidNote,
            None,
        ),
    ];
    for (what, request, outcome, message) in cases {
        let given = Given::with(&[a_tart().build(), a_pastry().build()]);

        let refusal = given.add(request).expect_err(what);

        assert_eq!(refusal.outcome, outcome, "{what}");
        if let Some(message) = message {
            assert_eq!(refusal.message, message, "{what}");
        }
        let field = match outcome {
            AddNestedRecipeOutcome::InvalidQuantity => Some(ComponentField::Quantity),
            AddNestedRecipeOutcome::InvalidNote => Some(ComponentField::Note),
            _ => None,
        };
        assert_eq!(refusal.outcome.field(), field, "{what}");
        assert_eq!(given.components_read(tart_id()), Vec::new(), "{what}");
        assert_eq!(given.journaled(), Vec::new(), "{what}");
    }
}

#[test]
fn ticket_ac3_of_two_additions_that_would_close_a_cycle_between_them_run_one_after_the_other_keeps_the_first_and_refuses_the_second_with_the_path_through_the_first()
 {
    let given = Given::with(&[a_tart().build(), a_pastry().build()]);

    let kept_first = given.add(of_pastry());
    let refused_second = given.add(AddNestedRecipeRequest {
        recipe_id: pastry_id(),
        nested_recipe_id: tart_id(),
        quantity: Quantity::of(1, Unit::Piece),
        ..of_pastry()
    });

    assert!(kept_first.is_ok(), "{kept_first:?}");
    assert_eq!(
        refused_second.map_err(|refusal| refusal.outcome),
        Err(AddNestedRecipeOutcome::RecipeWouldContainItself {
            path: vec![
                named(pastry_id(), PASTRY),
                named(tart_id(), "Tarte exemple"),
                named(pastry_id(), PASTRY),
            ],
        })
    );
    assert_eq!(given.components_read(pastry_id()), Vec::new());
    let journaled: Vec<String> = given
        .journaled()
        .into_iter()
        .map(|(_, change)| change.object_id)
        .collect();
    assert_eq!(journaled, vec![new().to_string()]);
}

// Changing and removing a component that is a nested recipe.

/// The example tart with 300 g of the example pastry, noted "abaisse", after some flour.
fn a_tart_of_pastry() -> Recipe {
    a_tart()
        .with([
            a_component().with_id(first()),
            nesting(second(), pastry_id(), grams(300))
                .noted("abaisse")
                .at(2),
        ])
        .build()
}

#[test]
fn changes_the_quantity_alone_of_a_nested_recipe_to_the_same_number_in_kilograms_which_keeps_its_note_and_what_it_is_of_and_journals_the_one_field()
 {
    let given = Given::with(&[a_tart_of_pastry(), a_pastry().build()]);

    let result = given.change_component(
        second(),
        ComponentChange {
            quantity: Some(kilograms(300)),
            ..ComponentChange::default()
        },
    );

    let changed = nesting(second(), pastry_id(), kilograms(300))
        .noted("abaisse")
        .at(2)
        .build();
    let nested_recipe = listed(&a_pastry().build());
    assert_eq!(
        result,
        Ok(ChangedComponent {
            component: with_nested_recipe(&changed, nested_recipe.clone()),
            changed_fields: vec![ComponentField::Quantity],
        })
    );
    assert_eq!(
        given.components_read(tart_id()).last(),
        Some(&with_nested_recipe(&changed, nested_recipe))
    );
    assert_eq!(
        given.journaled(),
        vec![entry(
            "recipe-component",
            second(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "quantity",
                kept("300", "gram"),
                kept("300", "kilogram")
            )],
        )]
    );
}

#[test]
fn changes_the_note_alone_of_a_nested_recipe_which_keeps_its_quantity() {
    let given = Given::with(&[a_tart_of_pastry(), a_pastry().build()]);

    let result = given.change_component(
        second(),
        ComponentChange {
            note: Some(None),
            ..ComponentChange::default()
        },
    );

    let changed = result.expect("a note removed");
    let component = changed.component.component();
    assert_eq!(
        (component.quantity(), component.note(), component.position()),
        (&grams(300), None, 2)
    );
    let ComponentRead::WithNestedRecipe(read) = &changed.component else {
        panic!("a nested recipe read as an ingredient");
    };
    assert_eq!(read.nested_recipe.id, pastry_id());
    assert_eq!(changed.changed_fields, vec![ComponentField::Note]);
}

#[test]
fn refuses_to_give_a_nested_recipe_a_quantity_of_another_dimension_than_its_yield_names_that_yield_and_keeps_and_journals_nothing()
 {
    let given = Given::with(&[a_tart_of_pastry(), a_pastry().build()]);

    let result = given.change_component(
        second(),
        ComponentChange {
            quantity: Some(Quantity::of(300, Unit::Piece)),
            note: Some(Some("fine".to_string())),
            ..ComponentChange::default()
        },
    );

    let refusal = result.expect_err("pieces of a mass");
    assert_eq!(
        refusal,
        Refusal {
            outcome: ChangeComponentOutcome::InvalidQuantity,
            message: "the quantity of the recipe \"Pâte sucrée exemple\" is a mass, as its yield, which is in kilogram: it was given in piece".to_string(),
        }
    );
    assert_eq!(refusal.outcome.field(), Some(ComponentField::Quantity));
    let read = given.components_read(tart_id());
    let last = read.last().map(ComponentRead::component);
    assert_eq!(
        last.map(|c| (c.quantity().clone(), c.note().map(str::to_string))),
        Some((grams(300), Some("abaisse".to_string())))
    );
    assert_eq!(given.journaled(), Vec::new());
}

#[test]
fn still_changes_an_ingredient_in_any_unit_beside_a_nested_recipe() {
    let given = Given::with(&[a_tart_of_pastry(), a_pastry().build()]);

    let result = given.change_component(
        first(),
        ComponentChange {
            quantity: Some(Quantity::of(3, Unit::Piece)),
            ..ComponentChange::default()
        },
    );

    let changed = result.expect("an ingredient in pieces");
    let ComponentRead::WithIngredient(read) = &changed.component else {
        panic!("an ingredient read as a nested recipe");
    };
    assert_eq!(read.component.quantity(), &Quantity::of(3, Unit::Piece));
    assert_eq!(read.ingredient, flour());
}

#[test]
fn removes_a_nested_recipe_and_journals_the_value_every_field_had_its_article_being_none() {
    let given = Given::with(&[a_tart_of_pastry(), a_pastry().build()]);

    given.remove(second());

    let ids: Vec<ComponentId> = given
        .components_read(tart_id())
        .iter()
        .map(|read| read.component().id())
        .collect();
    assert_eq!(ids, vec![first()]);
    assert_eq!(
        given.journaled(),
        vec![entry(
            "recipe-component",
            second(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("recipeId", json!(tart_id().to_string())),
                FieldChange::deleted("articleId", Value::Null),
                FieldChange::deleted("nestedRecipeId", json!(pastry_id().to_string())),
                FieldChange::deleted("quantity", kept("300", "gram")),
                FieldChange::deleted("note", json!("abaisse")),
                FieldChange::deleted("loss", Value::Null),
                FieldChange::deleted("position", json!(2)),
            ],
        )]
    );
}

// Setting the yield of a recipe that other recipes hold.

/// A recipe that holds 300 g of the example pastry once for each component given.
fn holding(id: impl Into<RecipeId>, name: &str, component_ids: &[Uuid]) -> Recipe {
    let components = component_ids
        .iter()
        .zip(1..)
        .map(|(&component_id, position)| {
            nesting(component_id.into(), pastry_id(), grams(300)).at(position)
        });
    a_recipe()
        .with_id(id.into())
        .named(name)
        .with(components)
        .build()
}

#[test]
fn refuses_a_yield_of_another_dimension_names_the_recipes_that_hold_it_each_once_in_the_order_of_their_names_the_first_three_and_how_many_more_and_keeps_and_journals_nothing()
 {
    // Kept in an order that is neither the one of the names nor its reverse; the tart holds the
    // pastry twice.
    let given = Given::with(&[
        a_pastry().build(),
        holding(syrup_id(), "Sablé exemple", &[]),
        holding(
            tart_id(),
            "tarte exemple",
            &[first().into(), second().into()],
        ),
        holding(cream_id(), "Charlotte exemple", &[third().into()]),
        holding(unknown(), "Entremets exemple", &[new()]),
        holding(id(0xc1), "Flan exemple", &[next()]),
    ]);

    let result = given.change_recipe(
        pastry_id(),
        RecipeChange {
            name: Some("Pâte exemple".to_string()),
            ..in_pieces()
        },
    );

    let refusal = result.expect_err("a yield of another dimension");
    assert_eq!(
        refusal,
        Refusal {
            outcome: ChangeRecipeOutcome::RecipeUsedAsAComponent {
                uses: vec![
                    named(cream_id(), "Charlotte exemple"),
                    named(unknown(), "Entremets exemple"),
                    named(id(0xc1), "Flan exemple"),
                    named(tart_id(), "tarte exemple"),
                ],
            },
            message: "the yield of the recipe \"Pâte sucrée exemple\", a mass, cannot become a number of pieces: it is used by the recipe \"Charlotte exemple\", the recipe \"Entremets exemple\", the recipe \"Flan exemple\" and 1 more".to_string(),
        }
    );
    assert_eq!(refusal.outcome.field(), None);
    let read = at_once(read_recipe(given.read_ports(), pastry_id()));
    let read = read
        .unwrap_or_else(|e| panic!("the read: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let pastry = a_pastry().build();
    assert_eq!(
        (read.name.value(), &read.r#yield),
        (pastry.name().value(), pastry.r#yield())
    );
    assert_eq!(given.journaled(), Vec::new());
}

#[test]
fn refuses_the_same_number_in_a_unit_of_another_dimension_1_200_g_to_1_200_ml() {
    let pastry = a_pastry().yielding(grams(1200), None).build();
    let given = Given::with(&[
        pastry,
        holding(tart_id(), "Tarte exemple", &[first().into()]),
    ]);

    let result = given.change_recipe(
        pastry_id(),
        changing_yield(Quantity::of(1200, Unit::Millilitre), None),
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeRecipeOutcome::RecipeUsedAsAComponent {
                uses: vec![named(tart_id(), "Tarte exemple")],
            },
            message: "the yield of the recipe \"Pâte sucrée exemple\", a mass, cannot become a volume: it is used by the recipe \"Tarte exemple\"".to_string(),
        })
    );
}

#[test]
fn sets_a_yield_in_another_unit_of_the_same_dimension_and_renames_the_recipe_while_a_recipe_holds_it_and_journals_both()
 {
    let given = Given::with(&[
        a_pastry().build(),
        holding(tart_id(), "Tarte exemple", &[first().into()]),
    ]);

    let result = given.change_recipe(
        pastry_id(),
        RecipeChange {
            name: Some("Pâte exemple".to_string()),
            ..changing_yield(grams(900), None)
        },
    );

    let changed = result.map(|changing| changing.changed_fields);
    assert_eq!(changed, Ok(vec![RecipeField::Name, RecipeField::Yield]));
    let read = given.components_read(tart_id());
    let Some(ComponentRead::WithNestedRecipe(first_read)) = read.first() else {
        panic!("the tart holds no nested recipe first: {read:?}");
    };
    assert_eq!(
        (
            first_read.nested_recipe.id,
            first_read.nested_recipe.r#yield.quantity()
        ),
        (pastry_id(), &grams(900))
    );
    assert_eq!(
        given.journaled(),
        vec![entry(
            "recipe",
            pastry_id(),
            ChangeAction::Changed,
            vec![
                FieldChange::changed("name", json!(PASTRY), json!("Pâte exemple")),
                FieldChange::changed(
                    "yield",
                    json!({ "value": { "numerator": "6", "denominator": "5" }, "unit": "kilogram" }),
                    kept("900", "gram"),
                ),
            ],
        )]
    );
}

#[test]
fn sets_a_yield_of_another_dimension_for_a_recipe_no_recipe_holds_one_that_holds_others_included_and_again_once_its_last_holder_lets_it_go()
 {
    let given = Given::with(&[
        a_pastry().build(),
        holding(tart_id(), "Tarte exemple", &[first().into()]),
    ]);

    let of_the_holder = given.change_recipe(tart_id(), changing_yield(kilograms(1), None));
    let while_held = given.change_recipe(pastry_id(), in_pieces());
    given.remove(first());
    let once_let_go = given.change_recipe(pastry_id(), in_pieces());

    let outcome = |result: &Result<RecipeChanging, Refusal<ChangeRecipeOutcome>>| {
        result
            .as_ref()
            .map(|_| ())
            .map_err(|refusal| refusal.outcome.clone())
    };
    assert_eq!(
        [
            outcome(&of_the_holder),
            outcome(&while_held),
            outcome(&once_let_go)
        ],
        [
            Ok(()),
            Err(ChangeRecipeOutcome::RecipeUsedAsAComponent {
                uses: vec![named(tart_id(), "Tarte exemple")],
            }),
            Ok(()),
        ]
    );
}

// Reading recipes that nest others.

#[test]
fn reads_a_recipe_with_its_components_in_their_order_a_nested_recipe_with_its_name_and_its_yield_and_without_its_own_components()
 {
    let tart = a_tart()
        .with([
            nesting(second(), pastry_id(), grams(300)).at(6),
            a_component().with_id(first()).of(butter_id()).at(3),
        ])
        .build();
    let pastry = a_pastry().with([a_component().with_id(third())]).build();
    let given = Given::with(&[tart.clone(), pastry.clone()]);

    assert_eq!(
        given.components_read(tart_id()),
        vec![
            with_ingredient(&tart.components()[0], butter()),
            with_nested_recipe(&tart.components()[1], listed(&pastry)),
        ]
    );
}

#[test]
fn cpt_07_2_ac3_reads_the_first_of_five_recipes_nested_one_in_the_next_expanded_the_ingredients_of_the_fifth_are_in_the_answer_each_recipe_once_from_the_first_down_its_components_in_the_order_of_their_positions()
 {
    let level = |depth: u128| RecipeId::from(id(0x5e0 + depth));
    let line = |depth: u128, number: u128| {
        a_component().with_id(id(depth * 0x1000 + 0x7a0 + number).into())
    };
    // Each of the first four holds some flour after the next recipe, kept before it; the fifth
    // holds butter then flour, kept in the other order.
    let nesting_ones: Vec<Recipe> = (1..=4)
        .map(|depth: u128| {
            let small = i64::try_from(depth).unwrap_or_default();
            a_recipe()
                .with_id(level(depth))
                .named(&format!("Recette exemple de niveau {depth}"))
                .yielding(kilograms(small), None)
                .with([
                    line(depth, 2).measuring(grams(small)).at(9),
                    line(depth, 1)
                        .nesting(level(depth + 1))
                        .measuring(grams(small * 100))
                        .at(4),
                ])
                .build()
        })
        .collect();
    let fifth = a_recipe()
        .with_id(level(5))
        .named("Recette exemple de niveau 5")
        .yielding(kilograms(5), None)
        .with([
            line(5, 2).measuring(grams(20)).at(8),
            line(5, 1).of(butter_id()).at(2),
        ])
        .build();
    let mut every = nesting_ones.clone();
    every.push(fifth.clone());
    let given = Given::with(&every);

    let read = given.expanded(level(1));

    let mut once: Vec<RecipeAmongExpanded> = nesting_ones
        .iter()
        .zip(2..)
        .map(|(recipe, below)| {
            let [nested, flour_line] = recipe.components() else {
                panic!("two components");
            };
            among(
                recipe,
                vec![
                    expanded_nesting(nested, level(below)),
                    expanded_with_ingredient(flour_line, flour()),
                ],
            )
        })
        .collect();
    once.push(among(
        &fifth,
        vec![
            expanded_with_ingredient(&fifth.components()[0], butter()),
            expanded_with_ingredient(&fifth.components()[1], flour()),
        ],
    ));
    assert_eq!(
        read,
        Ok(ExpandedRecipe {
            recipe_id: level(1),
            recipes: once,
        })
    );
}

#[test]
fn reads_expanded_a_recipe_nested_twice_under_one_recipe_once_every_recipe_level_by_level_from_the_first_and_a_recipe_without_a_nested_one_as_it_is()
 {
    let (fourth, fifth): (ComponentId, ComponentId) = (id(0x7d).into(), id(0x7e).into());
    // The tart holds the pastry twice, then the cream; the pastry holds the syrup. Level by level,
    // the cream comes before the syrup, which is deeper, though the pastry comes first.
    let tart = a_tart()
        .with([
            nesting(first(), pastry_id(), grams(300)),
            nesting(second(), pastry_id(), grams(100)).at(2),
            nesting(third(), cream_id(), litres(1)).at(3),
        ])
        .build();
    let pastry = a_pastry()
        .with([nesting(fourth, syrup_id(), litres(1))])
        .build();
    let cream = a_cream().with([a_component().with_id(fifth)]).build();
    let syrup = a_syrup().build();
    let given = Given::with(&[tart.clone(), pastry.clone(), cream.clone(), syrup.clone()]);

    let of_the_tart = among(
        &tart,
        vec![
            expanded_nesting(&tart.components()[0], pastry_id()),
            expanded_nesting(&tart.components()[1], pastry_id()),
            expanded_nesting(&tart.components()[2], cream_id()),
        ],
    );
    let of_the_pastry = among(
        &pastry,
        vec![expanded_nesting(&pastry.components()[0], syrup_id())],
    );
    let of_the_cream = among(
        &cream,
        vec![expanded_with_ingredient(&cream.components()[0], flour())],
    );
    let of_the_syrup = among(&syrup, Vec::new());
    assert_eq!(
        given.expanded(tart_id()),
        Ok(ExpandedRecipe {
            recipe_id: tart_id(),
            recipes: vec![
                of_the_tart,
                of_the_pastry,
                of_the_cream.clone(),
                of_the_syrup
            ],
        })
    );
    assert_eq!(
        given.expanded(cream_id()),
        Ok(ExpandedRecipe {
            recipe_id: cream_id(),
            recipes: vec![of_the_cream],
        })
    );
}

#[test]
fn ticket_ac2_reads_expanded_each_of_21_recipes_once_each_holding_the_next_twice_whatever_the_number_of_paths_down_to_the_last()
 {
    let level = |depth: u128| RecipeId::from(id(0x5e00 + depth));
    let line = |depth: u128, number: u128| {
        a_component().with_id(id(0x7a_0000 + (depth << 8) + number).into())
    };
    let levels: Vec<Recipe> = (1..=21)
        .map(|depth: u128| {
            let lines = if depth == 21 {
                vec![line(depth, 1), line(depth, 2).at(2)]
            } else {
                vec![
                    line(depth, 1).nesting(level(depth + 1)),
                    line(depth, 2).nesting(level(depth + 1)).at(2),
                ]
            };
            a_recipe()
                .with_id(level(depth))
                .named(&format!("Recette exemple doublée {depth}"))
                .yielding(kilograms(1), None)
                .with(lines)
                .build()
        })
        .collect();
    let given = Given::with(&levels);

    let read = given.expanded(level(1)).expect("the first is kept");

    let answered: Vec<(RecipeId, Vec<Uuid>)> = read
        .recipes
        .iter()
        .map(|recipe| (recipe.id, recipe.components.iter().map(what_of).collect()))
        .collect();
    let expected: Vec<(RecipeId, Vec<Uuid>)> = levels
        .iter()
        .enumerate()
        .map(|(index, recipe)| {
            let below = levels
                .get(index + 1)
                .map_or_else(|| flour_id().into(), |next| next.id().into());
            (recipe.id(), vec![below, below])
        })
        .collect();
    assert_eq!(answered, expected);
}

#[test]
fn refuses_to_read_expanded_a_recipe_no_one_has() {
    let given = Given::with(&[]);

    assert_eq!(
        given.expanded(unknown()),
        Err(Refusal {
            outcome: ReadRecipeOutcome::UnknownRecipe,
            message: format!("no recipe has the identifier {}", unknown()),
        })
    );
}

// Where a recipe is used.

#[test]
fn cpt_07_2_ac4_names_the_three_recipes_that_hold_a_recipe_each_once_by_its_identifier_and_its_name_in_the_order_of_their_names_and_not_one_that_holds_it_through_another()
 {
    let eclair_id: RecipeId = id(0xe5).into();
    let line = |number: i64, last: u128| {
        nesting(id(0x7d0 + last).into(), pastry_id(), grams(number * 100))
    };
    // Kept in an order that is neither the one answered nor its reverse; the tart holds the
    // pastry twice, and the syrup holds it through the cream alone.
    let tart = a_tart().with([line(1, 1), line(2, 2).at(2)]).build();
    let eclair = a_recipe()
        .with_id(eclair_id)
        .named("éclair exemple")
        .yielding(kilograms(1), None)
        .with([line(3, 3)])
        .build();
    let cream = a_cream().with([line(4, 4)]).build();
    let syrup = a_syrup()
        .with([nesting(first(), cream_id(), litres(1))])
        .build();
    let given = Given::with(&[tart, eclair, cream, syrup, a_pastry().build()]);

    assert_eq!(
        given.uses(pastry_id()),
        Ok(vec![
            named(cream_id(), "Crème exemple"),
            named(tart_id(), "Tarte exemple"),
            named(eclair_id, "éclair exemple"),
        ])
    );
    assert_eq!(
        given.uses(cream_id()),
        Ok(vec![named(syrup_id(), "Sirop exemple")])
    );
    assert_eq!(given.uses(syrup_id()), Ok(Vec::new()));
}

#[test]
fn cpt_07_2_ac4_refuses_to_tell_where_a_recipe_no_one_has_is_used() {
    let given = Given::with(&[a_pastry().build()]);

    assert_eq!(
        given.uses(unknown()),
        Err(Refusal {
            outcome: ReadRecipeOutcome::UnknownRecipe,
            message: format!("no recipe has the identifier {}", unknown()),
        })
    );
}

// What the TypeScript tests elsewhere: every recipe expanded, the recipes a recipe may nest, and
// the recipes that use an article.

#[test]
fn cpt_08_2_reads_every_recipe_expanded_each_once_with_its_components_in_the_order_of_their_positions_a_nested_recipe_by_its_identifier_a_recipe_without_a_component_too()
 {
    let component = |last: u128| a_component().with_id(id(0x6900 + last).into());
    let tart = a_tart()
        .with([
            component(1).measuring(grams(100)).at(5),
            component(2).nesting(cream_id()).measuring(grams(300)).at(2),
            component(3).nesting(cream_id()).measuring(grams(50)).at(9),
        ])
        .build();
    let cream = a_cream()
        .yielding(kilograms(1), None)
        .with([
            component(4).measuring(grams(20)).at(8),
            component(5)
                .of(butter_id())
                .measuring(Quantity::of(2, Unit::Piece))
                .at(3),
        ])
        .build();
    let empty = a_syrup().build();
    let given = Given::with(&[cream.clone(), empty.clone(), tart.clone()]);

    let mut read = given.every_expanded();

    read.sort_by_key(|recipe| recipe.id.to_string());
    assert_eq!(
        read,
        vec![
            among(
                &tart,
                vec![
                    expanded_nesting(&tart.components()[0], cream_id()),
                    expanded_with_ingredient(&tart.components()[1], flour()),
                    expanded_nesting(&tart.components()[2], cream_id()),
                ],
            ),
            among(
                &cream,
                vec![
                    expanded_with_ingredient(&cream.components()[0], butter()),
                    expanded_with_ingredient(&cream.components()[1], flour()),
                ],
            ),
            among(&empty, Vec::new()),
        ]
    );
}

#[test]
fn tells_the_recipes_a_recipe_may_nest_each_but_itself_and_those_that_contain_it_at_any_depth_in_the_order_given_and_none_for_a_recipe_not_among_them()
 {
    // The tart holds the cream, which holds the syrup; the pastry stands alone.
    let tart = a_tart()
        .with([nesting(first(), cream_id(), litres(1))])
        .build();
    let cream = a_cream()
        .with([nesting(second(), syrup_id(), litres(1))])
        .build();
    let given = Given::with(&[tart, cream, a_syrup().build(), a_pastry().build()]);
    let every = given.every_expanded();
    let ids_of = |recipes: Option<Vec<RecipeAmongExpanded>>| {
        recipes.map(|recipes| recipes.iter().map(|recipe| recipe.id).collect::<Vec<_>>())
    };

    assert_eq!(
        ids_of(recipes_nestable_in(syrup_id(), &every)),
        Some(vec![pastry_id()])
    );
    assert_eq!(
        ids_of(recipes_nestable_in(tart_id(), &every)),
        Some(vec![cream_id(), syrup_id(), pastry_id()])
    );
    assert_eq!(ids_of(recipes_nestable_in(unknown().into(), &every)), None);
}

#[test]
fn cpt_07_2_ac4_tells_the_recipes_that_use_an_article_each_once_by_its_identifier_and_its_name_in_the_order_of_their_names_whatever_the_case_of_their_letters_not_one_that_holds_one_of_them_and_none_for_an_article_no_recipe_uses()
 {
    // Kept in an order that is neither the one told nor its reverse: "a" comes before "B", and
    // "z" before "é". The last uses the butter alone.
    let names = [
        "zeste exemple",
        "abricot exemple",
        "éclair exemple",
        "Mousse exemple",
        "Brioche exemple",
        "Kouign exemple",
        "Flan exemple",
    ];
    let recipe_id = |number: u128| RecipeId::from(id(0x1300 + number));
    let line = |number: u128| a_component().with_id(id(0x13_7000 + number).into());
    let mut stores = names
        .iter()
        .zip(1..)
        .map(|(name, number)| {
            let article = if number == 7 { butter_id() } else { flour_id() };
            let mut lines = vec![line(number).of(article)];
            // The same ingredient twice in one recipe.
            if number == 2 {
                lines.push(line(9).at(2));
            }
            a_recipe()
                .with_id(recipe_id(number))
                .named(name)
                .with(lines)
                .build()
        })
        .fold(InMemoryRecipes::default(), |stores, recipe| {
            stores.holding_recipe(&recipe)
        });
    // A recipe that holds one that uses it.
    let holder = a_recipe()
        .with_id(recipe_id(8))
        .named("Chausson exemple")
        .with([nesting(
            id(0x13_700a).into(),
            recipe_id(2),
            Quantity::of(1, Unit::Piece),
        )])
        .build();
    stores = stores.holding_recipe(&holder);

    let told = |stores: &mut InMemoryRecipes, article: ArticleId| {
        at_once(stores.recipes_using_article(article)).unwrap_or_else(|e| panic!("the read: {e}"))
    };
    assert_eq!(
        told(&mut stores, flour_id()),
        vec![
            named(recipe_id(2), "abricot exemple"),
            named(recipe_id(5), "Brioche exemple"),
            named(recipe_id(6), "Kouign exemple"),
            named(recipe_id(4), "Mousse exemple"),
            named(recipe_id(1), "zeste exemple"),
            named(recipe_id(3), "éclair exemple"),
        ]
    );
    assert_eq!(
        told(&mut stores, butter_id()),
        vec![named(recipe_id(7), "Flan exemple")]
    );
    assert_eq!(told(&mut stores, unknown().into()), Vec::new());
}

/// Recipes read through stores in memory but one, which a read of every recipe leaves out while a
/// recipe still nests it: an adapter that breaks its contract.
struct LeavingOut {
    recipes: InMemoryWriteUnit<InMemoryRecipes>,
    left_out: RecipeId,
}

impl RecipeReading for LeavingOut {
    type Error = InMemoryFailure;

    async fn find_recipe(&self, id: RecipeId) -> Result<Option<Recipe>, InMemoryFailure> {
        self.recipes.find_recipe(id).await
    }

    async fn find_recipe_by_name(
        &self,
        name: &Name,
    ) -> Result<Option<ListedRecipe>, InMemoryFailure> {
        self.recipes.find_recipe_by_name(name).await
    }

    async fn list_recipes(&self) -> Result<Vec<ListedRecipe>, InMemoryFailure> {
        self.recipes.list_recipes().await
    }

    async fn nested_recipes_of_components(
        &self,
        ids: &[RecipeId],
    ) -> Result<Vec<NestedRecipe>, InMemoryFailure> {
        self.recipes.nested_recipes_of_components(ids).await
    }

    async fn find_recipe_and_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Vec<Recipe>, InMemoryFailure> {
        self.recipes.find_recipe_and_every_recipe_below(id).await
    }

    async fn list_recipes_with_components(&self) -> Result<Vec<Recipe>, InMemoryFailure> {
        let mut every = self.recipes.list_recipes_with_components().await?;
        every.retain(|recipe| recipe.id() != self.left_out);
        Ok(every)
    }

    async fn recipes_holding(&self, id: RecipeId) -> Result<Vec<NamedRecipe>, InMemoryFailure> {
        self.recipes.recipes_holding(id).await
    }

    async fn steps_with_an_appliance(&self) -> Result<Vec<StepOfARecipe>, InMemoryFailure> {
        self.recipes.steps_with_an_appliance().await
    }
}

#[test]
#[should_panic(expected = "the port of the recipes answered no nested recipe")]
fn reads_no_recipe_expanded_among_every_recipe_when_the_port_leaves_out_a_recipe_one_of_them_nests()
{
    let tart = a_tart()
        .with([nesting(first(), pastry_id(), grams(300))])
        .build();
    let given = Given::with(&[tart, a_pastry().build()]);
    let recipes = LeavingOut {
        recipes: given.unit,
        left_out: pastry_id(),
    };
    let ports = ReadRecipePorts {
        recipes: &recipes,
        ingredients: &given.ingredients,
        appliances: &InMemoryAppliances::default(),
    };

    let _ = at_once(list_expanded_recipes(ports));
}

/// As the adapter of the database: a component kept without the recipe it nests fails the reads
/// of the recipes below a recipe and of every recipe, naming that recipe, rather than answer a
/// component whose recipe the read lacks.
#[test]
fn a_component_kept_without_the_recipe_it_nests_fails_the_reads_of_the_recipes_below_and_of_every_recipe()
 {
    let tart = a_tart()
        .with([nesting(first(), pastry_id(), grams(300))])
        .build();
    let given = Given::with(&[tart]);
    let said = format!(
        "a component is kept in memory without the recipe {} it nests",
        pastry_id()
    );

    let below = at_once(given.unit.find_recipe_and_every_recipe_below(tart_id()));
    let every = at_once(given.unit.list_recipes_with_components());

    assert_eq!(below.map_err(|e| e.0), Err(said.clone()));
    assert_eq!(every.map_err(|e| e.0), Err(said));
}
