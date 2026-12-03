//! The operations of the categories of recipes: list them, create, change and move one, and list
//! the recipes by category, each answering the JSON of the route of the TypeScript server it
//! replaced (removed in CPT-07.27) and its refusals as the typed error, with the code of the route
//! as its kind. A recipe is put in a category, or taken out of it, by `change_recipe_inner`.

use std::fmt::Display;

use comptoir_recipes::{
    self as recipes, CategoryField, ChangeCategoryOutcome, ChangeCategoryPorts,
    ChangeCategoryRequest, CreateCategoryOutcome, CreateCategoryPorts, CreateCategoryRequest,
    ListRecipesByCategoryPorts, MoveCategoryOutcome, MoveCategoryPorts, MoveCategoryRequest,
    change_category, create_category, list_categories, list_recipes_by_category, move_category,
};
use uuid::Uuid;

use super::input::{LONGEST_NAME_READ, from_the_first, name_refused, typed_bounded};
use super::recipes::{failed, listed_recipe_of};
use crate::contract::{
    Categories, Category, CategoryChange, CategoryColour, CategoryCreation, CategoryIcon,
    CategoryMove, CategoryNameAlreadyUsed, CategoryWithRecipes, ErrorDto, Named, RecipesByCategory,
    sentence_of,
};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// Every category, in its order.
pub async fn list_categories_inner<U, I, R, S, E>(
    ports: &RecipesPorts<'_, U, I, R, S>,
) -> Result<Categories, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    let listed = list_categories(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    Ok(Categories {
        categories: listed.iter().map(category_of).collect(),
    })
}

/// Every recipe under its category: the categories in their order, each with its recipes sorted by
/// their names, then the recipes in no category.
pub async fn list_recipes_by_category_inner<U, I, R, S, E>(
    ports: &RecipesPorts<'_, U, I, R, S>,
) -> Result<RecipesByCategory, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    let listed = list_recipes_by_category(ListRecipesByCategoryPorts {
        recipes: ports.unit,
        categories: ports.unit,
    })
    .await
    .map_err(ErrorDto::database)?;
    Ok(RecipesByCategory {
        categories: listed
            .categories
            .iter()
            .map(|listed| {
                let Category {
                    id,
                    name,
                    colour,
                    icon,
                } = category_of(&listed.category);
                CategoryWithRecipes {
                    id,
                    name,
                    colour,
                    icon,
                    recipes: listed.recipes.iter().map(listed_recipe_of).collect(),
                }
            })
            .collect(),
        without_category: listed
            .without_category
            .iter()
            .map(listed_recipe_of)
            .collect(),
    })
}

/// Creates a category, last of the order, its creation journaled with the actor of the ports.
pub async fn create_category_inner<U, I, R, S, E>(
    ports: &RecipesPorts<'_, U, I, R, S>,
    creation: CategoryCreation,
) -> Result<Category, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    typed_bounded("name", &creation.name, LONGEST_NAME_READ)?;
    let typed_name = creation.name.clone();
    let request = CreateCategoryRequest {
        name: creation.name,
        colour: colour_in_recipes(creation.colour).name().to_string(),
        icon: icon_in_recipes(creation.icon).name().to_string(),
        actor: ports.actor.clone(),
    };
    let create_ports = CreateCategoryPorts {
        categories: ports.unit,
        writes: ports.unit,
        ids: ports.ids,
    };
    let created = create_category(create_ports, request)
        .await
        .map_err(failed)?;
    let category = created.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            CreateCategoryOutcome::InvalidName => name_refused("name", &typed_name, message),
            CreateCategoryOutcome::InvalidColour => invalid(CategoryField::Colour, message),
            CreateCategoryOutcome::InvalidIcon => invalid(CategoryField::Icon, message),
            CreateCategoryOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing.as_deref())
            }
        }
    })?;
    Ok(category_of(&category))
}

/// Changes the fields the change gives of the category that has the identifier, each change
/// journaled with the actor of the ports; its place stays.
pub async fn change_category_inner<U, I, R, S, E>(
    ports: &RecipesPorts<'_, U, I, R, S>,
    id: Uuid,
    change: CategoryChange,
) -> Result<Category, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    if let Some(name) = &change.name {
        typed_bounded("name", name, LONGEST_NAME_READ)?;
    }
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeCategoryRequest {
        id: id.into(),
        change: recipes::CategoryChange {
            name: change.name,
            colour: change
                .colour
                .map(|colour| colour_in_recipes(colour).name().to_string()),
            icon: change
                .icon
                .map(|icon| icon_in_recipes(icon).name().to_string()),
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeCategoryPorts {
        categories: ports.unit,
        writes: ports.unit,
    };
    let changed = change_category(change_ports, request)
        .await
        .map_err(failed)?;
    let changing = changed.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            ChangeCategoryOutcome::InvalidName => name_refused("name", &typed_name, message),
            ChangeCategoryOutcome::InvalidColour => invalid(CategoryField::Colour, message),
            ChangeCategoryOutcome::InvalidIcon => invalid(CategoryField::Icon, message),
            ChangeCategoryOutcome::NameAlreadyUsed { existing } => {
                name_already_used(message, existing.as_deref())
            }
            ChangeCategoryOutcome::UnknownCategory => ErrorDto::UnknownCategory {
                message: sentence_of(message),
            },
        }
    })?;
    Ok(category_of(&changing.category))
}

/// Moves the category that has the identifier to a place of the order, the place before and after
/// of every category whose place changed journaled with the actor of the ports, and answers every
/// category in the new order.
pub async fn move_category_inner<U, I, R, S, E>(
    ports: &RecipesPorts<'_, U, I, R, S>,
    id: Uuid,
    movement: CategoryMove,
) -> Result<Categories, ErrorDto>
where
    U: RecipesUnit<E>,
    E: Display,
{
    from_the_first("position", movement.position)?;
    let request = MoveCategoryRequest {
        id: id.into(),
        position: i64::from(movement.position),
        actor: ports.actor.clone(),
    };
    let moved = move_category(MoveCategoryPorts { writes: ports.unit }, request)
        .await
        .map_err(failed)?;
    let categories = moved.map_err(|refusal| {
        let message = &refusal.message;
        match refusal.outcome {
            MoveCategoryOutcome::InvalidPosition => invalid(CategoryField::Position, message),
            MoveCategoryOutcome::UnknownCategory => ErrorDto::UnknownCategory {
                message: sentence_of(message),
            },
        }
    })?;
    Ok(Categories {
        categories: categories.iter().map(category_of).collect(),
    })
}

fn invalid(field: CategoryField, message: &str) -> ErrorDto {
    let field = match field {
        CategoryField::Name => "name",
        CategoryField::Colour => "colour",
        CategoryField::Icon => "icon",
        CategoryField::Position => "position",
    };
    ErrorDto::invalid_input(field, message)
}

fn name_already_used(message: &str, existing: Option<&recipes::Category>) -> ErrorDto {
    ErrorDto::CategoryNameAlreadyUsed {
        message: sentence_of(message),
        data: CategoryNameAlreadyUsed {
            category: existing.map(|category| Named {
                id: category.id().to_string(),
                name: category.name().value().to_string(),
            }),
        },
    }
}

/// A category as the routes answered it, without its place: the order of a list is its order.
pub(super) fn category_of(category: &recipes::Category) -> Category {
    Category {
        id: category.id().to_string(),
        name: category.name().value().to_string(),
        colour: colour_on_the_wire(category.colour()),
        icon: icon_on_the_wire(category.icon()),
    }
}

// The colours and the icons cross as enums of their names, so that the bindings type them as their
// sets; Recipes takes them by name and owns their sets. Each is mapped to the domain's enum, and back,
// by an exhaustive `match`, so that a colour or an icon added on either side fails the build.
fn colour_in_recipes(colour: CategoryColour) -> recipes::CategoryColour {
    match colour {
        CategoryColour::Amber => recipes::CategoryColour::Amber,
        CategoryColour::Gold => recipes::CategoryColour::Gold,
        CategoryColour::Copper => recipes::CategoryColour::Copper,
        CategoryColour::Rose => recipes::CategoryColour::Rose,
        CategoryColour::Lavender => recipes::CategoryColour::Lavender,
    }
}

fn colour_on_the_wire(colour: recipes::CategoryColour) -> CategoryColour {
    match colour {
        recipes::CategoryColour::Amber => CategoryColour::Amber,
        recipes::CategoryColour::Gold => CategoryColour::Gold,
        recipes::CategoryColour::Copper => CategoryColour::Copper,
        recipes::CategoryColour::Rose => CategoryColour::Rose,
        recipes::CategoryColour::Lavender => CategoryColour::Lavender,
    }
}

fn icon_in_recipes(icon: CategoryIcon) -> recipes::CategoryIcon {
    match icon {
        CategoryIcon::CakeSlice => recipes::CategoryIcon::CakeSlice,
        CategoryIcon::Cookie => recipes::CategoryIcon::Cookie,
        CategoryIcon::Citrus => recipes::CategoryIcon::Citrus,
        CategoryIcon::Croissant => recipes::CategoryIcon::Croissant,
        CategoryIcon::Layers => recipes::CategoryIcon::Layers,
        CategoryIcon::Candy => recipes::CategoryIcon::Candy,
        CategoryIcon::Egg => recipes::CategoryIcon::Egg,
        CategoryIcon::Milk => recipes::CategoryIcon::Milk,
    }
}

fn icon_on_the_wire(icon: recipes::CategoryIcon) -> CategoryIcon {
    match icon {
        recipes::CategoryIcon::CakeSlice => CategoryIcon::CakeSlice,
        recipes::CategoryIcon::Cookie => CategoryIcon::Cookie,
        recipes::CategoryIcon::Citrus => CategoryIcon::Citrus,
        recipes::CategoryIcon::Croissant => CategoryIcon::Croissant,
        recipes::CategoryIcon::Layers => CategoryIcon::Layers,
        recipes::CategoryIcon::Candy => CategoryIcon::Candy,
        recipes::CategoryIcon::Egg => CategoryIcon::Egg,
        recipes::CategoryIcon::Milk => CategoryIcon::Milk,
    }
}

/// The Tauri commands of the categories, each its operation on the Recipes of the application, the
/// actor of each write the one Recipes is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        Categories, Category, CategoryChange, CategoryCreation, CategoryMove, ErrorDto,
    };
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// Every category, in its order.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_categories(
        recipes: State<'_, RecipesOfTheStation>,
    ) -> Result<Categories, ErrorDto> {
        super::list_categories_inner(&recipes.ports()).await
    }

    /// Creates a category, last of the order.
    #[tauri::command]
    #[specta::specta]
    pub async fn create_category(
        recipes: State<'_, RecipesOfTheStation>,
        creation: CategoryCreation,
    ) -> Result<Category, ErrorDto> {
        super::create_category_inner(&recipes.ports(), creation).await
    }

    /// Changes the fields given of a category.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_category(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
        change: CategoryChange,
    ) -> Result<Category, ErrorDto> {
        super::change_category_inner(&recipes.ports(), id, change).await
    }

    /// Moves a category to a place of the order, and answers every category in the new order.
    #[tauri::command]
    #[specta::specta]
    pub async fn move_category(
        recipes: State<'_, RecipesOfTheStation>,
        id: Uuid,
        movement: CategoryMove,
    ) -> Result<Categories, ErrorDto> {
        super::move_category_inner(&recipes.ports(), id, movement).await
    }
}
