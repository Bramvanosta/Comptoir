//! The menu bar in French, described as data, without a window: its submenus and items, their
//! titles and their ids, and the export and the import in Fichier, found by their ids. The native menu is checked
//! once by a person (`evidence/18.10.md`, AC2).

use std::collections::HashSet;

use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::export::EXPORT_MENU_ITEM;
use comptoir_lib::import::IMPORT_MENU_ITEM;
use comptoir_lib::menu::{
    APPLICATION_SUBMENU, Behaviour, FILES_SUBMENU, NEW_RECIPE_MENU_ITEM, NativeItem,
    RECIPE_FROM_A_PHOTO_MENU_ITEM, SETTINGS_MENU_ITEM, Submenu, WINDOW_EVENTS, menu_bar,
};

/// The bar as titles: each submenu's title, then the titles of its items in order.
fn titles(bar: &[Submenu]) -> Vec<(String, Vec<String>)> {
    bar.iter()
        .map(|submenu| {
            (
                submenu.title.clone(),
                submenu.items().map(|item| item.title.clone()).collect(),
            )
        })
        .collect()
}

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_string()).collect()
}

#[test]
fn ac1_every_submenu_and_item_has_its_french_title() {
    let about = format!("À propos de {PRODUCT_NAME}");
    let hide = format!("Masquer {PRODUCT_NAME}");
    let quit = format!("Quitter {PRODUCT_NAME}");

    assert_eq!(
        titles(&menu_bar()),
        vec![
            (
                PRODUCT_NAME.to_string(),
                owned(&[
                    &about,
                    "Réglages…",
                    &hide,
                    "Masquer les autres",
                    "Tout afficher",
                    &quit,
                ]),
            ),
            (
                "Fichier".to_string(),
                owned(&[
                    "Nouvelle recette",
                    "Nouvelle recette depuis une photo…",
                    "Exporter les données…",
                    "Importer des données…",
                    "Fermer la fenêtre",
                ]),
            ),
            (
                "Édition".to_string(),
                owned(&[
                    "Annuler",
                    "Rétablir",
                    "Couper",
                    "Copier",
                    "Coller",
                    "Tout sélectionner",
                ]),
            ),
            ("Présentation".to_string(), owned(&["Plein écran"])),
            ("Fenêtre".to_string(), owned(&["Réduire", "Zoom"])),
            ("Aide".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn ac1_every_submenu_and_item_has_an_id_of_its_own() {
    let bar = menu_bar();
    let ids: Vec<&str> = bar
        .iter()
        .flat_map(|submenu| std::iter::once(submenu.id).chain(submenu.items().map(|item| item.id)))
        .collect();

    assert!(ids.iter().all(|id| !id.trim().is_empty()), "{ids:?}");
    let distinct: HashSet<&str> = ids.iter().copied().collect();
    assert_eq!(distinct.len(), ids.len(), "an id is given twice: {ids:?}");
}

#[test]
fn ac1_the_export_is_in_fichier_found_by_its_id() {
    let bar = menu_bar();
    let holding: Vec<&str> = bar
        .iter()
        .filter(|submenu| submenu.items().any(|item| item.id == EXPORT_MENU_ITEM))
        .map(|submenu| submenu.id)
        .collect();

    assert_eq!(holding, vec![FILES_SUBMENU]);
    let files = bar
        .iter()
        .find(|submenu| submenu.id == FILES_SUBMENU)
        .expect("Fichier");
    assert_eq!(files.title, "Fichier");
    let export = files
        .items()
        .find(|item| item.id == EXPORT_MENU_ITEM)
        .expect("the export");
    assert_eq!(export.behaviour, Behaviour::Own);
}

#[test]
fn the_import_is_in_fichier_found_by_its_id() {
    let bar = menu_bar();
    let holding: Vec<(&str, Behaviour)> = bar
        .iter()
        .flat_map(|submenu| {
            submenu
                .items()
                .filter(|item| item.id == IMPORT_MENU_ITEM)
                .map(|item| (submenu.id, item.behaviour))
        })
        .collect();

    assert_eq!(holding, vec![(FILES_SUBMENU, Behaviour::Own)]);
}

#[test]
fn the_items_of_editing_are_those_of_the_system() {
    let bar = menu_bar();
    let natives: Vec<NativeItem> = bar
        .iter()
        .flat_map(Submenu::items)
        .filter_map(|item| match item.behaviour {
            Behaviour::Native(kind) => Some(kind),
            Behaviour::Own => None,
        })
        .collect();

    for kind in [
        NativeItem::Undo,
        NativeItem::Redo,
        NativeItem::Cut,
        NativeItem::Copy,
        NativeItem::Paste,
        NativeItem::SelectAll,
    ] {
        assert_eq!(
            natives.iter().filter(|native| **native == kind).count(),
            1,
            "{kind:?}"
        );
    }
}

/// Fenêtre and Aide carry Tauri's ids of the window and help menus, which make them those of
/// macOS.
#[cfg(feature = "desktop")]
#[test]
fn fenetre_and_aide_are_the_window_and_help_menus_of_the_system() {
    use comptoir_lib::menu::{HELP_SUBMENU, WINDOW_SUBMENU};

    assert_eq!(WINDOW_SUBMENU, tauri::menu::WINDOW_SUBMENU_ID);
    assert_eq!(HELP_SUBMENU, tauri::menu::HELP_SUBMENU_ID);
    let ids: Vec<&str> = menu_bar().iter().map(|submenu| submenu.id).collect();
    assert!(
        ids.contains(&WINDOW_SUBMENU) && ids.contains(&HELP_SUBMENU),
        "{ids:?}"
    );
}

#[test]
fn cpt_24_2_ac4_reglages_is_in_the_menu_of_the_application_under_command_comma() {
    let bar = menu_bar();
    let found: Vec<(&str, Behaviour, Option<&str>)> = bar
        .iter()
        .flat_map(|submenu| {
            submenu
                .items()
                .filter(|item| item.id == SETTINGS_MENU_ITEM)
                .map(|item| (submenu.id, item.behaviour, item.shortcut))
        })
        .collect();

    assert_eq!(
        found,
        vec![(APPLICATION_SUBMENU, Behaviour::Own, Some("CmdOrCtrl+,"))]
    );
}

#[test]
fn cpt_24_8_the_two_ways_of_a_new_recipe_are_in_fichier_and_sent_to_the_window() {
    let bar = menu_bar();
    let found: Vec<(&str, &str, Option<&str>)> = bar
        .iter()
        .flat_map(|submenu| {
            submenu
                .items()
                .filter(|item| {
                    item.id == NEW_RECIPE_MENU_ITEM || item.id == RECIPE_FROM_A_PHOTO_MENU_ITEM
                })
                .map(|item| (submenu.id, item.id, item.shortcut))
        })
        .collect();

    assert_eq!(
        found,
        vec![
            (FILES_SUBMENU, NEW_RECIPE_MENU_ITEM, Some("CmdOrCtrl+N")),
            (
                FILES_SUBMENU,
                RECIPE_FROM_A_PHOTO_MENU_ITEM,
                Some("Shift+CmdOrCtrl+N")
            ),
        ]
    );
    let sent: Vec<&str> = WINDOW_EVENTS.iter().map(|(_, event)| *event).collect();
    assert_eq!(
        sent,
        vec![
            "comptoir:open-settings",
            "comptoir:new-recipe",
            "comptoir:recipe-from-a-photo"
        ]
    );
}
