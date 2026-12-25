//! The operations (`*_inner`) and their Tauri commands. An operation takes its ports and answers
//! the wire types of `contract`, so every shell answers the same shape and the same failures; the
//! command beside it, behind the feature `desktop`, only gives it the application's state.

mod about;
mod allergen_poster;
mod appearance;
mod appliances;
mod article_facts;
mod articles;
mod assistant;
mod assistant_names;
mod categories;
mod channels;
mod component_proposals;
mod components;
mod costs;
mod deletions;
mod doses;
mod exports;
mod fixed_charges;
mod forecast;
mod forecast_charges;
mod forecast_dossier;
mod forecast_figures;
mod forecast_investments;
mod forecast_scenarios;
mod forecast_workbook;
mod full_costs;
mod icons;
mod input;
mod invoice_proposal;
mod invoice_recorded;
mod invoice_reviewed;
mod invoices;
mod journal;
mod journal_said;
mod kwh_price;
mod label_sheet;
mod menus;
mod moves;
mod offer_comparison;
mod offers;
mod old_prices;
mod photo_reading;
mod printed_sheet;
mod printing;
mod product_labels;
mod products_to_sell;
mod purchase_prices;
mod recipe_channels;
mod recipe_draft;
mod recipe_label;
mod recipe_list;
mod recipes;
mod request_reading;
mod requested;
mod requests;
mod sales;
mod search;
mod settings_window;
mod sheet;
mod sidebar;
mod spending;
mod station_preferences;
mod step_appliances;
mod step_costs;
mod steps;
mod supplier_report;
mod suppliers;
mod undo;
mod unit_prices;
mod updates;
mod variants;
mod venue;
mod window_labels;
mod work_settings;

pub use about::{StationSource, about_inner};
pub use allergen_poster::{allergen_poster_inner, write_allergen_poster_inner};
pub use appearance::{choose_appearance_inner, read_appearance_inner};
pub use appliances::{
    change_appliance_inner, create_appliance_inner, delete_appliance_inner, list_appliances_inner,
    rename_appliance_inner,
};
pub use article_facts::preview_label_name_inner;
pub use articles::{
    change_article_inner, change_article_on_its_page_inner, create_article_inner,
    delete_article_inner, list_articles_inner, list_shown_articles_inner,
    read_article_facts_with_exact_inner, read_article_inner, read_article_on_its_page_inner,
    read_article_uses_inner,
};
pub use assistant::{
    ReadingsOfTheStation, read_assistant_settings_inner, read_readings_of_the_month_inner,
    remove_assistant_key_inner, save_assistant_key_inner,
};
pub use assistant_names::name_assistant_inner;
pub use categories::{
    change_category_inner, create_category_inner, list_categories_inner,
    list_recipes_by_category_inner, move_category_inner,
};
pub use channels::{
    change_channel_inner, channel_asked_inner, create_channel_inner, delete_channel_inner,
    list_channels_inner, list_channels_with_exact_inner, read_channel_inner,
};
pub use component_proposals::{
    PROPOSALS_PER_KIND, list_component_proposals_inner, list_draft_proposals_inner,
};
pub use components::{
    add_component_inner, add_component_on_its_page_inner, change_component_inner,
    change_component_on_its_page_inner, check_component_quantity_inner,
    nudge_component_quantity_inner, remove_component_inner,
};
pub use costs::{
    list_recipe_costs_inner, read_recipe_cost_and_its_prices_inner, read_recipe_cost_inner,
    read_recipe_cost_on_its_page_inner,
};
pub use deletions::{
    DeletionOf, deletion_of, undo_profitability_deletion_inner, undo_purchasing_deletion_inner,
    undo_recipes_deletion_inner,
};
pub use doses::{change_article_dose_inner, preview_article_dose_inner};
pub use exports::read_last_export_inner;
pub use fixed_charges::{
    add_fixed_charge_amount_inner, check_fixed_charge_amount_inner,
    correct_fixed_charge_amount_inner, create_fixed_charge_inner, delete_fixed_charge_inner,
    list_fixed_charges_inner, list_fixed_charges_with_exact_inner,
    remove_fixed_charge_amount_inner, rename_fixed_charge_inner,
};
pub use forecast::{
    ForecastOperationPorts, ForecastStores, add_forecast_sale_inner, change_calendar_month_inner,
    change_forecast_inner, change_forecast_sale_inner, delete_forecast_sale_inner,
    list_forecast_sales_inner, read_calendar_inner, read_forecast_inner, read_forecast_sale_inner,
    start_forecast_inner, switch_forecast_market_inner, take_last_year_spread_inner,
    undo_forecast_deletion_inner,
};
pub use forecast_charges::{
    add_charge_change_inner, add_forecast_charge_inner, add_staff_member_inner,
    change_forecast_charge_inner, change_staff_member_inner, delete_forecast_charge_inner,
    delete_staff_member_inner, list_forecast_charges_inner, read_forecast_charge_inner,
    read_staff_member_inner, remove_charge_change_inner,
};
pub use forecast_figures::{
    read_forecast_cash_inner, read_forecast_summary_inner, read_forecast_three_years_inner,
    read_forecast_year_inner,
};
pub use forecast_investments::{
    add_aid_inner, add_investment_inner, add_loan_inner, change_aid_inner, change_investment_inner,
    change_loan_inner, change_own_contribution_inner, delete_aid_inner, delete_investment_inner,
    delete_loan_inner, financing_of_the_kind_inner, list_investments_inner, read_financing_inner,
    read_investment_inner, read_loan_inner,
};
pub use forecast_scenarios::{
    add_scenario_change_inner, create_scenario_inner, delete_scenario_inner,
    list_scenario_choices_inner, list_scenarios_inner, read_base_scenario_inner,
    read_scenario_inner, read_sensitivity_inner, remove_scenario_change_inner,
    rename_scenario_inner,
};
pub use label_sheet::LabelSheet;
pub use product_labels::{PRODUCT_LABELS, product_labels_inner, write_product_labels_inner};
pub use window_labels::{WINDOW_LABELS, window_labels_inner, write_window_labels_inner};
// The reads of the forecast with the exact values beside their figures, for the assistant
// (CPT-27.17).
pub use forecast::{list_forecast_sales_with_exact_inner, read_forecast_sale_with_exact_inner};
pub use forecast_charges::{
    list_forecast_charges_with_exact_inner, read_staff_member_with_exact_inner,
};
pub use forecast_dossier::{export_forecast_dossier_inner, forecast_dossier_inner};
pub use forecast_figures::{
    read_forecast_cash_with_exact_inner, read_forecast_summary_with_exact_inner,
    read_forecast_three_years_with_exact_inner, read_forecast_year_with_exact_inner,
};
pub use forecast_investments::{
    list_investments_with_exact_inner, read_financing_with_exact_inner,
    read_investment_with_exact_inner, read_loan_with_exact_inner,
};
pub use forecast_scenarios::{read_scenario_with_exact_inner, read_sensitivity_with_exact_inner};
pub use forecast_workbook::{
    export_forecast_workbook_inner, forecast_workbook_inner, read_forecast_export_inner,
};
pub use full_costs::{
    list_full_costs_inner, list_recipe_tiles_on_channel_inner, read_full_cost_inner,
    read_full_cost_with_exact_inner, read_margins_of_product_inner,
    read_margins_of_product_with_exact_inner, read_margins_on_channel_inner,
};
pub use icons::search_icons_inner;
pub use invoice_recorded::{read_invoice_line_change_inner, record_invoice_inner};
pub use invoice_reviewed::{
    DrawnPage, InvoiceFileOpening, InvoicePages, InvoiceStores, change_invoice_inner,
    correct_invoice_line_inner, create_article_for_invoice_line_inner, discard_invoice_inner,
    leave_invoice_line_inner, link_invoice_line_inner, open_invoice_file_inner, read_invoice_inner,
    read_invoice_line_first_offer_inner, read_invoice_preview_inner, read_invoice_with_exact_inner,
    unlink_invoice_line_inner,
};
#[cfg(feature = "desktop")]
pub use invoices::tauri_commands as invoices_commands;
pub use invoices::{
    ChosenInvoiceFiles, InvoiceFilesPanel, choose_invoice_files_inner, list_invoices_inner,
    list_invoices_with_exact_inner, read_invoice_files_inner, retry_invoice_reading_inner,
};
pub use journal::{list_actors_inner, list_changes_inner, list_shown_changes_inner};
pub use kwh_price::{
    correct_kwh_price_inner, read_kwh_price_inner, read_kwh_price_with_exact_inner,
    remove_kwh_price_inner, set_kwh_price_inner,
};
pub use menus::{
    MenuItemsShown, enable_menu_items_inner, open_component_menu_inner, open_recipe_card_menu_inner,
};
pub use moves::{
    ArticleMergeAsked, OfferMoveAsked, merge_articles_inner, move_offer_inner,
    preview_article_merge_inner, preview_offer_move_inner,
};
pub use offer_comparison::{
    compare_offers_of_article_inner, compare_offers_of_article_with_exact_inner,
    read_last_price_change_of_article_inner, read_last_price_change_of_article_with_exact_inner,
};
pub use offers::{
    add_offer_inner, change_offer_inner, choose_preferred_offer_inner, delete_offer_inner,
    list_offers_and_variants_of_article_inner, list_offers_of_article_inner,
    list_shown_offers_of_article_inner, product_page_of_offer_inner,
};
pub use old_prices::{read_old_price_setting_inner, set_old_price_after_inner};
#[cfg(feature = "desktop")]
pub use photo_reading::tauri_commands as photo_reading_commands;
pub use photo_reading::{
    PhotoReader, cancel_photo_reading_inner, forgotten_once_created, read_photo_reading_inner,
    read_reading_photo_inner, start_photo_reading_inner,
};
pub use printed_sheet::{printed_sheet_inner, write_printed_sheet_inner};
pub use printing::{
    A_DOCUMENT, COPIES_MESSAGE, PRINT_FAILED_MESSAGE, UNKNOWN_DOCUMENT_MESSAGE,
    list_printers_inner, print_document_inner, save_document_inner, unknown_printer_message,
};
pub use products_to_sell::{
    list_packaging_choices_inner, list_products_to_sell_inner, list_vat_rate_choices_inner,
    read_products_sold_on_channel_inner, read_products_sold_on_channel_with_exact_inner,
};
pub use purchase_prices::{
    add_purchase_price_inner, correct_purchase_price_inner, list_purchase_prices_of_offer_inner,
    list_shown_purchase_prices_of_offer_inner, remove_purchase_price_inner,
};
pub use recipe_channels::{read_channels_of_recipe_inner, read_margin_of_a_sale_inner};
pub use recipe_draft::{
    DraftCreationPorts, KnownToADraft, create_recipe_from_draft_inner, draft_of_a_sheet_inner,
    draft_shown, known_to_a_draft,
};
pub use recipe_label::{
    read_recipe_allergens_inner, read_recipe_label_inner, read_recipe_label_with_exact_inner,
    read_recipe_values_inner,
};
pub use recipe_list::{list_recipe_tiles_inner, list_shown_recipes_inner, recipes_counted_inner};
pub use recipes::{
    change_recipe_inner, change_recipe_on_its_page_inner, create_recipe_inner, delete_recipe_inner,
    duplicate_recipe_inner, list_recipes_inner, read_expanded_recipe_inner, read_recipe_inner,
    read_recipe_on_its_page_inner, read_recipe_uses_inner,
};
pub use request_reading::read_request_inner;
pub use requested::{
    DELETABLE_KINDS, FORECAST_CHARGE_CHANGE_KIND, FORECAST_SCENARIO_CHANGE_KIND,
    OperationsOfTheRequests, SqlitePurchasingPorts, owner_of_a_change, whole_recipe_read,
};
pub use requests::{
    accept_request_inner, ask_request_inner, list_requests_inner, list_requests_of_a_page_inner,
    refuse_request_inner, request_line_inner, request_waiting_said, requests_to_validate_said,
};
pub use sales::{
    add_packaging_inner, change_packaging_quantity_inner, change_product_vat_rate_inner,
    change_selling_price_inner, choose_packaging_inner, packaging_to_remove_inner,
    remove_packaging_inner, sale_to_stop_inner, sell_product_inner, stop_selling_inner,
};
pub use search::search_everything_inner;
pub use settings_window::{
    CLAUDE_EXTENSION, MCP_SERVER_BINARY, install_in_claude_inner, mcp_server_beside_this_binary,
    open_in_claude, put_on_the_pasteboard, read_assistant_entry_inner, read_data_folder_inner,
    show_in_the_finder,
};
pub use sheet::{Printing, read_shown_recipe_sheet_inner};
pub use sidebar::{ShownOn, read_sidebar_inner};
pub use spending::{
    read_spending_inner, read_spending_of_supplier_inner,
    read_spending_of_supplier_with_exact_inner, read_spending_with_exact_inner,
};
pub use station_preferences::{
    PreferencesRead, choose_channel_inner, choose_channel_read, choose_counted_parts_inner,
    choose_counted_parts_read, read_station_preferences_inner, station_preferences_read,
};
pub use step_appliances::link_name_to_appliance_inner;
pub use step_costs::{
    check_appliance_energy_inner, read_appliances_page_inner,
    read_appliances_page_with_exact_inner, read_step_costs_inner,
};
pub use steps::{
    add_step_inner, add_step_on_its_page_inner, change_step_inner, change_step_on_its_page_inner,
    move_step_inner, move_step_on_its_page_inner, remove_step_inner, remove_step_on_its_page_inner,
};
pub use supplier_report::{
    read_purchases_of_supplier_inner, read_purchases_of_supplier_with_exact_inner,
    read_supplier_report_inner, read_supplier_report_with_exact_inner,
};
pub use suppliers::{
    change_supplier_inner, create_supplier_inner, delete_supplier_inner,
    list_shown_suppliers_inner, list_suppliers_inner, read_supplier_inner,
};
pub use undo::{UndoReadPorts, read_write_to_undo_inner, undo_write_inner};
pub use unit_prices::read_unit_price_of_article_inner;
pub use updates::{
    checked_shown, choose_automatic_update_check_inner, read_update_ready_inner,
    read_updates_inner, status_shown,
};
pub use variants::{
    add_variant_inner, change_variant_inner, choose_variant_for_article_inner,
    create_variants_inner, delete_variant_inner,
};
pub use venue::{change_venue_inner, list_time_zones_inner, read_venue_inner, time_zone_shown};
pub use work_settings::{
    correct_production_hours_inner, correct_target_hourly_rate_inner, read_work_settings_inner,
    read_work_settings_with_exact_inner, remove_production_hours_inner,
    remove_target_hourly_rate_inner, set_production_hours_inner, set_target_hourly_rate_inner,
};

/// The commands of the interface, registered in the application (`desktop.rs`) and written as
/// TypeScript by `tests/codegen.rs`. A command added here is also allowed to the window that calls
/// it: its name in `COMMANDS` of `build.rs` and its `allow-` permission in the capability of that
/// window, `capabilities/default.json` for the main window, `capabilities/settings.json` for
/// Réglages, `capabilities/update.json` for the window of the notes of an update.
#[cfg(feature = "desktop")]
pub fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(tauri_specta::collect_commands![
            about::about,
            appearance::tauri_commands::read_appearance,
            appearance::tauri_commands::choose_appearance,
            old_prices::tauri_commands::read_old_price_setting,
            old_prices::tauri_commands::set_old_price_after,
            assistant_names::tauri_commands::name_assistant,
            articles::tauri_commands::list_articles,
            articles::tauri_commands::read_article,
            articles::tauri_commands::read_article_uses,
            articles::tauri_commands::create_article,
            articles::tauri_commands::change_article,
            article_facts::tauri_commands::preview_label_name,
            articles::tauri_commands::delete_article,
            suppliers::tauri_commands::list_suppliers,
            suppliers::tauri_commands::read_supplier,
            suppliers::tauri_commands::create_supplier,
            suppliers::tauri_commands::change_supplier,
            suppliers::tauri_commands::delete_supplier,
            deletions::tauri_commands::undo_deletion,
            offers::tauri_commands::list_offers_of_article,
            offers::tauri_commands::add_offer,
            offers::tauri_commands::choose_preferred_offer,
            offers::tauri_commands::change_offer,
            offers::tauri_commands::delete_offer,
            variants::tauri_commands::create_variants,
            variants::tauri_commands::add_variant,
            variants::tauri_commands::change_variant,
            variants::tauri_commands::choose_variant_for_article,
            variants::tauri_commands::delete_variant,
            offers::tauri_commands::open_product_page,
            purchase_prices::tauri_commands::list_purchase_prices_of_offer,
            purchase_prices::tauri_commands::add_purchase_price,
            purchase_prices::tauri_commands::correct_purchase_price,
            purchase_prices::tauri_commands::remove_purchase_price,
            unit_prices::tauri_commands::read_unit_price_of_article,
            recipes::tauri_commands::list_recipes,
            sidebar::tauri_commands::read_sidebar,
            exports::tauri_commands::start_export,
            exports::tauri_commands::start_import,
            exports::tauri_commands::read_last_export,
            settings_window::tauri_commands::read_data_folder,
            settings_window::tauri_commands::show_data_folder,
            settings_window::tauri_commands::read_assistant_entry,
            settings_window::tauri_commands::copy_assistant_entry,
            settings_window::tauri_commands::install_in_claude,
            settings_window::tauri_commands::open_settings,
            updates::tauri_commands::read_updates,
            updates::tauri_commands::read_update_ready,
            updates::tauri_commands::check_for_updates,
            updates::tauri_commands::choose_automatic_update_check,
            updates::tauri_commands::restart_to_update,
            updates::tauri_commands::open_update_notes,
            updates::tauri_commands::close_update_notes,
            search::tauri_commands::search_everything,
            menus::tauri_commands::enable_menu_items,
            menus::tauri_commands::open_recipe_card_menu,
            menus::tauri_commands::open_component_menu,
            station_preferences::tauri_commands::read_station_preferences,
            station_preferences::tauri_commands::choose_counted_parts,
            station_preferences::tauri_commands::choose_channel,
            icons::tauri_commands::search_icons,
            recipes::tauri_commands::read_recipe,
            recipes::tauri_commands::read_expanded_recipe,
            recipes::tauri_commands::read_recipe_uses,
            recipes::tauri_commands::create_recipe,
            recipes::tauri_commands::change_recipe,
            recipes::tauri_commands::duplicate_recipe,
            recipes::tauri_commands::delete_recipe,
            sheet::tauri_commands::read_recipe_sheet,
            printed_sheet::tauri_commands::write_printed_sheet,
            recipe_label::tauri_commands::read_recipe_allergens,
            recipe_label::tauri_commands::read_recipe_values,
            recipe_label::tauri_commands::read_recipe_label,
            allergen_poster::tauri_commands::write_allergen_poster,
            window_labels::tauri_commands::write_window_labels,
            product_labels::tauri_commands::write_product_labels,
            components::tauri_commands::add_component,
            components::tauri_commands::change_component,
            components::tauri_commands::check_component_quantity,
            components::tauri_commands::nudge_component_quantity,
            components::tauri_commands::remove_component,
            costs::tauri_commands::read_recipe_cost,
            full_costs::tauri_commands::read_full_cost,
            full_costs::tauri_commands::list_full_costs,
            full_costs::tauri_commands::read_margins_of_product,
            full_costs::tauri_commands::read_margins_on_channel,
            full_costs::tauri_commands::list_recipe_tiles_on_channel,
            component_proposals::tauri_commands::list_component_proposals,
            component_proposals::tauri_commands::list_draft_proposals,
            steps::tauri_commands::add_step,
            steps::tauri_commands::change_step,
            steps::tauri_commands::move_step,
            steps::tauri_commands::remove_step,
            step_appliances::tauri_commands::link_name_to_appliance,
            step_costs::tauri_commands::read_step_costs,
            categories::tauri_commands::list_categories,
            categories::tauri_commands::create_category,
            categories::tauri_commands::change_category,
            categories::tauri_commands::move_category,
            journal::tauri_commands::list_changes,
            journal::tauri_commands::list_actors,
            undo::tauri_commands::read_write_to_undo,
            undo::tauri_commands::undo_write,
            requests::tauri_commands::list_requests,
            requests::tauri_commands::accept_request,
            requests::tauri_commands::refuse_request,
            request_reading::tauri_commands::read_request,
            assistant::read_assistant_settings,
            assistant::save_assistant_key,
            assistant::remove_assistant_key,
            assistant::read_readings_of_the_month,
            photo_reading::tauri_commands::choose_recipe_photo,
            photo_reading::tauri_commands::start_photo_reading,
            photo_reading::tauri_commands::read_photo_reading,
            photo_reading::tauri_commands::read_reading_photo,
            photo_reading::tauri_commands::cancel_photo_reading,
            photo_reading::tauri_commands::create_recipe_from_draft,
            venue::tauri_commands::read_venue,
            venue::tauri_commands::change_venue,
            venue::tauri_commands::list_time_zones,
            work_settings::tauri_commands::read_work_settings,
            work_settings::tauri_commands::set_target_hourly_rate,
            work_settings::tauri_commands::correct_target_hourly_rate,
            work_settings::tauri_commands::remove_target_hourly_rate,
            work_settings::tauri_commands::set_production_hours,
            work_settings::tauri_commands::correct_production_hours,
            work_settings::tauri_commands::remove_production_hours,
            fixed_charges::tauri_commands::list_fixed_charges,
            fixed_charges::tauri_commands::create_fixed_charge,
            fixed_charges::tauri_commands::rename_fixed_charge,
            fixed_charges::tauri_commands::delete_fixed_charge,
            fixed_charges::tauri_commands::add_fixed_charge_amount,
            fixed_charges::tauri_commands::correct_fixed_charge_amount,
            fixed_charges::tauri_commands::remove_fixed_charge_amount,
            fixed_charges::tauri_commands::check_fixed_charge_amount,
            appliances::tauri_commands::list_appliances,
            appliances::tauri_commands::create_appliance,
            appliances::tauri_commands::rename_appliance,
            appliances::tauri_commands::change_appliance,
            appliances::tauri_commands::delete_appliance,
            step_costs::tauri_commands::check_appliance_energy,
            step_costs::tauri_commands::read_appliances_page,
            kwh_price::tauri_commands::read_kwh_price,
            kwh_price::tauri_commands::set_kwh_price,
            kwh_price::tauri_commands::correct_kwh_price,
            kwh_price::tauri_commands::remove_kwh_price,
            channels::tauri_commands::list_channels,
            channels::tauri_commands::read_channel,
            channels::tauri_commands::create_channel,
            channels::tauri_commands::change_channel,
            channels::tauri_commands::delete_channel,
            sales::tauri_commands::sell_product,
            sales::tauri_commands::change_selling_price,
            sales::tauri_commands::change_product_vat_rate,
            sales::tauri_commands::stop_selling,
            sales::tauri_commands::add_packaging,
            sales::tauri_commands::change_packaging_quantity,
            sales::tauri_commands::remove_packaging,
            sales::tauri_commands::choose_packaging,
            products_to_sell::tauri_commands::list_products_to_sell,
            products_to_sell::tauri_commands::list_vat_rate_choices,
            products_to_sell::tauri_commands::list_packaging_choices,
            products_to_sell::tauri_commands::read_products_sold_on_channel,
            recipe_channels::tauri_commands::read_channels_of_recipe,
            recipe_channels::tauri_commands::read_margin_of_a_sale,
            supplier_report::tauri_commands::read_supplier_report,
            supplier_report::tauri_commands::read_purchases_of_supplier,
            offer_comparison::tauri_commands::compare_offers_of_article,
            offer_comparison::tauri_commands::read_last_price_change_of_article,
            moves::tauri_commands::move_offer,
            moves::tauri_commands::preview_offer_move,
            moves::tauri_commands::preview_article_merge,
            moves::tauri_commands::merge_articles,
            doses::tauri_commands::preview_article_dose,
            doses::tauri_commands::change_article_dose,
            invoices::tauri_commands::choose_invoice_files,
            invoices::tauri_commands::read_invoice_files,
            invoices::tauri_commands::retry_invoice_reading,
            invoices::tauri_commands::list_invoices,
            invoice_reviewed::tauri_commands::read_invoice,
            invoice_reviewed::tauri_commands::read_invoice_preview,
            invoice_reviewed::tauri_commands::open_invoice_file,
            invoice_reviewed::tauri_commands::change_invoice,
            invoice_reviewed::tauri_commands::correct_invoice_line,
            invoice_reviewed::tauri_commands::link_invoice_line,
            invoice_reviewed::tauri_commands::create_article_for_invoice_line,
            invoice_reviewed::tauri_commands::read_invoice_line_first_offer,
            invoice_reviewed::tauri_commands::leave_invoice_line,
            invoice_reviewed::tauri_commands::unlink_invoice_line,
            invoice_reviewed::tauri_commands::discard_invoice,
            invoice_recorded::tauri_commands::read_invoice_line_change,
            invoice_recorded::tauri_commands::record_invoice,
            spending::tauri_commands::read_spending,
            spending::tauri_commands::read_spending_of_supplier,
            forecast::tauri_commands::read_forecast,
            forecast::tauri_commands::start_forecast,
            forecast::tauri_commands::change_forecast,
            forecast::tauri_commands::list_forecast_sales,
            forecast::tauri_commands::read_forecast_sale,
            forecast::tauri_commands::add_forecast_sale,
            forecast::tauri_commands::change_forecast_sale,
            forecast::tauri_commands::switch_forecast_market,
            forecast::tauri_commands::take_last_year_spread,
            forecast::tauri_commands::delete_forecast_sale,
            forecast::tauri_commands::read_calendar,
            forecast::tauri_commands::change_calendar_month,
            forecast_charges::tauri_commands::list_forecast_charges,
            forecast_charges::tauri_commands::read_forecast_charge,
            forecast_charges::tauri_commands::add_forecast_charge,
            forecast_charges::tauri_commands::change_forecast_charge,
            forecast_charges::tauri_commands::add_charge_change,
            forecast_charges::tauri_commands::remove_charge_change,
            forecast_charges::tauri_commands::delete_forecast_charge,
            forecast_charges::tauri_commands::read_staff_member,
            forecast_charges::tauri_commands::add_staff_member,
            forecast_charges::tauri_commands::change_staff_member,
            forecast_charges::tauri_commands::delete_staff_member,
            forecast_investments::tauri_commands::list_investments,
            forecast_investments::tauri_commands::read_investment,
            forecast_investments::tauri_commands::add_investment,
            forecast_investments::tauri_commands::change_investment,
            forecast_investments::tauri_commands::delete_investment,
            forecast_investments::tauri_commands::read_financing,
            forecast_investments::tauri_commands::read_loan,
            forecast_investments::tauri_commands::change_own_contribution,
            forecast_investments::tauri_commands::add_loan,
            forecast_investments::tauri_commands::change_loan,
            forecast_investments::tauri_commands::delete_loan,
            forecast_investments::tauri_commands::add_aid,
            forecast_investments::tauri_commands::change_aid,
            forecast_investments::tauri_commands::delete_aid,
            forecast_figures::tauri_commands::read_forecast_summary,
            forecast_figures::tauri_commands::read_forecast_year,
            forecast_figures::tauri_commands::read_forecast_cash,
            forecast_figures::tauri_commands::read_forecast_three_years,
            forecast_scenarios::tauri_commands::list_scenarios,
            forecast_scenarios::tauri_commands::read_scenario,
            forecast_scenarios::tauri_commands::create_scenario,
            forecast_scenarios::tauri_commands::rename_scenario,
            forecast_scenarios::tauri_commands::delete_scenario,
            forecast_scenarios::tauri_commands::add_scenario_change,
            forecast_scenarios::tauri_commands::remove_scenario_change,
            forecast_scenarios::tauri_commands::read_sensitivity,
            forecast_scenarios::tauri_commands::read_base_scenario,
            forecast_scenarios::tauri_commands::list_scenario_choices,
            forecast_workbook::tauri_commands::read_forecast_export,
            forecast_workbook::tauri_commands::export_forecast_workbook,
            forecast_dossier::tauri_commands::export_forecast_dossier,
            printing::tauri_commands::list_printers,
            printing::tauri_commands::print_document,
            printing::tauri_commands::save_document,
        ])
        // A command's failure resolves to `{ status: "error", error: ErrorDto }`, typed, rather
        // than rejecting with an untyped value.
        .error_handling(tauri_specta::ErrorHandlingMode::Result)
        // One type per wire type, as the routes had: a command reads its arguments and answers
        // its value, each type crossing in one direction only.
        .disable_serde_phases()
}

/// Writes the TypeScript bindings of the commands to `path`.
#[cfg(feature = "desktop")]
pub fn export_bindings(path: &std::path::Path) -> Result<(), specta_typescript::Error> {
    specta_builder().export(specta_typescript::Typescript::default(), path)
}
