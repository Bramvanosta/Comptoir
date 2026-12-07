//! The screen Appareils as the core writes it (`read_appliances_page_inner`, CPT-11.10 AC4), on
//! the example data of M2 in memory, composed as the application composes it, read on the set's
//! today: its subtitle, the name without an appliance with its step, each appliance with its
//! power, its utilisation and the recipes that use it, the price of the kWh with its day, and the
//! computation of the step of the venue whose energy is highest.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_lib::commands::read_appliances_page_inner;
use comptoir_profitability::testing::{InMemoryKwhPrices, InMemoryVenueSettings};
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{StationOfM2, id_of_example, the_example_of_m2, venue_of_the_set};
use serde_json::{Value, json};

/// What separates a number from its unit, a space that never breaks.
const NBSP: &str = "\u{A0}";

/// The screen Appareils of a station, as the wire carries it.
async fn the_page(station: &StationOfM2) -> Value {
    let read = read_appliances_page_inner(&station.ports())
        .await
        .unwrap_or_else(|refusal| panic!("the screen Appareils: {refusal:?}"));
    serde_json::to_value(read).expect("the screen as JSON")
}

/// An appliance as the screen shows it, without its identifier: its name, its power and its
/// utilisation, and the recipes that use it said.
fn appliance(name: &str, power: &str, utilisation: &str, uses: &str) -> Value {
    json!({
        "name": name,
        "power": format!("{power}{NBSP}kW"),
        "powerValue": power,
        "utilisation": format!("{utilisation}{NBSP}%"),
        "utilisationValue": utilisation,
        "uses": uses,
        "drawn": utilisation,
    })
}

/// The appliances of the screen, each without its identifier.
fn appliances_of(page: &Value) -> Vec<Value> {
    page["appliances"]
        .as_array()
        .expect("the appliances")
        .iter()
        .map(|shown| {
            let mut appliance = shown["appliance"].clone();
            appliance
                .as_object_mut()
                .expect("an appliance")
                .remove("id");
            appliance["uses"] = shown["usesShown"].clone();
            appliance["drawn"] = shown["utilisationDrawn"].clone();
            appliance
        })
        .collect()
}

/// CPT-11.10 AC4: the screen Appareils of the example data, every figure and sentence written.
#[tokio::test]
async fn cpt_11_10_ac4_the_screen_appareils_of_the_example_data_is_written_by_the_core() {
    let station = the_example_of_m2();

    let page = the_page(&station).await;

    assert_eq!(
        page["subtitle"],
        json!("5 appareils dont l'\u{E9}nergie se compte \u{E0} l'\u{E9}tape")
    );
    assert_eq!(page["dayShown"], json!("30 nov. 2026"));
    assert_eq!(page["namesCountShown"], json!("1"));
    let entremets = id_of_example("Entremets framboise pistache");
    let names = &page["namesWithoutAnAppliance"];
    assert_eq!(
        (
            names[0]["name"].clone(),
            names[0]["nameShown"].clone(),
            names[0]["steps"][0]["recipeId"].clone(),
            names[0]["steps"][0]["said"].clone(),
        ),
        (
            json!("Four \u{E0} sole"),
            json!("\u{AB}\u{202F}Four \u{E0} sole\u{202F}\u{BB}"),
            json!(entremets.to_string()),
            json!("\u{C9}tape 3 de Entremets framboise pistache, 35 min"),
        )
    );
    assert_eq!(names.as_array().map(Vec::len), Some(1));
    assert_eq!(
        appliances_of(&page),
        vec![
            appliance(
                "Batteur m\u{E9}langeur",
                "0,8",
                "100",
                "Sert dans 1 recette"
            ),
            appliance("Bouilloire", "2", "100", "Sert dans 1 recette"),
            appliance(
                "Cellule de refroidissement",
                "1,2",
                "100",
                "Ne sert dans aucune recette"
            ),
            appliance("Four ventil\u{E9}", "6", "60", "Sert dans 5 recettes"),
            appliance(
                "Plaque \u{E0} induction",
                "3,5",
                "100",
                "Sert dans 5 recettes"
            ),
        ]
    );
    assert_eq!(
        page["kwhPrice"],
        json!({ "amount": format!("0,25{NBSP}\u{20AC}"), "held": "depuis le 1er ao\u{FB}t 2026" })
    );
    assert_eq!(
        page["exampleStep"],
        json!(format!(
            "\u{C9}tape 2 de Flan vanille : 6{NBSP}kW \u{D7} 50 min \u{D7} 60{NBSP}% \u{D7} \
             0,25{NBSP}\u{20AC} = 0,75{NBSP}\u{20AC} pour la fourn\u{E9}e"
        ))
    );
}

/// CPT-11.10 AC4: without a price of the kWh, the screen answers none and no computation, its
/// appliances as they are.
#[tokio::test]
async fn cpt_11_10_ac4_without_a_price_of_the_kwh_the_screen_answers_neither_price_nor_computation()
{
    let today = comptoir_example_data::example_data().today.to_string();
    let venue = InMemoryVenueSettings {
        kwh_prices: InMemoryKwhPrices::default(),
        ..venue_of_the_set()
    };
    let without = StationOfM2::of(the_example_set_with_its_steps().on(&today), venue, &today);

    let page = the_page(&without).await;
    let priced = the_page(&the_example_of_m2()).await;

    assert_eq!(
        (page["kwhPrice"].clone(), page["exampleStep"].clone()),
        (Value::Null, Value::Null)
    );
    assert_eq!(page["appliances"], priced["appliances"]);
}
