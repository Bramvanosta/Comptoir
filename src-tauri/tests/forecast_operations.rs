//! The operations of the forecast (CPT-27.21) on the example data of a fictional tea room, its
//! venue made not subject to VAT: what it needs before it starts and its start (AC1), its sales
//! listed with their words (AC2), the inspector of the salon and a change of its visitors (AC3),
//! the deletion of the market undone and a month of the calendar refused (AC4). Each on SQLite as
//! the application composes it, then in memory: the forecast, the products of its channels, the
//! venue and what it needs copied from SQLite into the stores in memory, every answer the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use std::sync::Arc;

use comptoir_example_data::{channel_id, example_data, forecast_id, recipe_id};
use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    ChannelId, DAYS_MESSAGE, FixedChargesOfTheVenue, ProductsForTheForecast, RecipeId, SaleId,
    list_sales, read_forecast,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    ForecastOperationPorts, change_calendar_month_inner, change_forecast_sale_inner,
    delete_forecast_sale_inner, list_forecast_sales_inner, read_calendar_inner,
    read_forecast_inner, read_forecast_sale_inner, start_forecast_inner,
    undo_forecast_deletion_inner,
};
use comptoir_lib::contract::{ErrorDto, sentence_of};
use comptoir_lib::example_data::LoadOptions;
use comptoir_lib::forecast::{ForecastNeedsReading, WhatTheForecastNeeds};
use comptoir_lib::forecast_ports;
use forecast_support::ForecastStation;
use serde_json::{Value, json};
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The set without its forecast, its venue made not subject to VAT.
const NOT_STARTED: LoadOptions = LoadOptions {
    forecast: false,
    subject_to_vat: false,
};

/// Noon of the set's today at the example venue, one hour ahead of UTC.
const NOON: &str = "2026-11-30T11:00:00.000Z";

const SALON: Uuid = forecast_id::sale(1);
const MARCHE: Uuid = forecast_id::sale(2);

fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer
        .map(|value| serde_json::to_value(value).expect("an answer as JSON"))
        .map_err(|error| serde_json::to_value(error).expect("an error as JSON"))
}

fn given<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("what the screen sends")
}

// ---------- in memory ----------

/// What the forecast needs and the names of the channels, as read from SQLite.
struct NeedsInMemory {
    needs: WhatTheForecastNeeds,
    channel_names: Vec<(Uuid, String)>,
}

impl ForecastNeedsReading for NeedsInMemory {
    type Error = InMemoryFailure;

    async fn what_the_forecast_needs(&self) -> Result<WhatTheForecastNeeds, InMemoryFailure> {
        Ok(self.needs.clone())
    }

    async fn channel_names(&self) -> Result<Vec<(Uuid, String)>, InMemoryFailure> {
        Ok(self.channel_names.clone())
    }
}

/// The station of `on_sqlite` in memory: its forecast and its sales, the products of its
/// channels, the cost of each recipe of the set, its fixed charges on the set's today and what
/// the forecast needs, at noon of the set's today.
struct InMemoryStation {
    unit: InMemoryWriteUnit<InMemoryForecast>,
    products: InMemoryProducts,
    venue: InMemoryVenue,
    around: NeedsInMemory,
    station_time: FixedStationTime,
    actor: Actor,
}

type InMemoryPorts<'a> = ForecastOperationPorts<
    'a,
    InMemoryWriteUnit<InMemoryForecast>,
    InMemoryProducts,
    InMemoryVenue,
    NeedsInMemory,
>;

impl InMemoryStation {
    async fn copied_from(on_sqlite: &ForecastStation) -> Self {
        let today = example_data().today;
        let (forecast, sales, products, charges, needs, channel_names) = forecast_ports!(
            on_sqlite.purchasing,
            on_sqlite.recipes,
            on_sqlite.venue,
            on_sqlite.forecast,
            |ports| {
                let forecast = read_forecast(ports.unit).await.expect("the forecast read");
                let sales = list_sales(ports.unit).await.expect("the sales read");
                let mut copied = InMemoryProducts::default();
                for channel in [
                    channel_id::SALON_DE_THE,
                    channel_id::COMMANDE,
                    channel_id::MARCHE,
                    channel_id::EVENEMENT,
                ] {
                    let channel = ChannelId::from(channel);
                    let sold = (ports.products.products_of_channel(channel).await)
                        .expect("the products read")
                        .unwrap_or_default();
                    if let Some(rate) = (ports.products.default_vat_rate_of_channel(channel).await)
                        .expect("the rate read")
                    {
                        copied = copied.taxing(channel, rate);
                    }
                    copied = copied.selling(channel, sold);
                }
                // Each recipe of the set at its cost, those of the channels and the formulas of
                // the gatherings.
                for recipe in example_data().recipes {
                    let cost = (ports
                        .products
                        .cost_of_a_recipe(RecipeId::from(recipe.id))
                        .await)
                        .expect("the cost read");
                    if let Some(cost) = cost {
                        copied = copied.costing(cost);
                    }
                }
                let charges =
                    (ports.venue.fixed_charges_on(today).await).expect("the fixed charges read");
                let needs = (ports.around.what_the_forecast_needs().await).expect("the needs read");
                let names = ports.around.channel_names().await.expect("the names read");
                (forecast, sales, copied, charges, needs, names)
            }
        );
        let store = match forecast {
            Some(forecast) => InMemoryForecast::holding(forecast).with_sales(sales),
            None => InMemoryForecast::default(),
        };
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOON))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let venue = charges
            .into_iter()
            .fold(InMemoryVenue::default(), |venue, charge| {
                venue.charging(&charge.name, vec![(today, charge.per_month)])
            });
        Self {
            unit: store.unit(recorder),
            products,
            venue,
            around: NeedsInMemory {
                needs,
                channel_names,
            },
            station_time: FixedStationTime::at(time(NOON), 1),
            actor: Actor::Person,
        }
    }

    fn ports(&self) -> InMemoryPorts<'_> {
        ForecastOperationPorts {
            unit: &self.unit,
            ids: &UuidV7Generator,
            station_time: &self.station_time,
            actor: &self.actor,
            products: &self.products,
            venue: &self.venue,
            around: &self.around,
        }
    }
}

/// The example data loaded on SQLite as `options` ask, and the same station copied into memory.
async fn the_two_stations(options: LoadOptions) -> (ForecastStation, InMemoryStation) {
    let on_sqlite = ForecastStation::loaded(options).await;
    let in_memory = InMemoryStation::copied_from(&on_sqlite).await;
    (on_sqlite, in_memory)
}

/// `$body` run with `$ports` on SQLite as the application composes them, then in memory: its two
/// answers.
macro_rules! on_both {
    ($on_sqlite:expr, $in_memory:expr, |$ports:ident| $body:expr) => {{
        let on_sqlite = forecast_ports!(
            $on_sqlite.purchasing,
            $on_sqlite.recipes,
            $on_sqlite.venue,
            $on_sqlite.forecast,
            |$ports| $body
        );
        let in_memory = {
            let $ports = $in_memory.ports();
            $body
        };
        (on_sqlite, in_memory)
    }};
}

/// The answer of SQLite, once the answer in memory is found the same.
fn the_same<T: PartialEq + std::fmt::Debug>((on_sqlite, in_memory): (T, T)) -> T {
    assert_eq!(on_sqlite, in_memory, "SQLite and memory answer the same");
    on_sqlite
}

/// Each need as the screen lists it: its title, what it says, ready or not, and its action.
fn needs_of(forecast: &Value) -> Vec<(String, String, bool, Value)> {
    (forecast["needs"].as_array().expect("its needs").iter())
        .map(|need| {
            (
                need["title"].as_str().expect("a title").to_string(),
                need["said"].as_str().expect("what it says").to_string(),
                need["ready"].as_bool().expect("ready or not"),
                need["action"].clone(),
            )
        })
        .collect()
}

/// AC1: the example data without its forecast says it has none yet and what it needs, then
/// `start_forecast` without a month starts it in January 2027.
#[tokio::test]
async fn ac1_the_forecast_not_started_says_what_it_needs_and_starts_in_january_2027() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_inner(&ports).await
    )))
    .expect("the forecast read");
    let started = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let mut started =
            as_json(start_forecast_inner(&ports, None).await).expect("the forecast started");
        // Each store gives the forecast an identifier of its own.
        started["id"] = Value::Null;
        started
    }));

    assert_eq!(before["state"], json!("not_started"));
    assert_eq!(before["title"], json!("Pas encore de pr\u{E9}visionnel"));
    assert_eq!(
        needs_of(&before),
        [
            (
                "Recettes au co\u{FB}t complet".to_string(),
                "14 sur 15".to_string(),
                false,
                json!("Voir la recette incompl\u{E8}te"),
            ),
            (
                "Canaux et prix de vente".to_string(),
                "4 canaux, 20 prix".to_string(),
                true,
                Value::Null,
            ),
            (
                "Charges fixes".to_string(),
                "1\u{202F}035\u{A0}\u{20AC} par mois".to_string(),
                true,
                Value::Null,
            ),
            (
                "Sans TVA".to_string(),
                "franchise en base, dans \u{C9}tablissement".to_string(),
                true,
                Value::Null,
            ),
            (
                "Tes cotisations et ta r\u{E9}mun\u{E9}ration".to_string(),
                "un taux et un montant net \u{E0} donner".to_string(),
                false,
                json!("Les donner"),
            ),
        ]
    );
    assert_eq!(
        (
            &started["state"],
            &started["firstMonth"],
            &started["firstMonthShown"]
        ),
        (&json!("started"), &json!("2027-01"), &json!("janvier 2027"))
    );
}

/// AC1: a forecast started is not started again.
#[tokio::test]
async fn ac1_a_forecast_started_is_refused_a_second_start() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        start_forecast_inner(&ports, None).await
    )));

    assert_eq!(
        refused.expect_err("refused")["kind"],
        json!("forecast_already_started")
    );
}

/// AC2: the four sales of the example data listed with their words and their turnover to the
/// euro, and the toolbar their total over 2027.
#[tokio::test]
async fn ac2_the_sales_of_the_example_data_are_listed_with_their_words_and_their_total() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_sales_inner(&ports).await
    )))
    .expect("the sales listed");

    let rows: Vec<(&str, &str, &str, &str)> = (listed["sales"].as_array().expect("its sales"))
        .iter()
        .map(|sale| {
            let text = |field: &str| sale[field].as_str().expect("a text");
            (
                text("name"),
                text("subtitle"),
                text("tag"),
                text("turnover"),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "Salon de th\u{E9}",
                "12 clients par jour l'hiver, 18 l'\u{E9}t\u{E9}, panier de 7,95\u{A0}\u{20AC}",
                "Fr\u{E9}quentation \u{D7} panier",
                "29\u{202F}908\u{A0}\u{20AC}",
            ),
            (
                "March\u{E9} du samedi",
                "4 par mois, 114 pi\u{E8}ces par march\u{E9}",
                "Par march\u{E9}",
                "15\u{202F}356\u{A0}\u{20AC}",
            ),
            (
                "Brunch du dimanche",
                "Chaque mois, 14 l'hiver, 26 l'\u{E9}t\u{E9}, \u{E0} 25\u{A0}\u{20AC}",
                "Rendez-vous",
                "5\u{202F}350\u{A0}\u{20AC}",
            ),
            (
                "Go\u{FB}ters d'entreprise",
                "4\u{202F}000\u{A0}\u{20AC} sur l'ann\u{E9}e, surtout en juillet",
                "Montant sur l'ann\u{E9}e",
                "4\u{202F}000\u{A0}\u{20AC}",
            ),
        ]
    );
    assert_eq!(
        listed["toolbarSubtitle"],
        json!("54\u{202F}614\u{A0}\u{20AC} pr\u{E9}vus sur 2027")
    );
}

/// AC2: the sales of a forecast not started are refused, there being none.
#[tokio::test]
async fn ac2_the_sales_of_a_forecast_not_started_are_refused() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_sales_inner(&ports).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}

/// AC3: the inspector of the salon, then its winter visitors changed to 14.
#[tokio::test]
async fn ac3_the_inspector_of_the_salon_gives_its_visitors_its_basket_and_its_note_and_14_in_winter_read_31_911_30()
 {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let salon = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, SALON).await
    )))
    .expect("the salon read");
    let basket: Vec<Value> = (salon["way"]["basket"].as_array().expect("its basket").iter())
        .map(|line| json!({ "id": line["id"], "product": line["product"], "quantity": line["quantity"] }))
        .collect();
    let change: Value = json!({
        "way": {
            "kind": "visitors_and_basket",
            "visitorsInWinter": "14",
            "visitorsInSummer": "18",
            "basket": basket,
        },
    });
    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_sale_inner(&ports, SALON, given(change.clone())).await
    )))
    .expect("the salon changed");

    let way = &salon["way"];
    assert_eq!(
        (
            &way["visitorsInWinter"],
            &way["visitorsInSummer"],
            &way["visitorsSaid"]
        ),
        (
            &json!("12"),
            &json!("18"),
            &json!("3\u{202F}762 clients sur les 251 jours ouverts de l'ann\u{E9}e.")
        )
    );
    assert_eq!(
        way["basket"],
        json!([
            {
                "id": forecast_id::basket_line(1),
                "product": { "kind": "recipe", "id": recipe_id::THE_VERT_SENCHA },
                "quantity": "1",
                "line": { "label": "1 Th\u{E9} vert sencha", "detail": "co\u{FB}t 0,18\u{A0}\u{20AC}", "value": "4,50\u{A0}\u{20AC}" },
            },
            {
                "id": forecast_id::basket_line(2),
                "product": { "kind": "recipe", "id": recipe_id::TARTELETTE },
                "quantity": "0,5",
                "line": { "label": "0,5 Tartelette citron meringu\u{E9}e", "detail": "co\u{FB}t 0,42\u{A0}\u{20AC}", "value": "3,45\u{A0}\u{20AC}" },
            },
        ])
    );
    assert_eq!(
        way["total"],
        json!({
            "label": "Panier moyen",
            "detail": "co\u{FB}t 0,60\u{A0}\u{20AC}, 4 min de travail",
            "value": "7,95\u{A0}\u{20AC}",
        })
    );
    assert_eq!(salon["sourceShown"], json!("Sondage"));
    assert!(
        (salon["note"].as_str().expect("its note")).contains("sondage exemple"),
        "the salon keeps its note"
    );
    assert_eq!(salon["turnover"], json!("29\u{202F}907,90\u{A0}\u{20AC}"));
    assert_eq!(
        changed["sale"]["turnover"],
        json!("31\u{202F}911,30\u{A0}\u{20AC}")
    );
    assert_eq!(changed["sale"]["way"]["visitorsInWinter"], json!("14"));
}

/// AC4: the market deleted, then its deletion undone as the banner undoes it: it comes back
/// whole, its inspector as it was and the list its four sales and their total.
#[tokio::test]
async fn ac4_the_market_deleted_then_undone_comes_back_whole() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_sales_inner(&ports).await),
        as_json(read_forecast_sale_inner(&ports, MARCHE).await),
    )));
    let deleted = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        delete_forecast_sale_inner(&ports, MARCHE).await
    )))
    .expect("the market deleted");
    let gone = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, MARCHE).await
    )));
    the_same(on_both!(on_sqlite, in_memory, |ports| {
        undo_forecast_deletion_inner(ports.unit, ports.actor, SaleId::from(MARCHE))
            .await
            .expect("the deletion undone")
    }));
    let after = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_sales_inner(&ports).await),
        as_json(read_forecast_sale_inner(&ports, MARCHE).await),
    )));

    assert_eq!(
        (deleted["sales"].as_array().expect("its sales")).len(),
        3,
        "the list answers the three sales left"
    );
    assert_eq!(gone.expect_err("gone")["kind"], json!("unknown_sale"));
    assert!(before.1.is_ok(), "the market read before");
    assert_eq!(after.1, before.1, "the market comes back whole");
    // Back after the others, as the sales are listed in the order they were added (G-27.21-1).
    let by_name = |listed: &Result<Value, Value>| {
        let listed = listed.as_ref().expect("the sales listed");
        let mut sales = listed["sales"].as_array().expect("its sales").clone();
        sales.sort_by_key(|sale| sale["name"].as_str().expect("a name").to_string());
        (sales, listed["toolbarSubtitle"].clone())
    };
    assert_eq!(by_name(&after.0), by_name(&before.0));
}

/// AC4: a month of the calendar given 32 days is refused on its days with the core's sentence.
#[tokio::test]
async fn ac4_a_month_of_32_days_is_refused_invalid_days_on_days() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_calendar_month_inner(
            &ports,
            "2027-08".to_string(),
            given(json!({ "days": "32", "season": "summer" })),
        )
        .await
    )));
    let calendar = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_calendar_inner(&ports).await
    )))
    .expect("the calendar read");

    assert_eq!(
        refused,
        Err(json!({
            "kind": "invalid_days",
            "message": sentence_of(DAYS_MESSAGE),
            "data": { "field": "days" },
        }))
    );
    assert_eq!(
        (
            &calendar["daysSaid"],
            &calendar["closedSaid"],
            &calendar["months"][7]["daysOpen"]
        ),
        (
            &json!("251 jours"),
            &json!("janvier ferm\u{E9}"),
            &json!("26")
        )
    );
}
