//! The cases of the TypeScript's categories (removed in CPT-07.27), each kept, run on the stores of
//! Recipes in memory, the categories among them, written through the in-memory write unit with a
//! fixed clock and given identifiers. Who writes is an example assistant, as the caller names it:
//! each entry names it. A place that is not a whole number (1.5) cannot be written in Rust, where a
//! place is one: the case is kept with the smallest whole number, which a subtraction without a
//! check would overflow.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange};
use comptoir_kernel::{Quantity, Refusal, Unit};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes, a_category,
    a_component, a_recipe,
};
use comptoir_recipes::{
    Category, CategoryChange, CategoryChanging, CategoryColour, CategoryField, CategoryIcon,
    CategoryId, ChangeCategoryOutcome, ChangeCategoryPorts, ChangeCategoryRequest,
    ChangeRecipeOutcome, ChangeRecipePorts, ChangeRecipeRequest, CreateCategoryOutcome,
    CreateCategoryPorts, CreateCategoryRequest, ListRecipesByCategoryPorts, MoveCategoryOutcome,
    MoveCategoryPorts, MoveCategoryRequest, ReadRecipePorts, Recipe, RecipeChange, RecipeChanging,
    RecipeField, RecipeId, RecipeWithComponents, YieldDescription, change_category, change_recipe,
    create_category, list_categories, list_recipes_by_category, move_category, read_recipe,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn tarts_id() -> CategoryId {
    id(0xa1).into()
}

fn bases_id() -> CategoryId {
    id(0xa2).into()
}

fn biscuits_id() -> CategoryId {
    id(0xa3).into()
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn cream_id() -> RecipeId {
    id(0xe2).into()
}

fn pastry_id() -> RecipeId {
    id(0xe3).into()
}

fn cookie_id() -> RecipeId {
    id(0xe4).into()
}

/// An identifier no category has.
fn unknown_id() -> CategoryId {
    id(0xb9).into()
}

/// The identifier the use cases are given for the category they create.
fn new() -> CategoryId {
    id(0x91).into()
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

/// The example categories in the order they are given: tarts, then bases, then biscuits.
fn three_categories() -> Vec<Category> {
    vec![
        a_category().with_id(tarts_id()).at(1).build(),
        a_category()
            .with_id(bases_id())
            .named("Bases exemple")
            .coloured(CategoryColour::Lavender)
            .showing(CategoryIcon::LAYERS)
            .at(2)
            .build(),
        a_category()
            .with_id(biscuits_id())
            .named("Biscuits exemple")
            .coloured(CategoryColour::Amber)
            .showing(CategoryIcon::COOKIE)
            .at(3)
            .build(),
    ]
}

/// The ports over stores kept in memory, the categories, the recipes and the change journal
/// written as one unit. The categories and the recipes given are kept as they are; the category
/// the use cases create gets the identifier 91, and the entries 1, 2 and so on.
struct Given {
    unit: InMemoryWriteUnit<InMemoryRecipes>,
    ingredients: InMemoryIngredients,
    ids: TheseIds,
}

impl Given {
    fn with(categories: &[Category], recipes: &[Recipe]) -> Self {
        let stores = categories.iter().fold(
            InMemoryRecipes::default(),
            InMemoryRecipes::holding_category,
        );
        let stores = recipes.iter().fold(stores, InMemoryRecipes::holding_recipe);
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ingredients: InMemoryIngredients::default(),
            ids: TheseIds::new([new().into()]),
        }
    }

    fn three() -> Self {
        Self::with(&three_categories(), &[])
    }

    fn create(
        &self,
        request: CreateCategoryRequest,
    ) -> Result<Category, Refusal<CreateCategoryOutcome>> {
        let ports = CreateCategoryPorts {
            categories: &self.unit,
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(create_category(ports, request)).unwrap_or_else(|e| panic!("the creation: {e}"))
    }

    fn change(
        &self,
        id: CategoryId,
        change: CategoryChange,
    ) -> Result<CategoryChanging, Refusal<ChangeCategoryOutcome>> {
        let ports = ChangeCategoryPorts {
            categories: &self.unit,
            writes: &self.unit,
        };
        let request = ChangeCategoryRequest {
            id,
            change,
            actor: an_actor(),
        };
        at_once(change_category(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn move_to(
        &self,
        id: CategoryId,
        position: i64,
    ) -> Result<Vec<Category>, Refusal<MoveCategoryOutcome>> {
        let ports = MoveCategoryPorts { writes: &self.unit };
        let request = MoveCategoryRequest {
            id,
            position,
            actor: an_actor(),
        };
        at_once(move_category(ports, request)).unwrap_or_else(|e| panic!("the move: {e}"))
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

    fn read_recipe(&self, id: RecipeId) -> RecipeWithComponents {
        let ports = ReadRecipePorts {
            recipes: &self.unit,
            ingredients: &self.ingredients,
            appliances: &InMemoryAppliances::default(),
        };
        at_once(read_recipe(ports, id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn categories(&self) -> Vec<Category> {
        at_once(list_categories(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"))
    }

    /// The categories as they are listed: the identifier of each, in its order.
    fn order(&self) -> Vec<CategoryId> {
        self.categories().iter().map(Category::id).collect()
    }

    /// The recipes listed by category, each category and each recipe by its identifier.
    fn by_category(&self) -> (Vec<(CategoryId, Vec<RecipeId>)>, Vec<RecipeId>) {
        let ports = ListRecipesByCategoryPorts {
            recipes: &self.unit,
            categories: &self.unit,
        };
        let listed = at_once(list_recipes_by_category(ports))
            .unwrap_or_else(|e| panic!("the list by category: {e}"));
        let categories = listed
            .categories
            .iter()
            .map(|of_category| {
                let ids = of_category.recipes.iter().map(|recipe| recipe.id);
                (of_category.category.id(), ids.collect())
            })
            .collect();
        let without = listed.without_category.iter().map(|recipe| recipe.id);
        (categories, without.collect())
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

fn as_a_category(id: CategoryId, fields: Vec<FieldChange>) -> (Actor, ObjectChange) {
    entry("category", id, ChangeAction::Changed, fields)
}

fn as_a_recipe(id: RecipeId, fields: Vec<FieldChange>) -> (Actor, ObjectChange) {
    entry("recipe", id, ChangeAction::Changed, fields)
}

fn position_changed(from: i64, to: i64) -> FieldChange {
    FieldChange::changed("position", json!(from), json!(to))
}

fn the_id(id: impl ToString) -> Value {
    json!(id.to_string())
}

fn refused<O>(outcome: O, message: &str) -> Refusal<O> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

/// The request that creates the example category of choux, rose with the croissant.
fn of_choux() -> CreateCategoryRequest {
    CreateCategoryRequest {
        name: "Choux exemple".to_string(),
        colour: "rose".to_string(),
        icon: "croissant".to_string(),
        actor: an_actor(),
    }
}

fn changing(name: Option<&str>, colour: Option<&str>, icon: Option<&str>) -> CategoryChange {
    CategoryChange {
        name: name.map(str::to_string),
        colour: colour.map(str::to_string),
        icon: icon.map(str::to_string),
    }
}

fn putting_in(category_id: Option<CategoryId>) -> RecipeChange {
    RecipeChange {
        category_id: Some(category_id),
        ..RecipeChange::default()
    }
}

const SAID_OF_THE_COLOURS: &str =
    "the colour of a category is one of amber, gold, copper, rose, lavender, green, blue, slate";
const SAID_OF_THE_ICONS: &str =
    "the icon of a category is `layers` or a key of the catalogue of the icons";

// Creating a category.

#[test]
fn cpt_07_4_ac1_creates_a_category_with_a_colour_and_an_icon_of_the_sets_listed_last_and_journals_the_value_of_every_field()
 {
    let given = Given::three();

    let result = given.create(of_choux());

    let created = a_category()
        .with_id(new())
        .named("Choux exemple")
        .coloured(CategoryColour::Rose)
        .showing(CategoryIcon::CROISSANT)
        .at(4)
        .build();
    assert_eq!(result, Ok(created.clone()));
    let mut listed = three_categories();
    listed.push(created);
    assert_eq!(given.categories(), listed);
    assert_eq!(
        given.journaled(),
        [entry(
            "category",
            new(),
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Choux exemple")),
                FieldChange::created("colour", json!("rose")),
                FieldChange::created("icon", json!("croissant")),
                FieldChange::created("position", json!(4)),
            ],
        )]
    );
}

#[test]
fn cpt_07_4_ac1_creates_the_first_category_at_the_first_place() {
    let given = Given::with(&[], &[]);

    let result = given.create(of_choux());

    let created = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!((created.id(), created.position()), (new(), 1));
    assert_eq!(given.order(), [new()]);
}

#[test]
fn cpt_07_4_ac1_refuses_a_name_already_used_in_another_letter_case_names_the_category_that_has_it_and_keeps_and_journals_nothing()
 {
    let given = Given::three();

    let result = given.create(CreateCategoryRequest {
        name: "BASES exemple".to_string(),
        ..of_choux()
    });

    assert_eq!(
        result,
        Err(refused(
            CreateCategoryOutcome::NameAlreadyUsed {
                existing: Some(Box::new(three_categories()[1].clone())),
            },
            "the name is already used by the category \"Bases exemple\"",
        ))
    );
    assert_eq!(given.order(), [tarts_id(), bases_id(), biscuits_id()]);
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_4_ac1_refuses_a_colour_or_an_icon_outside_its_set_or_an_empty_name_first_of_them_and_keeps_and_journals_nothing()
 {
    let cases = [
        (
            "a colour outside the set",
            CreateCategoryRequest {
                colour: "plum".to_string(),
                ..of_choux()
            },
            CreateCategoryOutcome::InvalidColour,
            SAID_OF_THE_COLOURS,
            CategoryField::Colour,
        ),
        (
            "an icon outside the set",
            CreateCategoryRequest {
                icon: "exemple".to_string(),
                ..of_choux()
            },
            CreateCategoryOutcome::InvalidIcon,
            SAID_OF_THE_ICONS,
            CategoryField::Icon,
        ),
        (
            "a colour in another letter case, which is outside the set",
            CreateCategoryRequest {
                colour: "Rose".to_string(),
                ..of_choux()
            },
            CreateCategoryOutcome::InvalidColour,
            SAID_OF_THE_COLOURS,
            CategoryField::Colour,
        ),
        (
            "a name that is empty before a colour outside the set",
            CreateCategoryRequest {
                name: "  ".to_string(),
                colour: "plum".to_string(),
                ..of_choux()
            },
            CreateCategoryOutcome::InvalidName,
            "the name of a category is empty: expected 1 to 120 characters",
            CategoryField::Name,
        ),
        (
            "a colour outside the set before an icon outside the set",
            CreateCategoryRequest {
                colour: "plum".to_string(),
                icon: "exemple".to_string(),
                ..of_choux()
            },
            CreateCategoryOutcome::InvalidColour,
            SAID_OF_THE_COLOURS,
            CategoryField::Colour,
        ),
    ];
    for (what, request, outcome, message, field) in cases {
        let given = Given::three();

        let refusal = given.create(request).expect_err(what);

        assert_eq!(refusal, refused(outcome, message), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field), "{what}");
        assert_eq!(
            given.order(),
            [tarts_id(), bases_id(), biscuits_id()],
            "{what}"
        );
        assert_eq!(given.journaled(), [], "{what}");
    }
}

// Renaming a category and setting its colour and its icon.

#[test]
fn renames_a_category_alone_keeps_its_colour_its_icon_and_its_place_and_journals_the_name() {
    let given = Given::three();

    let result = given.change(
        bases_id(),
        changing(Some("Bases exemple et crèmes"), None, None),
    );

    let renamed = a_category()
        .with_id(bases_id())
        .named("Bases exemple et crèmes")
        .coloured(CategoryColour::Lavender)
        .showing(CategoryIcon::LAYERS)
        .at(2)
        .build();
    assert_eq!(
        result,
        Ok(CategoryChanging {
            category: renamed.clone(),
            changed_fields: vec![CategoryField::Name],
        })
    );
    assert_eq!(given.categories()[1], renamed);
    assert_eq!(
        given.journaled(),
        [as_a_category(
            bases_id(),
            vec![FieldChange::changed(
                "name",
                json!("Bases exemple"),
                json!("Bases exemple et crèmes"),
            )],
        )]
    );
}

#[test]
fn sets_the_colour_and_the_icon_of_a_category_keeps_its_name_and_its_place_and_journals_the_two() {
    let given = Given::three();

    given
        .change(bases_id(), changing(None, Some("copper"), Some("egg")))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        given.categories()[1],
        a_category()
            .with_id(bases_id())
            .named("Bases exemple")
            .coloured(CategoryColour::Copper)
            .showing(CategoryIcon::EGG)
            .at(2)
            .build()
    );
    assert_eq!(
        given.journaled(),
        [as_a_category(
            bases_id(),
            vec![
                FieldChange::changed("colour", json!("lavender"), json!("copper")),
                FieldChange::changed("icon", json!("layers"), json!("egg")),
            ],
        )]
    );
}

#[test]
fn changes_nothing_and_journals_nothing_when_every_field_given_has_the_value_it_had() {
    let given = Given::three();

    let result = given.change(
        bases_id(),
        changing(Some("Bases exemple"), Some("lavender"), None),
    );

    assert_eq!(
        result,
        Ok(CategoryChanging {
            category: three_categories()[1].clone(),
            changed_fields: vec![],
        })
    );
    assert_eq!(given.journaled(), []);
}

#[test]
fn refuses_the_name_of_another_category_in_another_letter_case_names_it_and_keeps_and_journals_nothing()
 {
    let given = Given::three();

    let result = given.change(
        bases_id(),
        changing(Some("biscuits EXEMPLE"), Some("copper"), None),
    );

    assert_eq!(
        result,
        Err(refused(
            ChangeCategoryOutcome::NameAlreadyUsed {
                existing: Some(Box::new(three_categories()[2].clone())),
            },
            "the name is already used by the category \"Biscuits exemple\"",
        ))
    );
    assert_eq!(given.categories(), three_categories());
    assert_eq!(given.journaled(), []);
}

#[test]
fn accepts_its_own_name_in_another_letter_case() {
    let given = Given::three();

    let result = given.change(bases_id(), changing(Some("BASES exemple"), None, None));

    let changing = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(changing.changed_fields, [CategoryField::Name]);
}

#[test]
fn refuses_an_icon_outside_the_set_and_keeps_and_journals_nothing() {
    let given = Given::three();

    let result = given.change(
        bases_id(),
        changing(Some("Bases exemple et crèmes"), None, Some("exemple")),
    );

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(ChangeCategoryOutcome::InvalidIcon, SAID_OF_THE_ICONS)
    );
    assert_eq!(refusal.outcome.field(), Some(CategoryField::Icon));
    assert_eq!(given.categories(), three_categories());
    assert_eq!(given.journaled(), []);
}

/// Beyond the TypeScript, which refuses only the icon: the name and the colour refused, each
/// naming its field.
#[test]
fn refuses_an_empty_name_or_a_colour_outside_the_set_naming_each_its_field_and_keeps_and_journals_nothing()
 {
    for (what, change, outcome, message, field) in [
        (
            "an empty name",
            changing(Some("  "), None, None),
            ChangeCategoryOutcome::InvalidName,
            "the name of a category is empty: expected 1 to 120 characters",
            CategoryField::Name,
        ),
        (
            "a colour outside the set",
            changing(None, Some("plum"), None),
            ChangeCategoryOutcome::InvalidColour,
            SAID_OF_THE_COLOURS,
            CategoryField::Colour,
        ),
    ] {
        let given = Given::three();

        let refusal = given.change(bases_id(), change).expect_err(what);

        assert_eq!(refusal, refused(outcome, message), "{what}");
        assert_eq!(refusal.outcome.field(), Some(field), "{what}");
        assert_eq!(given.categories(), three_categories(), "{what}");
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn refuses_a_category_no_one_has_the_identifier_of() {
    let given = Given::three();

    let result = given.change(
        unknown_id(),
        changing(Some("Bases exemple et crèmes"), None, None),
    );

    assert_eq!(
        result,
        Err(refused(
            ChangeCategoryOutcome::UnknownCategory,
            "no category has the identifier 00000000-0000-4000-8000-0000000000b9",
        ))
    );
}

// Moving a category.

#[test]
fn cpt_07_4_ac4_moves_the_third_category_first_the_order_is_the_third_the_first_the_second_and_each_category_whose_place_changed_is_journaled()
 {
    let given = Given::three();

    let result = given.move_to(biscuits_id(), 1);

    let moved = [biscuits_id(), tarts_id(), bases_id()];
    let answered = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let answered: Vec<CategoryId> = answered.iter().map(Category::id).collect();
    assert_eq!(answered, moved);
    assert_eq!(given.order(), moved);
    let positions: Vec<i64> = given.categories().iter().map(Category::position).collect();
    assert_eq!(positions, [1, 2, 3]);
    assert_eq!(
        given.journaled(),
        [
            as_a_category(biscuits_id(), vec![position_changed(3, 1)]),
            as_a_category(tarts_id(), vec![position_changed(1, 2)]),
            as_a_category(bases_id(), vec![position_changed(2, 3)]),
        ]
    );
}

#[test]
fn cpt_07_4_ac4_moves_the_first_category_last_and_journals_no_category_whose_place_stays() {
    let mut four = three_categories();
    four.push(
        a_category()
            .with_id(new())
            .named("Choux exemple")
            .at(4)
            .build(),
    );
    let given = Given::with(&four, &[]);

    given
        .move_to(tarts_id(), 3)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        given.order(),
        [bases_id(), biscuits_id(), tarts_id(), new()]
    );
    assert_eq!(
        given.journaled(),
        [
            as_a_category(bases_id(), vec![position_changed(2, 1)]),
            as_a_category(biscuits_id(), vec![position_changed(3, 2)]),
            as_a_category(tarts_id(), vec![position_changed(1, 3)]),
        ]
    );
}

#[test]
fn cpt_07_4_ac4_keeps_and_journals_nothing_when_the_category_is_moved_to_the_place_it_has() {
    let given = Given::three();

    let result = given.move_to(bases_id(), 2);

    assert_eq!(result, Ok(three_categories()));
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_4_ac4_refuses_a_place_below_the_first_after_the_last_or_the_smallest_whole_number_and_keeps_and_journals_nothing()
 {
    for (what, position) in [
        ("below the first", 0),
        ("after the last", 4),
        ("the smallest whole number", i64::MIN),
    ] {
        let given = Given::three();

        let refusal = given.move_to(biscuits_id(), position).expect_err(what);

        assert_eq!(
            refusal,
            refused(
                MoveCategoryOutcome::InvalidPosition,
                "the position of a category is a whole number from 1 to 3, the number of categories",
            ),
            "{what}"
        );
        assert_eq!(
            refusal.outcome.field(),
            Some(CategoryField::Position),
            "{what}"
        );
        assert_eq!(
            given.order(),
            [tarts_id(), bases_id(), biscuits_id()],
            "{what}"
        );
        assert_eq!(given.journaled(), [], "{what}");
    }
}

#[test]
fn cpt_07_4_ac4_refuses_a_category_no_one_has_the_identifier_of_before_its_place() {
    let given = Given::three();

    let result = given.move_to(unknown_id(), 9);

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(
            MoveCategoryOutcome::UnknownCategory,
            "no category has the identifier 00000000-0000-4000-8000-0000000000b9",
        )
    );
    assert_eq!(refusal.outcome.field(), None);
}

#[test]
fn cpt_07_4_ac1_lists_a_category_created_after_a_move_last() {
    let given = Given::three();

    given
        .move_to(biscuits_id(), 1)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
        .create(of_choux())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        given.order(),
        [biscuits_id(), tarts_id(), bases_id(), new()]
    );
}

// Putting a recipe in a category.

/// Four example recipes in no category, kept in no order of their names.
fn four_recipes() -> Vec<Recipe> {
    vec![
        a_recipe()
            .with_id(pastry_id())
            .named("Pâte sucrée exemple")
            .build(),
        a_recipe().with_id(tart_id()).named("Tarte exemple").build(),
        a_recipe()
            .with_id(cookie_id())
            .named("Cookie exemple")
            .build(),
        a_recipe()
            .with_id(cream_id())
            .named("Crème exemple")
            .build(),
    ]
}

fn cream_in(category_id: CategoryId) -> Recipe {
    a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .in_category(category_id)
        .build()
}

#[test]
fn cpt_07_4_ac2_puts_a_recipe_in_a_category_which_listing_the_recipes_by_category_returns_it_under_and_journals_its_category()
 {
    let given = Given::with(&three_categories(), &four_recipes());

    let result = given.change_recipe(cream_id(), putting_in(Some(bases_id())));

    let changing = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        (changing.recipe.id(), changing.recipe.category_id()),
        (cream_id(), Some(bases_id()))
    );
    assert_eq!(changing.changed_fields, [RecipeField::CategoryId]);
    assert_eq!(
        given.by_category(),
        (
            vec![
                (tarts_id(), vec![]),
                (bases_id(), vec![cream_id()]),
                (biscuits_id(), vec![]),
            ],
            vec![cookie_id(), pastry_id(), tart_id()],
        )
    );
    assert_eq!(
        given.journaled(),
        [as_a_recipe(
            cream_id(),
            vec![FieldChange::changed(
                "categoryId",
                Value::Null,
                the_id(bases_id())
            )],
        )]
    );
}

#[test]
fn cpt_07_4_ac2_moves_a_recipe_from_its_category_to_another_keeping_its_name_and_its_yield() {
    let cream = cream_in(tarts_id());
    let given = Given::with(&three_categories(), std::slice::from_ref(&cream));

    given
        .change_recipe(cream_id(), putting_in(Some(biscuits_id())))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let read = given.read_recipe(cream_id());
    assert_eq!(
        (read.name.value(), &read.r#yield, read.category_id),
        (cream.name().value(), cream.r#yield(), Some(biscuits_id()))
    );
    assert_eq!(
        given.journaled(),
        [as_a_recipe(
            cream_id(),
            vec![FieldChange::changed(
                "categoryId",
                the_id(tarts_id()),
                the_id(biscuits_id()),
            )],
        )]
    );
}

#[test]
fn cpt_07_4_ac2_takes_a_recipe_out_of_its_category_which_lists_it_among_the_recipes_without_one() {
    let given = Given::with(&three_categories(), &[cream_in(bases_id())]);

    given
        .change_recipe(cream_id(), putting_in(None))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(given.by_category().1, [cream_id()]);
    assert_eq!(
        given.journaled(),
        [as_a_recipe(
            cream_id(),
            vec![FieldChange::changed(
                "categoryId",
                the_id(bases_id()),
                Value::Null
            )],
        )]
    );
}

#[test]
fn cpt_07_4_ac2_renames_a_recipe_alone_and_keeps_its_category() {
    let given = Given::with(&three_categories(), &[cream_in(bases_id())]);

    given
        .change_recipe(
            cream_id(),
            RecipeChange {
                name: Some("Crème exemple au citron".to_string()),
                ..RecipeChange::default()
            },
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        given.by_category().0,
        [
            (tarts_id(), vec![]),
            (bases_id(), vec![cream_id()]),
            (biscuits_id(), vec![]),
        ]
    );
}

#[test]
fn cpt_07_4_ac2_keeps_and_journals_nothing_when_the_recipe_is_put_in_the_category_it_is_in() {
    let given = Given::with(&three_categories(), &[cream_in(bases_id())]);

    let result = given.change_recipe(cream_id(), putting_in(Some(bases_id())));

    let changing = result.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(changing.changed_fields, []);
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_4_ac2_refuses_a_category_no_one_has_the_identifier_of_and_keeps_and_journals_nothing() {
    let given = Given::with(&three_categories(), &four_recipes());

    let result = given.change_recipe(
        cream_id(),
        RecipeChange {
            name: Some("Crème exemple au citron".to_string()),
            category_id: Some(Some(unknown_id())),
            ..RecipeChange::default()
        },
    );

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(
            ChangeRecipeOutcome::UnknownCategory,
            "no category has the identifier 00000000-0000-4000-8000-0000000000b9",
        )
    );
    assert_eq!(refusal.outcome.field(), None);
    let read = given.read_recipe(cream_id());
    assert_eq!(
        (read.name.value(), read.category_id),
        (four_recipes()[3].name().value(), None)
    );
    assert_eq!(given.journaled(), []);
}

/// Beyond the TypeScript: the refusal names the category asked for, not the one the recipe is in.
#[test]
fn refuses_a_category_no_one_has_the_identifier_of_for_a_recipe_already_in_one_naming_the_unknown_one()
 {
    let given = Given::with(&three_categories(), &[cream_in(tarts_id())]);

    let result = given.change_recipe(cream_id(), putting_in(Some(unknown_id())));

    assert_eq!(
        result,
        Err(refused(
            ChangeRecipeOutcome::UnknownCategory,
            "no category has the identifier 00000000-0000-4000-8000-0000000000b9",
        ))
    );
    assert_eq!(given.read_recipe(cream_id()).category_id, Some(tarts_id()));
    assert_eq!(given.journaled(), []);
}

/// Beyond the TypeScript: an unknown category is refused before a yield of another dimension
/// while another recipe holds the recipe.
#[test]
fn refuses_a_category_no_one_has_the_identifier_of_before_a_yield_of_another_dimension_of_a_recipe_held()
 {
    let cream = a_recipe()
        .with_id(cream_id())
        .named("Crème exemple")
        .yielding(Quantity::of(500, Unit::Gram), None)
        .build();
    let tart = a_recipe()
        .with_id(tart_id())
        .with([a_component()
            .nesting(cream_id())
            .measuring(Quantity::of(200, Unit::Gram))])
        .build();
    let given = Given::with(&three_categories(), &[cream, tart]);

    let result = given.change_recipe(
        cream_id(),
        RecipeChange {
            r#yield: Some(YieldDescription {
                quantity: Quantity::of(1000, Unit::Millilitre),
                noun: None,
            }),
            category_id: Some(Some(unknown_id())),
            ..RecipeChange::default()
        },
    );

    assert_eq!(
        result,
        Err(refused(
            ChangeRecipeOutcome::UnknownCategory,
            "no category has the identifier 00000000-0000-4000-8000-0000000000b9",
        ))
    );
    assert_eq!(given.journaled(), []);
}

#[test]
fn cpt_07_4_ac2_refuses_an_empty_name_before_a_category_no_one_has_the_identifier_of() {
    let given = Given::with(&three_categories(), &four_recipes());

    let result = given.change_recipe(
        cream_id(),
        RecipeChange {
            name: Some(" ".to_string()),
            category_id: Some(Some(unknown_id())),
            ..RecipeChange::default()
        },
    );

    let refusal = result.expect_err("a refusal");
    assert_eq!(
        refusal,
        refused(
            ChangeRecipeOutcome::InvalidName,
            "the name of a recipe is empty: expected 1 to 120 characters",
        )
    );
    assert_eq!(refusal.outcome.field(), Some(RecipeField::Name));
}

// Listing the recipes by category.

#[test]
fn cpt_07_4_ac3_lists_the_categories_in_their_order_each_with_its_recipes_by_their_names_then_the_recipes_without_one()
 {
    let recipes = [
        a_recipe()
            .with_id(pastry_id())
            .named("Pâte sucrée exemple")
            .in_category(bases_id())
            .build(),
        a_recipe().with_id(tart_id()).named("Tarte exemple").build(),
        a_recipe()
            .with_id(cookie_id())
            .named("Cookie exemple")
            .in_category(biscuits_id())
            .build(),
        cream_in(bases_id()),
    ];
    let given = Given::with(&three_categories(), &recipes);
    // The order is neither the one of the names nor the one of the creations.
    given
        .move_to(biscuits_id(), 1)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        given.by_category(),
        (
            vec![
                (biscuits_id(), vec![cookie_id()]),
                (tarts_id(), vec![]),
                (bases_id(), vec![cream_id(), pastry_id()]),
            ],
            vec![tart_id()],
        )
    );
}

#[test]
fn cpt_07_4_ac3_lists_every_recipe_without_a_category_when_there_is_no_category() {
    let given = Given::with(&[], &four_recipes());

    assert_eq!(
        given.by_category(),
        (
            vec![],
            vec![cookie_id(), cream_id(), pastry_id(), tart_id()]
        )
    );
}
