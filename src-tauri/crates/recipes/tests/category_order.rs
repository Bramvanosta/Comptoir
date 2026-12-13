//! The cases of the TypeScript (removed in CPT-07.27) that judge a category and its order without a
//! store, each kept: what the use cases answer of the domain, without the journal. The cases of a
//! name already used, of an identifier no category has, of a recipe put in a category and of the
//! listing need the store, and stay with the use cases.

use comptoir_kernel::Refusal;
use comptoir_recipes::testing::{CategoryBuilder, a_category};
use comptoir_recipes::{
    Category, CategoryChange, CategoryColour, CategoryField, CategoryIcon, CategoryId,
    CategoryMoved, CategoryMovingOutcome, CategoryOrder, CategoryOutcome,
};
use uuid::Uuid;

fn category_id(id: u128) -> CategoryId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | id).into()
}

fn tarts_id() -> CategoryId {
    category_id(0xa1)
}

fn bases_id() -> CategoryId {
    category_id(0xa2)
}

fn biscuits_id() -> CategoryId {
    category_id(0xa3)
}

fn unknown_id() -> CategoryId {
    category_id(0xb9)
}

// The identifier of the category created.
fn new() -> CategoryId {
    category_id(0x91)
}

fn the_bases() -> CategoryBuilder {
    a_category()
        .with_id(bases_id())
        .named("Bases exemple")
        .coloured(CategoryColour::Lavender)
        .showing(CategoryIcon::LAYERS)
        .at(2)
}

/// The example categories in their order: tarts, then bases, then biscuits.
fn three_categories() -> Vec<Category> {
    vec![
        a_category().with_id(tarts_id()).at(1).build(),
        the_bases().build(),
        a_category()
            .with_id(biscuits_id())
            .named("Biscuits exemple")
            .coloured(CategoryColour::Amber)
            .showing(CategoryIcon::COOKIE)
            .at(3)
            .build(),
    ]
}

/// The example category of choux, rose with the croissant, before it is given its place.
fn of_choux() -> CategoryBuilder {
    a_category()
        .with_id(new())
        .named("Choux exemple")
        .coloured(CategoryColour::Rose)
        .showing(CategoryIcon::CROISSANT)
}

fn ids_of(categories: &[Category]) -> Vec<CategoryId> {
    categories.iter().map(Category::id).collect()
}

fn refused<Outcome>(outcome: Outcome, message: &str) -> Refusal<Outcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

// Creating a category.

#[test]
fn cpt_07_4_ac1_a_category_is_created_with_a_colour_and_an_icon_of_the_sets_and_placed_last() {
    let order = CategoryOrder::of(three_categories());

    let created = order.place_last(&of_choux().build());

    assert_eq!(created, of_choux().at(4).build());
    assert_ne!(
        created,
        of_choux().at(3).build(),
        "a category at another place is another"
    );
    assert_eq!(
        (created.colour().name(), created.icon().name()),
        ("rose", "croissant")
    );
}

#[test]
fn cpt_07_4_ac1_the_first_category_is_created_at_the_first_place() {
    assert_eq!(
        CategoryOrder::of(Vec::new())
            .place_last(&of_choux().at(7).build())
            .position(),
        1
    );
}

#[test]
fn cpt_07_4_ac1_a_category_is_refused_with_a_colour_or_an_icon_outside_its_set_or_an_empty_name_naming_the_field()
 {
    let colours = "the colour of a category is one of amber, gold, copper, rose, lavender, green, blue, slate";
    let icons = "the icon of a category is `layers` or a key of the catalogue of the icons";
    for (what, name, colour, icon, outcome, message) in [
        (
            "a colour outside the set",
            "Choux exemple",
            "plum",
            "croissant",
            CategoryOutcome::InvalidColour,
            colours,
        ),
        (
            "an icon outside the set",
            "Choux exemple",
            "rose",
            "exemple",
            CategoryOutcome::InvalidIcon,
            icons,
        ),
        (
            "a colour in another letter case, which is outside the set",
            "Choux exemple",
            "Rose",
            "croissant",
            CategoryOutcome::InvalidColour,
            colours,
        ),
        (
            "a name that is empty before a colour outside the set",
            "  ",
            "plum",
            "croissant",
            CategoryOutcome::InvalidName,
            "the name of a category is empty: expected 1 to 120 characters",
        ),
        (
            "a colour outside the set before an icon outside the set",
            "Choux exemple",
            "plum",
            "exemple",
            CategoryOutcome::InvalidColour,
            colours,
        ),
    ] {
        let mut description = of_choux().description();
        description.name = name.to_string();
        description.colour = colour.to_string();
        description.icon = icon.to_string();

        let refusal = Category::define(&description).expect_err("a refusal");

        assert_eq!(refusal, refused(outcome, message), "{what}");
        assert_eq!(
            refusal.outcome.field(),
            match outcome {
                CategoryOutcome::InvalidName => CategoryField::Name,
                CategoryOutcome::InvalidColour => CategoryField::Colour,
                CategoryOutcome::InvalidIcon => CategoryField::Icon,
            },
            "{what}"
        );
    }
}

// Renaming a category and setting its colour and its icon.

#[test]
fn a_category_is_renamed_alone_keeping_its_colour_its_icon_and_its_place() {
    let changing = the_bases()
        .build()
        .changed_by(&CategoryChange {
            name: Some("Bases exemple et crèmes".to_string()),
            ..CategoryChange::default()
        })
        .expect("a change");

    assert_eq!(
        (changing.category, changing.changed_fields),
        (
            the_bases().named("Bases exemple et crèmes").build(),
            vec![CategoryField::Name]
        )
    );
}

#[test]
fn a_category_takes_a_colour_and_an_icon_keeping_its_name_and_its_place() {
    let changing = the_bases()
        .build()
        .changed_by(&CategoryChange {
            colour: Some("copper".to_string()),
            icon: Some("egg".to_string()),
            ..CategoryChange::default()
        })
        .expect("a change");

    assert_eq!(
        (changing.category, changing.changed_fields),
        (
            the_bases()
                .coloured(CategoryColour::Copper)
                .showing(CategoryIcon::EGG)
                .build(),
            vec![CategoryField::Colour, CategoryField::Icon]
        )
    );
}

#[test]
fn a_category_changes_nothing_when_every_field_given_has_the_value_it_had() {
    let changing = the_bases()
        .build()
        .changed_by(&CategoryChange {
            name: Some("Bases exemple".to_string()),
            colour: Some("lavender".to_string()),
            ..CategoryChange::default()
        })
        .expect("a change");

    assert_eq!(
        (changing.category, changing.changed_fields),
        (the_bases().build(), vec![])
    );
}

#[test]
fn a_category_takes_its_own_name_in_another_letter_case() {
    assert_eq!(
        the_bases()
            .build()
            .changed_by(&CategoryChange {
                name: Some("BASES exemple".to_string()),
                ..CategoryChange::default()
            })
            .map(|changing| changing.changed_fields),
        Ok(vec![CategoryField::Name])
    );
}

#[test]
fn a_category_refuses_an_icon_outside_the_set() {
    assert_eq!(
        the_bases().build().changed_by(&CategoryChange {
            name: Some("Bases exemple et crèmes".to_string()),
            icon: Some("exemple".to_string()),
            ..CategoryChange::default()
        }),
        Err(refused(
            CategoryOutcome::InvalidIcon,
            "the icon of a category is `layers` or a key of the catalogue of the icons"
        ))
    );
}

// Moving a category.

/// The places a move changes, each category by its identifier, from where to where.
fn places_moved(moved: &[CategoryMoved]) -> Vec<(CategoryId, i64, i64)> {
    moved
        .iter()
        .map(|CategoryMoved { before, after }| (after.id(), before.position(), after.position()))
        .collect()
}

#[test]
fn cpt_07_4_ac4_the_third_category_moved_first_makes_the_order_the_third_the_first_the_second_and_answers_each_category_whose_place_changed()
 {
    let moving = CategoryOrder::of(three_categories())
        .move_category(biscuits_id(), 1)
        .expect("a move");

    assert_eq!(
        ids_of(&moving.categories),
        vec![biscuits_id(), tarts_id(), bases_id()]
    );
    assert_eq!(
        moving
            .categories
            .iter()
            .map(Category::position)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(
        places_moved(&moving.moved),
        vec![
            (biscuits_id(), 3, 1),
            (tarts_id(), 1, 2),
            (bases_id(), 2, 3)
        ]
    );
}

#[test]
fn cpt_07_4_ac4_the_first_category_moved_last_answers_no_category_whose_place_stays() {
    let fourth = a_category()
        .with_id(new())
        .named("Choux exemple")
        .at(4)
        .build();
    let order = CategoryOrder::of([three_categories(), vec![fourth]].concat());

    let moving = order.move_category(tarts_id(), 3).expect("a move");

    assert_eq!(
        ids_of(&moving.categories),
        vec![bases_id(), biscuits_id(), tarts_id(), new()]
    );
    assert_eq!(
        places_moved(&moving.moved),
        vec![
            (bases_id(), 2, 1),
            (biscuits_id(), 3, 2),
            (tarts_id(), 1, 3)
        ]
    );
}

#[test]
fn cpt_07_4_ac4_a_category_moved_to_the_place_it_has_answers_none_moved() {
    let moving = CategoryOrder::of(three_categories())
        .move_category(bases_id(), 2)
        .expect("a move");

    assert_eq!(
        (moving.categories, moving.moved),
        (three_categories(), vec![])
    );
}

#[test]
fn cpt_07_4_ac4_a_place_below_the_first_or_after_the_last_is_refused_naming_the_field() {
    for (what, position) in [
        ("below the first", 0),
        ("after the last", 4),
        ("the smallest whole number", i64::MIN),
    ] {
        let refusal = CategoryOrder::of(three_categories())
            .move_category(biscuits_id(), position)
            .expect_err("a refusal");

        assert_eq!(
            refusal,
            refused(
                CategoryMovingOutcome::InvalidPosition,
                "the position of a category is a whole number from 1 to 3, the number of categories"
            ),
            "{what}"
        );
        assert_eq!(
            refusal.outcome.field(),
            Some(CategoryField::Position),
            "{what}"
        );
    }
}

#[test]
fn cpt_07_4_ac4_a_category_that_is_not_one_of_the_order_is_refused_before_its_place() {
    let refusal = CategoryOrder::of(three_categories())
        .move_category(unknown_id(), 9)
        .expect_err("a refusal");

    assert_eq!(
        (refusal.outcome.field(), refusal),
        (
            None,
            refused(
                CategoryMovingOutcome::NotInTheOrder,
                "the category is not one of the order"
            )
        )
    );
}

#[test]
fn cpt_07_4_ac1_a_category_created_after_a_move_is_placed_last() {
    let moving = CategoryOrder::of(three_categories())
        .move_category(biscuits_id(), 1)
        .expect("a move");
    let order = CategoryOrder::of(moving.categories);

    let created = order.place_last(&of_choux().build());

    assert_eq!(
        ids_of(
            CategoryOrder::of([order.categories().to_vec(), vec![created]].concat()).categories()
        ),
        vec![biscuits_id(), tarts_id(), bases_id(), new()]
    );
}

// The order itself (AC4 of CPT-07.15).

#[test]
fn every_category_moved_to_every_place_keeps_the_places_dense_from_1_and_answers_only_the_places_that_change()
 {
    let four = [three_categories(), vec![of_choux().at(4).build()]].concat();
    let order = CategoryOrder::of(four.clone());
    for moving_category in &four {
        for position in 1..=4 {
            let what = format!("{} to {position}", moving_category.name().value());

            let moving = order
                .move_category(moving_category.id(), position)
                .expect("a move");

            assert_eq!(
                moving
                    .categories
                    .iter()
                    .map(Category::position)
                    .collect::<Vec<_>>(),
                vec![1, 2, 3, 4],
                "{what}"
            );
            assert_eq!(
                moving.categories[usize::try_from(position - 1).expect("a place")].id(),
                moving_category.id(),
                "{what}"
            );
            let changed: Vec<(CategoryId, i64, i64)> = moving
                .categories
                .iter()
                .filter_map(|after| {
                    let before = four.iter().find(|one| one.id() == after.id())?;
                    (before.position() != after.position()).then_some((
                        after.id(),
                        before.position(),
                        after.position(),
                    ))
                })
                .collect();
            assert_eq!(places_moved(&moving.moved), changed, "{what}");
            assert_eq!(
                moving.moved.is_empty(),
                position == moving_category.position(),
                "{what}"
            );
        }
    }
}

#[test]
#[should_panic(expected = "The places of the categories do not follow each other from 1: 1, 3.")]
fn an_order_whose_places_leave_a_hole_is_a_fault() {
    let _ = CategoryOrder::of(vec![
        a_category().with_id(tarts_id()).at(1).build(),
        the_bases().at(3).build(),
    ]);
}

// Taking a category out of the order and bringing it back (CPT-16.7, the undo of its creation and
// of that undo).

fn positions_of(categories: &[Category]) -> Vec<i64> {
    categories.iter().map(Category::position).collect()
}

#[test]
fn a_category_taken_out_brings_those_after_it_one_place_closer() {
    let removing = CategoryOrder::of(three_categories())
        .remove(tarts_id())
        .expect("a removal");

    assert_eq!(removing.removed.id(), tarts_id());
    assert_eq!(
        ids_of(&removing.categories),
        vec![bases_id(), biscuits_id()]
    );
    assert_eq!(positions_of(&removing.categories), vec![1, 2]);
    assert_eq!(
        places_moved(&removing.moved),
        vec![(bases_id(), 2, 1), (biscuits_id(), 3, 2)]
    );
}

#[test]
fn the_last_category_taken_out_moves_none() {
    let removing = CategoryOrder::of(three_categories())
        .remove(biscuits_id())
        .expect("a removal");

    assert_eq!(ids_of(&removing.categories), vec![tarts_id(), bases_id()]);
    assert_eq!(removing.moved, vec![]);
}

#[test]
fn a_category_that_is_not_one_of_the_order_is_refused_its_removal() {
    assert_eq!(
        CategoryOrder::of(three_categories()).remove(unknown_id()),
        Err(refused(
            CategoryMovingOutcome::NotInTheOrder,
            "the category is not one of the order"
        ))
    );
}

#[test]
fn a_category_brought_back_takes_its_place_and_moves_those_from_it_one_place_further() {
    let order = CategoryOrder::of(vec![
        a_category().with_id(tarts_id()).at(1).build(),
        a_category()
            .with_id(biscuits_id())
            .named("Biscuits exemple")
            .at(2)
            .build(),
    ]);

    let restoring = order.restore(&the_bases().build());

    assert_eq!(restoring.restored, the_bases().build());
    assert_eq!(places_moved(&restoring.moved), vec![(biscuits_id(), 2, 3)]);
}

#[test]
fn a_category_brought_back_after_the_last_place_comes_last() {
    let order = CategoryOrder::of(vec![a_category().with_id(tarts_id()).at(1).build()]);

    let restoring = order.restore(&the_bases().at(5).build());

    assert_eq!(restoring.restored, the_bases().at(2).build());
    assert_eq!(restoring.moved, vec![]);
}

#[test]
fn every_category_taken_out_and_brought_back_keeps_the_places_dense_from_1() {
    let four = [three_categories(), vec![of_choux().at(4).build()]].concat();
    let order = CategoryOrder::of(four.clone());
    for taken in &four {
        let what = taken.name().value().to_string();

        let removing = order.remove(taken.id()).expect("a removal");

        assert_eq!(positions_of(&removing.categories), vec![1, 2, 3], "{what}");
        let closer: Vec<(CategoryId, i64, i64)> = four
            .iter()
            .filter(|one| one.position() > taken.position())
            .map(|one| (one.id(), one.position(), one.position() - 1))
            .collect();
        assert_eq!(places_moved(&removing.moved), closer, "{what}");

        let without = CategoryOrder::of(removing.categories);
        let restoring = without.restore(&removing.removed);

        assert_eq!(restoring.restored, *taken, "{what}");
        let further: Vec<(CategoryId, i64, i64)> = closer
            .iter()
            .map(|(id, before, after)| (*id, *after, *before))
            .collect();
        assert_eq!(places_moved(&restoring.moved), further, "{what}");
    }
}
