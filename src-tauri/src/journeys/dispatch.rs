//! A command of the interface to the `*_inner` operation its Tauri command calls, written to mirror
//! that command: the same operation on the same ports, its answer and its error serialized as
//! Tauri serializes them. The routes are one list, from which `routes!` writes the `match`,
//! `SERVED` and `ARGUMENTS`; `tests/journeys_shell.rs` holds `SERVED` to the commands of the
//! bindings and `ARGUMENTS` to the keys each call of the bindings sends, so a command added to the
//! application and forgotten here, or an argument named otherwise, fails a test that names it.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use comptoir_labelling::LabellingPorts;

use super::Shell;
use crate::commands::preview_label_name_inner;
use crate::commands::write_printed_sheet_inner;
use crate::commands::{
    ArticleMergeAsked, DeletionOf, OfferMoveAsked, change_article_dose_inner, deletion_of,
    merge_articles_inner, move_offer_inner, preview_article_dose_inner,
    preview_article_merge_inner, preview_offer_move_inner, undo_profitability_deletion_inner,
    undo_purchasing_deletion_inner, undo_recipes_deletion_inner,
};
use crate::commands::{
    DraftCreationPorts, Printing, ShownOn, about_inner, add_component_on_its_page_inner,
    add_offer_inner, add_purchase_price_inner, add_step_on_its_page_inner,
    cancel_photo_reading_inner, change_article_on_its_page_inner, change_category_inner,
    change_component_on_its_page_inner, change_offer_inner, change_recipe_on_its_page_inner,
    change_step_on_its_page_inner, change_supplier_inner, check_component_quantity_inner,
    choose_appearance_inner, choose_preferred_offer_inner, correct_purchase_price_inner,
    create_article_inner, create_category_inner, create_recipe_from_draft_inner,
    create_recipe_inner, create_supplier_inner, delete_article_inner, delete_offer_inner,
    delete_recipe_inner, delete_supplier_inner, duplicate_recipe_inner, forgotten_once_created,
    link_name_to_appliance_inner, list_actors_inner, list_categories_inner,
    list_component_proposals_inner, list_draft_proposals_inner, list_recipe_tiles_inner,
    list_shown_articles_inner, list_shown_changes_inner, list_shown_offers_of_article_inner,
    list_shown_purchase_prices_of_offer_inner, list_shown_suppliers_inner, move_category_inner,
    move_step_on_its_page_inner, name_assistant_inner, nudge_component_quantity_inner,
    product_page_of_offer_inner, read_appearance_inner, read_article_on_its_page_inner,
    read_article_uses_inner, read_assistant_settings_inner, read_expanded_recipe_inner,
    read_last_export_inner, read_old_price_setting_inner, read_photo_reading_inner,
    read_reading_photo_inner, read_readings_of_the_month_inner, read_recipe_allergens_inner,
    read_recipe_cost_on_its_page_inner, read_recipe_label_inner, read_recipe_on_its_page_inner,
    read_recipe_uses_inner, read_recipe_values_inner, read_shown_recipe_sheet_inner,
    read_sidebar_inner, read_supplier_inner, read_unit_price_of_article_inner,
    remove_assistant_key_inner, remove_component_inner, remove_purchase_price_inner,
    remove_step_on_its_page_inner, save_assistant_key_inner, set_old_price_after_inner,
    start_photo_reading_inner,
};
use crate::commands::{
    InvoiceFilesPanel, choose_invoice_files_inner, list_invoices_inner, read_invoice_files_inner,
    retry_invoice_reading_inner,
};
use crate::commands::{UndoReadPorts, read_write_to_undo_inner, undo_write_inner};
use crate::commands::{
    accept_request_inner, list_requests_inner, read_request_inner, refuse_request_inner,
};
use crate::commands::{
    add_aid_inner, add_investment_inner, add_loan_inner, change_aid_inner, change_investment_inner,
    change_loan_inner, change_own_contribution_inner, delete_aid_inner, delete_investment_inner,
    delete_loan_inner, list_investments_inner, read_financing_inner, read_investment_inner,
    read_loan_inner,
};
use crate::commands::{
    add_charge_change_inner, add_forecast_charge_inner, add_staff_member_inner,
    change_forecast_charge_inner, change_staff_member_inner, delete_forecast_charge_inner,
    delete_staff_member_inner, list_forecast_charges_inner, read_forecast_charge_inner,
    read_staff_member_inner, remove_charge_change_inner,
};
use crate::commands::{
    add_fixed_charge_amount_inner, add_variant_inner, change_variant_inner, change_venue_inner,
    check_fixed_charge_amount_inner, choose_variant_for_article_inner,
    correct_fixed_charge_amount_inner, correct_production_hours_inner,
    correct_target_hourly_rate_inner, create_fixed_charge_inner, create_variants_inner,
    delete_fixed_charge_inner, delete_variant_inner, list_fixed_charges_inner,
    list_time_zones_inner, read_venue_inner, read_work_settings_inner,
    remove_fixed_charge_amount_inner, remove_production_hours_inner,
    remove_target_hourly_rate_inner, rename_fixed_charge_inner, set_production_hours_inner,
    set_target_hourly_rate_inner,
};
use crate::commands::{
    add_forecast_sale_inner, change_calendar_month_inner, change_forecast_inner,
    change_forecast_sale_inner, delete_forecast_sale_inner, list_forecast_sales_inner,
    read_calendar_inner, read_forecast_inner, read_forecast_sale_inner, start_forecast_inner,
    switch_forecast_market_inner, take_last_year_spread_inner,
};
use crate::commands::{
    add_packaging_inner, change_channel_inner, change_packaging_quantity_inner,
    change_product_vat_rate_inner, change_selling_price_inner, choose_packaging_inner,
    create_channel_inner, delete_appliance_inner, delete_channel_inner, list_channels_inner,
    read_channel_inner, remove_packaging_inner, sell_product_inner, stop_selling_inner,
};
use crate::commands::{
    add_scenario_change_inner, create_scenario_inner, delete_scenario_inner,
    list_scenario_choices_inner, list_scenarios_inner, read_base_scenario_inner,
    read_scenario_inner, read_sensitivity_inner, remove_scenario_change_inner,
    rename_scenario_inner,
};
use crate::commands::{
    change_appliance_inner, correct_kwh_price_inner, create_appliance_inner, list_appliances_inner,
    read_kwh_price_inner, remove_kwh_price_inner, rename_appliance_inner, set_kwh_price_inner,
};
use crate::commands::{
    change_invoice_inner, correct_invoice_line_inner, create_article_for_invoice_line_inner,
    discard_invoice_inner, leave_invoice_line_inner, link_invoice_line_inner,
    open_invoice_file_inner, read_invoice_inner, read_invoice_line_change_inner,
    read_invoice_line_first_offer_inner, read_invoice_preview_inner, record_invoice_inner,
    unlink_invoice_line_inner,
};
use crate::commands::{
    check_appliance_energy_inner, read_appliances_page_inner, read_step_costs_inner,
};
use crate::commands::{
    choose_automatic_update_check_inner, read_update_ready_inner, read_updates_inner,
};
use crate::commands::{
    choose_channel_inner, choose_counted_parts_inner, read_station_preferences_inner,
};
use crate::commands::{compare_offers_of_article_inner, read_last_price_change_of_article_inner};
use crate::commands::{
    enable_menu_items_inner, mcp_server_beside_this_binary, open_component_menu_inner,
    open_recipe_card_menu_inner, read_assistant_entry_inner, read_data_folder_inner,
    search_everything_inner, search_icons_inner,
};
use crate::commands::{
    export_forecast_dossier_inner, export_forecast_workbook_inner, read_forecast_export_inner,
};
use crate::commands::{
    list_full_costs_inner, list_recipe_tiles_on_channel_inner, read_full_cost_inner,
    read_margins_of_product_inner, read_margins_on_channel_inner,
};
use crate::commands::{
    list_packaging_choices_inner, list_products_to_sell_inner, list_vat_rate_choices_inner,
    read_products_sold_on_channel_inner,
};
use crate::commands::{
    list_printers_inner, print_document_inner, save_document_inner, write_allergen_poster_inner,
    write_product_labels_inner, write_window_labels_inner,
};
use crate::commands::{read_channels_of_recipe_inner, read_margin_of_a_sale_inner};
use crate::commands::{
    read_forecast_cash_inner, read_forecast_summary_inner, read_forecast_three_years_inner,
    read_forecast_year_inner,
};
use crate::commands::{read_purchases_of_supplier_inner, read_supplier_report_inner};
use crate::commands::{read_spending_inner, read_spending_of_supplier_inner};
use crate::contract::{ErrorDto, ProductLabelsOfARecipe, WindowLabelsOfARecipe};
use crate::export::{ExportDialogs, ExportSaid, SavedFile};
use crate::forecast_ports;
use crate::labelling::LabellingOnSqlite;
use crate::printing::{PrintJob, PrintRefused, Printer, Printers};
use crate::profitability::{CostsPorts, FullCostsPorts};
use crate::purchasing::WhatFollowsADoseInTheContexts;
use crate::recipes::IngredientsOfPurchasing;
use crate::updates::AutomaticCheckFile;
use crate::venue::VatOfTheVenue;
use comptoir_journal::Source;

/// The open panel of the journeys, which no person answers: as if it were cancelled.
struct NoOpenPanel;

impl InvoiceFilesPanel for NoOpenPanel {
    async fn chosen_files(&self) -> Option<Vec<std::path::PathBuf>> {
        None
    }
}

/// Why a call answered no value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The operation answered its error, the one its Tauri command answers.
    Answered(ErrorDto),
    /// The shell has no command of that name.
    UnknownCommand(String),
    /// An argument is missing or cannot be read as the command's type: refused before the
    /// operation runs, as Tauri refuses it, with why.
    Unreadable(String),
}

/// Writes `SERVED`, `ARGUMENTS` and `dispatch` from one list of routes, so the commands the shell
/// says it serves, and the arguments it says each takes, are the ones it matches and reads. A route
/// names its command, the arguments of its Tauri command, which it reads into variables of those
/// names, and the expression that answers with `answer`.
macro_rules! routes {
    ($shell:ident; $($name:literal ($($key:ident),*) => $route:expr;)*) => {
        /// Every command the shell serves, in the order of its routes.
        pub const SERVED: &[&str] = &[$($name),*];

        /// The arguments of each command the shell serves, named as its Tauri command names them;
        /// the interface sends each under `key_of` its name.
        pub const ARGUMENTS: &[(&str, &[&str])] = &[$(($name, &[$(stringify!($key)),*])),*];

        /// Runs the operation of `command` on the shell's ports with its `arguments`, the object
        /// the interface gave `invoke`.
        pub async fn dispatch(
            $shell: &Shell,
            command: &str,
            arguments: Value,
        ) -> Result<Value, Failure> {
            match command {
                // Each operation on the heap, so that the future of the dispatch stays the size of
                // one box whatever the number of its routes.
                $($name => {
                    $(let $key = argument($name, &arguments, stringify!($key))?;)*
                    Box::pin(async { $route }).await
                })*
                _ => Err(Failure::UnknownCommand(command.to_string())),
            }
        }
    };
}

// The actor of every write is the one the shell's Purchasing, Recipes or venue settings is composed
// with, as the application's.
routes! { shell;
    "about" () => answer(about_inner(&shell.database).await);
    // The page of the journeys has no window whose theme a choice could hold: the appearance is
    // kept in the folder of the journey's data, as the desktop keeps it.
    "read_appearance" () => {
        answer(read_appearance_inner(crate::export::folder_of_the_data(&shell.database), true))
    };
    "choose_appearance" (appearance) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(choose_appearance_inner(folder, appearance))
    };
    "read_old_price_setting" () => {
        answer(read_old_price_setting_inner(crate::export::folder_of_the_data(&shell.database)))
    };
    "set_old_price_after" (days) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(set_old_price_after_inner(folder, String::as_str(&days)))
    };
    "name_assistant" (declared, name) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(name_assistant_inner(folder, String::as_str(&declared), String::as_str(&name)))
    };
    "list_articles" (filter) => {
        answer(list_shown_articles_inner(&shell.purchasing.ports().await, filter).await)
    };
    "read_article" (id) => {
        answer(read_article_on_its_page_inner(&shell.purchasing.ports().await, id).await)
    };
    "read_article_uses" (id) => {
        answer(read_article_uses_inner(&shell.purchasing.ports().await, id).await)
    };
    "create_article" (creation) => {
        answer(create_article_inner(&shell.purchasing.ports().await, creation).await)
    };
    "change_article" (id, change) => {
        answer(change_article_on_its_page_inner(&shell.purchasing.ports().await, id, change).await)
    };
    "preview_label_name" (typed) => answer(preview_label_name_inner(typed));
    "delete_article" (id) => answer(delete_article_inner(&shell.purchasing.ports().await, id).await);
    "list_suppliers" () => answer(list_shown_suppliers_inner(&shell.purchasing.ports().await).await);
    "read_supplier" (id) => answer(read_supplier_inner(&shell.purchasing.ports().await, id).await);
    "create_supplier" (creation) => {
        answer(create_supplier_inner(&shell.purchasing.ports().await, creation).await)
    };
    "change_supplier" (id, change) => {
        answer(change_supplier_inner(&shell.purchasing.ports().await, id, change).await)
    };
    "delete_supplier" (id) => answer(delete_supplier_inner(&shell.purchasing.ports().await, id).await);
    "undo_deletion" (deletion) => {
        answer(match deletion_of(deletion) {
            DeletionOf::Purchasing(object) => {
                undo_purchasing_deletion_inner(&shell.purchasing.ports().await, object).await
            }
            DeletionOf::Recipes(object) => {
                undo_recipes_deletion_inner(&shell.recipes.ports(), object).await
            }
            DeletionOf::Profitability(object) => {
                undo_profitability_deletion_inner(&shell.venue.ports().await, object).await
            }
            DeletionOf::Forecast(object) => {
                let ports = shell.forecast.ports().await;
                crate::commands::undo_forecast_deletion_inner(ports.unit, ports.actor, object).await
            }
        })
    };
    "list_offers_of_article" (article_id) => {
        answer(list_shown_offers_of_article_inner(&shell.purchasing.ports().await, article_id).await)
    };
    "add_offer" (article_id, addition) => {
        answer(add_offer_inner(&shell.purchasing.ports().await, article_id, addition).await)
    };
    "choose_preferred_offer" (article_id, choice) => {
        answer(choose_preferred_offer_inner(&shell.purchasing.ports().await, article_id, choice).await)
    };
    "change_offer" (id, change) => {
        answer(change_offer_inner(&shell.purchasing.ports().await, id, change).await)
    };
    "delete_offer" (id) => answer(delete_offer_inner(&shell.purchasing.ports().await, id).await);
    "create_variants" (article_id, creation) => {
        answer(create_variants_inner(&shell.purchasing.ports().await, article_id, creation).await)
    };
    "add_variant" (article_id, addition) => {
        answer(add_variant_inner(&shell.purchasing.ports().await, article_id, addition).await)
    };
    "change_variant" (id, change) => {
        answer(change_variant_inner(&shell.purchasing.ports().await, id, change).await)
    };
    "choose_variant_for_article" (id) => {
        answer(choose_variant_for_article_inner(&shell.purchasing.ports().await, id).await)
    };
    "delete_variant" (id) => answer(delete_variant_inner(&shell.purchasing.ports().await, id).await);
    // The page of the journeys opens no browser: the link of the offer is read, and opened nowhere.
    "open_product_page" (id) => {
        answer(
            product_page_of_offer_inner(&shell.purchasing.ports().await, id).await.map(|_link| ()),
        )
    };
    "list_purchase_prices_of_offer" (offer_id) => answer(match shell.journal.ports().await {
        Ok(journal) => list_shown_purchase_prices_of_offer_inner(&shell.purchasing.ports().await, &journal, offer_id).await,
        Err(failure) => Err(failure),
    });
    "add_purchase_price" (offer_id, addition) => {
        answer(add_purchase_price_inner(&shell.purchasing.ports().await, offer_id, addition).await)
    };
    "correct_purchase_price" (id, correction) => {
        answer(correct_purchase_price_inner(&shell.purchasing.ports().await, id, correction).await)
    };
    "remove_purchase_price" (id) => {
        answer(remove_purchase_price_inner(&shell.purchasing.ports().await, id).await)
    };
    "read_unit_price_of_article" (article_id) => {
        answer(read_unit_price_of_article_inner(&shell.purchasing.ports().await, article_id).await)
    };
    "list_recipes" (filter, channel_id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_recipe_tiles_inner(&ports, filter, channel_id, counted_parts).await)
    };
    "read_sidebar" () => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database));
        let forecast = shell.forecast.ports().await;
        answer(read_sidebar_inner(&purchasing, &ports, forecast.unit, shown_on).await)
    };
    "start_export" () => answer(Ok::<(), ErrorDto>(()));
    "start_import" () => answer(Ok::<(), ErrorDto>(()));
    "read_last_export" () => {
        answer(read_last_export_inner(crate::export::folder_of_the_data(&shell.database)))
    };
    // The page of the journeys has no Finder, no pasteboard and no second window: the folder and
    // the entry are written as the desktop writes them, and what macOS would do answers done.
    "read_data_folder" () => {
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(read_data_folder_inner(folder, home.as_deref()))
    };
    "show_data_folder" () => answer(Ok::<(), ErrorDto>(()));
    "read_assistant_entry" () => answer(match mcp_server_beside_this_binary() {
        Ok(server) => read_assistant_entry_inner(&server),
        Err(error) => Err(error),
    });
    "copy_assistant_entry" () => answer(Ok::<(), ErrorDto>(()));
    "install_in_claude" () => answer(Ok::<(), ErrorDto>(()));
    "open_settings" (pane) => {
        let _: Option<crate::contract::SettingsPane> = pane;
        answer(Ok::<(), ErrorDto>(()))
    };
    // The page of the journeys reads no feed and installs nothing: the updates stand as before any
    // check, "Rechercher automatiquement" kept in the folder of the journey's data.
    "read_updates" () => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        let automatic = AutomaticCheckFile::in_folder(folder).read();
        answer(read_updates_inner(&shell.updates, automatic, shell.station_time.today()))
    };
    "read_update_ready" () => answer(read_update_ready_inner(&shell.updates));
    "check_for_updates" () => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        let automatic = AutomaticCheckFile::in_folder(folder).read();
        answer(read_updates_inner(&shell.updates, automatic, shell.station_time.today()))
    };
    "choose_automatic_update_check" (automatic) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(choose_automatic_update_check_inner(folder, automatic))
    };
    "restart_to_update" () => answer(Ok::<(), ErrorDto>(()));
    "open_update_notes" () => answer(Ok::<(), ErrorDto>(()));
    "close_update_notes" () => answer(Ok::<(), ErrorDto>(()));
    "search_everything" (text) => answer(match shell.journal.ports().await {
        Ok(journal) => {
            let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
            search_everything_inner(&purchasing, &recipes, &journal, text).await
        }
        Err(failure) => Err(failure),
    });
    // The journeys have no native menu: what the window asks is read, and nothing is shown.
    "enable_menu_items" (applying) => answer(enable_menu_items_inner(applying).map(|_| ()));
    "open_recipe_card_menu" (menu) => answer(open_recipe_card_menu_inner(&menu).map(|_| ()));
    "open_component_menu" (menu) => answer(open_component_menu_inner(&menu).map(|_| ()));
    // The page of the journeys has no menu bar: the preferences are kept in the folder of the
    // journey's data, as the desktop keeps them.
    "read_station_preferences" () => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(read_station_preferences_inner(folder, &shell.venue.ports().await).await)
    };
    "choose_counted_parts" (counted_parts) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(choose_counted_parts_inner(folder, &shell.venue.ports().await, counted_parts).await)
    };
    "choose_channel" (channel_id) => {
        let folder = crate::export::folder_of_the_data(&shell.database);
        answer(choose_channel_inner(folder, &shell.venue.ports().await, channel_id).await)
    };
    "search_icons" (text) => answer(search_icons_inner(String::as_str(&text)));
    "read_recipe" (id) => answer(read_recipe_on_its_page_inner(&shell.recipes.ports(), id).await);
    "read_expanded_recipe" (id) => {
        answer(read_expanded_recipe_inner(&shell.recipes.ports(), id).await)
    };
    "read_recipe_uses" (id) => answer(read_recipe_uses_inner(&shell.recipes.ports(), id).await);
    "create_recipe" (creation) => {
        answer(create_recipe_inner(&shell.recipes.ports(), creation).await)
    };
    "change_recipe" (id, change) => {
        answer(change_recipe_on_its_page_inner(&shell.recipes.ports(), id, change).await)
    };
    "duplicate_recipe" (id) => answer(duplicate_recipe_inner(&shell.recipes.ports(), id).await);
    "delete_recipe" (id) => answer(delete_recipe_inner(&shell.recipes.ports(), id).await);
    "read_recipe_sheet" (id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        // The browser of the journeys prints the page itself.
        let printing = Printing::Available;
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        answer(
            read_shown_recipe_sheet_inner(
                &recipes,
                LabellingPorts {
                    compositions: &compositions,
                    articles: &articles,
                },
                purchasing.unit,
                purchasing.unit,
                purchasing.station_time,
                printing,
                id,
            )
            .await,
        )
    };
    // No `sips` in the journeys: the first page of the sheet is drawn as a white page.
    "write_printed_sheet" (recipe_id, colour) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        answer(
            write_printed_sheet_inner(
                &recipes,
                LabellingPorts {
                    compositions: &compositions,
                    articles: &articles,
                },
                purchasing.unit,
                purchasing.unit,
                purchasing.unit,
                purchasing.station_time,
                &shell.documents,
                &super::JourneysPages,
                recipe_id,
                colour,
            )
            .await,
        )
    };
    "read_recipe_allergens" (id) => {
        let purchasing = shell.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        answer(read_recipe_allergens_inner(ports, id).await)
    };
    "read_recipe_values" (id) => {
        let purchasing = shell.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        answer(read_recipe_values_inner(ports, id).await)
    };
    "read_recipe_label" (id) => {
        let purchasing = shell.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        let (venue, station_time) = (purchasing.unit, purchasing.station_time);
        answer(read_recipe_label_inner(ports, venue, station_time, id).await)
    };
    // No `sips` in the journeys: the page of the poster is drawn as a white page.
    "write_allergen_poster" (recipe_id, colour) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        let (venue, station_time) = (purchasing.unit, purchasing.station_time);
        answer(
            write_allergen_poster_inner(
                &recipes,
                labelling,
                venue,
                station_time,
                &shell.documents,
                &super::JourneysPages,
                recipe_id,
                colour,
            )
            .await,
        )
    };
    // No `sips` in the journeys: the sheet of the labels is drawn as a white page.
    "write_window_labels" (labels, sheet) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        let labels: Vec<WindowLabelsOfARecipe> = labels;
        answer(
            write_window_labels_inner(
                &recipes,
                labelling,
                purchasing.station_time,
                &shell.documents,
                &super::JourneysPages,
                &labels,
                sheet,
            )
            .await,
        )
    };
    // No `sips` in the journeys: the sheet of the product labels is drawn as a white page.
    "write_product_labels" (labels, made, sheet) => {
        let purchasing = shell.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &shell.database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        let labels: Vec<ProductLabelsOfARecipe> = labels;
        let made: Option<String> = made;
        answer(
            write_product_labels_inner(
                labelling,
                purchasing.unit,
                purchasing.station_time,
                &shell.documents,
                &super::JourneysPages,
                &labels,
                made.as_deref(),
                sheet,
            )
            .await,
        )
    };
    "add_component" (recipe_id, addition) => {
        let ports = shell.recipes.ports();
        answer(add_component_on_its_page_inner(&ports, recipe_id, addition).await)
    };
    "change_component" (recipe_id, id, change) => {
        let ports = shell.recipes.ports();
        answer(change_component_on_its_page_inner(&ports, recipe_id, id, change).await)
    };
    "check_component_quantity" (quantity) => answer(check_component_quantity_inner(quantity));
    "nudge_component_quantity" (recipe_id, id, nudge) => {
        let ports = shell.recipes.ports();
        answer(nudge_component_quantity_inner(&ports, recipe_id, id, nudge).await)
    };
    "remove_component" (recipe_id, id) => {
        answer(remove_component_inner(&shell.recipes.ports(), recipe_id, id).await)
    };
    "read_recipe_cost" (id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer(read_recipe_cost_on_its_page_inner(&ports, id).await)
    };
    "read_full_cost" (id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_full_cost_inner(&ports, id, counted_parts).await)
    };
    "list_full_costs" (counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_full_costs_inner(&ports, counted_parts).await)
    };
    "read_margins_of_product" (product, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_margins_of_product_inner(&ports, product, counted_parts).await)
    };
    "read_margins_on_channel" (channel_id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_margins_on_channel_inner(&ports, channel_id, counted_parts).await)
    };
    "list_recipe_tiles_on_channel" (channel_id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_recipe_tiles_on_channel_inner(&ports, channel_id, counted_parts).await)
    };
    "list_component_proposals" (recipe_id, search) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer(list_component_proposals_inner(&ports, recipe_id, search).await)
    };
    "list_draft_proposals" (search) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer(list_draft_proposals_inner(&ports, search).await)
    };
    "add_step" (recipe_id, addition) => {
        answer(add_step_on_its_page_inner(&shell.recipes.ports(), recipe_id, addition).await)
    };
    "change_step" (recipe_id, id, change) => {
        let ports = shell.recipes.ports();
        answer(change_step_on_its_page_inner(&ports, recipe_id, id, change).await)
    };
    "move_step" (recipe_id, id, movement) => {
        let ports = shell.recipes.ports();
        answer(move_step_on_its_page_inner(&ports, recipe_id, id, movement).await)
    };
    "remove_step" (recipe_id, id) => {
        let ports = shell.recipes.ports();
        answer(remove_step_on_its_page_inner(&ports, recipe_id, id).await)
    };
    "link_name_to_appliance" (linking) => {
        answer(link_name_to_appliance_inner(&shell.recipes.ports(), linking).await)
    };
    "read_step_costs" (id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_step_costs_inner(&ports, id, counted_parts).await)
    };
    "list_categories" () => answer(list_categories_inner(&shell.recipes.ports()).await);
    "create_category" (creation) => {
        answer(create_category_inner(&shell.recipes.ports(), creation).await)
    };
    "change_category" (id, change) => {
        answer(change_category_inner(&shell.recipes.ports(), id, change).await)
    };
    "move_category" (id, movement) => {
        answer(move_category_inner(&shell.recipes.ports(), id, movement).await)
    };
    "list_changes" (query) => answer(match shell.journal.ports().await {
        Ok(ports) => list_shown_changes_inner(&ports, query).await,
        Err(failure) => Err(failure),
    });
    "list_actors" () => answer(match shell.journal.ports().await {
        Ok(ports) => list_actors_inner(&ports).await,
        Err(failure) => Err(failure),
    });
    "read_write_to_undo" (write) => answer(match shell.journal.ports().await {
        Ok(journal) => {
            let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
            let venue = shell.venue.ports().await;
            let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
            let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
            let ports = UndoReadPorts {
                journal,
                costs,
                unit: purchasing.unit,
                actor: purchasing.actor,
                counted_parts,
            };
            read_write_to_undo_inner(&ports, write).await
        }
        Err(failure) => Err(failure),
    });
    "undo_write" (write) => answer(match shell.journal.ports().await {
        Ok(journal) => {
            let purchasing = shell.purchasing.ports().await;
            undo_write_inner(&journal, purchasing.unit, purchasing.actor, write).await
        }
        Err(error) => Err(error),
    });
    "list_requests" (query) => answer(match shell.journal.ports().await {
        Ok(journal) => {
            let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
            let venue = shell.venue.ports().await;
            let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
            list_requests_inner(purchasing.unit, &journal, &costs, query).await
        }
        Err(error) => Err(error),
    });
    "accept_request" (id) => answer(match shell.journal.ports().await {
        Ok(journal) => accept_request_inner(&shell.purchasing.ports().await, &journal, id).await,
        Err(error) => Err(error),
    });
    "refuse_request" (id) => {
        answer(refuse_request_inner(&shell.purchasing.ports().await, id).await)
    };
    "read_request" (id) => answer(match shell.journal.ports().await {
        Ok(journal) => {
            let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
            let venue = shell.venue.ports().await;
            let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
            let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
            read_request_inner(&purchasing, &journal, &costs, counted_parts, id).await
        }
        Err(error) => Err(error),
    });
    "read_assistant_settings" () => answer(read_assistant_settings_inner(&shell.keys).await);
    "save_assistant_key" (key) => {
        answer(save_assistant_key_inner(&shell.keys, &shell.key_check, key).await)
    };
    "remove_assistant_key" () => answer(remove_assistant_key_inner(&shell.keys).await);
    "read_readings_of_the_month" () => {
        answer(read_readings_of_the_month_inner(&shell.readings).await)
    };
    // The open panel is a person's: a journey gives its photo by its bytes.
    "choose_recipe_photo" () => answer(Ok::<Option<String>, ErrorDto>(None));
    "start_photo_reading" (photo) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer(start_photo_reading_inner(&shell.photos, &shell.keys, &ports, photo).await)
    };
    "read_photo_reading" () => answer(Ok::<_, ErrorDto>(read_photo_reading_inner(&shell.photos)));
    "read_reading_photo" () => answer(Ok::<_, ErrorDto>(read_reading_photo_inner(&shell.photos)));
    "cancel_photo_reading" () => {
        answer(Ok::<_, ErrorDto>(cancel_photo_reading_inner(&shell.photos)))
    };
    "create_recipe_from_draft" (draft) => {
        let unit = shell.recipes.unit_from(Source::Photo);
        let ports = DraftCreationPorts {
            unit: &unit,
            ingredients: &IngredientsOfPurchasing,
            ids: shell.recipes.ids(),
            actor: shell.recipes.actor(),
        };
        let created = create_recipe_from_draft_inner(&ports, draft).await;
        answer(forgotten_once_created(&shell.photos, created))
    };
    "read_venue" () => answer(read_venue_inner(&shell.venue.ports().await).await);
    "change_venue" (change) => answer(change_venue_inner(&shell.venue.ports().await, change).await);
    "list_time_zones" () => answer(Ok::<_, ErrorDto>(list_time_zones_inner()));
    "read_work_settings" () => answer(read_work_settings_inner(&shell.venue.ports().await).await);
    "set_target_hourly_rate" (setting) => {
        answer(set_target_hourly_rate_inner(&shell.venue.ports().await, setting).await)
    };
    "correct_target_hourly_rate" (id, correction) => {
        let ports = shell.venue.ports().await;
        answer(correct_target_hourly_rate_inner(&ports, id, correction).await)
    };
    "remove_target_hourly_rate" (id) => {
        answer(remove_target_hourly_rate_inner(&shell.venue.ports().await, id).await)
    };
    "set_production_hours" (setting) => {
        answer(set_production_hours_inner(&shell.venue.ports().await, setting).await)
    };
    "correct_production_hours" (id, correction) => {
        let ports = shell.venue.ports().await;
        answer(correct_production_hours_inner(&ports, id, correction).await)
    };
    "remove_production_hours" (id) => {
        answer(remove_production_hours_inner(&shell.venue.ports().await, id).await)
    };
    "list_fixed_charges" () => answer(list_fixed_charges_inner(&shell.venue.ports().await).await);
    "create_fixed_charge" (creation) => {
        answer(create_fixed_charge_inner(&shell.venue.ports().await, creation).await)
    };
    "rename_fixed_charge" (id, renaming) => {
        answer(rename_fixed_charge_inner(&shell.venue.ports().await, id, renaming).await)
    };
    "delete_fixed_charge" (id) => {
        answer(delete_fixed_charge_inner(&shell.venue.ports().await, id).await)
    };
    "add_fixed_charge_amount" (charge_id, addition) => {
        let ports = shell.venue.ports().await;
        answer(add_fixed_charge_amount_inner(&ports, charge_id, addition).await)
    };
    "correct_fixed_charge_amount" (charge_id, id, correction) => {
        let ports = shell.venue.ports().await;
        answer(correct_fixed_charge_amount_inner(&ports, charge_id, id, correction).await)
    };
    "remove_fixed_charge_amount" (charge_id, id) => {
        let ports = shell.venue.ports().await;
        answer(remove_fixed_charge_amount_inner(&ports, charge_id, id).await)
    };
    "check_fixed_charge_amount" (amount) => answer(check_fixed_charge_amount_inner(amount));
    "list_appliances" () => answer(list_appliances_inner(&shell.venue.ports().await).await);
    "create_appliance" (creation) => {
        answer(create_appliance_inner(&shell.venue.ports().await, creation).await)
    };
    "rename_appliance" (id, renaming) => {
        answer(rename_appliance_inner(&shell.venue.ports().await, id, renaming).await)
    };
    "change_appliance" (id, change) => {
        answer(change_appliance_inner(&shell.venue.ports().await, id, change).await)
    };
    "delete_appliance" (id) => {
        answer(delete_appliance_inner(&shell.venue.ports().await, id).await)
    };
    "check_appliance_energy" (check) => {
        answer(check_appliance_energy_inner(&shell.venue.ports().await, check).await)
    };
    "read_appliances_page" () => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_appliances_page_inner(&ports).await)
    };
    "read_kwh_price" () => answer(read_kwh_price_inner(&shell.venue.ports().await).await);
    "set_kwh_price" (setting) => {
        answer(set_kwh_price_inner(&shell.venue.ports().await, setting).await)
    };
    "correct_kwh_price" (id, correction) => {
        answer(correct_kwh_price_inner(&shell.venue.ports().await, id, correction).await)
    };
    "remove_kwh_price" (id) => answer(remove_kwh_price_inner(&shell.venue.ports().await, id).await);
    "list_channels" () => answer(list_channels_inner(&shell.venue.ports().await).await);
    "read_channel" (id) => answer(read_channel_inner(&shell.venue.ports().await, id).await);
    "create_channel" (creation) => {
        answer(create_channel_inner(&shell.venue.ports().await, creation).await)
    };
    "change_channel" (id, change) => {
        answer(change_channel_inner(&shell.venue.ports().await, id, change).await)
    };
    "delete_channel" (id) => answer(delete_channel_inner(&shell.venue.ports().await, id).await);
    "sell_product" (channel_id, sale) => {
        answer(sell_product_inner(&shell.venue.ports().await, channel_id, sale).await)
    };
    "change_selling_price" (channel_id, product, change) => {
        let ports = shell.venue.ports().await;
        answer(change_selling_price_inner(&ports, channel_id, product, change).await)
    };
    "change_product_vat_rate" (channel_id, product, change) => {
        let ports = shell.venue.ports().await;
        answer(change_product_vat_rate_inner(&ports, channel_id, product, change).await)
    };
    "stop_selling" (channel_id, product) => {
        answer(stop_selling_inner(&shell.venue.ports().await, channel_id, product).await)
    };
    "add_packaging" (channel_id, product, packaging) => {
        let ports = shell.venue.ports().await;
        answer(add_packaging_inner(&ports, channel_id, product, packaging).await)
    };
    "change_packaging_quantity" (channel_id, product, article_id, change) => {
        let ports = shell.venue.ports().await;
        let changed =
            change_packaging_quantity_inner(&ports, channel_id, product, article_id, change);
        answer(changed.await)
    };
    "remove_packaging" (channel_id, product, article_id) => {
        let ports = shell.venue.ports().await;
        answer(remove_packaging_inner(&ports, channel_id, product, article_id).await)
    };
    "choose_packaging" (channel_id, product, chosen) => {
        let ports = shell.venue.ports().await;
        answer(choose_packaging_inner(&ports, channel_id, product, chosen).await)
    };
    "list_products_to_sell" (channel_id, search, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_products_to_sell_inner(&ports, channel_id, search, counted_parts).await)
    };
    "list_vat_rate_choices" (channel_id, product) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_vat_rate_choices_inner(&ports, channel_id, product).await)
    };
    "list_packaging_choices" (channel_id, product) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(list_packaging_choices_inner(&ports, channel_id, product).await)
    };
    "read_products_sold_on_channel" (channel_id, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_products_sold_on_channel_inner(&ports, channel_id, counted_parts).await)
    };
    "read_channels_of_recipe" (recipe_id, stopping_on, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_channels_of_recipe_inner(&ports, recipe_id, stopping_on, counted_parts).await)
    };
    "read_margin_of_a_sale" (channel_id, sale, counted_parts) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        answer(read_margin_of_a_sale_inner(&ports, channel_id, sale, counted_parts).await)
    };
    "read_supplier_report" (since, search) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database));
        answer(read_supplier_report_inner(&ports, since, search, shown_on).await)
    };
    "read_purchases_of_supplier" (supplier_id, since) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let ports = CostsPorts::of(&purchasing, &recipes);
        answer(read_purchases_of_supplier_inner(&ports, supplier_id, since).await)
    };
    "compare_offers_of_article" (article_id, offer_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database));
        answer(compare_offers_of_article_inner(&ports, article_id, offer_id, shown_on).await)
    };
    "read_last_price_change_of_article" (article_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        answer(read_last_price_change_of_article_inner(&ports, article_id, counted_parts).await)
    };
    "move_offer" (offer_id, article_id, variant_id) => {
        let asked = OfferMoveAsked { offer_id, article_id, variant_id };
        answer(move_offer_inner(&shell.purchasing.ports().await, asked).await)
    };
    "preview_offer_move" (offer_id, article_id, variant_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        let asked = OfferMoveAsked { offer_id, article_id, variant_id };
        answer(preview_offer_move_inner(&ports, purchasing.uses_reading, asked, counted_parts).await)
    };
    "preview_article_merge" (kept_article_id, merged_article_id, preferred_offer_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        let asked = ArticleMergeAsked { kept_article_id, merged_article_id, preferred_offer_id };
        answer(preview_article_merge_inner(&purchasing, &costs, asked, counted_parts).await)
    };
    "merge_articles" (kept_article_id, merged_article_id, preferred_offer_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        let asked = ArticleMergeAsked { kept_article_id, merged_article_id, preferred_offer_id };
        answer(merge_articles_inner(&purchasing, &costs, asked, counted_parts).await)
    };
    "preview_article_dose" (article_id, dose) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        answer(preview_article_dose_inner(&purchasing, &costs, article_id, dose, counted_parts).await)
    };
    "change_article_dose" (article_id, dose) => {
        let purchasing = shell.purchasing.ports().await;
        answer(change_article_dose_inner(&purchasing, &WhatFollowsADoseInTheContexts, article_id, dose).await)
    };
    // The open panel is a person's: a journey gives its files by their bytes.
    "choose_invoice_files" () => {
        answer(choose_invoice_files_inner(&NoOpenPanel, &shell.chosen_invoice_files).await)
    };
    "read_invoice_files" (files) => {
        answer(read_invoice_files_inner(&shell.invoices, &shell.chosen_invoice_files, files).await)
    };
    "retry_invoice_reading" (invoice_id) => {
        answer(retry_invoice_reading_inner(&shell.invoices, invoice_id).await)
    };
    "list_invoices" (filter) => {
        let ports = shell.purchasing.ports().await;
        let venue = VatOfTheVenue(ports.unit);
        answer(list_invoices_inner(ports.unit, &venue, ports.station_time, filter).await)
    };
    "read_invoice" (invoice_id) => {
        let ports = shell.purchasing.ports().await;
        let venue = VatOfTheVenue(ports.unit);
        let ledger = &shell.readings.ledger;
        answer(read_invoice_inner(ports.unit, &venue, ledger, ports.station_time, invoice_id).await)
    };
    // No `sips` and no Aperçu in the journeys: a white page, and a file as if opened.
    "read_invoice_preview" (invoice_id, page) => {
        let ports = shell.purchasing.ports().await;
        let (pages, photos) = (&super::JourneysPages, &super::JourneysPreparation);
        answer(read_invoice_preview_inner(ports.unit, pages, photos, invoice_id, page).await)
    };
    "open_invoice_file" (invoice_id) => {
        let ports = shell.purchasing.ports().await;
        answer(open_invoice_file_inner(ports.unit, &super::JourneysOpening, invoice_id).await)
    };
    "change_invoice" (invoice_id, change) => {
        let ports = shell.purchasing.ports().await;
        let venue = VatOfTheVenue(ports.unit);
        answer(change_invoice_inner(&ports, &venue, invoice_id, change).await)
    };
    "correct_invoice_line" (invoice_id, line_id, correction) => {
        let ports = shell.purchasing.ports().await;
        answer(correct_invoice_line_inner(&ports, invoice_id, line_id, correction).await)
    };
    "link_invoice_line" (invoice_id, line_id, link) => {
        let ports = shell.purchasing.ports().await;
        answer(link_invoice_line_inner(&ports, invoice_id, line_id, link).await)
    };
    "create_article_for_invoice_line" (invoice_id, line_id, article) => {
        let ports = shell.purchasing.ports().await;
        answer(create_article_for_invoice_line_inner(&ports, invoice_id, line_id, article).await)
    };
    "read_invoice_line_first_offer" (invoice_id, line_id, offer) => {
        let ports = shell.purchasing.ports().await;
        let vat = VatOfTheVenue(ports.unit);
        answer(read_invoice_line_first_offer_inner(ports.unit, &vat, invoice_id, line_id, offer).await)
    };
    "leave_invoice_line" (invoice_id, line_id) => {
        let ports = shell.purchasing.ports().await;
        answer(leave_invoice_line_inner(&ports, invoice_id, line_id).await)
    };
    "unlink_invoice_line" (invoice_id, line_id) => {
        let ports = shell.purchasing.ports().await;
        answer(unlink_invoice_line_inner(&ports, invoice_id, line_id).await)
    };
    "discard_invoice" (invoice_id) => {
        let ports = shell.purchasing.ports().await;
        answer(discard_invoice_inner(&ports, &super::JourneysOpening, invoice_id).await)
    };
    "read_invoice_line_change" (invoice_id, line_id) => {
        let (purchasing, recipes) = (shell.purchasing.ports().await, shell.recipes.ports());
        let venue = shell.venue.ports().await;
        let vat = VatOfTheVenue(purchasing.unit);
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(crate::export::folder_of_the_data(&shell.database)).counted_parts;
        answer(read_invoice_line_change_inner(&ports, &vat, invoice_id, line_id, counted_parts).await)
    };
    "record_invoice" (invoice_id) => {
        let ports = shell.purchasing.ports().await;
        answer(record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), invoice_id).await)
    };
    "read_spending" (month, period) => {
        let ports = shell.purchasing.ports().await;
        let venue = VatOfTheVenue(ports.unit);
        answer(read_spending_inner(ports.unit, &venue, ports.station_time, month, period).await)
    };
    "read_spending_of_supplier" (supplier_id, month, period) => {
        let ports = shell.purchasing.ports().await;
        let venue = VatOfTheVenue(ports.unit);
        let time = ports.station_time;
        answer(read_spending_of_supplier_inner(ports.unit, &venue, time, supplier_id, month, period).await)
    };
    "read_forecast" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_inner(&ports, scenario).await)
    });
    "start_forecast" (first_month) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(start_forecast_inner(&ports, first_month).await)
    });
    "change_forecast" (change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_forecast_inner(&ports, change).await)
    });
    "list_forecast_sales" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(list_forecast_sales_inner(&ports, scenario).await)
    });
    "read_forecast_sale" (id, scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_sale_inner(&ports, id, scenario).await)
    });
    "add_forecast_sale" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_forecast_sale_inner(&ports, addition).await)
    });
    "change_forecast_sale" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_forecast_sale_inner(&ports, id, change).await)
    });
    "switch_forecast_market" (id, to) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(switch_forecast_market_inner(&ports, id, to).await)
    });
    "take_last_year_spread" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(take_last_year_spread_inner(&ports, id).await)
    });
    "delete_forecast_sale" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_forecast_sale_inner(&ports, id).await)
    });
    "read_calendar" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_calendar_inner(&ports, scenario).await)
    });
    "change_calendar_month" (month, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_calendar_month_inner(&ports, month, change).await)
    });
    "list_forecast_charges" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(list_forecast_charges_inner(&ports, scenario).await)
    });
    "read_forecast_charge" (id, scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_charge_inner(&ports, id, scenario).await)
    });
    "add_forecast_charge" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_forecast_charge_inner(&ports, addition).await)
    });
    "change_forecast_charge" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_forecast_charge_inner(&ports, id, change).await)
    });
    "add_charge_change" (charge_id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_charge_change_inner(&ports, charge_id, change).await)
    });
    "remove_charge_change" (charge_id, change_id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(remove_charge_change_inner(&ports, charge_id, change_id).await)
    });
    "delete_forecast_charge" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_forecast_charge_inner(&ports, id).await)
    });
    "read_staff_member" (id, scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_staff_member_inner(&ports, id, scenario).await)
    });
    "add_staff_member" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_staff_member_inner(&ports, addition).await)
    });
    "change_staff_member" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_staff_member_inner(&ports, id, change).await)
    });
    "delete_staff_member" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_staff_member_inner(&ports, id).await)
    });
    "list_investments" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(list_investments_inner(&ports, scenario).await)
    });
    "read_investment" (id, scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_investment_inner(&ports, id, scenario).await)
    });
    "add_investment" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_investment_inner(&ports, addition).await)
    });
    "change_investment" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_investment_inner(&ports, id, change).await)
    });
    "delete_investment" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_investment_inner(&ports, id).await)
    });
    "read_financing" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_financing_inner(&ports, scenario).await)
    });
    "read_loan" (id, scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_loan_inner(&ports, id, scenario).await)
    });
    "change_own_contribution" (amount) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_own_contribution_inner(&ports, amount).await)
    });
    "add_loan" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_loan_inner(&ports, addition).await)
    });
    "change_loan" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_loan_inner(&ports, id, change).await)
    });
    "delete_loan" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_loan_inner(&ports, id).await)
    });
    "add_aid" (addition) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_aid_inner(&ports, addition).await)
    });
    "change_aid" (id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(change_aid_inner(&ports, id, change).await)
    });
    "delete_aid" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_aid_inner(&ports, id).await)
    });
    "read_forecast_summary" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_summary_inner(&ports, scenario).await)
    });
    "read_forecast_year" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_year_inner(&ports, scenario).await)
    });
    "read_forecast_cash" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_cash_inner(&ports, scenario).await)
    });
    "read_forecast_three_years" (scenario) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_three_years_inner(&ports, scenario).await)
    });
    "list_scenarios" () => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(list_scenarios_inner(&ports).await)
    });
    "read_scenario" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_scenario_inner(&ports, id).await)
    });
    "create_scenario" (name) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(create_scenario_inner(&ports, name).await)
    });
    "rename_scenario" (id, name) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(rename_scenario_inner(&ports, id, name).await)
    });
    "delete_scenario" (id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(delete_scenario_inner(&ports, id).await)
    });
    "add_scenario_change" (scenario_id, change) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(add_scenario_change_inner(&ports, scenario_id, change).await)
    });
    "remove_scenario_change" (scenario_id, change_id) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(remove_scenario_change_inner(&ports, scenario_id, change_id).await)
    });
    "read_sensitivity" () => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_sensitivity_inner(&ports).await)
    });
    "read_base_scenario" () => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_base_scenario_inner(&ports).await)
    });
    "list_scenario_choices" () => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(list_scenario_choices_inner(&ports).await)
    });
    "read_forecast_export" () => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        answer(read_forecast_export_inner(&ports).await)
    });
    "export_forecast_workbook" (choice) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        let exports = TheFolderOfTheExports(crate::export::folder_of_the_data(&shell.database));
        answer(export_forecast_workbook_inner(&ports, &exports, &choice).await)
    });
    "export_forecast_dossier" (choice) => forecast_ports!(shell.purchasing, shell.recipes, shell.venue, shell.forecast, |ports| {
        let exports = TheFolderOfTheExports(crate::export::folder_of_the_data(&shell.database));
        answer(export_forecast_dossier_inner(&ports, &exports, &choice).await)
    });
    "list_printers" () => {
        let prints = TheFolderOfThePrints(crate::export::folder_of_the_data(&shell.database));
        answer(list_printers_inner(&prints).await)
    };
    "print_document" (document, printer, copies) => {
        let prints = TheFolderOfThePrints(crate::export::folder_of_the_data(&shell.database));
        answer(print_document_inner(&shell.documents, &prints, document, String::as_str(&printer), copies).await)
    };
    "save_document" (document) => {
        let exports = TheFolderOfTheExports(crate::export::folder_of_the_data(&shell.database));
        answer(save_document_inner(&shell.documents, &exports, document).await)
    };
}

/// The journeys' shell reaches no printer (CPT-26.20): it lists one, `JOURNEYS_PRINTER`, the
/// default, and writes each print into the folder of the prints, `prints` in the data folder, a
/// throwaway folder that goes with it, named with the printer and the copies, so that a journey
/// reads what was printed.
struct TheFolderOfThePrints<'a>(&'a std::path::Path);

/// The folder of the prints in the data folder of the journeys' shell.
pub const PRINTS_FOLDER: &str = "prints";

/// The one printer of the journeys' shell, the name of the mockups' (an example).
pub const JOURNEYS_PRINTER: &str = "Imprimante du bureau";

/// The name of the file a print writes: the document's name, then the printer and the copies
/// (`Allergènes, Tartelette citron meringuée (Imprimante du bureau, 2 copies).pdf`, an example).
pub fn print_file_name(document: &str, printer: &str, copies: u32) -> String {
    let stem = document.strip_suffix(".pdf").unwrap_or(document);
    let plural = if copies > 1 { "s" } else { "" };
    format!("{stem} ({printer}, {copies} copie{plural}).pdf")
}

impl Printers for TheFolderOfThePrints<'_> {
    async fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(vec![Printer {
            name: JOURNEYS_PRINTER.to_string(),
            is_default: true,
        }])
    }

    async fn print(&self, job: PrintJob<'_>) -> Result<(), PrintRefused> {
        if job.printer != JOURNEYS_PRINTER {
            return Err(PrintRefused::UnknownPrinter);
        }
        let folder = self.0.join(PRINTS_FOLDER);
        let file = folder.join(print_file_name(job.name, job.printer, job.copies));
        std::fs::create_dir_all(&folder)
            .and_then(|()| std::fs::write(&file, job.pdf))
            .map_err(|e| PrintRefused::Failed(format!("{}: {e}", file.display())))
    }
}

/// The journeys' shell has no save dialog: an export of the forecast is written under the name the
/// core offers in the folder of the exports, `exports` in the data folder, which goes with it, so
/// that a journey reads the file written (CPT-27.31). Nothing says how it ended: the dialog that
/// says it is the system's.
struct TheFolderOfTheExports<'a>(&'a std::path::Path);

/// The folder of the exports of the forecast in the data folder of the journeys' shell.
pub const EXPORTS_FOLDER: &str = "exports";

impl ExportDialogs for TheFolderOfTheExports<'_> {
    async fn ask_destination(
        &self,
        _file: &SavedFile,
        suggested: &str,
    ) -> Option<std::path::PathBuf> {
        let folder = self.0.join(EXPORTS_FOLDER);
        match std::fs::create_dir_all(&folder) {
            Ok(()) => Some(folder.join(suggested)),
            Err(e) => {
                eprintln!("comptoir: {}: {e}", folder.display());
                None
            }
        }
    }

    fn say(&self, _file: &SavedFile, _said: &ExportSaid) {}
}

/// The key the interface sends an argument under: its name in camel case, as Tauri renames the
/// arguments of a command (`piece_weight` is sent as `pieceWeight`).
pub fn key_of(argument: &str) -> String {
    let mut words = argument.split('_');
    let first = words.next().unwrap_or_default().to_string();
    words.fold(first, |key, word| {
        let mut letters = word.chars();
        match letters.next() {
            Some(initial) => format!("{key}{}{}", initial.to_uppercase(), letters.as_str()),
            None => key,
        }
    })
}

/// The argument of a command, read from the object of its arguments as Tauri reads it: by its key,
/// with serde, refused with why when it is missing or cannot be read.
fn argument<T: DeserializeOwned>(
    command: &str,
    arguments: &Value,
    argument: &str,
) -> Result<T, Failure> {
    let key = key_of(argument);
    // An argument Tauri reads as optional, the scenario of a read, is `None` when its key is
    // left out; any other is required.
    let Some(value) = arguments.get(&key) else {
        return T::deserialize(Value::Null).map_err(|_| {
            Failure::Unreadable(format!("command {command} missing required key {key}"))
        });
    };
    T::deserialize(value).map_err(|e| {
        Failure::Unreadable(format!("invalid args `{key}` for command `{command}`: {e}"))
    })
}

/// The answer of an operation as Tauri writes it: its value, or its error, through serde.
fn answer<T: Serialize>(answered: Result<T, ErrorDto>) -> Result<Value, Failure> {
    let value = answered.map_err(Failure::Answered)?;
    Ok(serde_json::to_value(value).expect("a wire type is written as JSON"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Failure, argument};

    #[test]
    fn reads_an_argument_of_two_words_under_its_key_in_camel_case_as_tauri_sends_it() {
        let arguments = json!({ "pieceWeight": "an example", "piece_weight": "another" });

        let read: Result<String, Failure> = argument("an_example", &arguments, "piece_weight");

        assert_eq!(read, Ok("an example".to_string()));
    }
}
