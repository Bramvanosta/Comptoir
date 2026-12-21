//! The windows as `tauri.conf.json` describes them, without opening them: Prune A's frame, whose
//! title bar is an overlay over the page, the window Réglages, and the capability of each. The
//! windows themselves are opened once on the Mac (`evidence/25.6.md`, AC4; `evidence/25.28.md`,
//! AC1).

use std::path::Path;

use serde_json::Value;

fn read(file: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(&path).expect("the file of the description");
    serde_json::from_str(&text).expect("the description as JSON")
}

fn window(label: &str) -> Value {
    let configuration = read("tauri.conf.json");
    configuration["app"]["windows"]
        .as_array()
        .expect("the windows")
        .iter()
        .find(|window| window["label"] == label)
        .unwrap_or_else(|| panic!("the window {label}"))
        .clone()
}

fn main_window() -> Value {
    window("main")
}

fn permissions_of(capability: &Value) -> Vec<&str> {
    capability["permissions"]
        .as_array()
        .expect("its permissions")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn cpt_25_6_ac3_the_window_has_its_title_bar_in_overlay_its_title_hidden_and_its_lights_placed() {
    let window = main_window();
    assert_eq!(window["titleBarStyle"], "Overlay");
    assert_eq!(window["hiddenTitle"], true);
    assert_eq!(
        window["trafficLightPosition"],
        serde_json::json!({ "x": 20, "y": 30 })
    );
}

/// Acceptance of 0.3.0-rc.2, CPT-36: the toolbar is 60 points high (`--size-toolbar`), and the
/// traffic lights stay centred on it, 4 points lower than on the 52 points it had.
#[test]
fn cpt_36_the_traffic_lights_are_centred_on_the_toolbar_of_60_points() {
    let tokens = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/ui/src/tokens.css"),
    )
    .expect("the tokens");
    assert!(
        tokens.contains("  --size-toolbar: 60px;"),
        "the toolbar of tokens.css is 60 points high"
    );
    assert_eq!(main_window()["trafficLightPosition"]["y"], 30);
}

#[test]
fn cpt_25_6_ac3_the_window_is_at_least_1180_by_720_on_the_ground_of_the_page() {
    let window = main_window();
    assert_eq!(window["minWidth"], 1180);
    assert_eq!(window["minHeight"], 720);
    // The `--bg` of the tokens in light, so the window opens on the ground of its page.
    let tokens = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/ui/src/tokens.css"),
    )
    .expect("the tokens");
    let ground = window["backgroundColor"]
        .as_str()
        .expect("a background colour");
    assert!(
        tokens.contains(&format!("  --bg: {ground};")),
        "the background colour {ground} is the first --bg of tokens.css"
    );
}

#[test]
fn cpt_25_6_ac3_the_capability_grants_the_drag_and_no_other_api_of_the_core_than_the_print() {
    let capability = read("capabilities/default.json");
    let of_the_core: Vec<&str> = capability["permissions"]
        .as_array()
        .expect("its permissions")
        .iter()
        .filter_map(Value::as_str)
        .filter(|permission| permission.starts_with("core:"))
        .collect();
    assert_eq!(
        of_the_core,
        [
            "core:webview:allow-print",
            "core:window:allow-start-dragging"
        ]
    );
}

#[test]
fn cpt_25_14_ac3_the_export_and_the_import_are_granted_to_both_windows_the_last_export_to_reglages()
{
    let main = read("capabilities/default.json");
    let settings = read("capabilities/settings.json");
    for permission in ["allow-start-export", "allow-start-import"] {
        assert!(
            permissions_of(&main).contains(&permission),
            "the main window lacks {permission}"
        );
    }
    for permission in [
        "allow-start-export",
        "allow-start-import",
        "allow-read-last-export",
    ] {
        assert!(
            permissions_of(&settings).contains(&permission),
            "Réglages lacks {permission}"
        );
    }
}

#[test]
fn cpt_25_28_ac1_reglages_is_one_window_built_by_the_shell_600_wide_on_its_route() {
    let settings = window("settings");
    assert_eq!(settings["create"], false);
    assert_eq!(settings["url"], "reglages");
    assert_eq!(settings["width"], 600);
    assert_eq!(settings["resizable"], false);
    assert_eq!(settings["titleBarStyle"], "Overlay");
    assert_eq!(settings["hiddenTitle"], true);
    assert_eq!(
        settings["backgroundColor"],
        main_window()["backgroundColor"]
    );
}

#[test]
fn cpt_25_28_ac4_the_capability_of_reglages_grants_only_the_commands_of_its_panes() {
    let capability = read("capabilities/settings.json");
    assert_eq!(capability["windows"], serde_json::json!(["settings"]));
    assert_eq!(
        permissions_of(&capability),
        [
            // Général
            "allow-read-appearance",
            "allow-choose-appearance",
            "allow-read-old-price-setting",
            "allow-set-old-price-after",
            "allow-read-station-preferences",
            "allow-choose-counted-parts",
            // Établissement
            "allow-read-venue",
            "allow-change-venue",
            "allow-list-time-zones",
            "allow-read-work-settings",
            "allow-set-target-hourly-rate",
            "allow-correct-target-hourly-rate",
            "allow-remove-target-hourly-rate",
            "allow-set-production-hours",
            "allow-correct-production-hours",
            "allow-remove-production-hours",
            "allow-read-kwh-price",
            "allow-set-kwh-price",
            "allow-correct-kwh-price",
            "allow-remove-kwh-price",
            // Données
            "allow-read-data-folder",
            "allow-show-data-folder",
            "allow-read-last-export",
            "allow-start-export",
            "allow-start-import",
            // Assistant
            "allow-read-assistant-entry",
            "allow-copy-assistant-entry",
            "allow-install-in-claude",
            "allow-list-actors",
            "allow-list-changes",
            "allow-name-assistant",
            "allow-read-assistant-settings",
            "allow-save-assistant-key",
            "allow-remove-assistant-key",
            "allow-read-readings-of-the-month",
            // Mises à jour
            "allow-read-updates",
            "allow-check-for-updates",
            "allow-choose-automatic-update-check",
            "allow-restart-to-update",
            // Its toolbar moves the window.
            "core:window:allow-start-dragging",
        ]
    );
}

#[test]
fn cpt_25_28_ac4_the_main_window_keeps_none_of_the_settings_alone_and_opens_reglages() {
    let main = permissions_of(&read("capabilities/default.json")).join(" ");
    for permission in [
        "allow-read-appearance",
        "allow-choose-appearance",
        "allow-set-old-price-after",
        "allow-read-data-folder",
        "allow-show-data-folder",
        "allow-read-last-export",
        "allow-read-assistant-entry",
        "allow-copy-assistant-entry",
        "allow-install-in-claude",
        "allow-save-assistant-key",
        "allow-remove-assistant-key",
    ] {
        assert!(
            !main.split(' ').any(|granted| granted == permission),
            "the main window grants {permission}"
        );
    }
    assert!(
        main.split(' ')
            .any(|granted| granted == "allow-open-settings")
    );
}

#[test]
fn cpt_25_29_the_window_of_the_notes_is_one_window_built_by_the_shell_540_wide_on_its_route() {
    let update = window("update");
    assert_eq!(update["create"], false);
    assert_eq!(update["url"], "mise-a-jour");
    assert_eq!(update["width"], 540);
    assert_eq!(update["resizable"], false);
    assert_eq!(update["minimizable"], false);
    assert_eq!(update["maximizable"], false);
    assert_eq!(update["titleBarStyle"], "Overlay");
    assert_eq!(update["hiddenTitle"], true);
    assert_eq!(update["backgroundColor"], main_window()["backgroundColor"]);
}

#[test]
fn cpt_25_29_each_window_is_granted_what_it_does_of_the_updates_alone() {
    let capability = read("capabilities/update.json");
    assert_eq!(capability["windows"], serde_json::json!(["update"]));
    assert_eq!(
        permissions_of(&capability),
        [
            "allow-read-updates",
            "allow-restart-to-update",
            "allow-close-update-notes",
            "core:window:allow-start-dragging",
            "core:window:allow-set-size",
        ]
    );
    let main = permissions_of(&read("capabilities/default.json")).join(" ");
    for (permission, granted) in [
        ("allow-read-update-ready", true),
        ("allow-restart-to-update", true),
        ("allow-open-update-notes", true),
        ("allow-read-updates", false),
        ("allow-check-for-updates", false),
        ("allow-choose-automatic-update-check", false),
    ] {
        assert_eq!(
            main.split(' ').any(|given| given == permission),
            granted,
            "the main window and {permission}"
        );
    }
}

/// Acceptance of 0.3.0-rc.2, CPT-35: the settings of the venue are written in Réglages alone, its
/// tab Établissement, which reads them too; the main window reads the venue and its work, which
/// Établissement sums up, and no longer writes them, nor reads or writes the price of the kWh.
#[test]
fn cpt_35_the_settings_of_the_venue_are_written_in_reglages_alone() {
    let main = read("capabilities/default.json");
    let settings = read("capabilities/settings.json");
    let update = read("capabilities/update.json");
    for (command, read_by_the_main_window) in [
        ("read-venue", true),
        ("read-work-settings", true),
        ("change-venue", false),
        ("list-time-zones", false),
        ("set-target-hourly-rate", false),
        ("correct-target-hourly-rate", false),
        ("remove-target-hourly-rate", false),
        ("set-production-hours", false),
        ("correct-production-hours", false),
        ("remove-production-hours", false),
        ("read-kwh-price", false),
        ("set-kwh-price", false),
        ("correct-kwh-price", false),
        ("remove-kwh-price", false),
    ] {
        let permission = format!("allow-{command}");
        assert!(
            permissions_of(&settings).contains(&permission.as_str()),
            "Réglages does not grant {permission}"
        );
        assert_eq!(
            permissions_of(&main).contains(&permission.as_str()),
            read_by_the_main_window,
            "the main window and {permission}"
        );
        assert!(
            !permissions_of(&update).contains(&permission.as_str()),
            "the window of the notes grants {permission}"
        );
    }
}

/// CPT-12.8 AC5: the commands of the fixed charges are granted to the main window, which
/// Établissement is a page of, and to no other.
#[test]
fn cpt_12_8_ac5_the_commands_of_the_fixed_charges_are_granted_to_the_main_window_alone() {
    let main = read("capabilities/default.json");
    let settings = read("capabilities/settings.json");
    let update = read("capabilities/update.json");
    for command in [
        "list-fixed-charges",
        "create-fixed-charge",
        "rename-fixed-charge",
        "delete-fixed-charge",
        "add-fixed-charge-amount",
        "correct-fixed-charge-amount",
        "remove-fixed-charge-amount",
        "check-fixed-charge-amount",
    ] {
        let permission = format!("allow-{command}");
        assert!(
            permissions_of(&main).contains(&permission.as_str()),
            "the main window does not grant {permission}"
        );
        for other in [&settings, &update] {
            assert!(
                !permissions_of(other).contains(&permission.as_str()),
                "{} grants {permission}",
                other["identifier"]
            );
        }
    }
}

/// CPT-11.8: the commands of the appliances are granted to the main window, which Appareils is a
/// page of, and to no other; the price of the kWh is Réglages' since CPT-35.
#[test]
fn cpt_11_8_the_commands_of_the_appliances_are_granted_to_the_main_window_alone() {
    let main = read("capabilities/default.json");
    let settings = read("capabilities/settings.json");
    let update = read("capabilities/update.json");
    for command in [
        "list-appliances",
        "create-appliance",
        "rename-appliance",
        "change-appliance",
    ] {
        let permission = format!("allow-{command}");
        assert!(
            permissions_of(&main).contains(&permission.as_str()),
            "the main window does not grant {permission}"
        );
        for other in [&settings, &update] {
            assert!(
                !permissions_of(other).contains(&permission.as_str()),
                "{} grants {permission}",
                other["identifier"]
            );
        }
    }
}

/// CPT-11.9: the link of a name to an appliance is granted to the main window alone.
#[test]
fn cpt_11_9_the_link_of_a_name_to_an_appliance_is_granted_to_the_main_window_alone() {
    let main = read("capabilities/default.json");
    let permission = "allow-link-name-to-appliance";
    assert!(
        permissions_of(&main).contains(&permission),
        "the main window does not grant {permission}"
    );
    for other in [
        read("capabilities/settings.json"),
        read("capabilities/update.json"),
    ] {
        assert!(
            !permissions_of(&other).contains(&permission),
            "{} grants {permission}",
            other["identifier"]
        );
    }
}

/// CPT-11.10: the costs of the steps, the energy of an appliance to create and the screen
/// Appareils are granted to the main window alone.
#[test]
fn cpt_11_10_the_costs_of_the_steps_and_the_screen_appareils_are_granted_to_the_main_window_alone()
{
    let main = read("capabilities/default.json");
    let others = [
        read("capabilities/settings.json"),
        read("capabilities/update.json"),
    ];
    for permission in [
        "allow-read-step-costs",
        "allow-check-appliance-energy",
        "allow-read-appliances-page",
    ] {
        assert!(
            permissions_of(&main).contains(&permission),
            "the main window does not grant {permission}"
        );
        for other in &others {
            assert!(
                !permissions_of(other).contains(&permission),
                "{} grants {permission}",
                other["identifier"]
            );
        }
    }
}

/// CPT-13.8: the commands of the channels and of the sales are granted to the main window, which
/// Canaux is a page of, and to no other.
#[test]
fn cpt_13_8_the_commands_of_the_channels_and_the_sales_are_granted_to_the_main_window_alone() {
    let main = read("capabilities/default.json");
    let settings = read("capabilities/settings.json");
    let update = read("capabilities/update.json");
    for command in [
        "list-channels",
        "read-channel",
        "create-channel",
        "change-channel",
        "sell-product",
        "change-selling-price",
        "change-product-vat-rate",
        "stop-selling",
        "add-packaging",
        "change-packaging-quantity",
        "remove-packaging",
    ] {
        let permission = format!("allow-{command}");
        assert!(
            permissions_of(&main).contains(&permission.as_str()),
            "the main window does not grant {permission}"
        );
        for other in [&settings, &update] {
            assert!(
                !permissions_of(other).contains(&permission.as_str()),
                "{} grants {permission}",
                other["identifier"]
            );
        }
    }
}
