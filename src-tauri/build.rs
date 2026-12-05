/// The commands of the interface (`commands::specta_builder`). Tauri makes an `allow-` and a
/// `deny-` permission of each, and, since the application declares them, refuses every command
/// the capabilities of a window do not allow: `capabilities/default.json` allows those of the main
/// window, `capabilities/settings.json` those of Réglages.
#[cfg(feature = "desktop")]
const COMMANDS: &[&str] = &[
    "about",
    "read_appearance",
    "choose_appearance",
    "list_articles",
    "read_article",
    "read_article_uses",
    "create_article",
    "change_article",
    "delete_article",
    "list_suppliers",
    "read_supplier",
    "create_supplier",
    "change_supplier",
    "delete_supplier",
    "list_offers_of_article",
    "add_offer",
    "choose_preferred_offer",
    "change_offer",
    "delete_offer",
    "list_purchase_prices_of_offer",
    "add_purchase_price",
    "correct_purchase_price",
    "remove_purchase_price",
    "read_unit_price_of_article",
    "list_recipes",
    "read_sidebar",
    "start_export",
    "start_import",
    "read_last_export",
    "read_data_folder",
    "show_data_folder",
    "read_assistant_entry",
    "copy_assistant_entry",
    "open_settings",
    "search_everything",
    "search_icons",
    "read_recipe",
    "read_expanded_recipe",
    "read_recipe_uses",
    "create_recipe",
    "change_recipe",
    "duplicate_recipe",
    "delete_recipe",
    "read_recipe_sheet",
    "add_component",
    "change_component",
    "check_component_quantity",
    "nudge_component_quantity",
    "remove_component",
    "read_recipe_cost",
    "list_component_proposals",
    "list_draft_proposals",
    "add_step",
    "change_step",
    "move_step",
    "remove_step",
    "list_categories",
    "create_category",
    "change_category",
    "move_category",
    "list_changes",
    "list_actors",
    "read_assistant_settings",
    "save_assistant_key",
    "remove_assistant_key",
    "choose_recipe_photo",
    "start_photo_reading",
    "read_photo_reading",
    "read_reading_photo",
    "cancel_photo_reading",
    "create_recipe_from_draft",
];

/// The configuration of the application, the one place of its name and its identifier.
const CONFIGURATION: &str = "tauri.conf.json";

fn main() {
    identity();
    // Without the feature `desktop` the crate is no Tauri application: no capabilities, no icon
    // to read.
    #[cfg(feature = "desktop")]
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("the build of the Tauri application");
}

/// Gives the crate the product name and the bundle identifier, `productName` and `identifier` of
/// the configuration, as the variables `COMPTOIR_PRODUCT_NAME` and `COMPTOIR_IDENTIFIER` of its
/// compilation: the texts that name the application read the first (`PRODUCT_NAME`), and the MCP
/// server finds the folder of the application's data by the second (`IDENTIFIER`), with or
/// without the feature `desktop`.
fn identity() {
    println!("cargo:rerun-if-changed={CONFIGURATION}");
    let written =
        std::fs::read_to_string(CONFIGURATION).expect("the configuration of the application");
    let configuration: serde_json::Value =
        serde_json::from_str(&written).expect("the configuration of the application, in JSON");
    for (key, variable) in [
        ("productName", "COMPTOIR_PRODUCT_NAME"),
        ("identifier", "COMPTOIR_IDENTIFIER"),
    ] {
        let value = configuration
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_else(|| panic!("the configuration of the application names its {key}"));
        println!("cargo:rustc-env={variable}={value}");
    }
}
