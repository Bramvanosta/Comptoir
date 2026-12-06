//! The screen Appareils read on SQLite (`read_appliances_page_inner`, CPT-11.10 AC5), composed as
//! the application composes it: the steps of every recipe that use an appliance, the appliances
//! and the price of the kWh, in as many statements with ten recipes as with a hundred. The
//! statements are counted by `comptoir_sqlite::testing::statements`, the count alone in a child
//! process of this binary. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::process::Command;

use comptoir_journal::testing::contract::time;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::commands::{read_appliances_page_inner, set_kwh_price_inner};
use comptoir_lib::contract::AppliancesOnTheirPage;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use serde_json::json;
use support::{FIRST_OF_DECEMBER, RecipesAndVenueOnSqlite, arguments};
use uuid::Uuid;

const COUNTING_CHILD: &str = "COMPTOIR_APPLIANCES_PAGE_STATEMENTS_CHILD";

/// The recipes of the numbers given, each with a step using the oven of the venue and a step
/// naming "Four à sole exemple", which no appliance is.
async fn recipes_with_their_appliances(
    station: &RecipesAndVenueOnSqlite,
    numbers: std::ops::Range<i64>,
    oven: Uuid,
) {
    for number in numbers {
        let id = station
            .recipe(&format!("Recette exemple appareil {number}"))
            .await;
        station
            .step(
                id,
                json!({ "text": "Cuire.", "applianceId": oven, "applianceTime": 25 + number }),
            )
            .await;
        station
            .step(
                id,
                json!({
                    "text": "Dorer.",
                    "appliance": "Four \u{E0} sole exemple",
                    "applianceTime": 15,
                }),
            )
            .await;
    }
}

/// The statements asked while the screen Appareils is read, after a first read; and the screen.
async fn statements_reading(station: &RecipesAndVenueOnSqlite) -> (usize, AppliancesOnTheirPage) {
    let recipes = station.recipes.ports();
    let venue = station.venue().await;
    let station_time = FixedStationTime::at(time(FIRST_OF_DECEMBER), 1);
    let costs = CostsPorts {
        purchasing: &(),
        station_time: &station_time,
        recipes: recipes.unit,
        ingredient_reading: &recipes.ingredient_reading,
        appliances: recipes.appliances.reading(),
    };
    let ports = FullCostsPorts::of(costs, &venue);
    let read = async || {
        read_appliances_page_inner(&ports)
            .await
            .unwrap_or_else(|refusal| panic!("the screen Appareils: {refusal:?}"))
    };
    read().await;
    let (page, asked) = comptoir_sqlite::testing::statements::counted(read).await;
    (asked, page)
}

/// CPT-11.10 AC5, the count itself: alone in a child process of this binary, since the statements
/// are counted for the whole process.
#[tokio::test]
#[ignore = "run alone in a child process by cpt_11_10_ac5_the_screen_appareils_is_read_in_as_many_statements_with_ten_recipes_as_with_a_hundred"]
async fn counts_the_statements_of_the_screen_appareils_with_ten_recipes_then_a_hundred() {
    assert!(
        std::env::var_os(COUNTING_CHILD).is_some(),
        "run by its parent test alone in its process"
    );
    let station = RecipesAndVenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let oven = station
        .appliance("Four ventil\u{E9} exemple", "6 kW", "60 %")
        .await;
    station
        .appliance("Batteur exemple", "0,8 kW", "100 %")
        .await;
    set_kwh_price_inner(
        &station.venue().await,
        arguments(json!({ "date": "1er ao\u{FB}t 2026", "amount": "0,25" })),
    )
    .await
    .expect("the price");
    recipes_with_their_appliances(&station, 0..10, oven).await;

    let (with_ten, of_ten) = statements_reading(&station).await;
    recipes_with_their_appliances(&station, 10..100, oven).await;
    let (with_a_hundred, of_a_hundred) = statements_reading(&station).await;

    let steps_named = |page: &AppliancesOnTheirPage| {
        page.names_without_an_appliance
            .iter()
            .map(|name| name.steps.len())
            .sum::<usize>()
    };
    assert_eq!(
        (steps_named(&of_ten), steps_named(&of_a_hundred)),
        (10, 100),
        "the steps of a name without an appliance"
    );
    assert_eq!(
        (
            of_ten.appliances[1].uses_shown.as_str(),
            of_a_hundred.appliances[1].uses_shown.as_str()
        ),
        ("Sert dans 10 recettes", "Sert dans 100 recettes")
    );
    assert!(of_a_hundred.example_step.is_some(), "the computation");
    assert!(with_ten > 0, "no statement was counted");
    assert_eq!(with_a_hundred, with_ten, "the statements asked");
}

#[test]
fn cpt_11_10_ac5_the_screen_appareils_is_read_in_as_many_statements_with_ten_recipes_as_with_a_hundred()
 {
    let binary = std::env::current_exe().expect("the test binary");
    let output = Command::new(binary)
        .args([
            "counts_the_statements_of_the_screen_appareils_with_ten_recipes_then_a_hundred",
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
