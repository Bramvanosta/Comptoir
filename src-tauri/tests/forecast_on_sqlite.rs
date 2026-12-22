//! The forecast on SQLite (CPT-27.20), composed as the application composes it on the example data
//! loaded by `load-example-data`: the products of a channel and the cost of a recipe read from the
//! full costs of Profitability, nothing of them stored (AC4); a write of the forecast that fails
//! keeping nothing (AC4); and the reads of the first year and of the cash plan in as many
//! statements whatever the number of the sales, and the migration of the forecast keeping every
//! row and entry of a database of the example data of M5 (AC5). Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use comptoir_example_data::{
    article_id, channel_id, example_data, forecast_id, recipe_id, rounded,
};
use comptoir_forecast::{
    AddSalePorts, AddSaleRequest, BasketLine, MarketPieces, MissingItem, MissingReason,
    NamedRecipe, ProductForTheForecast, SaleReading, SaleWay, add_sale,
};
use comptoir_journal::Actor;
use comptoir_kernel::{Amount, IdGenerator, Ratio, Sign};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    read_forecast_cash_inner, read_forecast_summary_inner, read_forecast_three_years_inner,
    read_forecast_year_inner,
};
use comptoir_lib::example_data::{LoadOptions, load_example_data_into};
use comptoir_purchasing::{AddPurchasePricePorts, AddPurchasePriceRequest, add_purchase_price};
use forecast_support::{ForecastStation, composed};
use tempfile::TempDir;
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

fn decimal(digits: i64, decimals: u32) -> Ratio {
    Ratio::of(digits, 10_i64.pow(decimals))
}

fn named<'a>(products: &'a [ProductForTheForecast], name: &str) -> &'a ProductForTheForecast {
    products
        .iter()
        .find(|product| product.name == name)
        .unwrap_or_else(|| panic!("the channel sells {name}"))
}

async fn the_salon(station: &ForecastStation) -> Vec<ProductForTheForecast> {
    station
        .products_of(channel_id::SALON_DE_THE)
        .await
        .expect("the venue has Salon de thé")
}

/// AC4: the tart of the salon costs 0,8441 € a piece and takes 6 min, the tea 0,1754 € and 1 min,
/// each complete, at its price as typed, the venue not subject to VAT.
#[tokio::test]
async fn ac4_the_products_of_the_salon_read_through_profitability_cost_what_the_reference_cases_write()
 {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;

    let salon = the_salon(&station).await;

    let tart = named(&salon, "Tartelette citron meringuée");
    let tea = named(&salon, "Thé vert sencha");
    assert_eq!(rounded(tart.cost.whole().euros(), 4), decimal(8441, 4));
    assert_eq!(tart.cost.working_time, Ratio::from(6));
    assert_eq!(rounded(tea.cost.whole().euros(), 4), decimal(1754, 4));
    assert_eq!(tea.cost.working_time, Ratio::from(1));
    assert!(tart.cost.missing.is_empty() && tea.cost.missing.is_empty());
    assert_eq!(
        station
            .products_of(Uuid::nil())
            .await
            .map(|products| products.len()),
        None,
        "a channel the venue does not have"
    );
}

/// AC4: the entremets on Commande is incomplete, its two missing items named with their reasons
/// and the recipe that holds each: the purée without an offer, and the oven of a step the venue
/// does not have.
#[tokio::test]
async fn ac4_the_entremets_on_commande_is_incomplete_with_its_two_missing_items() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;

    let commande = station
        .products_of(channel_id::COMMANDE)
        .await
        .expect("the venue has Commande");

    let entremets = named(&commande, "Entremets framboise pistache");
    let held_by_the_entremets = Some(NamedRecipe {
        id: recipe_id::ENTREMETS.into(),
        name: "Entremets framboise pistache".to_string(),
    });
    assert_eq!(
        entremets.cost.missing,
        [
            MissingItem {
                name: "Purée de framboise".to_string(),
                article: entremets.cost.missing[0].article,
                reason: MissingReason::NoOffer,
                recipe: held_by_the_entremets.clone(),
            },
            MissingItem {
                name: "Four à sole".to_string(),
                article: None,
                reason: MissingReason::NameWithoutAnAppliance { step: 3 },
                recipe: held_by_the_entremets,
            },
        ]
    );
    assert!(
        entremets.cost.missing[0].article.is_some(),
        "the purée is an article"
    );
    let cost = station
        .cost_of(recipe_id::ENTREMETS)
        .await
        .expect("the recipe has a cost");
    assert_eq!(cost.name, "Entremets framboise pistache");
    assert_eq!(cost.missing, entremets.cost.missing);
}

/// AC4: the price of the butter changed, the salon's basket costs more at the next read, nothing of
/// the forecast written again.
#[tokio::test]
async fn ac4_the_price_of_the_butter_changed_the_salons_basket_costs_more_at_the_next_read_nothing_of_the_forecast_stored_again()
 {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let set = example_data();
    let before = the_salon(&station).await;
    let held_before = station.database.held_data().await.expect("held");
    let sales_before = station.forecast.ports().await.unit.list_sales().await;
    let first_year_before = station.result().await.years[0].turnover.clone();

    let butter = (set.offers.iter())
        .find(|offer| offer.article_id == article_id::BEURRE && offer.is_preferred)
        .expect("the butter has a preferred offer");
    let ports = station.purchasing.ports().await;
    let request = AddPurchasePriceRequest {
        offer_id: butter.id.into(),
        date: set.today,
        amount: Amount::of_euros(Ratio::from(90)),
        actor: Actor::Person,
    };
    let added = add_purchase_price(
        AddPurchasePricePorts {
            writes: ports.unit,
            ids: &UuidV7Generator,
            station_time: ports.station_time,
        },
        request,
    )
    .await;
    assert!(matches!(added, Ok(Ok(_))), "{added:?}");

    let after = the_salon(&station).await;
    let tart = |products: &[ProductForTheForecast]| {
        named(products, "Tartelette citron meringuée")
            .cost
            .whole()
            .euros()
            .clone()
    };
    assert!(
        tart(&after).compare(&tart(&before)) == Sign::Positive,
        "the tart costs {} then {}",
        tart(&before),
        tart(&after)
    );
    let held_after = station.database.held_data().await.expect("held");
    let of_the_forecast = |held: &comptoir_sqlite::HeldData| {
        (held.rows.iter())
            .filter(|row| row.table.starts_with("forecast"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(of_the_forecast(&held_after), of_the_forecast(&held_before));
    assert_eq!(
        format!(
            "{:?}",
            station.forecast.ports().await.unit.list_sales().await
        ),
        format!("{sales_before:?}")
    );
    assert_eq!(
        station.result().await.years[0].turnover,
        first_year_before,
        "the prices typed are what the forecast sells at"
    );
}

/// AC4: a sale whose basket takes again the identifier of a line of the salon's fails after its
/// first row, the sale's: nothing of it is kept, neither a row nor an entry.
#[tokio::test]
async fn ac4_a_write_of_the_forecast_that_fails_after_its_first_row_keeps_nothing() {
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let salon = forecast_id::sale(1);
    let line_of_the_salon = match station.forecast.ports().await.unit.list_sales().await {
        Ok(sales) => match sales.iter().find(|sale| Uuid::from(sale.id()) == salon) {
            Some(sale) => match sale.way() {
                SaleWay::VisitorsAndBasket { basket, .. } => basket[0].clone(),
                other => panic!("the salon sells by visitors: {other:?}"),
            },
            None => panic!("the set's salon"),
        },
        Err(e) => panic!("the sales read: {e}"),
    };
    let held_before = station.database.held_data().await.expect("held");

    let failed = composed!(station, |products, _venue, unit| {
        let request = AddSaleRequest {
            id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f51).into(),
            name: "Salon du dimanche exemple".to_string(),
            channel_id: channel_id::SALON_DE_THE.into(),
            way: SaleWay::VisitorsAndBasket {
                visitors_in_winter: Ratio::from(10),
                visitors_in_summer: Ratio::from(12),
                basket: vec![BasketLine {
                    id: line_of_the_salon.id,
                    ..line_of_the_salon.clone()
                }],
            },
            source: comptoir_forecast::AssumptionSource::Estimated,
            note: None,
            last_year: None,
            actor: Actor::Person,
        };
        add_sale(
            AddSalePorts {
                writes: unit,
                products: &products,
            },
            request,
        )
        .await
    });

    assert!(failed.is_err(), "{failed:?}");
    assert_eq!(
        station.database.held_data().await.expect("held"),
        held_before
    );
}

/// A sale of the set added again under identifiers of its own, a name of its own, and lines of its
/// own: forty sales sell on the channels the four do.
fn again(way: &SaleWay, ids: &UuidV7Generator) -> SaleWay {
    match way.clone() {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket: (basket.into_iter())
                .map(|line| BasketLine {
                    id: ids.new_id().into(),
                    ..line
                })
                .collect(),
        },
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets,
        } => SaleWay::ByMarket {
            pieces: (pieces.into_iter())
                .map(|piece| MarketPieces {
                    id: ids.new_id().into(),
                    ..piece
                })
                .collect(),
            placement,
            one_amount,
            markets,
        },
        other => other,
    }
}

/// The sales of the set added again until the forecast holds `count`.
async fn sales_until(station: &ForecastStation, count: usize) {
    let sales = station
        .forecast
        .ports()
        .await
        .unit
        .list_sales()
        .await
        .expect("the sales");
    let ids = UuidV7Generator;
    for at in sales.len()..count {
        let sale = &sales[at % sales.len()];
        let added = composed!(station, |products, _venue, unit| {
            let request = AddSaleRequest {
                id: ids.new_id().into(),
                name: format!("{} {at}", sale.name().value()),
                channel_id: sale.channel_id(),
                way: again(sale.way(), &ids),
                source: sale.source(),
                note: None,
                last_year: None,
                actor: Actor::Person,
            };
            add_sale(
                AddSalePorts {
                    writes: unit,
                    products: &products,
                },
                request,
            )
            .await
        });
        assert!(matches!(added, Ok(Ok(_))), "{added:?}");
    }
}

/// The statements the first year and the cash plan take, each.
async fn statements_reading(station: &ForecastStation) -> [usize; 2] {
    let (_, of_the_result) =
        comptoir_sqlite::testing::statements::counted(async || station.result().await).await;
    let (_, of_the_cash_plan) =
        comptoir_sqlite::testing::statements::counted(async || station.cash_plan().await).await;
    [of_the_result, of_the_cash_plan]
}

/// The statements the four reads of the forecast computed take, each (CPT-27.23).
async fn statements_of_the_commands(station: &ForecastStation) -> [usize; 4] {
    comptoir_lib::forecast_ports!(
        station.purchasing,
        station.recipes,
        station.venue,
        station.forecast,
        |ports| {
            let (summary, of_the_summary) =
                comptoir_sqlite::testing::statements::counted(async || {
                    read_forecast_summary_inner(&ports, None).await
                })
                .await;
            let (year, of_the_year) = comptoir_sqlite::testing::statements::counted(async || {
                read_forecast_year_inner(&ports, None).await
            })
            .await;
            let (cash, of_the_cash) = comptoir_sqlite::testing::statements::counted(async || {
                read_forecast_cash_inner(&ports, None).await
            })
            .await;
            let (years, of_the_years) = comptoir_sqlite::testing::statements::counted(async || {
                read_forecast_three_years_inner(&ports, None).await
            })
            .await;
            assert!(
                summary.is_ok() && year.is_ok() && cash.is_ok() && years.is_ok(),
                "the four read"
            );
            [of_the_summary, of_the_year, of_the_cash, of_the_years]
        }
    )
}

const COUNTING_CHILD: &str = "COMPTOIR_FORECAST_STATEMENTS_CHILD";

/// AC5, the count itself: alone in a child process of this binary, since the statements are
/// counted for the whole process.
#[tokio::test]
#[ignore = "run alone in a child process by ac5_the_first_year_and_the_cash_plan_take_as_many_statements_with_forty_sales_as_with_four"]
async fn counts_the_statements_of_the_first_year_and_the_cash_plan_with_four_sales_then_forty() {
    assert!(
        std::env::var_os(COUNTING_CHILD).is_some(),
        "run by its parent test alone in its process"
    );
    let station = ForecastStation::loaded(WITHOUT_VAT).await;
    let four = statements_reading(&station).await;
    let four_commands = statements_of_the_commands(&station).await;
    sales_until(&station, 40).await;

    let forty = statements_reading(&station).await;
    let forty_commands = statements_of_the_commands(&station).await;

    assert!(four.iter().all(|&asked| asked > 0), "no statement counted");
    assert_eq!(
        forty, four,
        "the statements of the result and the cash plan"
    );
    assert!(
        four_commands.iter().all(|&asked| asked > 0),
        "no statement counted"
    );
    assert_eq!(
        forty_commands, four_commands,
        "the statements of the summary, the year, the cash plan and the three years (CPT-27.23)"
    );
}

#[test]
fn ac5_the_first_year_and_the_cash_plan_take_as_many_statements_with_forty_sales_as_with_four() {
    let binary = std::env::current_exe().expect("the test binary");
    let output = Command::new(binary)
        .args([
            "counts_the_statements_of_the_first_year_and_the_cash_plan_with_four_sales_then_forty",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(COUNTING_CHILD, "1")
        .output()
        .expect("the child process");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        output.status.success() && said.contains("1 passed"),
        "the count in its child process:\n{said}"
    );
}

/// Every row of every table but the record of the migrations, each table's rows as SQLite quotes
/// their values, in order: what a migration must leave as it was.
async fn every_row(database: &comptoir_sqlite::Database) -> BTreeMap<String, Vec<String>> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite\\_%' \
         ESCAPE '\\' AND name <> '_sqlx_migrations' ORDER BY name",
    )
    .fetch_all(database.pool())
    .await
    .expect("the tables");
    let mut rows = BTreeMap::new();
    for table in tables {
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info(?) ORDER BY cid")
                .bind(&table)
                .fetch_all(database.pool())
                .await
                .expect("the columns");
        let quoted: Vec<String> = (columns.iter())
            .map(|column| format!("quote(\"{column}\")"))
            .collect();
        let read = format!(
            "SELECT {} AS row FROM \"{table}\" ORDER BY row",
            quoted.join(" || '|' || ")
        );
        let held: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(read))
            .fetch_all(database.pool())
            .await
            .expect("the rows");
        rows.insert(table, held);
    }
    rows
}

/// AC5: a database of the example data of M5, without a forecast and at the schema before the
/// forecast's (its tables dropped and the migration forgotten, the crate of SQLite being unable to
/// load the example data), keeps every row and every entry as it was once the migration of the
/// forecast is applied, which creates its tables empty.
#[tokio::test]
async fn ac5_the_migration_of_the_forecast_keeps_every_row_and_entry_of_a_database_of_the_example_data_of_m5()
 {
    let temporary = TempDir::new().expect("a temporary folder");
    let data = temporary.path().join("data");
    let without_the_forecast = LoadOptions {
        forecast: false,
        subject_to_vat: true,
    };
    load_example_data_into(
        &data,
        Path::new("/nowhere"),
        &example_data(),
        without_the_forecast,
    )
    .await
    .expect("the set of M5 loaded");
    let database = comptoir_sqlite::Database::open(&data)
        .await
        .expect("the database");
    let of_the_forecast: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'forecast%' \
         ORDER BY name DESC",
    )
    .fetch_all(database.pool())
    .await
    .expect("the tables of the forecast");
    assert!(!of_the_forecast.is_empty(), "the tables of the forecast");
    for table in &of_the_forecast {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TABLE \"{table}\"")))
            .execute(database.pool())
            .await
            .unwrap_or_else(|e| panic!("{table} dropped: {e}"));
    }
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 40")
        .execute(database.pool())
        .await
        .expect("the migration of the forecast forgotten");
    let before = every_row(&database).await;
    assert!(
        before
            .get("change_entry")
            .is_some_and(|entries| !entries.is_empty()),
        "the entries of the set"
    );
    database.close().await;

    let migrated = comptoir_sqlite::Database::open(&data)
        .await
        .expect("the database migrated");

    let mut after = every_row(&migrated).await;
    for table in &of_the_forecast {
        assert_eq!(
            after.remove(table),
            Some(Vec::new()),
            "{table} created empty"
        );
    }
    assert_eq!(after, before);
}
