//! The menus in French, described as data, without a window: the submenus and items of the bar,
//! their titles, ids and shortcuts, the export and the import in Fichier found by their ids, the
//! items a screen greys or enables, the menus of a right click on a recipe card and on a
//! component, and what About shows. The native menus are checked once by a person (`evidence/18.10.md`, AC2;
//! `evidence/25.27.md`).

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::collections::HashSet;

use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::commands::{
    choose_channel_read, choose_counted_parts_read, create_channel_inner, enable_menu_items_inner,
    open_component_menu_inner, open_recipe_card_menu_inner, station_preferences_read,
};
use comptoir_lib::contract::{
    CategoryOffered, ChannelCreation, ComponentMenu, CountedParts, RecipeCardMenu, ScreenAction,
};
use comptoir_lib::export::EXPORT_MENU_ITEM;
use comptoir_lib::import::IMPORT_MENU_ITEM;
use comptoir_lib::menu::{
    APPLICATION_SUBMENU, Behaviour, CHECK_FOR_UPDATES_MENU_ITEM, Entry, FILES_SUBMENU,
    LABEL_MENU_ITEM, MENU_ITEM_EVENT, NEW_ARTICLE_MENU_ITEM, NEW_RECIPE_MENU_ITEM, NativeItem,
    PROFITABILITY_MENU_ITEM, Presentation, RECIPE_FROM_A_PHOTO_MENU_ITEM, SETTINGS_MENU_ITEM,
    Submenu, VIEW_SUBMENU, about_shown, is_sent_to_the_window, keys_of, keys_shown, menu_bar,
    menu_bar_showing,
};
use support::{FIRST_OF_DECEMBER, VenueInMemory};
use tempfile::TempDir;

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

/// Every item of the bar with its keys as the Mac writes them, by submenu, an item with none
/// written alone.
fn shortcuts(bar: &[Submenu]) -> Vec<(String, Vec<String>)> {
    bar.iter()
        .map(|submenu| {
            (
                submenu.title.clone(),
                submenu
                    .items()
                    .filter_map(|item| {
                        item.shortcut
                            .map(|shortcut| format!("{} {}", item.title, keys_shown(shortcut)))
                    })
                    .collect(),
            )
        })
        .collect()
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
                    "Rechercher les mises à jour",
                    "Réglages",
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
                    "Nouvel article",
                    "Nouvelle recette depuis une photo",
                    "Aller à",
                    "Fermer la fenêtre",
                    "Exporter les données",
                    "Importer des données",
                    "Imprimer la fiche technique",
                ]),
            ),
            (
                "Recette".to_string(),
                owned(&["Ajouter un composant", "Ajouter une étape"]),
            ),
            ("Article".to_string(), owned(&["Saisir un nouveau prix"])),
            (
                "Édition".to_string(),
                owned(&[
                    "Annuler",
                    "Rétablir",
                    "Couper",
                    "Copier",
                    "Coller",
                    "Dupliquer",
                    "Supprimer",
                    "Tout sélectionner",
                    "Rechercher",
                ]),
            ),
            (
                "Présentation".to_string(),
                owned(&[
                    "Recettes",
                    "Achats",
                    "Rentabilité",
                    "Activité",
                    "Fiche technique ou édition",
                    "Étiquette",
                    "Plein écran",
                ]),
            ),
            (
                "Fenêtre".to_string(),
                owned(&["Réduire", "Zoom", "Tout ramener au premier plan"]),
            ),
            ("Aide".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn cpt_25_27_ac1_the_items_of_the_application_have_their_shortcuts_in_their_menus() {
    assert_eq!(
        shortcuts(&menu_bar()),
        vec![
            (PRODUCT_NAME.to_string(), owned(&["Réglages ⌘,"])),
            (
                "Fichier".to_string(),
                owned(&[
                    "Nouvelle recette ⌘N",
                    "Nouvel article ⇧⌘N",
                    "Nouvelle recette depuis une photo ⌥⌘N",
                    "Aller à ⌘K",
                    "Imprimer la fiche technique ⌘P",
                ]),
            ),
            (
                "Recette".to_string(),
                owned(&["Ajouter un composant ⇧⌘A", "Ajouter une étape ⇧⌘E"]),
            ),
            (
                "Article".to_string(),
                owned(&["Saisir un nouveau prix ⌥⌘P"]),
            ),
            (
                "Édition".to_string(),
                owned(&["Dupliquer ⌘D", "Supprimer ⌘⌫", "Rechercher ⌘F"]),
            ),
            (
                "Présentation".to_string(),
                owned(&[
                    "Recettes ⌘1",
                    "Achats ⌘2",
                    "Rentabilité ⌘3",
                    "Activité ⌘4",
                    "Fiche technique ou édition ⌘E",
                    "Étiquette ⌥⌘E",
                ]),
            ),
            ("Fenêtre".to_string(), Vec::new()),
            ("Aide".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn cpt_12_6_ac3_presentation_holds_rentabilite_under_command_3_between_achats_and_activite_sent_to_the_window()
 {
    let presentation: Vec<String> = menu_bar()
        .iter()
        .filter(|submenu| submenu.id == VIEW_SUBMENU)
        .flat_map(Submenu::items)
        .filter_map(|item| {
            item.shortcut
                .map(|shortcut| format!("{} {}", item.title, keys_shown(shortcut)))
        })
        .take(4)
        .collect();

    assert_eq!(
        presentation,
        owned(&["Recettes ⌘1", "Achats ⌘2", "Rentabilité ⌘3", "Activité ⌘4"])
    );
    assert_eq!(PROFITABILITY_MENU_ITEM, "profitability");
    assert_eq!(keys_of(PROFITABILITY_MENU_ITEM).as_deref(), Some("⌘3"));
    assert!(is_sent_to_the_window(PROFITABILITY_MENU_ITEM));
}

#[test]
fn cpt_25_27_ac1_no_two_items_of_the_bar_share_a_shortcut() {
    let bar = menu_bar();
    let given: Vec<&str> = bar
        .iter()
        .flat_map(Submenu::items)
        .filter_map(|item| item.shortcut)
        .collect();
    let distinct: HashSet<&str> = given.iter().copied().collect();

    assert_eq!(distinct.len(), given.len(), "{given:?}");
}

#[test]
fn ac1_every_submenu_and_item_has_an_id_of_its_own() {
    let bar = menu_bar();
    let ids: Vec<&str> = bar
        .iter()
        .flat_map(|submenu| {
            std::iter::once(submenu.id).chain(submenu.items().map(|item| item.id.as_str()))
        })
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
            Behaviour::Own | Behaviour::Checked | Behaviour::Unchecked => None,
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
fn cpt_25_29_rechercher_les_mises_a_jour_follows_about_and_is_run_by_the_shell() {
    let bar = menu_bar();
    let application = bar
        .iter()
        .find(|submenu| submenu.id == APPLICATION_SUBMENU)
        .expect("the menu of the application");
    let ids: Vec<&str> = application.items().map(|item| item.id.as_str()).collect();
    assert_eq!(
        &ids[..2],
        [NativeItem::About.id(), CHECK_FOR_UPDATES_MENU_ITEM]
    );
    let item = application
        .items()
        .find(|item| item.id == CHECK_FOR_UPDATES_MENU_ITEM)
        .expect("the item");
    assert_eq!(
        (item.behaviour, item.shortcut, item.applies_on),
        (Behaviour::Own, None, None)
    );
    assert!(!is_sent_to_the_window(CHECK_FOR_UPDATES_MENU_ITEM));
}

#[test]
fn cpt_25_27_the_two_ways_of_a_new_recipe_and_a_new_article_are_in_fichier() {
    let bar = menu_bar();
    let found: Vec<(&str, &str, Option<&str>)> = bar
        .iter()
        .flat_map(|submenu| {
            submenu
                .items()
                .filter(|item| {
                    [
                        NEW_RECIPE_MENU_ITEM,
                        NEW_ARTICLE_MENU_ITEM,
                        RECIPE_FROM_A_PHOTO_MENU_ITEM,
                    ]
                    .contains(&item.id.as_str())
                })
                .map(|item| (submenu.id, item.id.as_str(), item.shortcut))
        })
        .collect();

    assert_eq!(
        found,
        vec![
            (FILES_SUBMENU, NEW_RECIPE_MENU_ITEM, Some("CmdOrCtrl+N")),
            (
                FILES_SUBMENU,
                NEW_ARTICLE_MENU_ITEM,
                Some("Shift+CmdOrCtrl+N")
            ),
            (
                FILES_SUBMENU,
                RECIPE_FROM_A_PHOTO_MENU_ITEM,
                Some("Alt+CmdOrCtrl+N")
            ),
        ]
    );
}

#[test]
fn cpt_25_27_ac2_every_item_of_the_application_but_the_export_the_import_and_reglages_is_sent_to_the_window()
 {
    let bar = menu_bar();
    let own: Vec<&str> = bar
        .iter()
        .flat_map(Submenu::items)
        .filter(|item| item.behaviour == Behaviour::Own)
        .map(|item| item.id.as_str())
        .collect();
    let sent: Vec<&str> = own
        .iter()
        .copied()
        .filter(|id| is_sent_to_the_window(id))
        .collect();

    assert_eq!(MENU_ITEM_EVENT, "comptoir:menu-item");
    assert_eq!(
        sent,
        vec![
            "new-recipe",
            "new-article",
            "recipe-from-a-photo",
            "go-to",
            "print-sheet",
            "add-component",
            "add-step",
            "enter-new-price",
            "duplicate",
            "delete",
            "search",
            "recipes",
            "purchasing",
            "profitability",
            "activity",
            "sheet-or-editing",
        ]
    );
    assert!(!is_sent_to_the_window(EXPORT_MENU_ITEM));
    assert!(!is_sent_to_the_window(IMPORT_MENU_ITEM));
    assert!(!is_sent_to_the_window(SETTINGS_MENU_ITEM));
    assert!(!is_sent_to_the_window(CHECK_FOR_UPDATES_MENU_ITEM));
    assert!(!is_sent_to_the_window(NativeItem::Quit.id()));
    assert!(!is_sent_to_the_window("an-example-of-an-unknown-item"));
    assert!(is_sent_to_the_window("recipe-card:duplicate"));
    assert!(is_sent_to_the_window(LABEL_MENU_ITEM));
}

#[test]
fn cpt_25_27_ac2_the_items_a_screen_waits_for_are_greyed_but_those_it_says_apply() {
    let shown = enable_menu_items_inner(vec![ScreenAction::AddStep, ScreenAction::Search])
        .expect("the items");

    assert_eq!(
        shown.enabled,
        vec![
            ("print-sheet".to_string(), false),
            ("add-component".to_string(), false),
            ("add-step".to_string(), true),
            ("enter-new-price".to_string(), false),
            ("duplicate".to_string(), false),
            ("delete".to_string(), false),
            ("search".to_string(), true),
            ("sheet-or-editing".to_string(), false),
            ("label".to_string(), false),
        ]
    );
    assert_eq!(shown.checked, vec![("label".to_string(), false)]);
    let none = enable_menu_items_inner(Vec::new()).expect("the items");
    assert!(
        none.enabled.iter().all(|(_, is_enabled)| !is_enabled),
        "{none:?}"
    );
}

#[test]
fn cpt_26_9_ac5_etiquette_applies_on_a_recipe_and_is_checked_while_its_tab_shows() {
    let view = menu_bar()
        .into_iter()
        .find(|submenu| submenu.id == VIEW_SUBMENU)
        .expect("Présentation");
    let label = view
        .items()
        .find(|item| item.id == LABEL_MENU_ITEM)
        .expect("Étiquette")
        .clone();
    assert_eq!(label.behaviour, Behaviour::Unchecked);
    assert_eq!(keys_of(LABEL_MENU_ITEM).as_deref(), Some("⌥⌘E"));

    let on_the_sheet = enable_menu_items_inner(vec![
        ScreenAction::PrintSheet,
        ScreenAction::SheetOrEditing,
        ScreenAction::Label,
    ])
    .expect("the items");
    assert!(on_the_sheet.enabled.contains(&("label".to_string(), true)));
    assert_eq!(on_the_sheet.checked, vec![("label".to_string(), false)]);

    let on_the_tab = enable_menu_items_inner(vec![
        ScreenAction::PrintSheet,
        ScreenAction::SheetOrEditing,
        ScreenAction::Label,
        ScreenAction::LabelShown,
    ])
    .expect("the items");
    assert!(on_the_tab.enabled.contains(&("label".to_string(), true)));
    assert_eq!(on_the_tab.checked, vec![("label".to_string(), true)]);
}

#[test]
fn cpt_25_27_ac2_the_keys_aller_a_shows_are_those_of_the_menu() {
    assert_eq!(keys_of(NEW_RECIPE_MENU_ITEM).as_deref(), Some("⌘N"));
    assert_eq!(keys_of(NEW_ARTICLE_MENU_ITEM).as_deref(), Some("⇧⌘N"));
    assert_eq!(keys_of(SETTINGS_MENU_ITEM).as_deref(), Some("⌘,"));
    assert_eq!(keys_of(EXPORT_MENU_ITEM), None);
    assert_eq!(keys_shown("Ctrl+Alt+Shift+CmdOrCtrl+Up"), "⌃⌥⇧⌘↑");
}

/// The menu of a card as titles, a submenu's items after its title, each checked one marked.
fn card_titles(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|entry| match entry {
            Entry::Item(item) => vec![match (item.behaviour, item.shortcut) {
                (Behaviour::Checked, _) => format!("✓ {}", item.title),
                (_, Some(shortcut)) => format!("{} {}", item.title, keys_shown(shortcut)),
                (_, None) => item.title.clone(),
            }],
            Entry::Separator => vec!["—".to_string()],
            Entry::Submenu(submenu) => std::iter::once(format!("{} ›", submenu.title))
                .chain(
                    card_titles(&submenu.entries)
                        .into_iter()
                        .map(|title| format!("  {title}")),
                )
                .collect(),
        })
        .collect()
}

#[test]
fn cpt_25_27_ac3_the_right_click_on_a_recipe_card_offers_its_actions_and_the_categories() {
    let menu = RecipeCardMenu {
        categories: vec![
            CategoryOffered {
                id: "00000000-0000-4000-8000-0000000005c1".to_string(),
                name: "Tartes et flans".to_string(),
            },
            CategoryOffered {
                id: "00000000-0000-4000-8000-0000000005c2".to_string(),
                name: "Biscuits".to_string(),
            },
        ],
        category_id: Some("00000000-0000-4000-8000-0000000005c2".to_string()),
    };

    let entries = open_recipe_card_menu_inner(&menu).expect("the menu");

    assert_eq!(
        card_titles(&entries),
        owned(&[
            "Ouvrir ↩",
            "Fiche technique ⌘E",
            "—",
            "Dupliquer ⌘D",
            "Imprimer la fiche ⌘P",
            "Changer de catégorie ›",
            "  Tartes et flans",
            "  ✓ Biscuits",
            "—",
            "Supprimer ⌘⌫",
        ])
    );
    let ids: Vec<String> = entries
        .iter()
        .flat_map(|entry| match entry {
            Entry::Item(item) => vec![item.id.clone()],
            Entry::Submenu(submenu) => submenu.items().map(|item| item.id.clone()).collect(),
            Entry::Separator => Vec::new(),
        })
        .collect();
    assert_eq!(
        ids,
        owned(&[
            "recipe-card:open",
            "recipe-card:sheet",
            "recipe-card:duplicate",
            "recipe-card:print",
            "recipe-card:category:00000000-0000-4000-8000-0000000005c1",
            "recipe-card:category:00000000-0000-4000-8000-0000000005c2",
            "recipe-card:delete",
        ])
    );
    assert!(ids.iter().all(|id| is_sent_to_the_window(id)), "{ids:?}");
}

#[test]
fn cpt_14_13_ac5_the_right_click_on_a_component_offers_sur_demande_hors_cout_checked_while_it_is() {
    for (is_on_demand, behaviour) in [(false, Behaviour::Unchecked), (true, Behaviour::Checked)] {
        let entries = open_component_menu_inner(&ComponentMenu { is_on_demand }).expect("the menu");

        let [Entry::Item(item)] = entries.as_slice() else {
            panic!("one item: {entries:?}");
        };
        assert_eq!(
            (item.id.as_str(), item.title.as_str(), &item.behaviour),
            ("component:on-demand", "Sur demande, hors coût", &behaviour)
        );
        assert!(is_sent_to_the_window(&item.id));
    }
}

/// Présentation as titles, from "Fiche technique ou édition" on, each checked item marked and a
/// submenu's items after its title.
fn presentation_titles(presentation: &Presentation) -> Vec<String> {
    let bar = menu_bar_showing(presentation);
    let view = bar
        .iter()
        .find(|submenu| submenu.id == VIEW_SUBMENU)
        .expect("Présentation");
    let titles = card_titles(&view.entries);
    let from = titles
        .iter()
        .position(|title| title.starts_with("Fiche technique ou édition"))
        .expect("Fiche technique ou édition");
    titles[from..].to_vec()
}

/// The ids of the channels under "Marge sur le canal".
fn channel_ids(presentation: &Presentation) -> Vec<String> {
    let bar = menu_bar_showing(presentation);
    bar.iter()
        .flat_map(|submenu| submenu.entries.iter())
        .filter_map(|entry| match entry {
            Entry::Submenu(submenu) => Some(submenu.items().map(|item| item.id.clone())),
            Entry::Item(_) | Entry::Separator => None,
        })
        .flatten()
        .collect()
}

#[tokio::test]
async fn cpt_14_8_ac4_presentation_has_the_channels_the_core_lists_the_one_chosen_checked() {
    let data = TempDir::new().expect("a data folder");
    let venue = VenueInMemory::at(FIRST_OF_DECEMBER);
    let ports = venue.ports();
    let mut ids = Vec::new();
    for name in ["Salon de thé", "Commande", "Marché"] {
        let creation = ChannelCreation {
            name: name.to_string(),
        };
        ids.push(
            create_channel_inner(&ports, creation)
                .await
                .expect("the channel")
                .id,
        );
    }

    let at_first = station_preferences_read(data.path(), &ports)
        .await
        .expect("the preferences");

    assert_eq!(
        presentation_titles(&at_first.presentation),
        owned(&[
            "Fiche technique ou édition ⌘E",
            "Étiquette ⌥⌘E",
            "Marge sur le canal ›",
            "  Salon de thé",
            "  Commande",
            "  Marché",
            "—",
            "Plein écran",
        ])
    );
    let channel_items = channel_ids(&at_first.presentation);
    assert_eq!(
        channel_items,
        ids.iter()
            .map(|id| format!("channel:{id}"))
            .collect::<Vec<_>>()
    );
    assert!(
        channel_items.iter().all(|id| is_sent_to_the_window(id)),
        "{channel_items:?}"
    );

    // Labour left out in Réglages and Marché chosen in the pop-up: Présentation says the channel.
    choose_counted_parts_read(
        data.path(),
        &ports,
        CountedParts {
            labour: false,
            ..CountedParts::ALL
        },
    )
    .await
    .expect("labour left out");
    let market = ids[2].parse().expect("an identifier");
    let chosen = choose_channel_read(data.path(), &ports, market)
        .await
        .expect("Marché chosen");

    assert_eq!(
        presentation_titles(&chosen.presentation),
        owned(&[
            "Fiche technique ou édition ⌘E",
            "Étiquette ⌥⌘E",
            "Marge sur le canal ›",
            "  Salon de thé",
            "  Commande",
            "  ✓ Marché",
            "—",
            "Plein écran",
        ])
    );
}

/// Entry 1 of the acceptance of M2: whether the figures count labour is chosen in Réglages alone,
/// not in Présentation, nor by ⇧⌘L.
#[test]
fn m2_acceptance_1_presentation_has_no_item_of_labour() {
    let items: Vec<_> = menu_bar_showing(&Presentation::at_first())
        .iter()
        .flat_map(Submenu::items)
        .map(|item| (item.id.clone(), item.title.clone(), item.shortcut))
        .collect();
    assert!(
        items.iter().all(|(id, title, shortcut)| id != "labour"
            && !title.contains("main d'oeuvre")
            && *shortcut != Some("Shift+CmdOrCtrl+L")),
        "{items:?}"
    );
    assert!(!is_sent_to_the_window("labour"));
}

#[test]
fn cpt_14_8_ac4_without_a_channel_marge_sur_le_canal_is_empty() {
    assert_eq!(
        presentation_titles(&Presentation::at_first()),
        owned(&[
            "Fiche technique ou édition ⌘E",
            "Étiquette ⌥⌘E",
            "Marge sur le canal ›",
            "—",
            "Plein écran",
        ])
    );
}

/// The version `Cargo.toml` declares, read from the file.
fn version_of_the_manifest() -> String {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the manifest of the app crate");
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("the version of the package")
        .to_string()
}

/// `bundle.copyright` of `tauri.conf.json`, read from the file: the copyright Bram chose (P-21).
fn copyright_of_the_configuration() -> String {
    let written = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json"))
        .expect("the configuration of the application");
    let configuration: serde_json::Value =
        serde_json::from_str(&written).expect("the configuration, in JSON");
    configuration
        .pointer("/bundle/copyright")
        .and_then(serde_json::Value::as_str)
        .expect("the copyright of the configuration")
        .to_string()
}

#[test]
fn cpt_25_27_ac4_about_shows_the_version_the_build_and_the_copyright() {
    let about = about_shown();

    assert_eq!(about.version, version_of_the_manifest());
    assert_eq!(about.copyright, copyright_of_the_configuration());
    assert!(
        about.copyright.starts_with("© 2026 "),
        "{}",
        about.copyright
    );
    // Built in a repository, the build is the abbreviated commit.
    let build = about.build.expect("the build of a repository");
    assert!(
        build.len() >= 7 && build.chars().all(|sign| sign.is_ascii_hexdigit()),
        "{build}"
    );
}
