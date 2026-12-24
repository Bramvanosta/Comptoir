//! The cases of the TypeScript's duplication and deletion (removed in CPT-07.27), each kept, run on
//! the stores of Recipes in memory, written through the in-memory write unit with a fixed clock and
//! given identifiers. Who writes is an example assistant, as the caller names it: each entry names
//! it.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit, compare_texts};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes, RecipeBuilder,
    a_category, a_component, a_recipe, a_step, an_ingredient_article,
};
use comptoir_recipes::{
    Article, ArticleId, CategoryId, ChannelId, ComponentId, DeleteRecipeOutcome, DeleteRecipePorts,
    DeleteRecipeRequest, DuplicateRecipeOutcome, DuplicateRecipePorts, DuplicateRecipeRequest,
    NamedChannel, NamedRecipe, ReadRecipeOutcome, ReadRecipePorts, Recipe, RecipeId, RecipeReading,
    StepId, delete_recipe, duplicate_recipe, list_recipes, read_recipe,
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

fn category_id() -> CategoryId {
    id(0xa1).into()
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn cream_id() -> RecipeId {
    id(0xe2).into()
}

/// Other example recipes: the zest, the apricot, the mousse, then one more.
fn other_id(index: u128) -> RecipeId {
    id(0xe3 + index).into()
}

fn unknown_id() -> RecipeId {
    id(0xb9).into()
}

fn flour_line() -> ComponentId {
    id(0x71).into()
}

fn butter_line() -> ComponentId {
    id(0x72).into()
}

fn cream_line() -> ComponentId {
    id(0x73).into()
}

fn lining() -> StepId {
    id(0xb1).into()
}

fn baking() -> StepId {
    id(0xb2).into()
}

fn resting() -> StepId {
    id(0xb3).into()
}

/// The identifiers a duplication is given: the copy, then its components, then its steps, then
/// its sales.
fn copy_ids() -> [Uuid; 10] {
    [0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa].map(id)
}

fn copy_id() -> RecipeId {
    id(0xf1).into()
}

fn copied_flour() -> ComponentId {
    id(0xf2).into()
}

fn copied_butter() -> ComponentId {
    id(0xf3).into()
}

fn copied_cream() -> ComponentId {
    id(0xf4).into()
}

fn copied_lining() -> StepId {
    id(0xf5).into()
}

fn copied_baking() -> StepId {
    id(0xf6).into()
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn kept(value: &str, unit: &str) -> Value {
    json!({ "value": { "numerator": value, "denominator": "1" }, "unit": unit })
}

fn twenty() -> Value {
    json!({ "numerator": "20", "denominator": "1" })
}

fn the_id(id: impl ToString) -> Value {
    json!(id.to_string())
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example cream, which the tart nests: it yields 1 kg and has no component.
fn cream() -> RecipeBuilder {
    a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .yielding(Quantity::of(1, Unit::Kilogram), None)
}

/// The example tart, in the example category, which yields 8 "parts": the flour with a note and a
/// loss of 20 % (at 2), the butter (at 3) and 300 g of the cream with a note (at 5), given in none
/// of their orders; then two steps, lining with 15 minutes of work and baking with 25 minutes of an
/// example oven and 2 hours of rest.
fn tart() -> RecipeBuilder {
    a_recipe()
        .with_id(tart_id())
        .in_category(category_id())
        .with([
            a_component()
                .with_id(butter_line())
                .of(butter_id())
                .measuring(grams(125))
                .at(3),
            a_component()
                .with_id(cream_line())
                .nesting(cream_id())
                .measuring(grams(300))
                .noted("abaisse")
                .at(5),
            a_component()
                .with_id(flour_line())
                .of(flour_id())
                .noted("pour les moules")
                .losing(Ratio::from(20))
                .at(2),
        ])
        .with_steps([
            a_step()
                .with_id(baking())
                .saying("Cuire.")
                .using("Four exemple", 25)
                .resting(120)
                .at(2),
            a_step()
                .with_id(lining())
                .saying("Foncer.")
                .working(15)
                .at(1),
        ])
}

/// The ports over stores kept in memory, the recipes and the change journal written as one unit,
/// with the recipes given kept whole, journaling nothing. Purchasing has the example flour and the
/// example butter; the example category is kept. What a duplication creates gets the identifiers
/// of `copy_ids`, in their order; the entries 1, 2 and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    sales: InMemoryRecipeSales,
    ids: TheseIds,
}

impl Given {
    fn with(recipes: &[Recipe]) -> Self {
        let stores = InMemoryRecipes::default().holding_category(&a_category().build());
        let stores = recipes.iter().fold(stores, InMemoryRecipes::holding_recipe);
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let butter = Article {
            id: butter_id(),
            name: "Beurre exemple".to_string(),
            ..an_ingredient_article()
        };
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ingredients: InMemoryIngredients::default()
                .holding_article(an_ingredient_article())
                .holding_article(butter),
            sales: InMemoryRecipeSales::default(),
            ids: TheseIds::new(copy_ids()),
        }
    }

    /// The examples, sold where the port of the sales says.
    fn sold(sales: InMemoryRecipeSales) -> Self {
        Self {
            sales,
            ..Self::examples()
        }
    }

    fn examples() -> Self {
        Self::with(&[cream().build(), tart().build()])
    }

    fn duplicate(&self, id: RecipeId) -> Result<Recipe, Refusal<DuplicateRecipeOutcome>> {
        let ports = DuplicateRecipePorts {
            writes: &self.unit,
            sales: &self.sales,
            ids: &self.ids,
        };
        let request = DuplicateRecipeRequest {
            id,
            actor: an_actor(),
        };
        at_once(duplicate_recipe(ports, request)).unwrap_or_else(|e| panic!("the duplication: {e}"))
    }

    fn delete(&self, id: RecipeId) -> Result<(), Refusal<DeleteRecipeOutcome>> {
        let ports = DeleteRecipePorts {
            writes: &self.unit,
            sales: &self.sales,
        };
        let request = DeleteRecipeRequest {
            id,
            actor: an_actor(),
        };
        at_once(delete_recipe(ports, request)).unwrap_or_else(|e| panic!("the deletion: {e}"))
    }

    /// The recipe as it is kept: whole, with its components and its steps.
    fn kept_whole(&self, id: RecipeId) -> Option<Recipe> {
        at_once(self.unit.find_recipe(id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    /// The names of the recipes kept, sorted by UTF-16 code unit, as the TypeScript sorts them.
    fn names_kept(&self) -> Vec<String> {
        let listed = at_once(list_recipes(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"));
        let mut names: Vec<String> = listed
            .iter()
            .map(|recipe| recipe.name.value().to_string())
            .collect();
        names.sort_by(|first, second| compare_texts(first, second).into());
        names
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

const COMPONENT_FIELDS: [&str; 7] = [
    "recipeId",
    "articleId",
    "nestedRecipeId",
    "quantity",
    "note",
    "loss",
    "position",
];

const STEP_FIELDS: [&str; 8] = [
    "recipeId",
    "text",
    "workingTime",
    "appliance",
    "applianceId",
    "applianceTime",
    "restingTime",
    "position",
];

/// The fields of an entry, each named in its order with its value, by what tells one field.
fn fields<const N: usize>(
    names: &[&str],
    values: [Value; N],
    field: fn(&str, Value) -> FieldChange,
) -> Vec<FieldChange> {
    names
        .iter()
        .zip(values)
        .map(|(name, value)| field(name, value))
        .collect()
}

fn refused<O>(outcome: O, message: &str) -> Refusal<O> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

/// The name of each copy, or the message of its refusal.
fn names_of(copies: &[Result<Recipe, Refusal<DuplicateRecipeOutcome>>]) -> Vec<String> {
    copies
        .iter()
        .map(|copy| match copy {
            Ok(copy) => copy.name().value().to_string(),
            Err(refusal) => refusal.message.clone(),
        })
        .collect()
}

// Duplicating a recipe.

#[test]
fn cpt_07_10_ac1_makes_a_copy_named_after_the_recipe_with_copie_in_its_category_with_its_yield_its_components_with_their_notes_and_losses_the_nested_recipe_among_them_and_its_steps_with_their_times_in_their_order_under_identifiers_of_its_own_and_journals_the_creation_of_each()
 {
    let given = Given::examples();

    let result = given.duplicate(tart_id());

    let copy = a_recipe()
        .with_id(copy_id())
        .named("Tarte exemple (copie)")
        .in_category(category_id())
        .with([
            a_component()
                .with_id(copied_butter())
                .of(butter_id())
                .measuring(grams(125))
                .at(3),
            a_component()
                .with_id(copied_cream())
                .nesting(cream_id())
                .measuring(grams(300))
                .noted("abaisse")
                .at(5),
            a_component()
                .with_id(copied_flour())
                .of(flour_id())
                .noted("pour les moules")
                .losing(Ratio::from(20))
                .at(2),
        ])
        .with_steps([
            a_step()
                .with_id(copied_lining())
                .saying("Foncer.")
                .working(15)
                .at(1),
            a_step()
                .with_id(copied_baking())
                .saying("Cuire.")
                .using("Four exemple", 25)
                .resting(120)
                .at(2),
        ])
        .build();
    assert_eq!(result, Ok(copy.clone()));
    assert_eq!(given.kept_whole(copy.id()), Some(copy));
    assert_eq!(given.kept_whole(tart_id()), Some(tart().build()));
    assert_eq!(
        given.names_kept(),
        names(&["Crème exemple", "Tarte exemple", "Tarte exemple (copie)"])
    );
    let component = |id: ComponentId, values| {
        let fields = fields(&COMPONENT_FIELDS, values, FieldChange::created);
        entry("recipe-component", id, ChangeAction::Created, fields)
    };
    let step = |id: StepId, values| {
        let fields = fields(&STEP_FIELDS, values, FieldChange::created);
        entry("recipe-step", id, ChangeAction::Created, fields)
    };
    let null = Value::Null;
    assert_eq!(
        given.journaled(),
        [
            entry(
                "recipe",
                copy_id(),
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Tarte exemple (copie)")),
                    FieldChange::created("yield", kept("8", "piece")),
                    FieldChange::created("yieldNoun", json!("parts")),
                    FieldChange::created("categoryId", the_id(category_id())),
                    FieldChange::created("icon", json!("tarte")),
                ],
            ),
            component(
                copied_flour(),
                [
                    the_id(copy_id()),
                    the_id(flour_id()),
                    null.clone(),
                    kept("250", "gram"),
                    json!("pour les moules"),
                    twenty(),
                    json!(2),
                ],
            ),
            component(
                copied_butter(),
                [
                    the_id(copy_id()),
                    the_id(butter_id()),
                    null.clone(),
                    kept("125", "gram"),
                    null.clone(),
                    null.clone(),
                    json!(3),
                ],
            ),
            component(
                copied_cream(),
                [
                    the_id(copy_id()),
                    null.clone(),
                    the_id(cream_id()),
                    kept("300", "gram"),
                    json!("abaisse"),
                    null.clone(),
                    json!(5),
                ],
            ),
            step(
                copied_lining(),
                [
                    the_id(copy_id()),
                    json!("Foncer."),
                    json!(15),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    json!(1),
                ],
            ),
            step(
                copied_baking(),
                [
                    the_id(copy_id()),
                    json!("Cuire."),
                    null.clone(),
                    json!("Four exemple"),
                    null.clone(),
                    json!(25),
                    json!(120),
                    json!(2),
                ],
            ),
        ]
    );
}

#[test]
fn cpt_07_10_ac2_names_each_new_copy_with_the_first_number_no_recipe_has_whatever_the_case_of_its_letters_the_second_when_the_first_and_the_third_are_taken_then_the_fourth()
 {
    let given = Given::with(&[
        a_recipe().with_id(tart_id()).build(),
        a_recipe()
            .with_id(cream_id())
            .named("TARTE exemple (Copie)")
            .build(),
        a_recipe()
            .with_id(other_id(0))
            .named("Tarte exemple (copie 3)")
            .build(),
    ]);

    let copies = [given.duplicate(tart_id()), given.duplicate(tart_id())];

    assert_eq!(
        names_of(&copies),
        names(&["Tarte exemple (copie 2)", "Tarte exemple (copie 4)"])
    );
    assert_eq!(
        given.names_kept(),
        names(&[
            "TARTE exemple (Copie)",
            "Tarte exemple",
            "Tarte exemple (copie 2)",
            "Tarte exemple (copie 3)",
            "Tarte exemple (copie 4)",
        ])
    );
}

#[test]
fn cpt_07_10_ac1_ac2_shortens_a_name_of_120_characters_to_leave_room_for_its_number_never_in_the_middle_of_a_character_written_with_two_utf_16_units_nor_with_two_spaces()
 {
    // 111 characters, then a strawberry, two UTF-16 units, then " fraise": 120 in all. The first
    // copy leaves 112 for the name, which half of the strawberry would fill; the second leaves 110.
    let words = "Tarte exemple ".repeat(8).trim_end().to_string();
    let strawberry = format!("{words}🍓 fraise");
    // 111 characters, a space, then 8 more: the copy cuts after the space, which meets the one
    // that follows it and makes one space with it.
    let glazing = format!("{}nappage", "Flan exemple ".repeat(8));
    let spaced = format!("{glazing} 12345678");
    let given = Given::with(&[
        a_recipe().with_id(tart_id()).named(&strawberry).build(),
        a_recipe().with_id(cream_id()).named(&spaced).build(),
    ]);

    let copies = [
        given.duplicate(tart_id()),
        given.duplicate(tart_id()),
        given.duplicate(cream_id()),
    ];

    let names = names_of(&copies);
    assert_eq!(
        names,
        [
            format!("{words} (copie)"),
            format!("{} (copie 2)", &words[..110]),
            format!("{glazing} (copie)"),
        ]
    );
    let lengths: Vec<usize> = [&strawberry, &spaced]
        .into_iter()
        .chain(&names)
        .map(|name| name.encode_utf16().count())
        .collect();
    assert_eq!(lengths, [120, 120, 119, 120, 119]);
}

#[test]
fn refuses_to_duplicate_a_recipe_no_one_has_the_identifier_of_and_keeps_and_journals_nothing() {
    let given = Given::examples();

    let result = given.duplicate(unknown_id());

    assert_eq!(
        result,
        Err(refused(
            DuplicateRecipeOutcome::UnknownRecipe,
            &format!("no recipe has the identifier {}", unknown_id()),
        ))
    );
    assert_eq!(
        given.names_kept(),
        names(&["Crème exemple", "Tarte exemple"])
    );
    assert_eq!(given.journaled(), []);
}

// Deleting a recipe.

#[test]
fn cpt_07_10_ac3_deletes_a_recipe_no_recipe_holds_with_its_components_and_its_steps_and_journals_what_each_was_its_components_in_their_order_its_steps_from_the_last_then_the_recipe_the_recipe_it_nests_stays()
 {
    let with_three_steps = tart().with_steps([a_step()
        .with_id(resting())
        .saying("Laisser prendre.")
        .resting(60)
        .at(3)]);
    let given = Given::with(&[cream().build(), with_three_steps.build()]);

    let result = given.delete(tart_id());

    assert_eq!(result, Ok(()));
    let ports = ReadRecipePorts {
        recipes: &given.unit,
        ingredients: &given.ingredients,
        appliances: &InMemoryAppliances::default(),
    };
    let read = at_once(read_recipe(ports, tart_id())).unwrap_or_else(|e| panic!("the read: {e}"));
    assert_eq!(
        read.err(),
        Some(refused(
            ReadRecipeOutcome::UnknownRecipe,
            &format!("no recipe has the identifier {}", tart_id()),
        ))
    );
    assert_eq!(given.kept_whole(cream_id()), Some(cream().build()));
    assert_eq!(given.names_kept(), names(&["Crème exemple"]));
    let component = |id: ComponentId, values| {
        let fields = fields(&COMPONENT_FIELDS, values, FieldChange::deleted);
        entry("recipe-component", id, ChangeAction::Deleted, fields)
    };
    let step = |id: StepId, values| {
        let fields = fields(&STEP_FIELDS, values, FieldChange::deleted);
        entry("recipe-step", id, ChangeAction::Deleted, fields)
    };
    let null = Value::Null;
    assert_eq!(
        given.journaled(),
        [
            component(
                flour_line(),
                [
                    the_id(tart_id()),
                    the_id(flour_id()),
                    null.clone(),
                    kept("250", "gram"),
                    json!("pour les moules"),
                    twenty(),
                    json!(2),
                ],
            ),
            component(
                butter_line(),
                [
                    the_id(tart_id()),
                    the_id(butter_id()),
                    null.clone(),
                    kept("125", "gram"),
                    null.clone(),
                    null.clone(),
                    json!(3),
                ],
            ),
            component(
                cream_line(),
                [
                    the_id(tart_id()),
                    null.clone(),
                    the_id(cream_id()),
                    kept("300", "gram"),
                    json!("abaisse"),
                    null.clone(),
                    json!(5),
                ],
            ),
            step(
                resting(),
                [
                    the_id(tart_id()),
                    json!("Laisser prendre."),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    json!(60),
                    json!(3),
                ],
            ),
            step(
                baking(),
                [
                    the_id(tart_id()),
                    json!("Cuire."),
                    null.clone(),
                    json!("Four exemple"),
                    null.clone(),
                    json!(25),
                    json!(120),
                    json!(2),
                ],
            ),
            step(
                lining(),
                [
                    the_id(tart_id()),
                    json!("Foncer."),
                    json!(15),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    null.clone(),
                    json!(1),
                ],
            ),
            entry(
                "recipe",
                tart_id(),
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("name", json!("Tarte exemple")),
                    FieldChange::deleted("yield", kept("8", "piece")),
                    FieldChange::deleted("yieldNoun", json!("parts")),
                    FieldChange::deleted("categoryId", the_id(category_id())),
                    FieldChange::deleted("icon", json!("tarte")),
                    FieldChange::deleted("pieceWeightAfterBaking", null.clone()),
                    FieldChange::deleted("withoutNutritionValues", json!(false)),
                ],
            ),
        ]
    );
}

#[test]
fn cpt_07_10_ac4_refuses_to_delete_a_recipe_other_recipes_hold_naming_them_each_once_in_the_order_of_their_names_whatever_the_case_of_their_letters_not_one_that_holds_it_through_another_and_deletes_and_journals_nothing()
 {
    // Kept in an order that is neither the order of their names nor its reverse; the tart holds
    // the cream twice, and the mousse holds the cream through the tart alone.
    // Each holder's lines are numbered from the line given: 710 and 711 for the tart, 730 for the
    // zest, 740 for the apricot.
    let holding = |id: RecipeId, name: &str, first_line: u128, lines: u8| {
        a_recipe()
            .with_id(id)
            .named(name)
            .with((0..lines).map(|index| {
                a_component()
                    .with_id(self::id(first_line + u128::from(index)).into())
                    .nesting(cream_id())
                    .at(i64::from(index) + 1)
            }))
    };
    let (zest, apricot, mousse) = (other_id(0), other_id(1), other_id(2));
    let given = Given::with(&[
        cream().build(),
        holding(tart_id(), "Tarte exemple", 0x710, 2).build(),
        holding(zest, "Zeste exemple", 0x730, 1).build(),
        holding(apricot, "abricot exemple", 0x740, 1).build(),
        a_recipe()
            .with_id(mousse)
            .named("Mousse exemple")
            .with([a_component().with_id(flour_line()).nesting(tart_id())])
            .build(),
    ]);

    let result = given.delete(cream_id());

    let named = |id, name: &str| NamedRecipe {
        id,
        name: name.to_string(),
    };
    assert_eq!(
        result,
        Err(refused(
            DeleteRecipeOutcome::RecipeInUse {
                uses: vec![
                    named(apricot, "abricot exemple"),
                    named(tart_id(), "Tarte exemple"),
                    named(zest, "Zeste exemple"),
                ],
            },
            "the recipe \"Crème exemple\" cannot be deleted: it is used by the recipe \"abricot exemple\", the recipe \"Tarte exemple\", the recipe \"Zeste exemple\"",
        ))
    );
    assert_eq!(given.kept_whole(cream_id()), Some(cream().build()));
    assert_eq!(given.names_kept().len(), 5);
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_10_ac4_refuses_to_delete_a_recipe_one_other_recipe_holds_naming_it_and_deletes_and_journals_nothing()
 {
    let given = Given::examples();

    let result = given.delete(cream_id());

    assert_eq!(
        result,
        Err(refused(
            DeleteRecipeOutcome::RecipeInUse {
                uses: vec![NamedRecipe {
                    id: tart_id(),
                    name: "Tarte exemple".to_string(),
                }],
            },
            "the recipe \"Crème exemple\" cannot be deleted: it is used by the recipe \"Tarte exemple\"",
        ))
    );
    assert_eq!(given.kept_whole(cream_id()), Some(cream().build()));
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_to_delete_a_recipe_no_one_has_the_identifier_of_and_deletes_and_journals_nothing() {
    let given = Given::examples();

    let result = given.delete(unknown_id());

    assert_eq!(
        result,
        Err(refused(
            DeleteRecipeOutcome::UnknownRecipe,
            &format!("no recipe has the identifier {}", unknown_id()),
        ))
    );
    assert_eq!(
        given.names_kept(),
        names(&["Crème exemple", "Tarte exemple"])
    );
    assert_eq!(given.journaled(), []);
}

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
fn cpt_13_2_ac5_refuses_to_delete_a_recipe_sold_on_two_channels_naming_both_in_the_order_of_their_names_and_deletes_and_journals_nothing()
 {
    let channels = the_market_and_the_order();
    let given = Given::sold(InMemoryRecipeSales::default().sold_on(tart_id(), &channels));
    let [market, order] = channels;

    let result = given.delete(tart_id());

    assert_eq!(
        result,
        Err(refused(
            DeleteRecipeOutcome::RecipeSold {
                channels: vec![order, market],
            },
            "the recipe \"Tarte exemple\" cannot be deleted: it is sold on the channel \"Commande\", the channel \"Marché\"",
        ))
    );
    assert_eq!(given.kept_whole(tart_id()), Some(tart().build()));
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_13_2_ac5_deletes_a_recipe_once_it_is_sold_nowhere_however_others_are_sold() {
    let given = Given::sold(
        InMemoryRecipeSales::default().sold_on(cream_id(), &the_market_and_the_order()),
    );

    let result = given.delete(tart_id());

    assert_eq!(result, Ok(()));
    assert_eq!(given.kept_whole(tart_id()), None);
}

// Duplicating a sold recipe (CPT-13.6).

/// The channels Profitability would answer for the tart: Salon de thé, Marché and Commande, in no
/// order of their names.
fn the_three_channels() -> [NamedChannel; 3] {
    let [market, order] = the_market_and_the_order();
    let salon = NamedChannel {
        id: ChannelId::from(id(0x0c01)),
        name: "Salon de thé".to_string(),
    };
    [salon, market, order]
}

/// The entry of a sale of the copy on a channel, as the port in memory journals it.
fn sale_of_the_copy(sale: Uuid, channel: &NamedChannel) -> (Actor, ObjectChange) {
    let fields = vec![
        FieldChange::created("channelId", the_id(channel.id)),
        FieldChange::created("productKind", json!("recipe")),
        FieldChange::created("productId", the_id(copy_id())),
    ];
    entry("sale", sale, ChangeAction::Created, fields)
}

#[test]
fn cpt_13_6_ac1_the_copy_of_the_tart_sold_on_three_channels_is_sold_on_the_three_in_the_unit_of_the_duplication_each_sale_journaled_by_its_actor()
 {
    let channels = the_three_channels();
    let given = Given::sold(InMemoryRecipeSales::default().sold_on(tart_id(), &channels));
    let sold_nowhere = Given::examples();
    let [salon, market, order] = &channels;

    let result = given.duplicate(tart_id());

    let copy = sold_nowhere.duplicate(tart_id());
    assert_eq!(result, copy);
    let journaled = given.journaled();
    let (copy_entries, sales) = journaled.split_at(journaled.len() - 3);
    assert_eq!(copy_entries, sold_nowhere.journaled());
    assert_eq!(
        sales,
        [
            sale_of_the_copy(id(0xf7), order),
            sale_of_the_copy(id(0xf8), market),
            sale_of_the_copy(id(0xf9), salon),
        ]
    );
}

#[test]
fn cpt_13_6_ac2_ac3_the_copy_is_sold_under_sales_of_its_own_and_the_tart_keeps_its_own() {
    let channels = the_three_channels();
    let given = Given::sold(InMemoryRecipeSales::default().sold_on(tart_id(), &channels));

    given.duplicate(tart_id()).expect("the copy");

    let sales: Vec<ObjectChange> = given
        .journaled()
        .into_iter()
        .map(|(_, change)| change)
        .filter(|change| change.object_kind == "sale")
        .collect();
    assert_eq!(sales.len(), 3);
    for sale in &sales {
        assert_eq!(
            sale.fields.last(),
            Some(&FieldChange::created("productId", the_id(copy_id())))
        );
    }
    assert_eq!(given.kept_whole(tart_id()), Some(tart().build()));
    assert_eq!(
        given.delete(tart_id()).map_err(|refusal| refusal.outcome),
        {
            let [salon, market, order] = channels;
            Err(DeleteRecipeOutcome::RecipeSold {
                channels: vec![order, market, salon],
            })
        }
    );
}

#[test]
fn cpt_13_6_ac4_a_recipe_sold_on_no_channel_gives_a_copy_sold_on_none_and_no_sale_is_journaled() {
    let given = Given::sold(
        InMemoryRecipeSales::default().sold_on(cream_id(), &the_market_and_the_order()),
    );

    let result = given.duplicate(tart_id());

    assert!(result.is_ok(), "the copy: {result:?}");
    let journaled = given.journaled();
    assert!(
        journaled
            .iter()
            .any(|(_, change)| change.object_kind == "recipe")
    );
    assert!(
        journaled
            .iter()
            .all(|(_, change)| change.object_kind != "sale")
    );
}

#[test]
fn cpt_13_6_ac4_a_duplication_whose_copy_of_the_sales_is_refused_keeps_neither_the_copy_nor_any_entry()
 {
    let sales = InMemoryRecipeSales::default()
        .sold_on(tart_id(), &the_three_channels())
        .refusing_copies("the article \"Boîte exemple\" cannot pack a product on a channel");
    let given = Given::sold(sales);

    let result = given.duplicate(tart_id());

    assert_eq!(
        result,
        Err(refused(
            DuplicateRecipeOutcome::SalesNotCopied,
            "the article \"Boîte exemple\" cannot pack a product on a channel",
        ))
    );
    assert_eq!(given.kept_whole(copy_id()), None);
    assert_eq!(
        given.names_kept(),
        names(&["Crème exemple", "Tarte exemple"])
    );
    assert_eq!(given.journaled(), []);
}
