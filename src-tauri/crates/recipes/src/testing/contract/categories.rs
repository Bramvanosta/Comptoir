//! The contract of the categories and of a recipe kept in a category (a contract test of the
//! TypeScript, removed in CPT-07.27), then the writes of the order at the same time. A write the
//! TypeScript answered `false` for, of a category that is not kept, fails here inside the adapter,
//! and its unit keeps nothing. Each case has a database of its own, so its categories are the only
//! ones and their places start at 1.
//!
//! The TypeScript case that holds back a unit reading a category for a change while another has
//! read it kept from deletion, and lets several read it kept from deletion at once, is no case
//! here: a unit holds the lock of writing from its start, so no two units read at once, and what
//! the lock kept, the category a recipe is put in kept from deletion, holds by that lock alone.

use comptoir_journal::testing::TheseIds;
use comptoir_kernel::Name;
use futures_util::future::join_all;
use uuid::Uuid;

use super::recipes::{failed, find, harness, listed, recipe_id};
use super::{
    RecipesHarness, an_actor, example_id, in_a_unit, read, read_in_a_unit, tried_in_a_unit,
};
use crate::testing::{CategoryBuilder, a_category, a_recipe};
use crate::{
    Category, CategoryAddition, CategoryColour, CategoryIcon, CategoryId, CategoryReading,
    CategoryReplacement, CategoryRepository, CreateCategoryPorts, CreateCategoryRequest,
    MoveCategoryPorts, MoveCategoryRequest, RecipeRepository, create_category, move_category,
};

const NAMES: [&str; 5] = [
    "Tartes exemple",
    "Bases exemple",
    "Biscuits exemple",
    "Choux exemple",
    "Entremets exemple",
];

pub(super) fn category_id(case: u32, number: u32) -> CategoryId {
    example_id('c', case, number).into()
}

/// The category of a case of the given number, "Tartes exemple <case>" for the first, "Bases
/// exemple <case>" for the second and so on, at the place of its number.
pub(super) fn category(case: u32, number: u32) -> CategoryBuilder {
    let index = usize::try_from(number - 1).unwrap_or(usize::MAX);
    let name = NAMES.get(index).copied().unwrap_or("Glaces exemple");
    a_category()
        .with_id(category_id(case, number))
        .named(&format!("{name} {case}"))
        .at(i64::from(number))
}

/// Keeps the first `count` categories of a case, and gives them as kept, in their order.
pub(super) async fn categories_of<H: RecipesHarness>(
    harness: &H,
    case: u32,
    count: u32,
) -> Vec<Category> {
    let kept: Vec<Category> = (1..=count)
        .map(|number| category(case, number).build())
        .collect();
    in_a_unit(harness, async |stores: &mut H::Stores| {
        for one in &kept {
            stores.add_category(one).await?;
        }
        Ok(())
    })
    .await;
    kept
}

/// Every category, in its order, read outside any unit.
pub(super) async fn in_order<H: RecipesHarness>(harness: &H) -> Vec<Category> {
    read(harness.unit().list_categories().await, "the categories")
}

/// The identifiers of every category, in its order.
pub(super) async fn order_of<H: RecipesHarness>(harness: &H) -> Vec<CategoryId> {
    in_order(harness).await.iter().map(Category::id).collect()
}

/// The places of every category, in its order.
pub(super) async fn places_of<H: RecipesHarness>(harness: &H) -> Vec<i64> {
    in_order(harness)
        .await
        .iter()
        .map(Category::position)
        .collect()
}

fn name(text: &str) -> Name {
    a_category().named(text).build().name().clone()
}

/// CPT-07.4 AC1: keeps a category with its name, its colour, its icon and its place, lists it
/// last, finds it by its name in another letter case, and reads it for a change and kept from
/// deletion.
pub async fn keeps_a_category_lists_it_last_finds_it_by_its_name_and_reads_it_through_the_unit<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let tarts = categories_of(&harness, 1, 1).await.remove(0);

    assert_eq!(tarts.position(), 1);
    assert_eq!(in_order(&harness).await.last(), Some(&tarts));
    let named = harness
        .unit()
        .find_category_by_name(&name("TARTES exemple 1"))
        .await;
    assert_eq!(read(named, "the category by its name"), Some(tarts.clone()));
    let read_through = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.find_category_for_change(category_id(1, 1)).await?,
            stores
                .find_category_kept_from_deletion(category_id(1, 1))
                .await?,
            stores.find_category_for_change(category_id(1, 9)).await?,
        ])
    })
    .await;
    assert_eq!(
        read_through,
        [Some(tarts.clone()), Some(tarts.clone()), None]
    );
    assert_eq!(
        (tarts.name().value(), tarts.colour(), tarts.icon()),
        (
            "Tartes exemple 1",
            CategoryColour::Gold,
            CategoryIcon::CITRUS
        )
    );
}

/// CPT-07.4 AC1 and CPT-25.8 AC1: keeps a category of every colour and of icons of the catalogue
/// and `layers`, read back as kept.
pub async fn keeps_a_category_of_every_colour_and_of_every_icon_read_back_as_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let colours = CategoryColour::ALL.iter().cycle();
    // The icons it could take before the catalogue, then two more of the catalogue.
    let icons: Vec<CategoryIcon> = [
        "layers",
        "cake-slice",
        "cookie",
        "citrus",
        "croissant",
        "candy",
        "egg",
        "milk",
        "tartelette",
        "macaron",
    ]
    .into_iter()
    .map(|name| CategoryIcon::of(name).expect("an icon a category can take"))
    .collect();
    let of_every: Vec<Category> = (1..)
        .zip(icons.iter().zip(colours))
        .map(|(number, (&icon, &colour))| {
            a_category()
                .with_id(category_id(2, number))
                .named(&format!("Catégorie exemple 2 {}", icon.name()))
                .coloured(colour)
                .showing(icon)
                .at(i64::from(number))
                .build()
        })
        .collect();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &of_every {
            stores.add_category(one).await?;
        }
        Ok(())
    })
    .await;

    assert_eq!(in_order(&harness).await, of_every);
}

/// CPT-07.4 AC1: refuses a second category under a name in another letter case, and renaming one
/// to the name of another, as values; says so of a category no one has.
pub async fn refuses_a_name_in_another_letter_case_as_values_and_says_unknown_of_none<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let kept = categories_of(&harness, 3, 2).await;
    let same_name = a_category()
        .with_id(category_id(3, 9))
        .named("tartes EXEMPLE 3")
        .at(3)
        .build();
    let renamed = a_category()
        .with_id(category_id(3, 2))
        .named("TARTES exemple 3")
        .at(2)
        .build();
    let nobody = a_category()
        .with_id(category_id(3, 8))
        .named("Flans exemple 3")
        .build();

    let written = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_category(&same_name).await?,
            stores.replace_category(&renamed).await?,
            stores.replace_category(&nobody).await?,
        ))
    })
    .await;

    assert_eq!(
        written,
        (
            CategoryAddition::NameAlreadyUsed,
            CategoryReplacement::NameAlreadyUsed,
            CategoryReplacement::UnknownCategory,
        )
    );
    assert_eq!(in_order(&harness).await, kept);
}

/// Writes the name, the colour and the icon a replacement gives, and keeps the place, whatever
/// place it gives.
pub async fn writes_the_name_the_colour_and_the_icon_a_replacement_gives_and_keeps_the_place<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 4, 2).await;
    let replacement = a_category()
        .with_id(category_id(4, 2))
        .named("Bases et crèmes exemple 4")
        .coloured(CategoryColour::Copper)
        .showing(CategoryIcon::EGG);

    let written = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores
            .replace_category(&replacement.clone().at(1).build())
            .await
    })
    .await;

    assert_eq!(written, CategoryReplacement::Replaced);
    let kept = in_order(&harness).await;
    assert_eq!(kept.get(1), Some(&replacement.at(2).build()));
}

/// CPT-07.4 AC4: keeps the places of several categories at once, the third first, though two would
/// meet at one place halfway, and fails the unit, which keeps nothing, for a category no one has,
/// alone or given with a kept one, which keeps its place.
pub async fn keeps_the_places_of_several_categories_at_once_and_fails_for_one_not_kept<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 5, 3).await;
    let moved = [
        category(5, 3).at(1).build(),
        category(5, 1).at(2).build(),
        category(5, 2).at(3).build(),
    ];

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.reposition_categories(&moved).await
    })
    .await;
    let with_an_unknown = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let unknown = a_category().with_id(category_id(5, 9)).at(1).build();
        stores.reposition_categories(&[unknown]).await
    })
    .await;

    let mixed = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let kept = category(5, 3).at(1).build();
        let unknown = a_category().with_id(category_id(5, 9)).at(4).build();
        stores.reposition_categories(&[kept, unknown]).await
    })
    .await;

    failed(with_an_unknown, "a category no one has");
    failed(mixed, "a category kept with one no one has");
    assert_eq!(in_order(&harness).await, moved);
    assert_eq!(places_of(&harness).await, [1, 2, 3]);
}

/// Refuses to keep two categories at one place, and keeps nothing of the unit.
pub async fn refuses_to_keep_two_categories_at_one_place_and_keeps_nothing_of_the_unit<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let kept = categories_of(&harness, 6, 2).await;

    let keeping = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let at_the_first = category(6, 2).at(1).build();
        stores.reposition_categories(&[at_the_first]).await
    })
    .await;

    failed(keeping, "two categories at one place");
    assert_eq!(in_order(&harness).await, kept);
}

/// CPT-07.4 AC2: keeps a recipe in a category, lists and reads it with that category, writes it
/// with a new name, which keeps the category, and takes it out.
pub async fn keeps_a_recipe_in_a_category_reads_it_with_it_renames_it_and_takes_it_out<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 7, 2).await;
    let bases = category_id(7, 2);
    let cream = a_recipe().with_id(recipe_id(7, 1)).named("Crème exemple 7");

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&cream.clone().build()).await?;
        let in_bases = cream.clone().in_category(bases).build();
        stores.replace_recipe(&in_bases).await
    })
    .await;
    let listed_in = listed(&harness).await;
    let listed_in = listed_in.iter().find(|one| one.id == recipe_id(7, 1));
    let read_in = find(&harness, recipe_id(7, 1)).await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        let renamed = cream.clone().named("Crème exemple 7 au citron");
        stores
            .replace_recipe(&renamed.in_category(bases).build())
            .await
    })
    .await;
    let renamed = find(&harness, recipe_id(7, 1)).await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_recipe(&cream.clone().build()).await
    })
    .await;
    let taken_out = find(&harness, recipe_id(7, 1)).await;

    assert_eq!(listed_in.and_then(|one| one.category_id), Some(bases));
    assert_eq!(read_in.and_then(|one| one.category_id()), Some(bases));
    let renamed = renamed.map(|one| (one.name().value().to_string(), one.category_id()));
    assert_eq!(
        renamed,
        Some(("Crème exemple 7 au citron".to_string(), Some(bases)))
    );
    assert_eq!(taken_out.map(|one| one.category_id()), Some(None));
}

/// Refuses to keep a recipe in a category no one has, added or replaced, and keeps nothing of the
/// unit.
pub async fn refuses_to_keep_a_recipe_in_a_category_no_one_has_and_keeps_nothing_of_the_unit<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let tart = a_recipe().with_id(recipe_id(8, 1)).named("Tarte exemple 8");
    let nowhere = category_id(8, 9);

    let replaced = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_recipe(&tart.clone().build()).await?;
        let in_nowhere = tart.clone().in_category(nowhere).build();
        stores.replace_recipe(&in_nowhere).await
    })
    .await;
    let added = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let in_nowhere = tart.clone().in_category(nowhere).build();
        stores.add_recipe(&in_nowhere).await
    })
    .await;

    failed(replaced, "a recipe replaced in a category no one has");
    failed(added, "a recipe added in a category no one has");
    assert_eq!(find(&harness, recipe_id(8, 1)).await, None);
}

/// CPT-07.4 AC4, at the same time: applies two moves one after the other, the third category moved
/// first and the first moved last, which end in one order whichever is applied first, the places
/// following each other without a hole.
pub async fn applies_two_moves_of_the_order_one_after_the_other_without_a_hole<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 10, 3).await;
    let moving = |number: u32, position: i64| {
        let ports = MoveCategoryPorts {
            writes: harness.unit(),
        };
        let request = MoveCategoryRequest {
            id: category_id(10, number),
            position,
            actor: an_actor(),
        };
        move_category(ports, request)
    };

    let moves = join_all([moving(3, 1), moving(1, 3)]).await;

    for one in moves {
        let moved = read(one, "the move");
        assert!(moved.is_ok(), "a move was refused: {moved:?}");
    }
    let expected: Vec<CategoryId> = [3, 2, 1].map(|number| category_id(10, number)).to_vec();
    assert_eq!(order_of(&harness).await, expected);
    assert_eq!(places_of(&harness).await, [1, 2, 3]);
}

/// CPT-07.4 AC1, at the same time: applies two creations one after the other, each kept last, at a
/// place of its own.
pub async fn applies_two_creations_one_after_the_other_each_last_at_a_place_of_its_own<
    H: RecipesHarness,
>() {
    let harness = harness::<H>().await;
    let ids = TheseIds::new([1, 2].map(|number| Uuid::from(category_id(11, number))));
    let creating = |name: &str, colour: CategoryColour, icon: CategoryIcon| {
        let ports = CreateCategoryPorts {
            categories: harness.unit(),
            writes: harness.unit(),
            ids: &ids,
        };
        let request = CreateCategoryRequest {
            name: name.to_string(),
            colour: colour.name().to_string(),
            icon: icon.name().to_string(),
            actor: an_actor(),
        };
        create_category(ports, request)
    };

    let creations = join_all([
        creating(
            "Tartes exemple 11",
            CategoryColour::Gold,
            CategoryIcon::CITRUS,
        ),
        creating(
            "Bases exemple 11",
            CategoryColour::Lavender,
            CategoryIcon::LAYERS,
        ),
    ])
    .await;

    let mut places: Vec<i64> = creations
        .into_iter()
        .map(|one| match read(one, "the creation") {
            Ok(created) => created.position(),
            Err(refusal) => panic!("a creation was refused: {}", refusal.message),
        })
        .collect();
    places.sort_unstable();
    assert_eq!(places, [1, 2]);
    assert_eq!(places_of(&harness).await, [1, 2]);
}

/// CPT-16.7: tells the recipes in a category, in the order of their names, removes a category no
/// recipe is in, and fails the unit, which keeps nothing, for a category a recipe is in or no one
/// has.
pub async fn tells_the_recipes_in_a_category_and_removes_one_no_recipe_is_in<H: RecipesHarness>() {
    let harness = harness::<H>().await;
    categories_of(&harness, 12, 3).await;
    let in_the_second = [
        a_recipe()
            .with_id(recipe_id(12, 1))
            .named("Tarte exemple 12"),
        a_recipe()
            .with_id(recipe_id(12, 2))
            .named("Crème exemple 12"),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &in_the_second {
            let built = one.clone().in_category(category_id(12, 2)).build();
            stores.add_recipe(&built).await?;
        }
        Ok(())
    })
    .await;

    let told = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        let first = stores
            .recipes_in_category_for_change(category_id(12, 1))
            .await?;
        let second = stores
            .recipes_in_category_for_change(category_id(12, 2))
            .await?;
        Ok((first, second))
    })
    .await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_category(category_id(12, 1)).await?;
        let closer = [category(12, 2).at(1).build(), category(12, 3).at(2).build()];
        stores.reposition_categories(&closer).await
    })
    .await;
    let in_use = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_category(category_id(12, 2)).await
    })
    .await;
    let unknown = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_category(category_id(12, 9)).await
    })
    .await;

    let names: Vec<String> = told.1.iter().map(|named| named.name.clone()).collect();
    assert_eq!(told.0, Vec::new());
    assert_eq!(names, ["Crème exemple 12", "Tarte exemple 12"]);
    failed(in_use, "a category a recipe is in");
    failed(unknown, "a category no one has");
    assert_eq!(
        order_of(&harness).await,
        [category_id(12, 2), category_id(12, 3)]
    );
    assert_eq!(places_of(&harness).await, [1, 2]);
}

/// The tests of every case of this suite for a harness: `categories_contract!(Harness, #[test]
/// with at_once)` or `categories_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! categories_contract {
    ($($form:tt)*) => {
        $crate::__recipes_contract_tests!(categories; [$($form)*];
            keeps_a_category_lists_it_last_finds_it_by_its_name_and_reads_it_through_the_unit,
            keeps_a_category_of_every_colour_and_of_every_icon_read_back_as_kept,
            refuses_a_name_in_another_letter_case_as_values_and_says_unknown_of_none,
            writes_the_name_the_colour_and_the_icon_a_replacement_gives_and_keeps_the_place,
            keeps_the_places_of_several_categories_at_once_and_fails_for_one_not_kept,
            refuses_to_keep_two_categories_at_one_place_and_keeps_nothing_of_the_unit,
            keeps_a_recipe_in_a_category_reads_it_with_it_renames_it_and_takes_it_out,
            refuses_to_keep_a_recipe_in_a_category_no_one_has_and_keeps_nothing_of_the_unit,
            applies_two_moves_of_the_order_one_after_the_other_without_a_hole,
            applies_two_creations_one_after_the_other_each_last_at_a_place_of_its_own,
            tells_the_recipes_in_a_category_and_removes_one_no_recipe_is_in,
        );
    };
}
