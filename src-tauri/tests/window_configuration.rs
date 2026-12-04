//! The main window as `tauri.conf.json` describes it, without opening it: Prune A's frame, whose
//! title bar is an overlay over the page, and the capability that lets the page move the window.
//! The window itself is opened once on the Mac (`evidence/25.6.md`, AC4).

use std::path::Path;

use serde_json::Value;

fn read(file: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(&path).expect("the file of the description");
    serde_json::from_str(&text).expect("the description as JSON")
}

fn main_window() -> Value {
    let configuration = read("tauri.conf.json");
    configuration["app"]["windows"]
        .as_array()
        .expect("the windows")
        .iter()
        .find(|window| window["label"] == "main")
        .expect("the main window")
        .clone()
}

#[test]
fn cpt_25_6_ac3_the_window_has_its_title_bar_in_overlay_its_title_hidden_and_its_lights_placed() {
    let window = main_window();
    assert_eq!(window["titleBarStyle"], "Overlay");
    assert_eq!(window["hiddenTitle"], true);
    assert_eq!(
        window["trafficLightPosition"],
        serde_json::json!({ "x": 20, "y": 26 })
    );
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
fn cpt_25_14_ac3_the_capability_grants_the_export_the_import_and_the_read_of_the_last_export() {
    let capability = read("capabilities/default.json");
    let permissions: Vec<&str> = capability["permissions"]
        .as_array()
        .expect("its permissions")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for permission in [
        "allow-start-export",
        "allow-start-import",
        "allow-read-last-export",
    ] {
        assert!(
            permissions.contains(&permission),
            "the capability does not grant {permission}"
        );
    }
}
