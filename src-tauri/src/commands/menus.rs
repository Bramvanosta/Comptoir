//! The menus the window drives: the items of the menu bar the screen shown says apply, and the
//! native menus of a right click on a recipe card and on a component of a recipe. The choice of an
//! item comes back to the window as the event `menu::MENU_ITEM_EVENT`.

use crate::contract::{ComponentMenu, ErrorDto, RecipeCardMenu, ScreenAction};
use crate::menu::{
    Entry, component_menu, menu_items_checked, menu_items_enabled, recipe_card_menu,
};

/// The items of the bar the screen shown changes, by their ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemsShown {
    /// Each item that waits for a screen, enabled when it is among the actions the screen shown
    /// says apply, greyed otherwise.
    pub enabled: Vec<(String, bool)>,
    /// Each item a screen checks, checked when the screen shown says it, unchecked otherwise.
    pub checked: Vec<(String, bool)>,
}

/// The items of the bar the screen shown greys, enables, checks or unchecks, from the actions it
/// says apply.
pub fn enable_menu_items_inner(applying: Vec<ScreenAction>) -> Result<MenuItemsShown, ErrorDto> {
    Ok(MenuItemsShown {
        enabled: menu_items_enabled(&applying),
        checked: menu_items_checked(&applying),
    })
}

/// The menu of a right click on a recipe card, with the categories it offers.
pub fn open_recipe_card_menu_inner(menu: &RecipeCardMenu) -> Result<Vec<Entry>, ErrorDto> {
    Ok(recipe_card_menu(menu))
}

/// The menu of a right click on a component of a recipe, "Sur demande, hors coût" checked while it
/// is on demand.
pub fn open_component_menu_inner(menu: &ComponentMenu) -> Result<Vec<Entry>, ErrorDto> {
    Ok(component_menu(menu))
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::{AppHandle, Manager, Window};

    use crate::contract::{ComponentMenu, ErrorDto, RecipeCardMenu, ScreenAction};

    /// Greys the items of the bar that do not apply to the screen shown and enables those that do,
    /// and checks those the screen says are checked. A menu Tauri could not change is only logged:
    /// the screen has nothing to say of it.
    #[tauri::command]
    #[specta::specta]
    pub async fn enable_menu_items(
        app: AppHandle,
        applying: Vec<ScreenAction>,
    ) -> Result<(), ErrorDto> {
        let shown = super::enable_menu_items_inner(applying)?;
        if let Err(error) = crate::desktop::enable_menu_items(&app, &shown) {
            eprintln!("comptoir: the items of the menu bar were not changed: {error}");
        }
        Ok(())
    }

    /// Shows the menu of a recipe card under the pointer. Answers once it is shown; the item
    /// chosen, if any, comes back as the event of the menus. A menu Tauri could not show is only
    /// logged.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_recipe_card_menu(
        window: Window,
        menu: RecipeCardMenu,
    ) -> Result<(), ErrorDto> {
        let entries = super::open_recipe_card_menu_inner(&menu)?;
        let shown = crate::desktop::context_menu(window.app_handle(), &entries)
            .and_then(|native| window.popup_menu(&native));
        if let Err(error) = shown {
            eprintln!("comptoir: the menu of a recipe card was not shown: {error}");
        }
        Ok(())
    }

    /// Shows the menu of a component of a recipe under the pointer. Answers once it is shown; the
    /// item chosen, if any, comes back as the event of the menus. A menu Tauri could not show is
    /// only logged.
    #[tauri::command]
    #[specta::specta]
    pub async fn open_component_menu(window: Window, menu: ComponentMenu) -> Result<(), ErrorDto> {
        let entries = super::open_component_menu_inner(&menu)?;
        let shown = crate::desktop::context_menu(window.app_handle(), &entries)
            .and_then(|native| window.popup_menu(&native));
        if let Err(error) = shown {
            eprintln!("comptoir: the menu of a component was not shown: {error}");
        }
        Ok(())
    }
}
