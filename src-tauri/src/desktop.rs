//! The desktop shell: Tauri, its plugins and the windows on the interface of `apps/web`: the main
//! one, Réglages, opened on "Réglages" (⌘,), and the window of the notes of an update, opened on
//! "Nouveautés" and "Rechercher les mises à jour".

use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;

use comptoir_kernel::StationTime;
use comptoir_sqlite::{Database, SqliteReadingLedger};
use std::time::Duration;
use tauri::menu::{
    AboutMetadata, CheckMenuItem, IsMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem,
    Submenu as NativeSubmenu,
};
use tauri::webview::PageLoadEvent;
use tauri::window::Color;
use tauri::{AppHandle, Manager, RunEvent, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::adapters::{SystemClock, UuidV7Generator, VenueTime, system_time_zone};
use crate::appearance::{AppearanceFile, Theme, theme_of};
use crate::assistant::{
    ClaudeInvoiceReading, ClaudeKeyCheck, ClaudeSheetReading, Keychain, ReadingsKept,
    SipsPreparation, keychain_service,
};
use crate::commands::invoices_commands::DesktopInvoiceReadings;
use crate::commands::photo_reading_commands::DesktopPhotoReader;
use crate::commands::{ChosenInvoiceFiles, ReadingsOfTheStation};
use crate::contract::Appearance;
use crate::export::{
    EXPORT_EXTENSION, EXPORT_FILE_KIND, EXPORT_MENU_ITEM, ExportDialogs, ExportPorts, ExportSaid,
    SavedFile, export_from_the_menu,
};
use crate::forecast::ForecastOfTheStation;
use crate::import::{
    CANCEL_BUTTON, IMPORT_MENU_ITEM, ImportDialogs, OPEN_DIALOG_TITLE, OneImportAtATime,
    REFUSED_TITLE, REPLACE_BUTTON, REPLACING_TITLE, import_from_the_menu,
};
use crate::invoice_reading::NETWORK_WAIT_INTERVAL;
use crate::journal::Journal;
use crate::menu::{
    Behaviour, CHECK_FOR_UPDATES_MENU_ITEM, Entry, MENU_ITEM_EVENT, NativeItem, SETTINGS_MENU_ITEM,
    Submenu, about_shown, is_sent_to_the_window, menu_bar,
};
use crate::purchasing::Purchasing;
use crate::recipes::Recipes;
use crate::startup::{self, Exit, OpenedData, QUIT_BUTTON, REFUSAL_TITLE, Refusal, RefusalDialog};
use crate::venue::VenueMakingPorts;
use crate::venue::VenueSettings;

/// The label of the window, as `tauri.conf.json` and the capabilities name it.
pub(crate) const MAIN_WINDOW: &str = "main";

/// The label of the window Réglages, as `tauri.conf.json` and `capabilities/settings.json` name it.
pub(crate) const SETTINGS_WINDOW: &str = "settings";

/// The label of the window of the notes of an update, as `tauri.conf.json` and
/// `capabilities/update.json` name it.
pub(crate) const UPDATE_WINDOW: &str = "update";

/// The desktop application. A second launch brings the window of the first to the front. At
/// start it opens the database in the folder of its data (`startup::data_folder`), then creates
/// the window (`create: false` in `tauri.conf.json`), titled with the product name and shown once
/// its page has loaded so it never opens blank; a database that cannot be opened is said in a
/// native dialog and no window opens. The appearance kept in that folder is applied to the
/// application before the window is made, its ground following the theme then and whenever the
/// theme changes (`crate::appearance`). The menu bar is the one `menu::menu_bar` describes, in
/// French, the export, the import and Réglages found by their ids: Réglages is a second window,
/// one at most (`open_settings_window`). Once the window is made, the feed of the
/// updates is read at most once a day, while "Rechercher automatiquement" is on, and an update found
/// downloaded without a word (`updates::start_the_updates`); it is installed when the application
/// quits.
pub fn run() {
    let commands = crate::commands::specta_builder();
    tauri::Builder::default()
        // First, as its documentation asks: the other plugins never start in a second instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Its Rust API alone, called by the updates in the background (`updates::shell`).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(commands.invoke_handler())
        .menu(menu)
        .on_menu_event(|app, event| {
            if event.id() == SETTINGS_MENU_ITEM {
                let _ = open_settings_window(app, None);
            } else if event.id() == CHECK_FOR_UPDATES_MENU_ITEM {
                crate::updates::check_for_updates_from_the_menu(app);
            } else if event.id() == EXPORT_MENU_ITEM {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { export(app).await });
            } else if event.id() == IMPORT_MENU_ITEM {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { import(app).await });
            } else if is_sent_to_the_window(event.id().as_ref())
                && let Some(window) = app.get_webview_window(MAIN_WINDOW)
            {
                // The interface listens for the event and does what the item says, on the screen
                // it shows.
                let _ = window.eval(menu_item_chosen(event.id().as_ref()));
            }
        })
        .on_window_event(|window, event| {
            // The ground before the page draws follows the theme, the system's included.
            if let WindowEvent::ThemeChanged(theme) = event
                && ground_is_settable_here()
            {
                let _ = window.set_background_color(Some(ground_of(*theme)));
            }
        })
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let _ = webview.window().show();
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let folder = startup::data_folder(
                startup::Build::CURRENT,
                std::env::var_os(startup::DATA_FOLDER_VARIABLE),
                &app.path().app_data_dir()?,
            )?;
            let opened = tauri::async_runtime::block_on(startup::open_data(
                &folder,
                &NativeDialog(handle.clone()),
                AppExit(handle.clone()),
            ));
            let Some(OpenedData { database, station }) = opened else {
                return Ok(());
            };
            // Today is the day at the venue, in the time zone the database keeps for it, read
            // again before each use case (`VenueTime`).
            let station_time = Arc::new(tauri::async_runtime::block_on(VenueTime::of(
                &database,
                Arc::new(SystemClock),
            )));
            app.manage(station_time.clone());
            app.manage(Purchasing::of_the_person_at_the_station(
                &database,
                station,
                Arc::new(SystemClock),
                Arc::new(UuidV7Generator),
                station_time.clone(),
            ));
            app.manage(Recipes::of_the_person_at_the_station(
                &database,
                station,
                Arc::new(SystemClock),
                Arc::new(UuidV7Generator),
            ));
            app.manage(VenueSettings::of_the_person_at_the_station(
                &database,
                station,
                Arc::new(SystemClock),
                Arc::new(UuidV7Generator),
                station_time.clone(),
            ));
            app.manage(ForecastOfTheStation::of_the_person_at_the_station(
                &database,
                station,
                Arc::new(SystemClock),
                Arc::new(UuidV7Generator),
                station_time.clone(),
            ));
            app.manage(Journal::on(&database, station, station_time.clone()));
            app.manage(Keychain::under(keychain_service()));
            app.manage(ClaudeKeyCheck::on(claude_api::ANTHROPIC_API));
            app.manage(DesktopPhotoReader::new(
                SipsPreparation,
                ClaudeSheetReading::on(
                    claude_api::ANTHROPIC_API,
                    Keychain::under(keychain_service()),
                    ReadingsKept {
                        ledger: SqliteReadingLedger::on(&database),
                        clock: Arc::new(SystemClock),
                        ids: Arc::new(UuidV7Generator),
                    },
                ),
            ));
            // The invoices read one at a time off the thread of the window: those still to read
            // read again now, those waiting for the network every minute (CPT-29.13). Each reading
            // answered is kept in the ledger of the database before the invoice names it.
            let invoice_readings = DesktopInvoiceReadings::on(
                &database,
                station,
                Arc::new(SystemClock),
                Arc::new(UuidV7Generator),
                station_time.clone(),
                ClaudeInvoiceReading::on(
                    claude_api::ANTHROPIC_API,
                    Keychain::under(keychain_service()),
                    SipsPreparation,
                    ReadingsKept {
                        ledger: SqliteReadingLedger::on(&database),
                        clock: Arc::new(SystemClock),
                        ids: Arc::new(UuidV7Generator),
                    },
                ),
            );
            let started = invoice_readings.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = started.read_again_at_start().await {
                    eprintln!("comptoir: the invoices to read were not read again: {error}");
                }
                started.wait_for_the_network(NETWORK_WAIT_INTERVAL).await;
            });
            app.manage(invoice_readings);
            app.manage(ChosenInvoiceFiles::default());
            // The documents the core wrote, held until printed or saved (CPT-26.20).
            app.manage(crate::printing::WrittenDocuments::new(Arc::new(
                UuidV7Generator,
            )));
            app.manage(ReadingsOfTheStation {
                ledger: SqliteReadingLedger::on(&database),
                clock: Arc::new(SystemClock),
                station_time: station_time.clone(),
            });
            app.manage(database);
            let mut window = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == MAIN_WINDOW)
                .ok_or("tauri.conf.json declares no main window")?
                .clone();
            // The title is the product name, which the configuration writes once.
            window.title = app.package_info().name.clone();
            let theme = theme_of(
                AppearanceFile::in_folder(&folder).read(),
                appearance_is_choosable_here(),
            );
            handle.set_theme(theme.map(tauri_theme));
            window.theme = theme.map(tauri_theme);
            without_a_ground_where_it_fails(&mut window);
            let built = WebviewWindowBuilder::from_config(&handle, &window)?.build()?;
            follow_the_ground(&built);
            crate::updates::start_the_updates(&handle, folder, station_time);
            watch_the_data(&handle);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the desktop application builds")
        .run(|app, event| {
            // The update downloaded is installed as the application quits, before it ends.
            if let RunEvent::Exit = event
                && let Some(updates) = app.try_state::<crate::updates::DesktopUpdates>()
            {
                updates.install_at_quit();
            }
        });
}

/// The event every window gets when the database changed, from another process (the assistant's
/// server) or from the application itself: what a screen shows of it is read again.
pub const DATA_CHANGED_EVENT: &str = "comptoir:data-changed";

/// The event the main window gets when Réglages changed the parts the figures count: its
/// screens read the preferences of the station again, and their costs with them.
pub const STATION_PREFERENCES_CHANGED_EVENT: &str = "comptoir:station-preferences-changed";

/// Tells the main window the preferences of the station changed (`STATION_PREFERENCES_CHANGED_EVENT`);
/// without the window, nothing is told.
pub(crate) fn tell_the_preferences_changed(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.eval(format!(
            "window.dispatchEvent(new Event({STATION_PREFERENCES_CHANGED_EVENT:?}))"
        ));
    }
}

/// How often the database is asked whether it changed: a second, which costs nothing, the
/// question reading no data.
const DATA_WATCH_INTERVAL: Duration = Duration::from_secs(1);

/// Asks the database every second whether it changed (`PRAGMA data_version`, decided by Bram on
/// 2026-12-05) and tells every window when it did. Without a watch, nothing is told.
fn watch_the_data(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(database) = app.try_state::<Database>() else {
            return;
        };
        let mut watch = match database.watch_the_changes().await {
            Ok(watch) => watch,
            Err(e) => {
                eprintln!("The changes of the database cannot be watched: {e}");
                return;
            }
        };
        let script = format!("window.dispatchEvent(new Event({DATA_CHANGED_EVENT:?}))");
        loop {
            tokio::time::sleep(DATA_WATCH_INTERVAL).await;
            match watch.has_changed().await {
                Ok(true) => {
                    for window in app.webview_windows().into_values() {
                        let _ = window.eval(&script);
                    }
                }
                Ok(false) => {}
                Err(e) => eprintln!("The changes of the database could not be read: {e}"),
            }
        }
    });
}

/// Whether the appearance may be chosen on the macOS the application runs on, as `NSProcessInfo`
/// gives its version.
#[cfg(target_os = "macos")]
pub(crate) fn appearance_is_choosable_here() -> bool {
    let version = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
    crate::appearance::appearance_is_choosable_on_macos(version.majorVersion, version.minorVersion)
}

/// Another system has a dark appearance of its own.
#[cfg(not(target_os = "macos"))]
pub(crate) fn appearance_is_choosable_here() -> bool {
    true
}

/// Applies the appearance chosen to the application, app-wide on macOS: its windows, its dialogs and
/// its menus, and the `prefers-color-scheme` of the page. Where it cannot be chosen, nothing changes.
pub(crate) fn apply_appearance(app: &AppHandle, chosen: Appearance) {
    let theme = theme_of(chosen, appearance_is_choosable_here());
    app.set_theme(theme.map(tauri_theme));
    for window in app.webview_windows().into_values() {
        match theme {
            Some(held) => {
                let _ = window.set_background_color(Some(ground_of_theme(held)));
            }
            // The system's theme, once the window follows it again, comes with `ThemeChanged`.
            None => follow_the_ground(&window),
        }
    }
}

/// The event the window Réglages gets when the main window asks it to show a pane while it is open:
/// its `detail` is the key of the pane (`SettingsPane::key`).
pub const SETTINGS_PANE_EVENT: &str = "comptoir:settings-pane";

/// The parameter of the address of Réglages that names the pane it opens on.
const SETTINGS_PANE_PARAMETER: &str = "onglet";

/// Opens the window Réglages from its description in `tauri.conf.json` (`create: false`), shown
/// once its page has loaded; when it is open, brings it to the front instead, so that there is
/// never more than one. Asked for a pane, the window opens on it, its address naming it, or, when
/// it is open, is told to show it (`SETTINGS_PANE_EVENT`); else it opens on Général, or keeps the
/// pane it shows.
pub(crate) fn open_settings_window(
    app: &AppHandle,
    pane: Option<crate::contract::SettingsPane>,
) -> tauri::Result<()> {
    if let (Some(pane), Some(window)) = (pane, app.get_webview_window(SETTINGS_WINDOW)) {
        let _ = window.eval(format!(
            "window.dispatchEvent(new CustomEvent({SETTINGS_PANE_EVENT:?}, {{ detail: {:?} }}))",
            pane.key()
        ));
    }
    match pane {
        Some(pane) => open_one_window_at(app, SETTINGS_WINDOW, |url| {
            format!("{url}?{SETTINGS_PANE_PARAMETER}={}", pane.key())
        }),
        None => open_one_window(app, SETTINGS_WINDOW),
    }
}

/// Opens the window of the notes of an update as Réglages opens: one at most.
pub(crate) fn open_update_window(app: &AppHandle) -> tauri::Result<()> {
    open_one_window(app, UPDATE_WINDOW)
}

/// Closes the window of the notes of an update, when it is open.
pub(crate) fn close_update_window(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(UPDATE_WINDOW) {
        Some(window) => window.close(),
        None => Ok(()),
    }
}

/// Opens the window of `label` from its description in `tauri.conf.json` (`create: false`), or
/// brings it to the front when it is open.
fn open_one_window(app: &AppHandle, label: &str) -> tauri::Result<()> {
    open_one_window_at(app, label, |url| url.to_string())
}

/// Opens the window of `label` as `open_one_window` does, at the address `at` writes from the one
/// of its description when it is made.
fn open_one_window_at(
    app: &AppHandle,
    label: &str,
    at: impl FnOnce(&str) -> String,
) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(label) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let mut window = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == label)
        .ok_or_else(|| tauri::Error::WindowNotFound)?
        .clone();
    if let tauri::WebviewUrl::App(path) = &window.url {
        window.url = tauri::WebviewUrl::App(at(&path.to_string_lossy()).into());
    }
    without_a_ground_where_it_fails(&mut window);
    let built = WebviewWindowBuilder::from_config(app, &window)?.build()?;
    follow_the_ground(&built);
    built.set_focus()
}

/// The window a dialog is attached to: Réglages when it is in front, where the export or the import
/// was started, the main window otherwise.
fn window_in_front(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(SETTINGS_WINDOW)
        .filter(|settings| settings.is_focused().unwrap_or(false))
        .or_else(|| app.get_webview_window(MAIN_WINDOW))
}

/// Whether the ground of a window may be set on the macOS the application runs on, as
/// `NSProcessInfo` gives its version.
#[cfg(target_os = "macos")]
fn ground_is_settable_here() -> bool {
    let version = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
    crate::appearance::ground_is_settable_on_macos(version.majorVersion, version.minorVersion)
}

/// Another system sets the ground of its windows.
#[cfg(not(target_os = "macos"))]
fn ground_is_settable_here() -> bool {
    true
}

/// Removes the ground `tauri.conf.json` gives a window where setting it makes the window fail as it
/// is built: on High Sierra, the window is built without it, white until its page draws, which it
/// is shown after.
fn without_a_ground_where_it_fails(window: &mut tauri::utils::config::WindowConfig) {
    if !ground_is_settable_here() {
        window.background_color = None;
    }
}

/// Sets the ground of the window from the theme it is drawn in now, where it may be set.
fn follow_the_ground(window: &WebviewWindow) {
    if !ground_is_settable_here() {
        return;
    }
    if let Ok(theme) = window.theme() {
        let _ = window.set_background_color(Some(ground_of(theme)));
    }
}

fn tauri_theme(theme: Theme) -> tauri::Theme {
    match theme {
        Theme::Light => tauri::Theme::Light,
        Theme::Dark => tauri::Theme::Dark,
    }
}

/// The ground of the window in a theme of Tauri, light for any it may add.
fn ground_of(theme: tauri::Theme) -> Color {
    match theme {
        tauri::Theme::Dark => ground_of_theme(Theme::Dark),
        _ => ground_of_theme(Theme::Light),
    }
}

fn ground_of_theme(theme: Theme) -> Color {
    let (red, green, blue) = theme.ground_channels();
    Color(red, green, blue, 255)
}

/// The dialog of the plugin, an alert with the one button that quits.
struct NativeDialog(AppHandle);

impl RefusalDialog for NativeDialog {
    fn show(&self, refusal: &Refusal, closed: Box<dyn FnOnce() + Send>) {
        self.0
            .dialog()
            .message(&refusal.reason)
            .title(REFUSAL_TITLE)
            .kind(MessageDialogKind::Error)
            .buttons(MessageDialogButtons::OkCustom(QUIT_BUTTON.to_string()))
            .show(move |_| closed());
    }
}

/// The end of the application through Tauri, which closes its plugins and its event loop.
struct AppExit(AppHandle);

impl Exit for AppExit {
    fn exit(&self, code: i32) {
        self.0.exit(code);
    }
}

/// The script that tells the window an item was chosen: the event `MENU_ITEM_EVENT`, the id of the
/// item as its detail, written as a JSON string.
fn menu_item_chosen(id: &str) -> String {
    let detail = serde_json::to_string(id).unwrap_or_else(|_| "\"\"".to_string());
    format!("window.dispatchEvent(new CustomEvent({MENU_ITEM_EVENT:?}, {{ detail: {detail} }}))")
}

/// The menu bar `menu::menu_bar` describes, built with Tauri: a native item of the system with
/// its behaviour and its shortcut, the application's own items with their ids, those that wait for
/// a screen greyed until the screen says they apply.
fn menu(handle: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::new(handle)?;
    for submenu in menu_bar() {
        menu.append(&native_submenu(handle, &submenu)?)?;
    }
    Ok(menu)
}

/// A menu `menu.rs` describes as its entries, for a right click: shown under the pointer by the
/// caller, the choice of an item coming back as a menu event.
pub(crate) fn context_menu(handle: &AppHandle, entries: &[Entry]) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::new(handle)?;
    for entry in entries {
        menu.append(native_entry(handle, entry)?.as_ref())?;
    }
    Ok(menu)
}

/// Greys or enables each item of the bar by its id, and checks or unchecks each a screen checks,
/// as `commands::enable_menu_items_inner` answers.
pub(crate) fn enable_menu_items(
    handle: &AppHandle,
    shown: &crate::commands::MenuItemsShown,
) -> tauri::Result<()> {
    let Some(bar) = handle.menu() else {
        return Ok(());
    };
    for kind in bar.items()? {
        let Some(submenu) = kind.as_submenu() else {
            continue;
        };
        for (id, is_enabled) in &shown.enabled {
            match submenu.get(id.as_str()) {
                Some(MenuItemKind::MenuItem(item)) => item.set_enabled(*is_enabled)?,
                Some(MenuItemKind::Check(item)) => item.set_enabled(*is_enabled)?,
                _ => {}
            }
        }
        for (id, is_checked) in &shown.checked {
            if let Some(MenuItemKind::Check(item)) = submenu.get(id.as_str()) {
                item.set_checked(*is_checked)?;
            }
        }
    }
    Ok(())
}

/// Says the preferences of the station in Présentation: the channels under "Marge sur le canal"
/// built again, the one chosen checked, the submenu greyed while there is none. A click on a check
/// item of macOS turns its mark itself: each choice says it again, whatever the item showed.
pub(crate) fn show_presentation(
    handle: &AppHandle,
    presentation: &crate::menu::Presentation,
) -> tauri::Result<()> {
    let Some(view) = handle
        .menu()
        .and_then(|bar| bar.get(crate::menu::VIEW_SUBMENU))
    else {
        return Ok(());
    };
    let Some(view) = view.as_submenu() else {
        return Ok(());
    };
    for entry in crate::menu::presentation_entries(presentation) {
        match entry {
            Entry::Item(item) => {
                if let Some(MenuItemKind::Check(native)) = view.get(item.id.as_str()) {
                    native.set_checked(item.behaviour == Behaviour::Checked)?;
                }
            }
            Entry::Submenu(channels) => {
                let Some(MenuItemKind::Submenu(native)) = view.get(channels.id) else {
                    continue;
                };
                for _ in native.items()? {
                    native.remove_at(0)?;
                }
                for channel in &channels.entries {
                    native.append(native_entry(handle, channel)?.as_ref())?;
                }
                native.set_enabled(!channels.entries.is_empty())?;
            }
            Entry::Separator => {}
        }
    }
    Ok(())
}

fn native_submenu(handle: &AppHandle, submenu: &Submenu) -> tauri::Result<NativeSubmenu<Wry>> {
    let native = NativeSubmenu::with_id(
        handle,
        submenu.id,
        &submenu.title,
        submenu.id == crate::menu::HELP_SUBMENU || !submenu.entries.is_empty(),
    )?;
    for entry in &submenu.entries {
        native.append(native_entry(handle, entry)?.as_ref())?;
    }
    Ok(native)
}

fn native_entry(handle: &AppHandle, entry: &Entry) -> tauri::Result<Box<dyn IsMenuItem<Wry>>> {
    Ok(match entry {
        Entry::Separator => Box::new(PredefinedMenuItem::separator(handle)?),
        Entry::Submenu(submenu) => Box::new(native_submenu(handle, submenu)?),
        Entry::Item(item) => match item.behaviour {
            Behaviour::Own => Box::new(MenuItem::with_id(
                handle,
                item.id.as_str(),
                &item.title,
                item.applies_on.is_none(),
                item.shortcut,
            )?),
            Behaviour::Checked | Behaviour::Unchecked => Box::new(CheckMenuItem::with_id(
                handle,
                item.id.as_str(),
                &item.title,
                item.applies_on.is_none(),
                item.behaviour == Behaviour::Checked,
                item.shortcut,
            )?),
            Behaviour::Native(kind) => Box::new(native_item(handle, kind, &item.title)?),
        },
    })
}

fn native_item(
    handle: &AppHandle,
    kind: NativeItem,
    title: &str,
) -> tauri::Result<PredefinedMenuItem<Wry>> {
    let text = Some(title);
    match kind {
        NativeItem::About => {
            let about = about_shown();
            // macOS shows the version of the application as "Version 0.1.0" and the version of
            // the build after it, between parentheses.
            let metadata = AboutMetadata {
                name: Some(handle.package_info().name.clone()),
                version: Some(about.version),
                short_version: about.build,
                copyright: Some(about.copyright),
                ..Default::default()
            };
            PredefinedMenuItem::about(handle, text, Some(metadata))
        }
        NativeItem::Hide => PredefinedMenuItem::hide(handle, text),
        NativeItem::HideOthers => PredefinedMenuItem::hide_others(handle, text),
        NativeItem::ShowAll => PredefinedMenuItem::show_all(handle, text),
        NativeItem::Quit => PredefinedMenuItem::quit(handle, text),
        NativeItem::CloseWindow => PredefinedMenuItem::close_window(handle, text),
        NativeItem::Undo => PredefinedMenuItem::undo(handle, text),
        NativeItem::Redo => PredefinedMenuItem::redo(handle, text),
        NativeItem::Cut => PredefinedMenuItem::cut(handle, text),
        NativeItem::Copy => PredefinedMenuItem::copy(handle, text),
        NativeItem::Paste => PredefinedMenuItem::paste(handle, text),
        NativeItem::SelectAll => PredefinedMenuItem::select_all(handle, text),
        NativeItem::Fullscreen => PredefinedMenuItem::fullscreen(handle, text),
        NativeItem::Minimize => PredefinedMenuItem::minimize(handle, text),
        NativeItem::Zoom => PredefinedMenuItem::maximize(handle, text),
        NativeItem::BringAllToFront => PredefinedMenuItem::bring_all_to_front(handle, text),
    }
}

/// The export chosen in the menu, on the database of the application. Before the database is open,
/// or when it could not be, there is nothing to export.
pub(crate) async fn export(app: AppHandle) {
    let (Some(database), Some(station_time)) = (
        app.try_state::<Database>(),
        app.try_state::<Arc<VenueTime>>(),
    ) else {
        return;
    };
    station_time.read_again().await;
    let ports = ExportPorts {
        clock: &SystemClock,
        station_time: station_time.inner().as_ref(),
    };
    export_from_the_menu(database.inner(), &NativeExportDialogs(app.clone()), ports).await;
}

/// The dialogs of the plugin, attached to the window when it is open.
pub(crate) struct NativeExportDialogs(pub(crate) AppHandle);

impl ExportDialogs for NativeExportDialogs {
    fn ask_destination(
        &self,
        file: &SavedFile,
        suggested: &str,
    ) -> impl Future<Output = Option<PathBuf>> + Send {
        let app = self.0.clone();
        let file = *file;
        let suggested = suggested.to_string();
        async move {
            // The blocking form, off the main thread, where the dialog runs.
            tauri::async_runtime::spawn_blocking(move || {
                let mut dialog = app
                    .dialog()
                    .file()
                    .set_title(file.dialog_title)
                    .set_file_name(suggested)
                    .add_filter(file.kind, &[file.extension]);
                if let Some(window) = window_in_front(&app) {
                    dialog = dialog.set_parent(&window);
                }
                dialog.blocking_save_file()
            })
            .await
            .ok()
            .flatten()
            .and_then(|path| path.into_path().ok())
        }
    }

    fn say(&self, file: &SavedFile, said: &ExportSaid) {
        let kind = match said {
            ExportSaid::Done { .. } => MessageDialogKind::Info,
            ExportSaid::Failed { .. } => MessageDialogKind::Error,
        };
        let mut dialog = self
            .0
            .dialog()
            .message(said.message())
            .title(said.title(file))
            .kind(kind);
        if let Some(window) = window_in_front(&self.0) {
            dialog = dialog.parent(&window);
        }
        dialog.show(|_| {});
    }
}

/// Whether the alert asking to replace the data was answered by a press on "Remplacer": any other
/// outcome, the other button, a result rfd gives for no click, cancels.
fn replacing_confirmed(pressed: &rfd::MessageDialogResult) -> bool {
    matches!(pressed, rfd::MessageDialogResult::Custom(label) if label == REPLACE_BUTTON)
}

/// The import chosen in the menu, into the database of the application. Before the database is
/// open, or when it could not be, there is nothing to import into.
pub(crate) async fn import(app: AppHandle) {
    let (Some(database), Some(station_time)) = (
        app.try_state::<Database>(),
        app.try_state::<Arc<VenueTime>>(),
    ) else {
        return;
    };
    let Some(_running) = IMPORTING.begun() else {
        return;
    };
    station_time.read_again().await;
    let venue = VenueMakingPorts {
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7Generator),
        time_zone: &system_time_zone(),
    };
    let imported = import_from_the_menu(
        database.inner(),
        &NativeImportDialogs(app.clone()),
        station_time.inner().as_ref(),
        venue,
    )
    .await;
    // The invoices still to read of the data imported are read at once, not at the next start.
    if imported
        && let Some(readings) = app.try_state::<DesktopInvoiceReadings>()
        && let Err(error) = readings.read_again_after_an_import().await
    {
        eprintln!("comptoir: the invoices to read were not read after the import: {error}");
    }
}

/// The import of the application, one at a time.
static IMPORTING: OneImportAtATime = OneImportAtATime::new();

/// The dialogs of the plugin, attached to the window when it is open, and the window itself; the
/// confirmation through rfd itself (see `confirm_replacing`).
struct NativeImportDialogs(AppHandle);

impl ImportDialogs for NativeImportDialogs {
    fn ask_file(&self) -> impl Future<Output = Option<PathBuf>> + Send {
        let app = self.0.clone();
        async move {
            // The blocking form, off the main thread, where the dialog runs.
            tauri::async_runtime::spawn_blocking(move || {
                let mut dialog = app
                    .dialog()
                    .file()
                    .set_title(OPEN_DIALOG_TITLE)
                    .add_filter(EXPORT_FILE_KIND, &[EXPORT_EXTENSION]);
                if let Some(window) = window_in_front(&app) {
                    dialog = dialog.set_parent(&window);
                }
                dialog.blocking_pick_file()
            })
            .await
            .ok()
            .flatten()
            .and_then(|path| path.into_path().ok())
        }
    }

    /// Through rfd rather than the dialog plugin, which maps any outcome that is no click (a sheet
    /// stopped, the result lost) to its second button, here "Remplacer": only a press on that
    /// button confirms. "Annuler" is given first, the default button of an alert of macOS (Return).
    /// The alert is made on the main thread and waited for on a thread of its own, as the plugin
    /// does.
    fn confirm_replacing(&self, asked: &str) -> impl Future<Output = bool> + Send {
        let app = self.0.clone();
        let asked = asked.to_string();
        async move {
            let (answer, answered) = tokio::sync::oneshot::channel();
            let shown = app.clone().run_on_main_thread(move || {
                let mut dialog = rfd::AsyncMessageDialog::new()
                    .set_level(rfd::MessageLevel::Warning)
                    .set_title(REPLACING_TITLE)
                    .set_description(asked)
                    .set_buttons(rfd::MessageButtons::OkCancelCustom(
                        CANCEL_BUTTON.to_string(),
                        REPLACE_BUTTON.to_string(),
                    ));
                if let Some(window) = window_in_front(&app) {
                    dialog = dialog.set_parent(&window);
                }
                let pressed = dialog.show();
                std::thread::spawn(move || {
                    let _ = answer.send(tauri::async_runtime::block_on(pressed));
                });
            });
            shown.is_ok()
                && answered
                    .await
                    .is_ok_and(|pressed| replacing_confirmed(&pressed))
        }
    }

    fn say_refused(&self, reason: &str) {
        let mut dialog = self
            .0
            .dialog()
            .message(reason)
            .title(REFUSED_TITLE)
            .kind(MessageDialogKind::Error);
        if let Some(window) = window_in_front(&self.0) {
            dialog = dialog.parent(&window);
        }
        dialog.show(|_| {});
    }

    fn reload(&self) {
        if let Some(window) = self.0.get_webview_window(MAIN_WINDOW) {
            let _ = window.reload();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_press_on_remplacer_confirms_replacing_the_data() {
        use rfd::MessageDialogResult::{Cancel, Custom, No, Ok, Yes};
        assert!(replacing_confirmed(&Custom("Remplacer".to_string())));
        for pressed in [
            Custom("Annuler".to_string()),
            Custom("Example: another label".to_string()),
            Custom(String::new()),
            Cancel,
            Ok,
            Yes,
            No,
        ] {
            assert!(!replacing_confirmed(&pressed), "{pressed:?} confirms");
        }
    }
}
