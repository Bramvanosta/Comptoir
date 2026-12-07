//! Today at the venue, read in the time zone the database keeps for it, by the application's
//! composition and by the MCP server's on one database, each with its own connections as the two
//! processes have: the venue moved to another zone is read at the next operation of either,
//! without a restart (CPT-12.5 AC4). The example data are loaded, and a purchase price of one of
//! its offers dated 2 December 2026 is added at 01:00 that day in Paris.

mod mcp_support;

use std::sync::{Arc, Mutex, PoisonError};

use chrono::{DateTime, Utc};
use comptoir_example_data::{example_data, offer_id};
use comptoir_journal::Actor;
use comptoir_journal::{ChangeRecorder, StationId};
use comptoir_kernel::{Clock, TimeZone};
use comptoir_lib::adapters::{UuidV7Generator, VenueTime};
use comptoir_lib::commands::{add_purchase_price_inner, list_purchase_prices_of_offer_inner};
use comptoir_lib::contract::PurchasePriceAddition;
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::shells::mcp::{self, ComptoirMcp, opening};
use comptoir_lib::startup::{self, Exit, OpenedData, Refusal, RefusalDialog};
use comptoir_profitability::{ChangeVenuePorts, ChangeVenueRequest, VenueChange, change_the_venue};
use comptoir_sqlite::{Database, SqliteWriteUnit};
use mcp_support::{AT_MOST, CLIENT_NAME, Client, answered, client_declaring, within};
use rmcp::service::ServiceExt;
use serde_json::json;
use tempfile::TempDir;

/// A clock a test sets, shared by both compositions.
struct SetClock(Mutex<DateTime<Utc>>);

impl SetClock {
    fn at(instant: &str) -> Arc<Self> {
        Arc::new(Self(Mutex::new(utc(instant))))
    }

    fn set(&self, instant: &str) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = utc(instant);
    }
}

impl Clock for SetClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn utc(instant: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(instant)
        .expect("an example instant")
        .to_utc()
}

/// No refusal is expected at the opening.
struct NoRefusal;

impl RefusalDialog for NoRefusal {
    fn show(&self, refusal: &Refusal, _: Box<dyn FnOnce() + Send>) {
        panic!("the data did not open: {}", refusal.reason);
    }
}

impl Exit for NoRefusal {
    fn exit(&self, code: i32) {
        panic!("the exit was asked: {code}");
    }
}

/// The prices of the flour's offer as the application reads them: its today, and the day of its
/// current price.
async fn read_by_the_application(purchasing: &Purchasing) -> (String, Option<String>) {
    let listed = list_purchase_prices_of_offer_inner(&purchasing.ports().await, offer_id::FARINE)
        .await
        .expect("the prices");
    let current = listed.current_price_id.as_ref().map(|id| {
        listed
            .prices
            .iter()
            .find(|price| &price.id == id)
            .expect("the current price is listed")
            .date
            .clone()
    });
    (listed.today, current)
}

/// The same, as the MCP server answers them.
async fn read_by_the_server(client: &Client) -> (String, Option<String>) {
    let listed = answered(
        client,
        "list_purchase_prices_of_offer",
        json!({ "offerId": offer_id::FARINE.to_string() }),
    )
    .await;
    let current = listed["currentPriceId"].as_str().map(|id| {
        listed["prices"]
            .as_array()
            .expect("the prices")
            .iter()
            .find(|price| price["id"] == id)
            .expect("the current price is listed")["date"]
            .as_str()
            .expect("a date")
            .to_string()
    });
    (
        listed["today"].as_str().expect("today").to_string(),
        current,
    )
}

/// Moves the venue to `zone`, through its use case, as the person at the station.
async fn venue_moved_to(database: &Database, station: StationId, zone: &str) {
    let recorder = ChangeRecorder::new(
        Arc::new(comptoir_lib::adapters::SystemClock),
        Arc::new(UuidV7Generator),
        station,
    );
    let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
    change_the_venue(
        ChangeVenuePorts { writes: &unit },
        ChangeVenueRequest {
            change: VenueChange {
                time_zone: Some(zone.to_string()),
                ..VenueChange::default()
            },
            actor: Actor::Person,
        },
    )
    .await
    .expect("the change is written")
    .expect("the zone is accepted");
}

#[tokio::test]
async fn ac4_the_venue_moved_from_paris_to_montreal_makes_today_the_first_and_the_price_of_the_second_wait_in_the_application_and_the_mcp_server_without_a_restart()
 {
    let folder = TempDir::new().expect("a data folder");
    let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
    let OpenedData { database, station } =
        startup::open_data_in(folder.path(), &paris, &NoRefusal, NoRefusal)
            .await
            .expect("the data open");
    load_example_data(&database, station, &example_data())
        .await
        .expect("the example data load");

    // 01:00 on 2 December 2026 in Paris; still 19:00 on 1 December in Montreal.
    let clock = SetClock::at("2026-12-02T00:00:00Z");
    let application = Purchasing::of_the_person_at_the_station(
        &database,
        station,
        clock.clone(),
        Arc::new(UuidV7Generator),
        Arc::new(VenueTime::of(&database, clock.clone()).await),
    );
    let (server_database, server_station) = opening::open_current(folder.path())
        .await
        .expect("the server opens the database");
    assert_eq!(server_station, station);
    let server = ComptoirMcp::on_the_clock(server_database, station, clock.clone());
    let (client_end, server_end) = tokio::io::duplex(64 * 1024);
    let watch = mcp::Watch {
        every: AT_MOST,
        grace: AT_MOST,
    };
    let served = tokio::spawn(mcp::serve(server, server_end, watch));
    let client = within(
        "the client initializes",
        client_declaring(CLIENT_NAME).serve(client_end),
    )
    .await
    .expect("the client initializes");

    add_purchase_price_inner(
        &application.ports().await,
        offer_id::FARINE,
        PurchasePriceAddition {
            date: "2026-12-02".to_string(),
            amount: "24,00".to_string(),
        },
    )
    .await
    .expect("the price dated 2 December is added");
    let in_paris = ("2026-12-02".to_string(), Some("2026-12-02".to_string()));
    assert_eq!(read_by_the_application(&application).await, in_paris);
    assert_eq!(read_by_the_server(&client).await, in_paris);

    venue_moved_to(&database, station, "America/Montreal").await;

    // The price of 3 November is the current one until the price of 2 December's day comes.
    let in_montreal = ("2026-12-01".to_string(), Some("2026-11-03".to_string()));
    assert_eq!(read_by_the_application(&application).await, in_montreal);
    assert_eq!(read_by_the_server(&client).await, in_montreal);
    clock.set("2026-12-02T04:59:59Z");
    assert_eq!(read_by_the_application(&application).await, in_montreal);
    assert_eq!(read_by_the_server(&client).await, in_montreal);
    // Midnight in Montreal, UTC-5 in December.
    clock.set("2026-12-02T05:00:00Z");
    assert_eq!(read_by_the_application(&application).await, in_paris);
    assert_eq!(read_by_the_server(&client).await, in_paris);

    client.cancel().await.expect("the client closes");
    served
        .await
        .expect("the session runs")
        .expect("the session ends");
    database.close().await;
}
