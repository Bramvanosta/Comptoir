//! The menu bar of the application, in French, described as data: its submenus and their items,
//! each with a title and an id, outside the feature `desktop` so that `tests/menu.rs` reads it
//! without a window. The desktop shell (`desktop.rs`) builds the native menu from it, a native
//! item of the system keeping its behaviour and its shortcut, and finds the export and the import
//! by their ids.

use crate::PRODUCT_NAME;
use crate::export::{EXPORT_MENU_ITEM, EXPORT_MENU_LABEL};
use crate::import::{IMPORT_MENU_ITEM, IMPORT_MENU_LABEL};

/// The id of the application's menu, the first of the bar, titled with the product name.
pub const APPLICATION_SUBMENU: &str = "application";

/// The id of Fichier.
pub const FILES_SUBMENU: &str = "files";

/// The id of Édition.
pub const EDITION_SUBMENU: &str = "edition";

/// The id of Présentation.
pub const VIEW_SUBMENU: &str = "view";

/// The id of Fenêtre: Tauri's id of the window menu (`tauri::menu::WINDOW_SUBMENU_ID`), which
/// makes it the menu of the windows of macOS.
pub const WINDOW_SUBMENU: &str = "__tauri_window_menu__";

/// The id of Aide: Tauri's id of the help menu (`tauri::menu::HELP_SUBMENU_ID`), which makes it
/// the help menu of macOS.
pub const HELP_SUBMENU: &str = "__tauri_help_menu__";

/// An item the system provides, with its behaviour and its usual shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeItem {
    About,
    Hide,
    HideOthers,
    ShowAll,
    Quit,
    CloseWindow,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Fullscreen,
    Minimize,
    Zoom,
}

impl NativeItem {
    /// The id of the item in the description. Tauri gives the native item an id of its own, which
    /// no caller chooses; nothing finds a native item by its id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Hide => "hide",
            Self::HideOthers => "hide-others",
            Self::ShowAll => "show-all",
            Self::Quit => "quit",
            Self::CloseWindow => "close-window",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Cut => "cut",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::SelectAll => "select-all",
            Self::Fullscreen => "fullscreen",
            Self::Minimize => "minimize",
            Self::Zoom => "zoom",
        }
    }
}

/// What an item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behaviour {
    /// The item of the system.
    Native(NativeItem),
    /// The application's own item, whose choice the shell receives as an event carrying its id.
    Own,
}

/// An item of a submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    pub title: String,
    pub behaviour: Behaviour,
    /// The shortcut of an item of the application's own, in Tauri's writing (`CmdOrCtrl+,`); a
    /// native item keeps the system's.
    pub shortcut: Option<&'static str>,
}

/// The id of "Réglages…" in the menu of the application.
pub const SETTINGS_MENU_ITEM: &str = "settings";

/// The event the window is sent when "Réglages…" is chosen: the interface opens the Réglages.
pub const OPEN_SETTINGS_EVENT: &str = "comptoir:open-settings";

/// The id of "Nouvelle recette" in Fichier.
pub const NEW_RECIPE_MENU_ITEM: &str = "new-recipe";

/// The event the window is sent when "Nouvelle recette" is chosen: the list of recipes opens with
/// the creation of a recipe.
pub const NEW_RECIPE_EVENT: &str = "comptoir:new-recipe";

/// The id of "Nouvelle recette depuis une photo…" in Fichier (CPT-24.8).
pub const RECIPE_FROM_A_PHOTO_MENU_ITEM: &str = "recipe-from-a-photo";

/// The event the window is sent when "Nouvelle recette depuis une photo…" is chosen: the screen of
/// the photo opens.
pub const RECIPE_FROM_A_PHOTO_EVENT: &str = "comptoir:recipe-from-a-photo";

/// The items of the application whose choice the window is sent as an event, with that event.
pub const WINDOW_EVENTS: [(&str, &str); 3] = [
    (SETTINGS_MENU_ITEM, OPEN_SETTINGS_EVENT),
    (NEW_RECIPE_MENU_ITEM, NEW_RECIPE_EVENT),
    (RECIPE_FROM_A_PHOTO_MENU_ITEM, RECIPE_FROM_A_PHOTO_EVENT),
];

/// What a submenu holds, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Item(Item),
    Separator,
}

/// A submenu of the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submenu {
    pub id: &'static str,
    pub title: String,
    pub entries: Vec<Entry>,
}

impl Submenu {
    /// Its items, without the separators.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item),
            Entry::Separator => None,
        })
    }
}

/// The menu bar: the application's menu, Fichier, Édition, Présentation, Fenêtre and Aide.
pub fn menu_bar() -> Vec<Submenu> {
    vec![
        submenu(
            APPLICATION_SUBMENU,
            PRODUCT_NAME,
            vec![
                native(NativeItem::About, &format!("À propos de {PRODUCT_NAME}")),
                Entry::Separator,
                Entry::Item(Item {
                    id: SETTINGS_MENU_ITEM,
                    title: "Réglages…".to_string(),
                    behaviour: Behaviour::Own,
                    shortcut: Some("CmdOrCtrl+,"),
                }),
                Entry::Separator,
                native(NativeItem::Hide, &format!("Masquer {PRODUCT_NAME}")),
                native(NativeItem::HideOthers, "Masquer les autres"),
                native(NativeItem::ShowAll, "Tout afficher"),
                Entry::Separator,
                native(NativeItem::Quit, &format!("Quitter {PRODUCT_NAME}")),
            ],
        ),
        submenu(
            FILES_SUBMENU,
            "Fichier",
            vec![
                Entry::Item(Item {
                    id: NEW_RECIPE_MENU_ITEM,
                    title: "Nouvelle recette".to_string(),
                    behaviour: Behaviour::Own,
                    shortcut: Some("CmdOrCtrl+N"),
                }),
                Entry::Item(Item {
                    id: RECIPE_FROM_A_PHOTO_MENU_ITEM,
                    title: "Nouvelle recette depuis une photo…".to_string(),
                    behaviour: Behaviour::Own,
                    shortcut: Some("Shift+CmdOrCtrl+N"),
                }),
                Entry::Separator,
                Entry::Item(Item {
                    id: EXPORT_MENU_ITEM,
                    title: EXPORT_MENU_LABEL.to_string(),
                    behaviour: Behaviour::Own,
                    shortcut: None,
                }),
                Entry::Item(Item {
                    id: IMPORT_MENU_ITEM,
                    title: IMPORT_MENU_LABEL.to_string(),
                    behaviour: Behaviour::Own,
                    shortcut: None,
                }),
                Entry::Separator,
                native(NativeItem::CloseWindow, "Fermer la fenêtre"),
            ],
        ),
        submenu(
            EDITION_SUBMENU,
            "Édition",
            vec![
                native(NativeItem::Undo, "Annuler"),
                native(NativeItem::Redo, "Rétablir"),
                Entry::Separator,
                native(NativeItem::Cut, "Couper"),
                native(NativeItem::Copy, "Copier"),
                native(NativeItem::Paste, "Coller"),
                native(NativeItem::SelectAll, "Tout sélectionner"),
            ],
        ),
        submenu(
            VIEW_SUBMENU,
            "Présentation",
            vec![native(NativeItem::Fullscreen, "Plein écran")],
        ),
        submenu(
            WINDOW_SUBMENU,
            "Fenêtre",
            vec![
                native(NativeItem::Minimize, "Réduire"),
                native(NativeItem::Zoom, "Zoom"),
            ],
        ),
        submenu(HELP_SUBMENU, "Aide", Vec::new()),
    ]
}

fn submenu(id: &'static str, title: &str, entries: Vec<Entry>) -> Submenu {
    Submenu {
        id,
        title: title.to_string(),
        entries,
    }
}

fn native(item: NativeItem, title: &str) -> Entry {
    Entry::Item(Item {
        id: item.id(),
        title: title.to_string(),
        behaviour: Behaviour::Native(item),
        shortcut: None,
    })
}
