//! The menus of the application, in French, described as data: the menu bar, its submenus and
//! their items, each with a title, an id, its shortcut and the screen it waits for, and the menu
//! of a right click on a recipe card; outside the feature `desktop`, so that `tests/menu.rs` reads
//! them without a window. The desktop shell (`desktop.rs`) builds the native menus from them, a
//! native item of the system keeping its behaviour and its shortcut, finds the export, the import
//! and Réglages by their ids, and sends the window the choice of every other item of its own.

use crate::PRODUCT_NAME;
use crate::contract::{ComponentMenu, RecipeCardMenu, ScreenAction};
use crate::export::{EXPORT_MENU_ITEM, EXPORT_MENU_LABEL};
use crate::import::{IMPORT_MENU_ITEM, IMPORT_MENU_LABEL};

/// The id of the application's menu, the first of the bar, titled with the product name.
pub const APPLICATION_SUBMENU: &str = "application";

/// The id of Fichier.
pub const FILES_SUBMENU: &str = "files";

/// The id of Recette.
pub const RECIPE_SUBMENU: &str = "recipe";

/// The id of Article.
pub const ARTICLE_SUBMENU: &str = "article";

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
    BringAllToFront,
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
            Self::BringAllToFront => "bring-all-to-front",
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
    /// An item of the application's own drawn with a check mark: what is chosen now.
    Checked,
    /// An item of the application's own that a check mark may come to, without one now: a choice
    /// that can be turned on.
    Unchecked,
}

/// An item of a submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub behaviour: Behaviour,
    /// The shortcut of an item of the application's own, in Tauri's writing (`CmdOrCtrl+,`); a
    /// native item keeps the system's.
    pub shortcut: Option<&'static str>,
    /// The action of a screen the item waits for: greyed until the screen shown says it applies.
    /// `None` for an item that always applies.
    pub applies_on: Option<ScreenAction>,
    /// The action of a screen that checks an item drawn with a check mark: checked while the
    /// screen shown says it, unchecked otherwise. `None` for an item whose mark nothing but its
    /// menu sets.
    pub checked_on: Option<ScreenAction>,
}

/// What a submenu holds, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Item(Item),
    Separator,
    Submenu(Submenu),
}

/// A submenu of the bar or of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submenu {
    pub id: &'static str,
    pub title: String,
    pub entries: Vec<Entry>,
}

impl Submenu {
    /// Its items, without the separators and the submenus it holds.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item),
            Entry::Separator | Entry::Submenu(_) => None,
        })
    }
}

/// The id of "Réglages" in the menu of the application, which opens the window Réglages or brings
/// it to the front.
pub const SETTINGS_MENU_ITEM: &str = "settings";
/// The id of "Rechercher les mises à jour" in the menu of the application, which reads the feed
/// now and opens the window of the notes of an update on its outcome.
pub const CHECK_FOR_UPDATES_MENU_ITEM: &str = "check-for-updates";
/// The id of "Nouvelle recette" in Fichier.
pub const NEW_RECIPE_MENU_ITEM: &str = "new-recipe";
/// The id of "Nouvel article" in Fichier.
pub const NEW_ARTICLE_MENU_ITEM: &str = "new-article";
/// The id of "Nouvelle recette depuis une photo" in Fichier (CPT-24.8).
pub const RECIPE_FROM_A_PHOTO_MENU_ITEM: &str = "recipe-from-a-photo";
/// The id of "Aller à" in Fichier.
pub const GO_TO_MENU_ITEM: &str = "go-to";
/// The id of "Imprimer la fiche technique" in Fichier.
pub const PRINT_SHEET_MENU_ITEM: &str = "print-sheet";
/// The id of "Ajouter un composant" in Recette.
pub const ADD_COMPONENT_MENU_ITEM: &str = "add-component";
/// The id of "Ajouter une étape" in Recette.
pub const ADD_STEP_MENU_ITEM: &str = "add-step";
/// The id of "Saisir un nouveau prix" in Article.
pub const ENTER_NEW_PRICE_MENU_ITEM: &str = "enter-new-price";
/// The id of "Dupliquer" in Édition.
pub const DUPLICATE_MENU_ITEM: &str = "duplicate";
/// The id of "Supprimer" in Édition.
pub const DELETE_MENU_ITEM: &str = "delete";
/// The id of "Rechercher" in Édition.
pub const SEARCH_MENU_ITEM: &str = "search";
/// The id of "Recettes" in Présentation.
pub const RECIPES_MENU_ITEM: &str = "recipes";
/// The id of "Achats" in Présentation.
pub const PURCHASING_MENU_ITEM: &str = "purchasing";
/// The id of "Rentabilité" in Présentation.
pub const PROFITABILITY_MENU_ITEM: &str = "profitability";
/// The id of "Activité" in Présentation.
pub const ACTIVITY_MENU_ITEM: &str = "activity";
/// The id of "Fiche technique ou édition" in Présentation.
pub const SHEET_OR_EDITING_MENU_ITEM: &str = "sheet-or-editing";
/// The id of "Étiquette" in Présentation, which opens the tab Étiquette of a recipe (CPT-26.9).
pub const LABEL_MENU_ITEM: &str = "label";
/// The id of the submenu "Marge sur le canal" in Présentation.
pub const CHANNEL_SUBMENU: &str = "channel-of-the-margins";
/// What the id of a channel under "Marge sur le canal" starts with, its identifier after it.
pub const CHANNEL_MENU_ITEM: &str = "channel:";

/// The event the window is sent when an item of the application's own is chosen, other than the
/// export and the import, which the shell runs itself: its `detail` is the id of the item, and the
/// interface does what the item says.
pub const MENU_ITEM_EVENT: &str = "comptoir:menu-item";

/// What the ids of the menu of a recipe card start with.
pub const RECIPE_CARD_ITEM: &str = "recipe-card:";
/// The id of "Ouvrir" in the menu of a recipe card.
pub const RECIPE_CARD_OPEN: &str = "recipe-card:open";
/// The id of "Fiche technique" in the menu of a recipe card.
pub const RECIPE_CARD_SHEET: &str = "recipe-card:sheet";
/// The id of "Dupliquer" in the menu of a recipe card.
pub const RECIPE_CARD_DUPLICATE: &str = "recipe-card:duplicate";
/// The id of "Imprimer la fiche" in the menu of a recipe card.
pub const RECIPE_CARD_PRINT: &str = "recipe-card:print";
/// The id of "Supprimer" in the menu of a recipe card.
pub const RECIPE_CARD_DELETE: &str = "recipe-card:delete";
/// What the id of a category under "Changer de catégorie" starts with, its identifier after it.
pub const RECIPE_CARD_CATEGORY: &str = "recipe-card:category:";
/// The id of the submenu "Changer de catégorie".
pub const RECIPE_CARD_CATEGORIES_SUBMENU: &str = "recipe-card-categories";

/// What the ids of the menu of a component of a recipe start with.
pub const COMPONENT_ITEM: &str = "component:";
/// The id of "Sur demande, hors coût" in the menu of a component.
pub const COMPONENT_ON_DEMAND: &str = "component:on-demand";

/// A channel offered under "Marge sur le canal", by its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelOffered {
    pub id: String,
    pub name: String,
}

/// What Présentation shows of the preferences of the station: the channels the core lists in their
/// order, and the one chosen, if any. The parts the figures count are chosen in Réglages alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presentation {
    pub channels: Vec<ChannelOffered>,
    pub chosen: Option<String>,
}

impl Presentation {
    /// Présentation as the shell builds it before the window read the preferences: no channel.
    pub fn at_first() -> Self {
        Self {
            channels: Vec::new(),
            chosen: None,
        }
    }
}

/// The items of Présentation that say the preferences of the station: "Marge sur le canal", the
/// channels with the one chosen checked, greyed while there is none.
pub fn presentation_entries(presentation: &Presentation) -> Vec<Entry> {
    let channels = presentation
        .channels
        .iter()
        .map(|channel| {
            let is_chosen = presentation.chosen.as_deref() == Some(channel.id.as_str());
            Entry::Item(Item {
                id: format!("{CHANNEL_MENU_ITEM}{}", channel.id),
                title: channel.name.clone(),
                behaviour: if is_chosen {
                    Behaviour::Checked
                } else {
                    Behaviour::Own
                },
                shortcut: None,
                applies_on: None,
                checked_on: None,
            })
        })
        .collect();
    vec![Entry::Submenu(submenu(
        CHANNEL_SUBMENU,
        "Marge sur le canal",
        channels,
    ))]
}

/// The menu bar: the application's menu, Fichier, Recette, Article, Édition, Présentation, Fenêtre
/// and Aide, Présentation as the shell builds it first.
pub fn menu_bar() -> Vec<Submenu> {
    menu_bar_showing(&Presentation::at_first())
}

/// The menu bar, Présentation saying the preferences given.
pub fn menu_bar_showing(presentation: &Presentation) -> Vec<Submenu> {
    let mut view = vec![
        own(RECIPES_MENU_ITEM, "Recettes", Some("CmdOrCtrl+1"), None),
        own(PURCHASING_MENU_ITEM, "Achats", Some("CmdOrCtrl+2"), None),
        own(
            PROFITABILITY_MENU_ITEM,
            "Rentabilité",
            Some("CmdOrCtrl+3"),
            None,
        ),
        own(ACTIVITY_MENU_ITEM, "Activité", Some("CmdOrCtrl+4"), None),
        Entry::Separator,
        own(
            SHEET_OR_EDITING_MENU_ITEM,
            "Fiche technique ou édition",
            Some("CmdOrCtrl+E"),
            Some(ScreenAction::SheetOrEditing),
        ),
        Entry::Item(Item {
            id: LABEL_MENU_ITEM.to_string(),
            title: "Étiquette".to_string(),
            behaviour: Behaviour::Unchecked,
            shortcut: Some("Alt+CmdOrCtrl+E"),
            applies_on: Some(ScreenAction::Label),
            checked_on: Some(ScreenAction::LabelShown),
        }),
    ];
    view.extend(presentation_entries(presentation));
    view.extend([
        Entry::Separator,
        native(NativeItem::Fullscreen, "Plein écran"),
    ]);
    vec![
        submenu(
            APPLICATION_SUBMENU,
            PRODUCT_NAME,
            vec![
                native(NativeItem::About, &format!("À propos de {PRODUCT_NAME}")),
                own(
                    CHECK_FOR_UPDATES_MENU_ITEM,
                    "Rechercher les mises à jour",
                    None,
                    None,
                ),
                Entry::Separator,
                own(SETTINGS_MENU_ITEM, "Réglages", Some("CmdOrCtrl+,"), None),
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
                own(
                    NEW_RECIPE_MENU_ITEM,
                    "Nouvelle recette",
                    Some("CmdOrCtrl+N"),
                    None,
                ),
                own(
                    NEW_ARTICLE_MENU_ITEM,
                    "Nouvel article",
                    Some("Shift+CmdOrCtrl+N"),
                    None,
                ),
                own(
                    RECIPE_FROM_A_PHOTO_MENU_ITEM,
                    "Nouvelle recette depuis une photo",
                    Some("Alt+CmdOrCtrl+N"),
                    None,
                ),
                own(GO_TO_MENU_ITEM, "Aller à", Some("CmdOrCtrl+K"), None),
                Entry::Separator,
                native(NativeItem::CloseWindow, "Fermer la fenêtre"),
                Entry::Separator,
                own(EXPORT_MENU_ITEM, EXPORT_MENU_LABEL, None, None),
                own(IMPORT_MENU_ITEM, IMPORT_MENU_LABEL, None, None),
                Entry::Separator,
                own(
                    PRINT_SHEET_MENU_ITEM,
                    "Imprimer la fiche technique",
                    Some("CmdOrCtrl+P"),
                    Some(ScreenAction::PrintSheet),
                ),
            ],
        ),
        submenu(
            RECIPE_SUBMENU,
            "Recette",
            vec![
                own(
                    ADD_COMPONENT_MENU_ITEM,
                    "Ajouter un composant",
                    Some("Shift+CmdOrCtrl+A"),
                    Some(ScreenAction::AddComponent),
                ),
                own(
                    ADD_STEP_MENU_ITEM,
                    "Ajouter une étape",
                    Some("Shift+CmdOrCtrl+E"),
                    Some(ScreenAction::AddStep),
                ),
            ],
        ),
        submenu(
            ARTICLE_SUBMENU,
            "Article",
            vec![own(
                ENTER_NEW_PRICE_MENU_ITEM,
                "Saisir un nouveau prix",
                Some("Alt+CmdOrCtrl+P"),
                Some(ScreenAction::EnterNewPrice),
            )],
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
                own(
                    DUPLICATE_MENU_ITEM,
                    "Dupliquer",
                    Some("CmdOrCtrl+D"),
                    Some(ScreenAction::Duplicate),
                ),
                own(
                    DELETE_MENU_ITEM,
                    "Supprimer",
                    Some("CmdOrCtrl+Backspace"),
                    Some(ScreenAction::Delete),
                ),
                native(NativeItem::SelectAll, "Tout sélectionner"),
                Entry::Separator,
                own(
                    SEARCH_MENU_ITEM,
                    "Rechercher",
                    Some("CmdOrCtrl+F"),
                    Some(ScreenAction::Search),
                ),
            ],
        ),
        submenu(VIEW_SUBMENU, "Présentation", view),
        submenu(
            WINDOW_SUBMENU,
            "Fenêtre",
            vec![
                native(NativeItem::Minimize, "Réduire"),
                native(NativeItem::Zoom, "Zoom"),
                Entry::Separator,
                native(NativeItem::BringAllToFront, "Tout ramener au premier plan"),
            ],
        ),
        submenu(HELP_SUBMENU, "Aide", Vec::new()),
    ]
}

/// The menu of a right click on a recipe card: Ouvrir, Fiche technique, Dupliquer, Imprimer la
/// fiche, Changer de catégorie with the categories offered, the one the recipe is in checked, and
/// Supprimer (P-16), no label ending in an ellipsis.
pub fn recipe_card_menu(menu: &RecipeCardMenu) -> Vec<Entry> {
    let categories = menu
        .categories
        .iter()
        .map(|category| {
            let is_current = menu.category_id.as_deref() == Some(category.id.as_str());
            Entry::Item(Item {
                id: format!("{RECIPE_CARD_CATEGORY}{}", category.id),
                title: category.name.clone(),
                behaviour: if is_current {
                    Behaviour::Checked
                } else {
                    Behaviour::Own
                },
                shortcut: None,
                applies_on: None,
                checked_on: None,
            })
        })
        .collect();
    vec![
        own(RECIPE_CARD_OPEN, "Ouvrir", Some("Enter"), None),
        own(
            RECIPE_CARD_SHEET,
            "Fiche technique",
            Some("CmdOrCtrl+E"),
            None,
        ),
        Entry::Separator,
        own(
            RECIPE_CARD_DUPLICATE,
            "Dupliquer",
            Some("CmdOrCtrl+D"),
            None,
        ),
        own(
            RECIPE_CARD_PRINT,
            "Imprimer la fiche",
            Some("CmdOrCtrl+P"),
            None,
        ),
        Entry::Submenu(submenu(
            RECIPE_CARD_CATEGORIES_SUBMENU,
            "Changer de catégorie",
            categories,
        )),
        Entry::Separator,
        own(
            RECIPE_CARD_DELETE,
            "Supprimer",
            Some("CmdOrCtrl+Backspace"),
            None,
        ),
    ]
}

/// The menu of a right click on a component of a recipe: "Sur demande, hors coût", checked while
/// the component is on demand, out of the cost (CPT-14.13).
pub fn component_menu(menu: &ComponentMenu) -> Vec<Entry> {
    vec![Entry::Item(Item {
        id: COMPONENT_ON_DEMAND.to_string(),
        title: "Sur demande, hors co\u{FB}t".to_string(),
        behaviour: if menu.is_on_demand {
            Behaviour::Checked
        } else {
            Behaviour::Unchecked
        },
        shortcut: None,
        applies_on: None,
        checked_on: None,
    })]
}

/// Whether the choice of an item is sent to the window: an item of the application's own in the
/// bar, but the export, the import, Réglages and the check of the updates, which the shell runs
/// itself, a channel under "Marge sur le canal", or an item of the menu of a recipe card or of a
/// component.
pub fn is_sent_to_the_window(id: &str) -> bool {
    if id.starts_with(RECIPE_CARD_ITEM)
        || id.starts_with(COMPONENT_ITEM)
        || id.starts_with(CHANNEL_MENU_ITEM)
    {
        return true;
    }
    id != EXPORT_MENU_ITEM
        && id != IMPORT_MENU_ITEM
        && id != SETTINGS_MENU_ITEM
        && id != CHECK_FOR_UPDATES_MENU_ITEM
        && menu_bar()
            .iter()
            .flat_map(Submenu::items)
            .any(|item| item.id == id && !matches!(item.behaviour, Behaviour::Native(_)))
}

/// Each item of the bar that waits for a screen, by its id, with whether it applies to what the
/// screen shown says: the others are greyed.
pub fn menu_items_enabled(applying: &[ScreenAction]) -> Vec<(String, bool)> {
    menu_bar()
        .iter()
        .flat_map(Submenu::items)
        .filter_map(|item| {
            item.applies_on
                .map(|action| (item.id.clone(), applying.contains(&action)))
        })
        .collect()
}

/// Each item of the bar that a screen checks, by its id, with whether the screen shown says it is
/// checked: the others are unchecked.
pub fn menu_items_checked(applying: &[ScreenAction]) -> Vec<(String, bool)> {
    menu_bar()
        .iter()
        .flat_map(Submenu::items)
        .filter_map(|item| {
            item.checked_on
                .map(|action| (item.id.clone(), applying.contains(&action)))
        })
        .collect()
}

/// The keys of an item of the bar, by its id, as the Mac writes them (`⇧⌘N`): what "Aller à"
/// shows beside an action, so that it says what the menu says. `None` for an item with no
/// shortcut or no such item.
pub fn keys_of(id: &str) -> Option<String> {
    menu_bar()
        .iter()
        .flat_map(Submenu::items)
        .find(|item| item.id == id)
        .and_then(|item| item.shortcut)
        .map(keys_shown)
}

/// A shortcut in Tauri's writing as the Mac writes it, its modifiers in the Mac's order (⌃ ⌥ ⇧ ⌘)
/// before its key: `Shift+CmdOrCtrl+N` is `⇧⌘N`, `CmdOrCtrl+Backspace` is `⌘⌫`.
pub fn keys_shown(shortcut: &str) -> String {
    let mut modifiers = [false; 4];
    let mut key = String::new();
    for part in shortcut.split('+') {
        match part {
            "Ctrl" | "Control" => modifiers[0] = true,
            "Alt" | "Option" => modifiers[1] = true,
            "Shift" => modifiers[2] = true,
            "CmdOrCtrl" | "Cmd" | "Command" | "Super" => modifiers[3] = true,
            "Backspace" => key.push('⌫'),
            "Enter" => key.push('↩'),
            "Up" => key.push('↑'),
            "Down" => key.push('↓'),
            other => key.push_str(&other.to_uppercase()),
        }
    }
    let mut shown: String = ['⌃', '⌥', '⇧', '⌘']
        .iter()
        .zip(modifiers)
        .filter_map(|(sign, is_held)| is_held.then_some(*sign))
        .collect();
    shown.push_str(&key);
    shown
}

/// What About shows: the version, the build and the copyright.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutShown {
    /// The version of the application, `version` of `Cargo.toml`: `0.1.0`.
    pub version: String,
    /// The build, the abbreviated commit the application was built from, which `build.rs` reads
    /// from git; `None` for a build outside a repository.
    pub build: Option<String>,
    /// `bundle.copyright` of `tauri.conf.json`, which `build.rs` reads there.
    pub copyright: String,
}

/// What About shows for this build.
pub fn about_shown() -> AboutShown {
    AboutShown {
        version: env!("CARGO_PKG_VERSION").to_string(),
        build: option_env!("COMPTOIR_BUILD")
            .filter(|build| !build.is_empty())
            .map(str::to_string),
        copyright: env!("COMPTOIR_COPYRIGHT").to_string(),
    }
}

fn submenu(id: &'static str, title: &str, entries: Vec<Entry>) -> Submenu {
    Submenu {
        id,
        title: title.to_string(),
        entries,
    }
}

fn own(
    id: &str,
    title: &str,
    shortcut: Option<&'static str>,
    applies_on: Option<ScreenAction>,
) -> Entry {
    Entry::Item(Item {
        id: id.to_string(),
        title: title.to_string(),
        behaviour: Behaviour::Own,
        shortcut,
        applies_on,
        checked_on: None,
    })
}

fn native(item: NativeItem, title: &str) -> Entry {
    Entry::Item(Item {
        id: item.id().to_string(),
        title: title.to_string(),
        behaviour: Behaviour::Native(item),
        shortcut: None,
        applies_on: None,
        checked_on: None,
    })
}
