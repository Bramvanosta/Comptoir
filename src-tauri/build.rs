/// The commands of the interface (`commands::specta_builder`). Tauri makes an `allow-` and a
/// `deny-` permission of each, and, since the application declares them, refuses every command
/// the capabilities of a window do not allow: `capabilities/default.json` allows those of the main
/// window, `capabilities/settings.json` those of Réglages, `capabilities/update.json` those of the
/// window of the notes of an update.
#[cfg(feature = "desktop")]
const COMMANDS: &[&str] = &[
    "about",
    "read_appearance",
    "choose_appearance",
    "read_old_price_setting",
    "set_old_price_after",
    "name_assistant",
    "list_articles",
    "read_article",
    "read_article_uses",
    "create_article",
    "change_article",
    "preview_label_name",
    "delete_article",
    "list_suppliers",
    "read_supplier",
    "create_supplier",
    "change_supplier",
    "delete_supplier",
    "undo_deletion",
    "read_write_to_undo",
    "undo_write",
    "list_requests",
    "accept_request",
    "refuse_request",
    "read_request",
    "list_offers_of_article",
    "add_offer",
    "choose_preferred_offer",
    "change_offer",
    "open_product_page",
    "delete_offer",
    "create_variants",
    "add_variant",
    "change_variant",
    "choose_variant_for_article",
    "delete_variant",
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
    "install_in_claude",
    "open_settings",
    "read_updates",
    "read_update_ready",
    "check_for_updates",
    "choose_automatic_update_check",
    "restart_to_update",
    "open_update_notes",
    "close_update_notes",
    "search_everything",
    "enable_menu_items",
    "open_recipe_card_menu",
    "open_component_menu",
    "read_station_preferences",
    "choose_counted_parts",
    "choose_channel",
    "search_icons",
    "read_recipe",
    "read_expanded_recipe",
    "read_recipe_uses",
    "create_recipe",
    "change_recipe",
    "duplicate_recipe",
    "delete_recipe",
    "read_recipe_sheet",
    "write_printed_sheet",
    "read_recipe_allergens",
    "read_recipe_values",
    "read_recipe_label",
    "write_allergen_poster",
    "write_window_labels",
    "write_product_labels",
    "add_component",
    "change_component",
    "check_component_quantity",
    "nudge_component_quantity",
    "remove_component",
    "read_recipe_cost",
    "read_full_cost",
    "list_full_costs",
    "read_margins_of_product",
    "read_margins_on_channel",
    "list_recipe_tiles_on_channel",
    "list_component_proposals",
    "list_draft_proposals",
    "add_step",
    "change_step",
    "move_step",
    "remove_step",
    "link_name_to_appliance",
    "read_step_costs",
    "list_categories",
    "create_category",
    "change_category",
    "move_category",
    "list_changes",
    "list_actors",
    "read_assistant_settings",
    "save_assistant_key",
    "remove_assistant_key",
    "read_readings_of_the_month",
    "choose_recipe_photo",
    "start_photo_reading",
    "read_photo_reading",
    "read_reading_photo",
    "cancel_photo_reading",
    "create_recipe_from_draft",
    "read_venue",
    "change_venue",
    "list_time_zones",
    "read_work_settings",
    "set_target_hourly_rate",
    "correct_target_hourly_rate",
    "remove_target_hourly_rate",
    "set_production_hours",
    "correct_production_hours",
    "remove_production_hours",
    "list_fixed_charges",
    "create_fixed_charge",
    "rename_fixed_charge",
    "delete_fixed_charge",
    "add_fixed_charge_amount",
    "correct_fixed_charge_amount",
    "remove_fixed_charge_amount",
    "check_fixed_charge_amount",
    "list_appliances",
    "create_appliance",
    "rename_appliance",
    "change_appliance",
    "delete_appliance",
    "check_appliance_energy",
    "read_appliances_page",
    "read_kwh_price",
    "set_kwh_price",
    "correct_kwh_price",
    "remove_kwh_price",
    "list_channels",
    "read_channel",
    "create_channel",
    "change_channel",
    "delete_channel",
    "sell_product",
    "change_selling_price",
    "change_product_vat_rate",
    "stop_selling",
    "add_packaging",
    "change_packaging_quantity",
    "remove_packaging",
    "choose_packaging",
    "list_products_to_sell",
    "list_vat_rate_choices",
    "list_packaging_choices",
    "read_products_sold_on_channel",
    "read_channels_of_recipe",
    "read_margin_of_a_sale",
    "read_supplier_report",
    "read_purchases_of_supplier",
    "compare_offers_of_article",
    "read_last_price_change_of_article",
    "move_offer",
    "preview_offer_move",
    "preview_article_merge",
    "merge_articles",
    "preview_article_dose",
    "change_article_dose",
    "choose_invoice_files",
    "read_invoice_files",
    "retry_invoice_reading",
    "list_invoices",
    "read_invoice",
    "read_invoice_preview",
    "open_invoice_file",
    "change_invoice",
    "correct_invoice_line",
    "link_invoice_line",
    "create_article_for_invoice_line",
    "read_invoice_line_first_offer",
    "leave_invoice_line",
    "unlink_invoice_line",
    "discard_invoice",
    "read_invoice_line_change",
    "record_invoice",
    "read_spending",
    "read_spending_of_supplier",
    "read_forecast",
    "start_forecast",
    "change_forecast",
    "list_forecast_sales",
    "read_forecast_sale",
    "add_forecast_sale",
    "change_forecast_sale",
    "switch_forecast_market",
    "take_last_year_spread",
    "delete_forecast_sale",
    "read_calendar",
    "change_calendar_month",
    "list_forecast_charges",
    "read_forecast_charge",
    "add_forecast_charge",
    "change_forecast_charge",
    "add_charge_change",
    "remove_charge_change",
    "delete_forecast_charge",
    "read_staff_member",
    "add_staff_member",
    "change_staff_member",
    "delete_staff_member",
    "list_investments",
    "read_investment",
    "add_investment",
    "change_investment",
    "delete_investment",
    "read_financing",
    "read_loan",
    "change_own_contribution",
    "add_loan",
    "change_loan",
    "delete_loan",
    "add_aid",
    "change_aid",
    "delete_aid",
    "read_forecast_summary",
    "read_forecast_year",
    "read_forecast_cash",
    "read_forecast_three_years",
    "list_scenarios",
    "read_scenario",
    "create_scenario",
    "rename_scenario",
    "delete_scenario",
    "add_scenario_change",
    "remove_scenario_change",
    "read_sensitivity",
    "read_base_scenario",
    "list_scenario_choices",
    "read_forecast_export",
    "export_forecast_workbook",
    "export_forecast_dossier",
    "list_printers",
    "print_document",
    "save_document",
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
    // The line of About, the one place of the copyright.
    let copyright = configuration
        .pointer("/bundle/copyright")
        .and_then(serde_json::Value::as_str)
        .expect("the configuration of the application names its copyright");
    println!("cargo:rustc-env=COMPTOIR_COPYRIGHT={copyright}");
    build();
}

/// Gives the crate the build About shows, the abbreviated commit it is built from, as the variable
/// `COMPTOIR_BUILD`, and builds it again when the commit changes; outside a repository, or without
/// git, it has none and About shows the version alone.
fn build() {
    let git = |arguments: &[&str]| {
        std::process::Command::new("git")
            .args(arguments)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|written| written.trim().to_string())
    };
    let Some(commit) = git(&["rev-parse", "--short=7", "HEAD"]) else {
        return;
    };
    println!("cargo:rustc-env=COMPTOIR_BUILD={commit}");
    for watched in [
        git(&["rev-parse", "--git-path", "HEAD"]),
        git(&["rev-parse", "--symbolic-full-name", "HEAD"])
            .and_then(|reference| git(&["rev-parse", "--git-path", &reference])),
    ]
    .into_iter()
    .flatten()
    {
        println!("cargo:rerun-if-changed={watched}");
    }
}
