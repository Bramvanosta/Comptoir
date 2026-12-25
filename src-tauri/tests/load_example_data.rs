//! The loading of the example data (`comptoir_lib::example_data`, binary `load-example-data`), on
//! a SQLite of the test helper (`TestDatabase`): the set written through the use cases of
//! Purchasing, Recipes and Profitability under its identifiers, written once, and refused onto
//! other data.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use comptoir_example_data::{
    ExampleComponent, ExampleData, ExampleInvoiceLineLink, ExampleProduct, article_id,
    example_data, invoice_files, purchase_price_id, rounded,
};
use comptoir_forecast::{ChargeReading, ForecastReading};
use comptoir_journal::{Actor, ChangeJournalReading, EntriesAsked, FieldChange, Source, StationId};
use comptoir_kernel::{Ratio, StationTime, Unit};
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator, VenueTime};
use comptoir_lib::commands::{
    change_venue_inner, list_recipe_tiles_inner, read_full_cost_inner,
    read_margins_of_product_inner, read_recipe_inner, read_recipe_on_its_page_inner,
    read_venue_inner,
};
use comptoir_lib::contract::{CountedParts, ShownVenue};
use comptoir_lib::example_data::{
    LOADER, LoadFailure, LoadOptions, Loaded, identifiers_loaded, identifiers_of,
    load_example_data, load_example_data_into, load_example_data_with,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::startup::{OpenedData, opened_with_its_station};
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_profitability::{
    ReadFixedChargesPorts, ReadWorkSettingPorts, SaleReading, read_appliances, read_channels,
    read_fixed_charges, read_kwh_price, read_production_hours, read_target_hourly_rate,
};
use comptoir_purchasing::{
    ArticleReading, CreateSupplierPorts, CreateSupplierRequest, DeleteSupplierPorts,
    DeleteSupplierRequest, InvoiceLineLink, InvoiceListing, InvoiceState, ListOffersOfArticlePorts,
    ListPurchasePricesOfOfferPorts, SupplierId, create_supplier, delete_supplier, list_articles,
    list_offers_of_article, list_purchase_prices_of_offer, list_suppliers,
};
use comptoir_recipes::{ComponentRead, StepContent, list_categories, read_recipe};
use comptoir_sqlite::test_database::TestDatabase;
use comptoir_sqlite::{Database, MIGRATIONS, SqliteReadUnit};
use forecast_support::ForecastStation;
use tempfile::TempDir;
use uuid::Uuid;

/// A migrated database and its station, as the application opens it: its row of `station` alone.
async fn a_fresh_station() -> (TestDatabase, StationId) {
    let database = TestDatabase::new().await;
    let station = database
        .database()
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    (database, station)
}

/// Purchasing and Recipes as the person at the station writes and reads them, at the set's today.
async fn the_contexts(database: &Database, station: StationId) -> (Purchasing, Recipes) {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    let purchasing = Purchasing::of_the_person_at_the_station(
        database,
        station,
        Arc::clone(&clock),
        Arc::new(UuidV7Generator),
        station_time,
    );
    let recipes =
        Recipes::of_the_person_at_the_station(database, station, clock, Arc::new(UuidV7Generator));
    (purchasing, recipes)
}

/// The set written one object a line, every identifier, name and figure the domain keeps of it.
fn lines_of_the_set(set: &ExampleData) -> Vec<String> {
    let mut lines = Vec::new();
    for supplier in &set.suppliers {
        lines.push(format!(
            "supplier {} {:?} {:?}",
            supplier.id, supplier.name, supplier.note
        ));
    }
    for article in &set.articles {
        lines.push(format!(
            "article {} {:?} {} {:?} {:?}",
            article.id,
            article.name,
            article.r#type.key(),
            article.unit,
            article.piece_weight
        ));
    }
    for offer in &set.offers {
        lines.push(format!(
            "offer {} of {} from {} {:?} {:?} preferred {}",
            offer.id,
            offer.article_id,
            offer.supplier_id,
            offer.pack_size,
            offer.pack_name,
            offer.is_preferred
        ));
    }
    for price in &set.purchase_prices {
        lines.push(format!(
            "price {} of {} {} {:?}",
            price.id, price.offer_id, price.date, price.amount
        ));
    }
    for category in &set.categories {
        lines.push(format!(
            "category {} {:?} {} {}",
            category.id,
            category.name,
            category.colour.key(),
            category.icon.key()
        ));
    }
    for recipe in &set.recipes {
        lines.push(format!(
            "recipe {} {:?} in {} yields {:?} {:?} weighs {:?} without values {}",
            recipe.id,
            recipe.name,
            recipe.category_id,
            recipe.r#yield.quantity,
            recipe.r#yield.noun,
            recipe.piece_weight_after_baking,
            recipe.without_nutrition_values
        ));
        for (component, at) in recipe.components.iter().zip(1..) {
            lines.push(match component {
                ExampleComponent::Ingredient(ingredient) => format!(
                    "  {at} {} {} of {} {:?} {:?} loss {:?} on demand {}",
                    component.kind(),
                    ingredient.id,
                    ingredient.article_id,
                    ingredient.quantity,
                    ingredient.note,
                    ingredient.loss,
                    ingredient.on_demand
                ),
                ExampleComponent::Recipe(nested) => format!(
                    "  {at} {} {} of {} {:?}",
                    component.kind(),
                    nested.id,
                    nested.nested_recipe_id,
                    nested.quantity
                ),
            });
        }
        for (step, at) in recipe.steps.iter().zip(1..) {
            // A step naming an appliance of the set is linked to it as it is added, the
            // appliances being loaded first; a name without an appliance stays a name.
            let appliance = set
                .appliances
                .iter()
                .find(|appliance| step.appliance == Some(appliance.name));
            let content = StepContent {
                text: step.text.to_string(),
                working_time: step.working_time,
                appliance: step
                    .appliance
                    .filter(|_| appliance.is_none())
                    .map(str::to_string),
                appliance_id: appliance.map(|appliance| appliance.id.into()),
                appliance_time: step.appliance_time,
                resting_time: step.resting_time,
            };
            lines.push(format!("  step {at} {} {content:?}", step.id));
        }
    }
    lines.sort();
    lines
}

/// What the database holds of the set, read back through the use cases of the two contexts and
/// written as `lines_of_the_set` writes the set.
async fn lines_read_back(
    database: &Database,
    station: StationId,
    set: &ExampleData,
) -> Vec<String> {
    let (purchasing, recipes) = the_contexts(database, station).await;
    let ports = purchasing.ports().await;
    let unit = ports.unit;
    let mut lines = Vec::new();
    for supplier in list_suppliers(unit).await.expect("the suppliers") {
        lines.push(format!(
            "supplier {} {:?} {:?}",
            supplier.id(),
            supplier.name().value(),
            supplier.note()
        ));
    }
    for article in list_articles(unit).await.expect("the articles") {
        lines.push(format!(
            "article {} {:?} {} {:?} {:?}",
            article.id(),
            article.name().value(),
            article.article_type().word(),
            article.unit(),
            article.piece_weight()
        ));
        let offers = ListOffersOfArticlePorts {
            articles: unit,
            offers: unit,
            station_time: ports.station_time,
        };
        let offers = list_offers_of_article(offers, article.id())
            .await
            .expect("the offers")
            .expect("an article kept");
        for listed in offers {
            let offer = listed.offer;
            lines.push(format!(
                "offer {} of {} from {} {:?} {:?} preferred {}",
                offer.id(),
                offer.article_id(),
                offer.supplier_id(),
                offer.pack().size(),
                offer.pack().name().unwrap_or_default(),
                offer.is_preferred()
            ));
            let prices = ListPurchasePricesOfOfferPorts {
                offers: unit,
                prices: unit,
                station_time: ports.station_time,
            };
            let prices = list_purchase_prices_of_offer(prices, offer.id())
                .await
                .expect("the prices")
                .expect("an offer kept");
            for price in prices.prices {
                lines.push(format!(
                    "price {} of {} {} {:?}",
                    price.id(),
                    price.offer_id(),
                    price.date(),
                    price.amount()
                ));
            }
        }
    }
    let ports = recipes.ports();
    for category in list_categories(ports.unit).await.expect("the categories") {
        lines.push(format!(
            "category {} {:?} {} {}",
            category.id(),
            category.name().value(),
            category.colour().name(),
            category.icon().name()
        ));
    }
    // Every recipe of the set, read by its identifier: one the set lacks fails the comparison of
    // the identifiers held (`held_data`).
    for of_the_set in &set.recipes {
        let recipe = read_recipe(ports.recipe_reading, of_the_set.id.into())
            .await
            .expect("the recipe")
            .expect("a recipe kept");
        let category = recipe
            .category_id
            .map(|id| id.to_string())
            .unwrap_or_default();
        lines.push(format!(
            "recipe {} {:?} in {category} yields {:?} {:?} weighs {:?} without values {}",
            recipe.id,
            recipe.name.value(),
            recipe.r#yield.quantity(),
            recipe.r#yield.noun(),
            recipe.piece_weight_after_baking,
            recipe.without_nutrition_values
        ));
        // In the order the recipe answers them, each numbered by its place in it.
        for (read, at) in recipe.components.iter().zip(1..) {
            let component = read.component();
            lines.push(match read {
                ComponentRead::WithIngredient(_) => format!(
                    "  {at} ingredient {} of {} {:?} {:?} loss {:?} on demand {}",
                    component.id(),
                    component.article_id().expect("an article"),
                    component.quantity(),
                    component.note(),
                    component.loss().map(|loss| loss.percentage()),
                    component.is_on_demand()
                ),
                ComponentRead::WithNestedRecipe(_) => format!(
                    "  {at} recipe {} of {} {:?}",
                    component.id(),
                    component.nested_recipe_id().expect("a recipe"),
                    component.quantity()
                ),
            });
        }
        for (step, at) in recipe.steps.iter().zip(1..) {
            lines.push(format!("  step {at} {} {:?}", step.id(), step.content()));
        }
    }
    lines.sort();
    lines
}

/// The data of M2 in the set, one object a line: the settings of the venue, its appliances, its
/// channels and what they sell, every identifier and figure the domain keeps of them.
fn lines_of_m2_of_the_set(set: &ExampleData) -> Vec<String> {
    let mut lines = Vec::new();
    for rate in &set.target_hourly_rates {
        lines.push(format!("rate {} {} {:?}", rate.id, rate.date, rate.amount));
    }
    for hours in &set.production_hours {
        lines.push(format!(
            "hours {} {} {:?} a week {} weeks",
            hours.id, hours.date, hours.hours_per_week, hours.weeks_per_year
        ));
    }
    for price in &set.kwh_prices {
        lines.push(format!(
            "kwh {} {} {:?}",
            price.id, price.date, price.amount
        ));
    }
    for charge in &set.fixed_charges {
        lines.push(format!("charge {} {:?}", charge.id, charge.name));
        for amount in &charge.amounts {
            lines.push(format!(
                "  amount {} {} {:?} a {}",
                amount.id,
                amount.date,
                amount.amount,
                amount.period.key()
            ));
        }
    }
    for appliance in &set.appliances {
        lines.push(format!(
            "appliance {} {:?} {:?} kW {:?} %",
            appliance.id, appliance.name, appliance.power, appliance.utilisation
        ));
    }
    for channel in &set.channels {
        lines.push(format!(
            "channel {} {:?} vat {:?} flat {:?} target {:?}",
            channel.id,
            channel.name,
            channel.default_vat_rate,
            channel.flat_amount_per_piece,
            channel.target_margin_rate
        ));
    }
    for sale in &set.sales {
        lines.push(format!(
            // A product of the set takes the VAT rate of its channel, but the drinks.
            "sale {} on {} of {} {} at {:?} vat {:?}",
            sale.id,
            sale.channel_id,
            sale.product.kind(),
            sale.product.id(),
            sale.price,
            sale.vat_rate
        ));
        for packaging in &sale.packaging {
            lines.push(format!(
                "  packaging {} {} {:?}",
                packaging.id, packaging.article_id, packaging.quantity_per_piece
            ));
        }
    }
    lines.sort();
    lines
}

/// What the database holds of the data of M2, read back through the use cases of Profitability
/// and written as `lines_of_m2_of_the_set` writes them.
async fn lines_of_m2_read_back(database: &Database, station: StationId) -> Vec<String> {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    let venue = VenueSettings::of_the_person_at_the_station(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    );
    let ports = venue.ports().await;
    let (unit, station_time) = (ports.unit, ports.station_time);
    let settings = || ReadWorkSettingPorts {
        settings: unit,
        station_time,
    };
    let mut lines = Vec::new();
    let rates = read_target_hourly_rate(settings(), None)
        .await
        .expect("rates");
    for held in rates.history {
        let rate = held.value;
        lines.push(format!(
            "rate {} {} {:?}",
            rate.id(),
            rate.date(),
            rate.value().amount()
        ));
    }
    let hours = read_production_hours(settings(), None)
        .await
        .expect("hours");
    for held in hours.history {
        let hours = held.value;
        lines.push(format!(
            "hours {} {} {:?} a week {} weeks",
            hours.id(),
            hours.date(),
            hours.value().hours_per_week(),
            hours.value().weeks_per_year()
        ));
    }
    let prices = read_kwh_price(settings(), None).await.expect("the kWh");
    for held in prices.history {
        let price = held.value;
        lines.push(format!(
            "kwh {} {} {:?}",
            price.id(),
            price.date(),
            price.value().amount()
        ));
    }
    let charges = ReadFixedChargesPorts {
        charges: unit,
        station_time,
    };
    for charge in read_fixed_charges(charges, None)
        .await
        .expect("charges")
        .charges
    {
        lines.push(format!(
            "charge {} {:?}",
            charge.id(),
            charge.name().value()
        ));
        for amount in charge.amounts() {
            lines.push(format!(
                "  amount {} {} {:?} a {}",
                amount.id(),
                amount.date(),
                amount.amount(),
                amount.period().name()
            ));
        }
    }
    for appliance in read_appliances(unit).await.expect("appliances") {
        lines.push(format!(
            "appliance {} {:?} {:?} kW {:?} %",
            appliance.id(),
            appliance.name().value(),
            appliance.power(),
            appliance.utilisation()
        ));
    }
    for channel in read_channels(unit).await.expect("channels") {
        lines.push(format!(
            "channel {} {:?} vat {:?} flat {:?} target {:?}",
            channel.id(),
            channel.name().value(),
            channel.default_vat_rate(),
            channel.flat_amount_per_piece(),
            channel.target_margin_rate()
        ));
        for sale in unit
            .sales_on_channel(channel.id())
            .await
            .expect("its sales")
        {
            lines.push(format!(
                "sale {} on {} of {} {} at {:?} vat {:?}",
                sale.id(),
                sale.channel_id(),
                sale.product().kind_word(),
                sale.product().said_id(),
                sale.price(),
                sale.vat_rate()
            ));
            for packaging in sale.packaging() {
                lines.push(format!(
                    "  packaging {} {} {:?}",
                    packaging.id, packaging.article_id, packaging.quantity_per_piece
                ));
            }
        }
    }
    lines.sort();
    lines
}

#[tokio::test]
async fn cpt_14_9_ac2_an_empty_database_takes_the_data_of_m2_each_entry_naming_example_data_and_a_second_load_adds_nothing()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();

    let loaded = load_example_data(database.database(), station, &set).await;
    let again = load_example_data(database.database(), station, &set).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    assert_eq!(
        lines_of_m2_read_back(database.database(), station).await,
        lines_of_m2_of_the_set(&set)
    );
    let system = Actor::System {
        name: "example-data".to_string(),
    };
    let entries = database.recorded().await;
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");
    let tables_of_m2 = [
        "fixed_charge",
        "fixed_charge_amount",
        "target_hourly_rate",
        "production_hours",
        "appliance",
        "kwh_price",
        "channel",
        "sale",
        "sale_packaging",
    ];
    let rows_of_m2: Vec<_> = held
        .rows
        .iter()
        .filter(|row| tables_of_m2.contains(&row.table.as_str()))
        .collect();
    assert_eq!(
        tables_of_m2.map(|table| rows_of_m2.iter().filter(|row| row.table == table).count()),
        [7, 8, 2, 1, 5, 1, 4, 20, 8],
        "the rows of M2"
    );
    for row in rows_of_m2 {
        assert!(
            entries
                .iter()
                .any(|recorded| recorded.entry.object_id() == row.id
                    && recorded.entry.actor() == &system),
            "the {} {} has no entry naming the system example-data",
            row.table,
            row.id
        );
    }
    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(database.recorded().await.len(), entries.len());
    assert_eq!(database.database().held_data().await.expect("after"), held);
}

#[tokio::test]
async fn cpt_15_5_ac2_an_empty_database_takes_the_three_earlier_prices_each_entry_naming_example_data_and_a_second_load_adds_nothing()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    let added: Vec<_> = (21..=23).map(purchase_price_id).collect();

    let loaded = load_example_data(database.database(), station, &set).await;
    let again = load_example_data(database.database(), station, &set).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    let (purchasing, _) = the_contexts(database.database(), station).await;
    let ports = purchasing.ports().await;
    let mut read = Vec::new();
    for price in set
        .purchase_prices
        .iter()
        .filter(|price| added.contains(&price.id))
    {
        let prices = ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        };
        let held = list_purchase_prices_of_offer(prices, price.offer_id.into())
            .await
            .expect("the prices")
            .expect("an offer kept");
        read.extend(
            held.prices
                .iter()
                .filter(|held| Uuid::from(held.id()) == price.id)
                .map(|held| {
                    format!(
                        "{} of {} {} {:?}",
                        held.id(),
                        held.offer_id(),
                        held.date(),
                        held.amount()
                    )
                }),
        );
    }
    let system = Actor::System {
        name: "example-data".to_string(),
    };
    let entries = database.recorded().await;
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");

    assert_eq!(
        read,
        set.purchase_prices
            .iter()
            .filter(|price| added.contains(&price.id))
            .map(|price| format!(
                "{} of {} {} {:?}",
                price.id, price.offer_id, price.date, price.amount
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(read.len(), 3);
    assert_eq!(
        held.rows
            .iter()
            .filter(|row| row.table == "purchase_price")
            .count(),
        23
    );
    for id in &added {
        assert!(
            entries
                .iter()
                .any(|recorded| recorded.entry.object_id() == id.to_string()
                    && recorded.entry.actor() == &system),
            "the price {id} has no entry naming the system example-data"
        );
    }
    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(database.recorded().await.len(), entries.len());
    assert_eq!(database.database().held_data().await.expect("after"), held);
}

/// A figure as the core writes it: a space that never breaks before `€` and `%`.
fn written(figure: &str) -> String {
    figure
        .replace(" €", "\u{A0}\u{20AC}")
        .replace(" %", "\u{A0}%")
}

#[tokio::test]
async fn cpt_14_14_ac1_once_loaded_boissons_holds_four_recipes_of_one_cup_and_the_tea_reads_its_reference_case()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the set loaded");
    let paris = comptoir_kernel::TimeZone::parse("Europe/Paris").expect("an example zone");
    venue_made_when_none(
        database.database(),
        station,
        MADE_AT_THE_OPENING,
        VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &paris,
        },
    )
    .await
    .expect("the venue made");
    let (purchasing, recipes) = the_contexts(database.database(), station).await;
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(set.today), SystemClock, database.database())
        .await
        .expect("a noon");
    let venue = VenueSettings::of_the_person_at_the_station(
        database.database(),
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    );
    let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
    let venue = venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let boissons = serde_json::from_value(serde_json::json!({
        "search": "",
        "toLookAt": false,
        "categoryId": comptoir_example_data::category_id::BOISSONS,
    }))
    .expect("a filter");
    let tea = comptoir_example_data::recipe_id::THE_VERT_SENCHA;

    let list = list_recipe_tiles_inner(&ports, boissons, None, CountedParts::ALL)
        .await
        .expect("the drinks");
    let cost = read_full_cost_inner(&ports, tea, CountedParts::ALL)
        .await
        .expect("the cost of the tea");
    let channels = read_margins_of_product_inner(
        &ports,
        serde_json::from_value(serde_json::json!({ "kind": "recipe", "id": tea }))
            .expect("a product"),
        CountedParts::ALL,
    )
    .await
    .expect("the margins of the tea");

    let drinks: Vec<(&str, &str)> = list
        .lines
        .iter()
        .flat_map(|line| &line.recipes)
        .map(|recipe| (recipe.name.as_str(), recipe.batch_shown.as_str()))
        .collect();
    assert_eq!(
        drinks,
        [
            ("Café crème", "1 tasse"),
            ("Chocolat chaud", "1 tasse"),
            ("Matcha latte", "1 tasse"),
            ("Thé vert sencha", "1 tasse"),
        ]
    );
    assert_eq!(
        cost.parts
            .iter()
            .map(|part| part.value_shown.clone())
            .collect::<Vec<_>>(),
        ["0,16 €", "0,33 €", "0,02 €", "0,15 €"].map(written)
    );
    assert_eq!(cost.amount_shown, written("0,66 €"));
    let salon = channels
        .iter()
        .find(|channel| channel.name == "Salon de th\u{E9}")
        .and_then(|channel| channel.margin.as_ref())
        .expect("the tea sold at the tea room");
    assert_eq!(salon.price_shown, written("4,50 €"));
    assert_eq!(salon.rate_shown, Some(written("83,9 %")));
}

/// The tables of the forecast whose rows are kept under the identifier of what they belong to.
const OF_THEIR_OWNER: [&str; 8] = [
    "article_allergen",
    "article_allergen_kind",
    "article_values",
    "forecast_month",
    "forecast_sale_month",
    "forecast_charge_sale",
    "forecast_staff_month",
    "forecast_scenario_change_month",
];

#[tokio::test]
async fn ac1_an_empty_database_takes_the_set_its_objects_under_the_sets_identifiers() {
    let (database, station) = a_fresh_station().await;
    let set = example_data();

    let loaded = load_example_data(database.database(), station, &set).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    assert_eq!(
        lines_read_back(database.database(), station, &set).await,
        lines_of_the_set(&set)
    );
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");
    let ids: BTreeSet<String> = held.rows.iter().map(|row| row.id.clone()).collect();
    let rows_by_table = |table: &str| held.rows.iter().filter(|row| row.table == table).count();
    assert_eq!(
        ids,
        identifiers_of(&set),
        "the identifiers held are not the set's"
    );
    // The file of an invoice is kept under the identifier of its invoice.
    let files: Vec<_> = held
        .rows
        .iter()
        .filter(|row| row.table == "invoice_file")
        .collect();
    assert_eq!(files.len(), set.invoices.len(), "the files of the invoices");
    for file in &files {
        assert!(
            held.rows
                .iter()
                .any(|row| row.table == "invoice" && row.id == file.id),
            "the file {} is of no invoice",
            file.id
        );
    }
    // The months of the forecast and of its objects, and the sales a share is taken on, are kept
    // under the identifier of what they belong to.
    let of_their_owner = held
        .rows
        .iter()
        .filter(|row| OF_THEIR_OWNER.contains(&row.table.as_str()))
        .count();
    assert_eq!(
        ids.len(),
        held.rows.len() - files.len() - of_their_owner,
        "an identifier in two tables"
    );
    assert_eq!(rows_by_table("recipe_step"), 40, "the steps of the set");
    assert_eq!(
        rows_by_table("recipe_component"),
        52,
        "the components of the set"
    );
    assert!(
        set.recipes.iter().any(|recipe| recipe
            .components
            .iter()
            .any(|component| matches!(component, ExampleComponent::Recipe(_)))),
        "the set nests no recipe"
    );
}

#[tokio::test]
async fn ac4_every_entry_names_the_system_example_data_at_the_sets_today() {
    let (database, station) = a_fresh_station().await;
    let set = example_data();

    load_example_data(database.database(), station, &set)
        .await
        .expect("every rule of the domain accepts the set");

    let entries = database.recorded().await;
    let system = Actor::System {
        name: "example-data".to_string(),
    };
    assert_eq!(LOADER, "example-data");
    assert!(!entries.is_empty(), "the load journals nothing");
    let at_the_station = VenueTime::of(database.database(), Arc::new(SystemClock)).await;
    for recorded in &entries {
        let entry = &recorded.entry;
        assert_eq!(entry.actor(), &system, "{}", entry.object_id());
        assert_eq!(entry.station(), station);
        assert_eq!(
            at_the_station.at_the_station(entry.happened_at()).day,
            set.today,
            "an entry recorded at another day than the set's"
        );
    }
    let journaled: BTreeSet<&str> = entries
        .iter()
        .map(|recorded| recorded.entry.object_id())
        .collect();
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");
    // The file of an invoice and its lines are journaled with the invoice its recording journals.
    let journaled_with_its_invoice = |row: &comptoir_sqlite::HeldRow| match row.table.as_str() {
        "invoice_file" => journaled.contains(row.id.as_str()),
        "invoice_line" => entries.iter().any(|recorded| {
            recorded.entry.object_kind() == "invoice"
                && format!("{:?}", recorded.entry.fields()).contains(&row.id)
        }),
        // A line of a basket, the pieces of a market, a dated change of a charge and a change of a
        // scenario are journaled among the fields of what holds them.
        table if table.starts_with("forecast_") => entries
            .iter()
            .any(|recorded| format!("{:?}", recorded.entry.fields()).contains(&row.id)),
        _ => false,
    };
    for row in &held.rows {
        assert!(
            journaled.contains(row.id.as_str()) || journaled_with_its_invoice(row),
            "the {} {} has no entry: it was not written through a use case",
            row.table,
            row.id
        );
    }
}

#[tokio::test]
async fn ac2_loaded_again_nothing_is_added_and_it_says_so() {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the first load");
    let before = database.database().held_data().await.expect("before");

    let again = load_example_data(database.database(), station, &set).await;

    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}

#[tokio::test]
async fn ac2_the_set_changed_by_a_person_is_still_the_set_and_nothing_is_added() {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the first load");
    let (purchasing, _) = the_contexts(database.database(), station).await;
    let first = set.suppliers[0].id;
    let renamed = comptoir_purchasing::change_supplier(
        comptoir_purchasing::ChangeSupplierPorts {
            suppliers: purchasing.ports().await.unit,
            writes: purchasing.ports().await.unit,
        },
        comptoir_purchasing::ChangeSupplierRequest {
            id: first.into(),
            change: comptoir_purchasing::SupplierChange {
                name: Some("Fournisseur renommé exemple".to_string()),
                note: None,
            },
            actor: Actor::Person,
        },
    )
    .await;
    assert!(matches!(renamed, Ok(Ok(_))), "{renamed:?}");
    let before = database.database().held_data().await.expect("before");

    let again = load_example_data(database.database(), station, &set).await;

    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}

/// Creates a supplier of the example, not of the set, as the person at the station: other data.
async fn a_supplier_of_a_person(database: &Database, station: StationId) -> SupplierId {
    let (purchasing, _) = the_contexts(database, station).await;
    let unit = purchasing.ports().await.unit;
    let ports = CreateSupplierPorts {
        suppliers: unit,
        writes: unit,
        ids: &UuidV7Generator,
    };
    let request = CreateSupplierRequest {
        name: "Fournisseur hors du jeu exemple".to_string(),
        note: None,
        actor: Actor::Person,
    };
    let created = create_supplier(ports, request).await;
    match created {
        Ok(Ok(supplier)) => supplier.id(),
        other => panic!("the supplier of the example: {other:?}"),
    }
}

#[tokio::test]
async fn ac3_a_database_holding_other_data_is_refused_saying_why_and_left_as_it_was() {
    let (database, station) = a_fresh_station().await;
    let supplier = a_supplier_of_a_person(database.database(), station).await;
    let before = database.database().held_data().await.expect("before");

    let refused = load_example_data(database.database(), station, &example_data()).await;

    let Err(LoadFailure::OtherData(why)) = &refused else {
        panic!("not refused as other data: {refused:?}");
    };
    assert_eq!(
        why,
        &format!("1 object(s) that are not of the set, the first the supplier {supplier}")
    );
    assert_eq!(
        refused.expect_err("refused").to_string(),
        format!(
            "the database holds data other than the example data, 1 object(s) that are not of the set, the first the supplier {supplier}: nothing was written"
        )
    );
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}

#[tokio::test]
async fn ac3_a_database_holding_the_set_and_more_is_refused() {
    let (database, station) = a_fresh_station().await;
    load_example_data(database.database(), station, &example_data())
        .await
        .expect("the first load");
    let supplier = a_supplier_of_a_person(database.database(), station).await;
    let before = database.database().held_data().await.expect("before");

    let refused = load_example_data(database.database(), station, &example_data()).await;

    let Err(LoadFailure::OtherData(why)) = &refused else {
        panic!("not refused as other data: {refused:?}");
    };
    assert!(why.contains(&supplier.to_string()), "{why}");
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}

#[tokio::test]
async fn ac3_a_database_holding_part_of_the_set_is_refused_naming_what_is_missing() {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    let mut part = set.clone();
    let last = part.recipes.pop().expect("a recipe");
    // What sells the recipe goes with it.
    let (sold, kept) = part
        .sales
        .into_iter()
        .partition(|sale| sale.product == ExampleProduct::Recipe(last.id));
    part.sales = kept;
    let sold: Vec<_> = sold;
    // The recipe is the formula of a sale of the forecast, which goes with it.
    let without_the_forecast = LoadOptions {
        forecast: false,
        ..LoadOptions::default()
    };
    load_example_data_with(database.database(), station, &part, without_the_forecast)
        .await
        .expect("part of the set");
    let before = database.database().held_data().await.expect("before");

    let refused = load_example_data(database.database(), station, &set).await;

    let Err(LoadFailure::OtherData(why)) = &refused else {
        panic!("not refused as other data: {refused:?}");
    };
    let missing = 1
        + last.components.len()
        + last.steps.len()
        + sold
            .iter()
            .map(|sale| 1 + sale.packaging.len())
            .sum::<usize>()
        + identifiers_of(&set).len()
        - identifiers_loaded(&set, without_the_forecast).len();
    assert!(
        why.starts_with(&format!(
            "part of the set alone, {missing} object(s) of it missing, the first "
        )),
        "{why}"
    );
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}

#[tokio::test]
async fn ac3_a_database_whose_journal_alone_holds_entries_is_refused() {
    let (database, station) = a_fresh_station().await;
    let supplier = a_supplier_of_a_person(database.database(), station).await;
    let (purchasing, _) = the_contexts(database.database(), station).await;
    let deleted = delete_supplier(
        DeleteSupplierPorts {
            writes: purchasing.ports().await.unit,
        },
        DeleteSupplierRequest {
            id: supplier,
            actor: Actor::Person,
        },
    )
    .await;
    assert!(matches!(deleted, Ok(Ok(()))), "{deleted:?}");

    let refused = load_example_data(database.database(), station, &example_data()).await;

    let Err(LoadFailure::OtherData(why)) = &refused else {
        panic!("not refused as other data: {refused:?}");
    };
    assert_eq!(why, "2 entries of the change journal and no object");
    assert_eq!(database.recorded().await.len(), 2);
}

#[tokio::test]
async fn ac3_a_database_freshly_opened_with_its_row_of_station_alone_loads() {
    let (database, station) = a_fresh_station().await;
    assert_eq!(
        database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("its station"),
        station,
        "the station made at its opening is not the one kept"
    );
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");
    assert!(held.is_empty(), "{held:?}");

    let loaded = load_example_data(database.database(), station, &example_data()).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
}

/// The venue of `database` as the screens read it, at the set's today.
async fn the_venue_read(database: &Database, station: StationId) -> ShownVenue {
    let ShellTime {
        clock,
        station_time,
    } = ShellTime::starting(Some(example_data().today), SystemClock, database)
        .await
        .expect("a noon");
    let venue = VenueSettings::of_the_person_at_the_station(
        database,
        station,
        clock,
        Arc::new(UuidV7Generator),
        station_time,
    );
    read_venue_inner(&venue.ports().await)
        .await
        .expect("the venue")
}

/// Decision of 2026-12-18: the venue the core made at the opening is named as the set names it,
/// through the change of the venue, journaled by the system `example-data`; its zone stays the one
/// the core made it in.
#[tokio::test]
async fn the_venue_made_at_the_opening_is_named_as_the_set_names_it_by_example_data_its_zone_kept()
{
    let (database, station) = a_fresh_station().await;
    // An example of a zone other than the set's, which the load leaves as it is.
    let zone = comptoir_kernel::TimeZone::parse("Pacific/Kiritimati").expect("an example zone");
    let made = venue_made_when_none(
        database.database(),
        station,
        MADE_AT_THE_OPENING,
        VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &zone,
        },
    )
    .await
    .expect("the venue made");
    let comptoir_profitability::VenueMaking::Made(made) = made else {
        panic!("a venue was there already");
    };
    let set = example_data();

    let loaded = load_example_data(database.database(), station, &set).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    let venue = the_venue_read(database.database(), station).await;
    assert_eq!(venue.name.as_deref(), Some("Pâtisserie exemple"));
    assert_eq!(venue.name.as_deref(), Some(set.venue.name));
    assert_eq!(venue.time_zone, "Pacific/Kiritimati");
    let named: Vec<_> = database
        .recorded()
        .await
        .into_iter()
        .map(|recorded| recorded.entry)
        .filter(|entry| {
            entry.object_kind() == "venue" && entry.object_id() == made.id().to_string()
        })
        .filter(|entry| {
            entry.actor()
                == &Actor::System {
                    name: LOADER.to_string(),
                }
        })
        .collect();
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(
        named[0].fields(),
        [
            FieldChange::changed(
                "name",
                serde_json::Value::Null,
                serde_json::json!("Pâtisserie exemple")
            ),
            FieldChange::changed(
                "logo",
                serde_json::Value::Null,
                serde_json::json!("cupcake")
            ),
            FieldChange::changed("colour", serde_json::Value::Null, serde_json::json!("plum")),
        ]
    );
    let again = load_example_data(database.database(), station, &set).await;
    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
}

/// The loader opens the database of a folder as the application opens it: the core makes its venue,
/// which the set then names.
#[tokio::test]
async fn a_folder_loaded_holds_the_venue_named_as_the_set_names_it() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let folder = temporary.path().join("data");

    let loaded = load_example_data_into(
        &folder,
        Path::new("/nowhere"),
        &example_data(),
        LoadOptions::default(),
    )
    .await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    let database = Database::open(&folder).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let venue = the_venue_read(&database, station).await;
    database.close().await;
    assert_eq!(venue.name.as_deref(), Some("Pâtisserie exemple"));
}

/// A venue a person named is data: the loader refuses the folder whose only data it is, and leaves
/// it as it was, the venue keeping the person's name and zone.
#[tokio::test]
async fn a_folder_whose_only_data_is_a_venue_a_person_named_is_refused_and_left_as_it_was() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let folder = temporary.path().join("data");
    std::fs::create_dir_all(&folder).expect("the folder");
    // An example of a zone and of a name a person gave the venue.
    let zone = comptoir_kernel::TimeZone::parse("Pacific/Kiritimati").expect("an example zone");
    let OpenedData { database, station } = opened_with_its_station(&folder, &zone, None)
        .await
        .expect("the data opened");
    let venue = VenueSettings::of_the_person_at_the_station(
        &database,
        station,
        Arc::new(SystemClock),
        Arc::new(UuidV7Generator),
        Arc::new(VenueTime::of(&database, Arc::new(SystemClock)).await),
    );
    let change = serde_json::from_value(serde_json::json!({
        "name": "Salon exemple",
        "timeZone": "America/Montreal",
    }))
    .expect("a change of the venue");
    change_venue_inner(&venue.ports().await, change)
        .await
        .expect("the venue changed");
    database.close().await;
    let before = std::fs::read(folder.join("comptoir.db")).expect("the database file");

    let refused = load_example_data_into(
        &folder,
        Path::new("/nowhere"),
        &example_data(),
        LoadOptions::default(),
    )
    .await;

    assert!(
        matches!(refused, Err(LoadFailure::OtherData(_))),
        "{refused:?}"
    );
    assert_eq!(
        std::fs::read(folder.join("comptoir.db")).expect("the database file"),
        before
    );
    let database = Database::open(&folder).await.expect("the database");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station");
    let venue = the_venue_read(&database, station).await;
    database.close().await;
    assert_eq!(venue.name.as_deref(), Some("Salon exemple"));
    assert_eq!(venue.time_zone, "America/Montreal");
}

#[tokio::test]
async fn ac4_a_set_a_rule_of_the_domain_refuses_stops_the_load_naming_the_object() {
    let (database, station) = a_fresh_station().await;
    let mut set = example_data();
    // An example of a set the rules refuse: an article dosed in pieces whose piece weighs a
    // volume.
    let article = set
        .articles
        .iter_mut()
        .find(|article| article.unit == Unit::Piece)
        .expect("an article in pieces");
    let id = article.id;
    article.piece_weight = Some(comptoir_kernel::Quantity::of(
        comptoir_kernel::Ratio::one(),
        Unit::Litre,
    ));

    let refused = load_example_data(database.database(), station, &set).await;

    let Err(LoadFailure::Refused { object, .. }) = &refused else {
        panic!("not refused by a rule: {refused:?}");
    };
    assert_eq!(object, &format!("the article {id}"));
}

/// The loader's binary on `folder`, its status and what it wrote on its two outputs.
fn the_loader_on(folder: &Path) -> (Option<i32>, String, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_load-example-data"))
        .arg(folder)
        .output()
        .expect("the loader runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

#[test]
fn the_loader_loads_into_the_folder_it_is_given_once_and_says_so() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let folder = temporary.path().join("données");
    let shown = folder.display();

    assert_eq!(
        the_loader_on(&folder),
        (
            Some(0),
            format!("The example data is loaded into {shown}.\n"),
            String::new()
        )
    );
    assert!(folder.join("comptoir.db").is_file());
    assert_eq!(
        the_loader_on(&folder),
        (
            Some(0),
            format!("{shown} holds the example data already: nothing was added.\n"),
            String::new()
        )
    );
}

#[test]
fn the_loader_refuses_a_folder_named_by_a_relative_path_and_creates_nothing() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let ran = Command::new(env!("CARGO_BIN_EXE_load-example-data"))
        .arg("données")
        .current_dir(temporary.path())
        .output()
        .expect("the loader runs");

    assert_eq!(ran.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        "load-example-data: données is no absolute path, which would depend on where the loader runs\nusage: load-example-data [--without-forecast] [--without-vat] <absolute path of a data folder>\n"
    );
    assert!(!temporary.path().join("données").exists());
}

#[tokio::test]
async fn ac1_an_offer_preferred_though_added_after_another_is_the_preferred_one() {
    let (database, station) = a_fresh_station().await;
    let mut set = example_data();
    // An example of a set whose preferred offer of an article is not the first one added, which
    // the article would take as its preferred offer without a choice.
    let article = set
        .offers
        .iter()
        .find(|offer| {
            set.offers
                .iter()
                .filter(|other| other.article_id == offer.article_id)
                .count()
                > 1
        })
        .expect("an article of two offers")
        .article_id;
    for offer in set
        .offers
        .iter_mut()
        .filter(|offer| offer.article_id == article)
    {
        offer.is_preferred = !offer.is_preferred;
    }
    assert!(
        !set.offers
            .iter()
            .find(|offer| offer.article_id == article)
            .expect("an offer")
            .is_preferred,
        "the first offer of the article is still the preferred one"
    );

    load_example_data(database.database(), station, &set)
        .await
        .expect("the load");

    assert_eq!(
        lines_read_back(database.database(), station, &set).await,
        lines_of_the_set(&set)
    );
}

#[tokio::test]
async fn ac3_a_database_at_an_older_schema_holding_data_is_refused_and_left_untouched() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let folder = temporary.path();
    // A database of a version that knew every migration but the last, holding a supplier, written
    // by hand: the application of today journals in the columns of today's schema.
    let older = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .take(MIGRATIONS.iter().count() - 1)
            .cloned()
            .collect(),
    );
    let database = Database::open_with(folder, &older)
        .await
        .expect("the older database");
    database
        .station(&UuidV7Generator)
        .await
        .expect("its station");
    sqlx::query(
        "INSERT INTO supplier (id, name, folded_name, note) VALUES \
         ('00000000-0000-4000-8000-0000000005a1', 'Fournisseur hors du jeu exemple', \
         'fournisseur hors du jeu exemple', NULL)",
    )
    .execute(database.pool())
    .await
    .expect("a supplier");
    database.close().await;
    let files_before = files_of(folder);
    let before = std::fs::read(folder.join("comptoir.db")).expect("the database file");

    let refused = load_example_data_into(
        folder,
        Path::new("/nowhere"),
        &example_data(),
        LoadOptions::default(),
    )
    .await;

    let known = MIGRATIONS
        .iter()
        .map(|m| m.version)
        .max()
        .expect("a migration");
    let Err(LoadFailure::OtherSchema { found, known: said }) = &refused else {
        panic!("not refused as another schema: {refused:?}");
    };
    assert_eq!((*found, *said), (known - 1, known));
    assert_eq!(
        std::fs::read(folder.join("comptoir.db")).expect("the database file"),
        before,
        "the database file changed"
    );
    assert_eq!(
        files_of(folder),
        files_before,
        "a file was added or removed"
    );
}

/// The names of the files of a folder, sorted.
fn files_of(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("a file")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn ac3_the_applications_own_folder_is_refused_whatever_it_holds_and_nothing_is_made() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let own = temporary.path().join("com.example.comptoir");

    let refused = load_example_data_into(&own, &own, &example_data(), LoadOptions::default()).await;

    assert!(
        matches!(&refused, Err(LoadFailure::OwnFolder(folder)) if folder == &own),
        "{refused:?}"
    );
    assert!(!own.exists(), "the folder was made");
}

#[tokio::test]
async fn ac2_a_folder_holding_the_set_is_left_as_it_is_without_being_opened_for_writing() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let folder = temporary.path().join("data");
    let own = Path::new("/nowhere");
    let first = load_example_data_into(&folder, own, &example_data(), LoadOptions::default()).await;
    assert!(matches!(first, Ok(Loaded::Written)), "{first:?}");
    let before = std::fs::read(folder.join("comptoir.db")).expect("the database file");

    let again = load_example_data_into(&folder, own, &example_data(), LoadOptions::default()).await;

    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(
        std::fs::read(folder.join("comptoir.db")).expect("the database file"),
        before
    );
}

#[test]
fn the_loader_refuses_the_applications_own_folder_with_the_status_1_saying_why() {
    // The home of the run is a temporary folder: the application's own folder of data, found from
    // it, is the one of an example, never the person's.
    let home = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let own = if cfg!(target_os = "macos") {
        home.path().join("Library").join("Application Support")
    } else {
        home.path().join(".local").join("share")
    }
    .join(comptoir_lib::IDENTIFIER);
    let ran = Command::new(env!("CARGO_BIN_EXE_load-example-data"))
        .arg(&own)
        .env("HOME", home.path())
        .env_remove("XDG_DATA_HOME")
        .output()
        .expect("the loader runs");

    assert_eq!(ran.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        format!(
            "load-example-data: {0}: {0} is the application's own folder of data, which the example data never goes into\n",
            own.display()
        )
    );
    assert!(String::from_utf8_lossy(&ran.stdout).is_empty());
    assert!(!own.exists(), "the folder was made");
}

/// CPT-29.12, AC2: on an empty database, the load writes by hand the prices no invoice gives and
/// records the ten invoices in their order, so that the 23 prices of the set are kept under its
/// identifiers, the 15 the invoices give with their invoice as their source, the butter's of 12
/// November 2026 naming EX-2026; each invoice kept with its file byte for byte, the labels its
/// recording confirmed kept, and EX-2033's butter linked to its offer, whose price on its day is
/// that of EX-2026; every entry names the system `example-data`, and a second load adds nothing.
#[tokio::test]
async fn cpt_29_12_ac2_an_empty_database_takes_the_prices_by_hand_then_the_ten_invoices_recorded_and_a_second_load_adds_nothing()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();

    let loaded = load_example_data(database.database(), station, &set).await;
    let again = load_example_data(database.database(), station, &set).await;

    assert!(matches!(loaded, Ok(Loaded::Written)), "{loaded:?}");
    let (purchasing, _) = the_contexts(database.database(), station).await;
    let ports = purchasing.ports().await;
    let mut prices = Vec::new();
    let offers: BTreeSet<Uuid> = set.purchase_prices.iter().map(|p| p.offer_id).collect();
    for offer_id in offers {
        let read = ListPurchasePricesOfOfferPorts {
            offers: ports.unit,
            prices: ports.unit,
            station_time: ports.station_time,
        };
        let held = list_purchase_prices_of_offer(read, offer_id.into())
            .await
            .expect("the prices")
            .expect("an offer kept");
        prices.extend(held.prices);
    }
    let source_of = |id: Uuid| {
        prices
            .iter()
            .find(|price| Uuid::from(price.id()) == id)
            .unwrap_or_else(|| panic!("the price {id} is not kept"))
            .invoice_id()
            .map(Uuid::from)
    };
    let given: Vec<(Uuid, Uuid)> = set
        .invoices
        .iter()
        .flat_map(|invoice| {
            invoice
                .prices_given()
                .into_iter()
                .map(move |price| (price, invoice.id))
        })
        .collect();
    let invoice_numbered = |number: &str| {
        set.invoices
            .iter()
            .find(|invoice| invoice.number == number)
            .unwrap_or_else(|| panic!("the set has no invoice {number}"))
    };
    let ex_2026 = invoice_numbered("EX-2026");
    let ex_2033 = invoice_numbered("EX-2033");
    let butter_of_ex_2033 = ex_2033
        .lines
        .iter()
        .find_map(|line| match line.link {
            ExampleInvoiceLineLink::Matches {
                offer_id,
                purchase_price_id,
            } => Some((line.id, offer_id, purchase_price_id)),
            _ => None,
        })
        .expect("EX-2033 matches the butter's price");
    let butter_of_12_november = set
        .purchase_prices
        .iter()
        .find(|price| {
            price.offer_id == butter_of_ex_2033.1 && price.date.to_string() == "2026-11-12"
        })
        .expect("the butter's price of 12 November 2026");

    assert_eq!(prices.len(), 23, "the prices of the set");
    let ids: BTreeSet<Uuid> = prices.iter().map(|price| price.id().into()).collect();
    let of_the_set: BTreeSet<Uuid> = set.purchase_prices.iter().map(|price| price.id).collect();
    assert_eq!(ids, of_the_set);
    assert_eq!(given.len(), 15, "the prices the invoices give");
    for (price, invoice) in &given {
        assert_eq!(source_of(*price), Some(*invoice), "the source of {price}");
    }
    assert_eq!(
        prices
            .iter()
            .filter(|price| price.invoice_id().is_some())
            .count(),
        15
    );
    assert_eq!(source_of(butter_of_12_november.id), Some(ex_2026.id));
    assert_eq!(butter_of_ex_2033.2, butter_of_12_november.id);

    let files = invoice_files();
    for invoice in &set.invoices {
        let kept = ports
            .unit
            .find_invoice(invoice.id.into())
            .await
            .expect("the invoice")
            .unwrap_or_else(|| panic!("{} is not kept", invoice.number));
        assert!(
            matches!(kept.state(), InvoiceState::Recorded { .. }),
            "{} is not recorded",
            invoice.number
        );
        let file = ports
            .unit
            .find_invoice_file(invoice.id.into())
            .await
            .expect("the file")
            .unwrap_or_else(|| panic!("{} has no file", invoice.number));
        let printed = files
            .iter()
            .find(|printed| printed.name == invoice.file_name)
            .expect("a file of the set");
        assert_eq!(file.bytes(), printed.bytes.as_slice(), "{}", invoice.number);
        let lines: Vec<Uuid> = kept.lines().iter().map(|line| line.id().into()).collect();
        let of_the_set: Vec<Uuid> = invoice.lines.iter().map(|line| line.id).collect();
        assert_eq!(lines, of_the_set, "the lines of {}", invoice.number);
    }
    let ex_2033_kept = ports
        .unit
        .find_invoice(ex_2033.id.into())
        .await
        .expect("EX-2033")
        .expect("EX-2033 kept");
    let butter_line = ex_2033_kept
        .lines()
        .iter()
        .find(|line| Uuid::from(line.id()) == butter_of_ex_2033.0)
        .expect("the butter's line of EX-2033");
    assert!(
        matches!(butter_line.link(), InvoiceLineLink::Offer { offer_id, .. }
            if Uuid::from(*offer_id) == butter_of_ex_2033.1),
        "{:?}",
        butter_line.link()
    );
    let held = database
        .database()
        .held_data()
        .await
        .expect("what it holds");
    let labels: BTreeSet<String> = held
        .rows
        .iter()
        .filter(|row| row.table == "invoice_label")
        .map(|row| row.id.clone())
        .collect();
    let labels_of_the_set: BTreeSet<String> = set
        .labels_confirmed()
        .iter()
        .map(|label| label.id.to_string())
        .collect();
    assert!(!labels.is_empty(), "no label confirmed");
    assert_eq!(labels, labels_of_the_set);

    let system = Actor::System {
        name: "example-data".to_string(),
    };
    let entries = database.recorded().await;
    assert!(
        entries
            .iter()
            .all(|recorded| recorded.entry.actor() == &system)
    );
    for invoice in &set.invoices {
        assert!(
            entries.iter().any(
                |recorded| recorded.entry.object_id() == invoice.id.to_string()
                    && recorded.entry.source() == Some(Source::Invoice)
            ),
            "{} has no entry of its recording",
            invoice.number
        );
    }
    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(database.recorded().await.len(), entries.len());
    assert_eq!(database.database().held_data().await.expect("after"), held);
}

/// `load-example-data` run on `folder` with `options`: its status, then what it wrote to its
/// standard output.
fn the_loader_with(options: &[&str], folder: &Path) -> (Option<i32>, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_load-example-data"))
        .args(options)
        .arg(folder)
        .output()
        .expect("the loader runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
    )
}

/// What the station holds as identifiers, and the actors its entries name.
async fn held_and_journaled(station: &ForecastStation) -> (BTreeSet<String>, BTreeSet<String>) {
    let held = station.database.held_data().await.expect("what it holds");
    let reads = SqliteReadUnit::new(station.database.pool().clone());
    let asked = EntriesAsked {
        count: usize::MAX >> 1,
        before: None,
        actor: None,
    };
    let entries = reads.latest_entries(asked).await.expect("the entries");
    (
        held.rows.into_iter().map(|row| row.id).collect(),
        (entries.iter())
            .map(|recorded| format!("{:?}", recorded.entry.actor()))
            .collect(),
    )
}

/// CPT-27.20 AC2: `load-example-data --without-vat` on an empty data folder writes the forecast of
/// the set under its identifiers, without a charge proposed beside its own, the venue made not
/// subject to VAT, every entry naming the system `example-data`; a second run adds nothing; and
/// the first year computed on SQLite sells 54 613,90 € and leaves 18 203,87 €, as the reference
/// case.
#[tokio::test]
async fn cpt_27_20_ac2_without_vat_the_set_takes_its_forecast_whose_first_year_on_sqlite_is_the_reference_case()
 {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let data = temporary.path().join("données");
    let set = example_data();

    let (status, said) = the_loader_with(&["--without-vat"], &data);
    let again = the_loader_with(&["--without-vat"], &data);

    assert_eq!(status, Some(0), "{said}");
    assert_eq!(
        again,
        (
            Some(0),
            format!(
                "{} holds the example data already: nothing was added.\n",
                data.display()
            )
        )
    );
    let station = ForecastStation::opened(temporary, &data).await;
    let (held, actors) = held_and_journaled(&station).await;
    assert_eq!(held, identifiers_of(&set), "the identifiers held");
    // The venue was made by the core at the opening of the folder, before the load.
    let system = |name: &str| {
        format!(
            "{:?}",
            Actor::System {
                name: name.to_string()
            }
        )
    };
    assert_eq!(
        actors,
        BTreeSet::from([system(LOADER), system(MADE_AT_THE_OPENING)]),
        "the actors of the entries"
    );
    let unit = station.forecast.ports().await.unit;
    let forecast = unit.find_forecast().await.expect("read").expect("started");
    assert_eq!(Uuid::from(forecast.id()), set.forecast.id);
    let charges: Vec<Uuid> = (unit.list_charges().await.expect("the charges").iter())
        .map(|charge| Uuid::from(charge.id()))
        .collect();
    let of_the_set: Vec<Uuid> = set
        .forecast
        .charges
        .iter()
        .map(|charge| charge.id)
        .collect();
    assert_eq!(charges, of_the_set, "no charge proposed beside the set's");
    let venue = read_venue_inner(&station.venue.ports().await)
        .await
        .expect("the venue");
    assert!(!venue.subject_to_vat, "the venue made not subject to VAT");
    let result = station.result().await;
    let first = &result.years[0];
    assert_eq!(
        [
            rounded(first.turnover.euros(), 2),
            rounded(first.left().euros(), 2)
        ],
        [Ratio::of(5_461_390, 100), Ratio::of(1_820_387, 100)]
    );
}

/// CPT-27.20 AC3: `load-example-data --without-forecast` on an empty data folder writes the set
/// without a forecast, its venue subject to VAT, as the set gives it.
#[tokio::test]
async fn cpt_27_20_ac3_without_the_forecast_the_set_is_there_without_one_its_venue_subject_to_vat()
{
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let data = temporary.path().join("données");
    let set = example_data();

    let (status, said) = the_loader_with(&["--without-forecast"], &data);

    assert_eq!(status, Some(0), "{said}");
    let station = ForecastStation::opened(temporary, &data).await;
    let (held, _) = held_and_journaled(&station).await;
    let without_the_forecast = LoadOptions {
        forecast: false,
        subject_to_vat: true,
    };
    assert_eq!(held, identifiers_loaded(&set, without_the_forecast));
    assert!(!held.contains(&set.forecast.id.to_string()));
    let unit = station.forecast.ports().await.unit;
    assert!(unit.find_forecast().await.expect("read").is_none());
    let venue = read_venue_inner(&station.venue.ports().await)
        .await
        .expect("the venue");
    assert!(venue.subject_to_vat, "the venue as the set gives it");
}

/// CPT-27.20 AC3: the journeys' station asked with `exampleForecast` false and `exampleVat` false
/// runs the loader with both options: the same set without a forecast, its venue not subject to
/// VAT; an option given twice or unknown is refused, the status 2, nothing made.
#[tokio::test]
async fn cpt_27_20_ac3_both_options_load_the_set_without_a_forecast_its_venue_not_subject_to_vat() {
    let temporary = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    let data = temporary.path().join("données");
    let set = example_data();

    assert_eq!(
        the_loader_with(&["--without-vat", "--without-vat"], &data).0,
        Some(2)
    );
    assert_eq!(the_loader_with(&["--sans-tva"], &data).0, Some(2));
    assert!(!data.exists(), "nothing made on a wrong call");
    let (status, said) = the_loader_with(&["--without-forecast", "--without-vat"], &data);

    assert_eq!(status, Some(0), "{said}");
    let station = ForecastStation::opened(temporary, &data).await;
    let (held, _) = held_and_journaled(&station).await;
    let neither = LoadOptions {
        forecast: false,
        subject_to_vat: false,
    };
    assert_eq!(held, identifiers_loaded(&set, neither));
    let unit = station.forecast.ports().await.unit;
    assert!(unit.find_forecast().await.expect("read").is_none());
    let venue = read_venue_inner(&station.venue.ports().await)
        .await
        .expect("the venue");
    assert!(!venue.subject_to_vat, "the venue made not subject to VAT");
}

/// The identifier of the recipe of the set that has the name.
fn recipe_of_the_set(set: &ExampleData, name: &str) -> Uuid {
    set.recipes
        .iter()
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("no recipe {name} in the set"))
        .id
}

#[tokio::test]
async fn cpt_26_18_ac1_once_loaded_the_tartelette_weighs_100_g_after_baking_the_paris_brest_nothing_and_the_tea_has_no_values()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();
    load_example_data(database.database(), station, &set)
        .await
        .expect("the load");
    let (_, recipes) = the_contexts(database.database(), station).await;
    let page = async |name: &str| {
        let id = recipe_of_the_set(&set, name);
        let page = read_recipe_on_its_page_inner(&recipes.ports(), id)
            .await
            .unwrap_or_else(|e| panic!("the page of {name}: {e:?}"));
        let read = read_recipe_inner(&recipes.ports(), id)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        (
            page.batch_shown,
            page.piece_weight_after_baking
                .map(|weight| (weight.value, weight.unit)),
            read.piece_weight_after_baking,
            read.without_nutrition_values,
        )
    };

    let tartelette = page("Tartelette citron meringuée").await;
    let paris_brest = page("Paris-brest individuel").await;
    let tea = page("Thé vert sencha").await;

    assert_eq!(
        (&tartelette.0, &tartelette.1, tartelette.3),
        (
            &"12 pièces de 100 g".to_string(),
            &Some(("100".to_string(), comptoir_lib::contract::Unit::Gram)),
            false
        )
    );
    assert_eq!(
        tartelette
            .2
            .map(|weight| serde_json::to_value(weight).expect("a quantity")),
        Some(serde_json::json!({
            "value": { "numerator": "100", "denominator": "1" },
            "unit": "gram",
        }))
    );
    assert_eq!(
        (
            paris_brest.0.as_str(),
            paris_brest.1,
            paris_brest.2,
            paris_brest.3
        ),
        ("10 pièces", None, None, false)
    );
    assert_eq!((tea.1, tea.2, tea.3), (None, None, true));
    let weighed = set
        .recipes
        .iter()
        .filter(|recipe| recipe.piece_weight_after_baking.is_some())
        .count();
    let marked = set
        .recipes
        .iter()
        .filter(|recipe| recipe.without_nutrition_values)
        .count();
    assert_eq!((weighed, marked), (5, 4));
}

/// The rows of every table of a database, but `_sqlx_migrations`, each written by SQL's `quote`
/// in the order of its columns, without the columns named in `leaving`, in the order of the rows.
async fn rows_of_every_table(
    connection: &mut sqlx::SqliteConnection,
    leaving: &[&str],
) -> Vec<(String, Vec<String>)> {
    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM main.sqlite_master WHERE type = 'table' \
         AND name NOT LIKE 'sqlite_%' AND name <> '_sqlx_migrations' ORDER BY name",
    )
    .fetch_all(&mut *connection)
    .await
    .expect("the tables");
    let mut every = Vec::new();
    for (table,) in tables {
        let columns = columns_of(connection, "main", &table).await;
        let quoted: Vec<String> = columns
            .iter()
            .filter(|column| !leaving.contains(&column.as_str()))
            .map(|column| format!("quote(\"{column}\")"))
            .collect();
        let statement = format!(
            "SELECT {} FROM \"{table}\" ORDER BY 1",
            quoted.join(" || ',' || ")
        );
        let mut rows: Vec<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(statement))
            .fetch_all(&mut *connection)
            .await
            .unwrap_or_else(|e| panic!("the rows of {table}: {e}"));
        rows.sort();
        every.push((table, rows.into_iter().map(|(row,)| row).collect()));
    }
    every
}

/// The columns of a table a person writes, in their order: none hidden or generated.
async fn columns_of(
    connection: &mut sqlx::SqliteConnection,
    schema: &str,
    table: &str,
) -> Vec<String> {
    let columns: Vec<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT name FROM pragma_table_xinfo('{table}', '{schema}') WHERE hidden = 0 ORDER BY cid"
    )))
    .fetch_all(&mut *connection)
    .await
    .unwrap_or_else(|e| panic!("the columns of {table}: {e}"));
    columns.into_iter().map(|(column,)| column).collect()
}

#[tokio::test]
async fn cpt_26_18_ac4_the_example_data_of_m4_migrated_keeps_every_row_and_entry_and_its_recipes_wait_to_be_weighed()
 {
    let loaded = TempDir::with_prefix("comptoir-example-data-").expect("a temporary folder");
    load_example_data_into(
        loaded.path(),
        Path::new("/nowhere"),
        &example_data(),
        LoadOptions::default(),
    )
    .await
    .expect("the load");
    // The data of M4, before the weights: the rows of the set, every table of migration 0044
    // copied column by column from the set loaded on today's schema, the weights, the marks and
    // their entries left behind.
    let folder = TempDir::with_prefix("comptoir-at-0044-").expect("a temporary folder");
    let at_0044 = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 44)
            .cloned()
            .collect(),
    );
    let before = Database::open_with(folder.path(), &at_0044)
        .await
        .expect("the database at migration 0044");
    let mut connection = before.pool().acquire().await.expect("a connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await
        .expect("no foreign key while copying");
    sqlx::query("ATTACH DATABASE ? AS loaded")
        .bind(loaded.path().join("comptoir.db").display().to_string())
        .execute(&mut *connection)
        .await
        .expect("the set attached");
    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM main.sqlite_master WHERE type = 'table' \
         AND name NOT LIKE 'sqlite_%' AND name <> '_sqlx_migrations'",
    )
    .fetch_all(&mut *connection)
    .await
    .expect("the tables");
    for (table,) in &tables {
        let columns = columns_of(&mut connection, "main", table).await;
        let columns: Vec<String> = columns
            .iter()
            .map(|column| format!("\"{column}\""))
            .collect();
        let columns = columns.join(", ");
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM main.\"{table}\"")))
            .execute(&mut *connection)
            .await
            .unwrap_or_else(|e| panic!("{table} emptied: {e}"));
        // The entries that weighed and marked the recipes are not of M4.
        let of_m4 = if table == "change_entry" {
            " WHERE fields NOT LIKE '%pieceWeightAfterBaking%' \
             AND fields NOT LIKE '%withoutNutritionValues%'"
        } else {
            ""
        };
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO main.\"{table}\" ({columns}) SELECT {columns} FROM loaded.\"{table}\"{of_m4}"
        )))
        .execute(&mut *connection)
        .await
        .unwrap_or_else(|e| panic!("{table} copied: {e}"));
    }
    sqlx::query("DETACH DATABASE loaded")
        .execute(&mut *connection)
        .await
        .expect("the set detached");
    let rows = rows_of_every_table(&mut connection, &[]).await;
    let recipes = rows
        .iter()
        .find(|(table, _)| table == "recipe")
        .map_or(0, |(_, rows)| rows.len());
    assert_eq!(recipes, example_data().recipes.len(), "the recipes of M4");
    assert!(
        rows.iter()
            .any(|(table, rows)| table == "change_entry" && !rows.is_empty()),
        "the entries of M4"
    );
    connection.close().await.expect("the connection closed");
    before.close().await;

    // Migrated to migration 0045 alone, whose rows the case is about: a later migration's tables
    // and columns are those of its own case (CPT-26.16, `article_allergens_on_sqlite.rs`).
    let at_0045 = sqlx::migrate::Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version <= 45)
            .cloned()
            .collect(),
    );
    let after = Database::open_with(folder.path(), &at_0045)
        .await
        .expect("the database migrated");
    let mut connection = after.pool().acquire().await.expect("a connection");
    let new_columns = [
        "piece_weight_after_baking_numerator",
        "piece_weight_after_baking_denominator",
        "piece_weight_after_baking_unit",
        "without_nutrition_values",
    ];

    assert_eq!(
        rows_of_every_table(&mut connection, &new_columns).await,
        rows
    );
    let weighed_or_marked: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM recipe WHERE piece_weight_after_baking_numerator IS NOT NULL \
         OR piece_weight_after_baking_denominator IS NOT NULL \
         OR piece_weight_after_baking_unit IS NOT NULL OR without_nutrition_values <> 0",
    )
    .fetch_one(&mut *connection)
    .await
    .expect("the recipes weighed or marked");
    assert_eq!(weighed_or_marked, (0,));
}

#[tokio::test]
async fn cpt_26_16_ac2_an_empty_database_takes_the_allergens_and_values_of_the_set_and_a_second_load_adds_nothing()
 {
    let (database, station) = a_fresh_station().await;
    let set = example_data();

    load_example_data(database.database(), station, &set)
        .await
        .expect("the load");
    let before = database.database().held_data().await.expect("before");
    let again = load_example_data(database.database(), station, &set).await;

    let (purchasing, _) = the_contexts(database.database(), station).await;
    let ports = purchasing.ports().await;
    let article = async |id: Uuid| {
        ports
            .unit
            .find_article(id.into())
            .await
            .expect("the read")
            .expect("an article of the set")
    };
    let keys = |allergens: Vec<comptoir_purchasing::Allergen>| -> Vec<&str> {
        allergens.into_iter().map(|a| a.key()).collect()
    };
    let chocolate = article(article_id::CHOCOLAT).await;
    let typed = chocolate.allergens().as_typed().expect("typed");
    assert_eq!(
        (keys(typed.contained()), keys(typed.traces())),
        (vec!["soybeans", "milk"], vec!["nuts"])
    );
    let values = chocolate.values().expect("its values");
    assert_eq!(values.values().energy(), &Ratio::from(565));
    assert_eq!(
        (values.source().key(), values.day(), values.offer()),
        (
            "supplier_label",
            set.today,
            Some(comptoir_example_data::offer_id::CHOCOLAT.into())
        )
    );
    assert_eq!(chocolate.name_on_the_label().marked(), ["soja", "lait"]);
    let flour = article(article_id::FARINE).await;
    let typed = flour.allergens().as_typed().expect("typed");
    assert_eq!(
        (
            keys(typed.contained()),
            typed.cereals().iter().map(|c| c.key()).collect::<Vec<_>>()
        ),
        (vec!["gluten"], vec!["wheat"])
    );
    assert_eq!(flour.name_on_the_label().written(), "farine de blé");
    assert_eq!(flour.name_on_the_label().marked(), ["blé"]);
    let lime = article(article_id::CITRON_VERT).await;
    assert_eq!(
        (
            lime.allergens().is_typed(),
            lime.values().is_some(),
            lime.label_name().is_some()
        ),
        (false, false, false)
    );
    // Every article of the set reads back with the facts the set types for it.
    for of_the_set in &set.articles {
        let read = article(of_the_set.id).await;
        assert_eq!(
            read.allergens().is_typed(),
            of_the_set.allergens.is_some(),
            "{}",
            of_the_set.name
        );
        assert_eq!(
            read.values()
                .map(|v| (v.values().salt().clone(), v.offer().map(Uuid::from))),
            of_the_set
                .nutrition
                .as_ref()
                .map(|n| (n.salt.clone(), n.offer_id)),
            "{}",
            of_the_set.name
        );
        assert_eq!(
            read.label_name().map(|name| name.typed().to_string()),
            of_the_set.label_name.map(str::to_string),
            "{}",
            of_the_set.name
        );
    }
    let entries = database.recorded().await;
    let system = Actor::System {
        name: "example-data".to_string(),
    };
    let typing: Vec<_> = entries
        .iter()
        .filter(|recorded| {
            recorded.entry.object_kind() == "article"
                && format!("{:?}", recorded.entry.fields()).contains("allergens")
        })
        .collect();
    let typed_in_the_set = set
        .articles
        .iter()
        .filter(|article| article.allergens.is_some())
        .count();
    assert_eq!(
        typing.len(),
        typed_in_the_set,
        "one entry per article typed"
    );
    assert!(
        typing
            .iter()
            .all(|recorded| recorded.entry.actor() == &system),
        "each names the system example-data"
    );
    assert!(matches!(again, Ok(Loaded::AlreadyThere)), "{again:?}");
    assert_eq!(
        database.database().held_data().await.expect("after"),
        before
    );
}
