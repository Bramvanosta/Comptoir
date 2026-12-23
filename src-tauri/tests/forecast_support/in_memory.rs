//! The station of `ForecastStation` in memory: its forecast, its sales, its charges, its staff, its
//! investments and its financing,
//! the products of its channels, the cost of each recipe of the set, its fixed charges on the
//! set's today, its target hourly rate on the first day of the forecast, its VAT and what the
//! forecast needs, copied from SQLite into the stores in memory
//! at noon of the set's today; and `on_both!`, which asks an operation of the forecast on SQLite
//! as the application composes it then in memory, so that a test finds both answers the same.
//! Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_example_data::{channel_id, example_data};
use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    ChannelId, FixedChargesOfTheVenue, ProductsForTheForecast, RecipeId,
    TargetHourlyRateOfTheVenue, VenueVat, list_charges, list_financing, list_investments,
    list_sales, list_scenarios, list_staff, read_forecast,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::ForecastOperationPorts;
use comptoir_lib::contract::ErrorDto;
use comptoir_lib::example_data::LoadOptions;
use comptoir_lib::forecast::{ForecastNeedsReading, WhatTheForecastNeeds};
use comptoir_lib::forecast_ports;
use serde_json::Value;
use uuid::Uuid;

use super::ForecastStation;

/// Noon of the set's today at the example venue, one hour ahead of UTC.
pub const NOON: &str = "2026-11-30T11:00:00.000Z";

/// An answer as JSON, its error as JSON too.
pub fn as_json<T: serde::Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    answer
        .map(|value| serde_json::to_value(value).expect("an answer as JSON"))
        .map_err(|error| serde_json::to_value(error).expect("an error as JSON"))
}

/// What the screen sends, read as the command reads it.
pub fn given<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("what the screen sends")
}

/// What the forecast needs and the names of the channels, as read from SQLite.
pub struct NeedsInMemory {
    needs: WhatTheForecastNeeds,
    channel_names: Vec<(Uuid, String)>,
    venue_name: Option<String>,
    venue_mark: comptoir_profitability::VenueMark,
}

impl ForecastNeedsReading for NeedsInMemory {
    type Error = InMemoryFailure;

    async fn what_the_forecast_needs(&self) -> Result<WhatTheForecastNeeds, InMemoryFailure> {
        Ok(self.needs.clone())
    }

    async fn channel_names(&self) -> Result<Vec<(Uuid, String)>, InMemoryFailure> {
        Ok(self.channel_names.clone())
    }

    async fn venue_name(&self) -> Result<Option<String>, InMemoryFailure> {
        Ok(self.venue_name.clone())
    }

    async fn venue_mark(&self) -> Result<comptoir_profitability::VenueMark, InMemoryFailure> {
        Ok(self.venue_mark.clone())
    }
}

/// The station of `ForecastStation` in memory.
pub struct InMemoryStation {
    pub unit: InMemoryWriteUnit<InMemoryForecast>,
    products: InMemoryProducts,
    venue: InMemoryVenue,
    around: NeedsInMemory,
    station_time: FixedStationTime,
    actor: Actor,
}

pub type InMemoryPorts<'a> = ForecastOperationPorts<
    'a,
    InMemoryWriteUnit<InMemoryForecast>,
    InMemoryProducts,
    InMemoryVenue,
    NeedsInMemory,
>;

impl InMemoryStation {
    pub async fn copied_from(on_sqlite: &ForecastStation) -> Self {
        let today = example_data().today;
        let (
            forecast,
            (sales, charges, staff, investments, financing, scenarios),
            products,
            fixed,
            vat,
            needs,
            (channel_names, venue_name, venue_mark),
            target,
        ) = forecast_ports!(
            on_sqlite.purchasing,
            on_sqlite.recipes,
            on_sqlite.venue,
            on_sqlite.forecast,
            |ports| {
                let forecast = read_forecast(ports.unit).await.expect("the forecast read");
                let held = (
                    list_sales(ports.unit).await.expect("the sales read"),
                    list_charges(ports.unit).await.expect("the charges read"),
                    list_staff(ports.unit).await.expect("the staff read"),
                    (list_investments(ports.unit).await).expect("the investments read"),
                    (list_financing(ports.unit).await).expect("the financing read"),
                    (list_scenarios(ports.unit).await).expect("the scenarios read"),
                );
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
                // Each recipe of the set at its cost, those of the channels and the formulas
                // of the gatherings.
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
                let fixed =
                    (ports.venue.fixed_charges_on(today).await).expect("the fixed charges read");
                let vat = (ports.venue.venue_is_subject_to_vat().await).expect("the VAT read");
                let needs = (ports.around.what_the_forecast_needs().await).expect("the needs read");
                let names = ports.around.channel_names().await.expect("the names read");
                let venue_name = ports.around.venue_name().await.expect("the venue read");
                let venue_mark = ports.around.venue_mark().await.expect("the venue read");
                // The target hourly rate on the first day of the forecast, which its result reads.
                let first_day =
                    (forecast.as_ref()).and_then(|forecast| forecast.first_month().first_day());
                let target = match first_day {
                    Some(day) => (ports.venue.target_hourly_rate_on(day).await)
                        .expect("the target hourly rate read")
                        .map(|rate| (day, rate)),
                    None => None,
                };
                (
                    forecast,
                    held,
                    copied,
                    fixed,
                    vat,
                    needs,
                    (names, venue_name, venue_mark),
                    target,
                )
            }
        );
        let store = match forecast {
            Some(forecast) => InMemoryForecast::holding(forecast)
                .with_sales(sales)
                .with_charges(charges)
                .with_staff(staff)
                .with_investments(investments)
                .with_financing(financing)
                .with_scenarios(scenarios),
            None => InMemoryForecast::default(),
        };
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOON))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let venue = fixed
            .into_iter()
            .fold(InMemoryVenue::default(), |venue, charge| {
                venue.charging(&charge.name, vec![(today, charge.per_month)])
            });
        let venue = match target {
            Some((day, rate)) => venue.valuing_an_hour(day, rate),
            None => venue,
        };
        Self {
            unit: store.unit(recorder),
            products,
            venue: if vat { venue.subject_to_vat() } else { venue },
            around: NeedsInMemory {
                needs,
                channel_names,
                venue_name,
                venue_mark,
            },
            station_time: FixedStationTime::at(time(NOON), 1),
            actor: Actor::Person,
        }
    }

    /// The same station, its venue without a logo: the first letter of its name on its colour.
    pub fn without_a_logo(mut self) -> Self {
        let letter = (self.around.venue_name.as_deref())
            .and_then(|name| name.chars().next())
            .map(|first| first.to_uppercase().collect());
        self.around.venue_mark.icon = None;
        self.around.venue_mark.letter = letter;
        self
    }

    pub fn ports(&self) -> InMemoryPorts<'_> {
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
pub async fn the_two_stations(options: LoadOptions) -> (ForecastStation, InMemoryStation) {
    let on_sqlite = ForecastStation::loaded(options).await;
    let in_memory = InMemoryStation::copied_from(&on_sqlite).await;
    (on_sqlite, in_memory)
}

/// `$body` run with `$ports` on SQLite as the application composes them, then in memory: its two
/// answers.
#[allow(unused_macros, reason = "each test file uses a part of the support")]
macro_rules! on_both {
    ($on_sqlite:expr, $in_memory:expr, |$ports:ident| $body:expr) => {{
        let on_sqlite = comptoir_lib::forecast_ports!(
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

#[allow(unused_imports, reason = "each test file uses a part of the support")]
pub(crate) use on_both;

/// The answer of SQLite, once the answer in memory is found the same.
pub fn the_same<T: PartialEq + std::fmt::Debug>((on_sqlite, in_memory): (T, T)) -> T {
    assert_eq!(on_sqlite, in_memory, "SQLite and memory answer the same");
    on_sqlite
}

/// Whether a value is an identifier made by the write, a UUID v7, not one of the set's.
fn made_by_the_write(value: &Value) -> bool {
    (value.as_str())
        .and_then(|text| Uuid::parse_str(text).ok())
        .is_some_and(|id| id.get_version_num() == 7)
}

/// `in_memory` with each identifier it made read as the one SQLite made at the same place.
fn with_the_ids_of(on_sqlite: &Value, in_memory: &mut Value) {
    match (on_sqlite, in_memory) {
        (Value::Array(sqlite), Value::Array(memory)) => {
            for (sqlite, memory) in sqlite.iter().zip(memory.iter_mut()) {
                with_the_ids_of(sqlite, memory);
            }
        }
        (Value::Object(sqlite), Value::Object(memory)) => {
            for (key, memory) in memory.iter_mut() {
                if let Some(sqlite) = sqlite.get(key) {
                    with_the_ids_of(sqlite, memory);
                }
            }
        }
        (sqlite, memory) if made_by_the_write(sqlite) && made_by_the_write(memory) => {
            *memory = sqlite.clone();
        }
        _ => {}
    }
}

/// The answer of SQLite, once the answer in memory is found the same but for the identifiers each
/// made for what a write added.
pub fn the_same_but_the_ids_made(
    (on_sqlite, mut in_memory): (Result<Value, Value>, Result<Value, Value>),
) -> Result<Value, Value> {
    if let (Ok(sqlite), Ok(memory)) = (&on_sqlite, &mut in_memory) {
        with_the_ids_of(sqlite, memory);
    }
    assert_eq!(on_sqlite, in_memory, "SQLite and memory answer the same");
    on_sqlite
}
