//! The journeys' shell, for the journeys alone (feature `journeys`, binary `comptoir-journeys`):
//! the built interface and `POST /invoke/{command}` over HTTP on the loopback, each command calling
//! the same `*_inner` operation as the Tauri command of its name, on the SQLite of a data folder it
//! is given. The journeys run in a browser, where the interface's journeys runtime sends each call
//! of `invoke` here (`apps/web/src/runtime/journeys-runtime.ts`), so they cross a process boundary
//! into the real core and its database; only Tauri's IPC is left to the commands' own tests.
//! Tauri's WebDriver does not reach a macOS application, hence this shell, after Ranch's
//! `ranch-server`. Never shipped: no build of the release turns the feature on.

mod assistant;
mod dispatch;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path as Segment, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use comptoir_journal::StationId;
use comptoir_kernel::{CalendarDay, Clock, StationTime};
use comptoir_sqlite::{Database, SqliteReadingLedger};
use tower_http::services::{ServeDir, ServeFile};

use crate::adapters::{SystemClock, UuidV7Generator};
use crate::commands::{ChosenInvoiceFiles, PhotoReader, ReadingsOfTheStation};
use crate::forecast::ForecastOfTheStation;
use crate::invoice_reading::{InvoiceReadings, NETWORK_WAIT_INTERVAL};
use crate::journal::Journal;
use crate::printing::WrittenDocuments;
use crate::purchasing::Purchasing;
use crate::recipes::Recipes;
use crate::updates::UpdatesInBackground;
use crate::venue::VenueSettings;

pub use crate::adapters::{DayWithoutNoon, ShellTime};
pub use assistant::{
    JourneysInvoiceReading, JourneysKeyCheck, JourneysKeyStore, JourneysOpening, JourneysPages,
    JourneysPreparation, JourneysSheetReading, NO_NETWORK_MARK, NOT_A_RECIPE_MARK,
    NOT_AN_INVOICE_MARK, REFUSED_KEY_MARK, the_cake_of_the_mockup, the_invoice_ex_2041,
};
pub use dispatch::{
    ARGUMENTS, EXPORTS_FOLDER, Failure, JOURNEYS_PRINTER, PRINTS_FOLDER, SERVED, dispatch, key_of,
    print_file_name,
};

/// What the operations of the shell are given: the database of its data folder, Purchasing,
/// Recipes, the venue with its settings, the forecast and the journal composed on it as the application composes them, and the time, the system's or that of
/// the day it was started with.
pub struct Shell {
    pub database: Database,
    pub purchasing: Purchasing,
    pub recipes: Recipes,
    pub venue: VenueSettings,
    pub forecast: ForecastOfTheStation,
    pub journal: Journal,
    pub clock: Arc<dyn Clock>,
    pub station_time: Arc<dyn StationTime>,
    /// The key of the assistant, kept in memory: a journey never touches the Keychain.
    pub keys: JourneysKeyStore,
    /// The check of a key, without the provider.
    pub key_check: JourneysKeyCheck,
    /// The reading of a photo, without `sips` nor the provider.
    pub photos: PhotoReader<JourneysPreparation, JourneysSheetReading>,
    /// The readings of the invoices, without the provider: every file read as EX-2041.
    pub invoices: InvoiceReadings<JourneysInvoiceReading>,
    /// The files chosen in the open panel, which a journey never opens: none.
    pub chosen_invoice_files: ChosenInvoiceFiles,
    /// The updates of the application, which a journey never checks: no feed is read.
    pub updates: UpdatesInBackground,
    /// The readings by AI kept in its database, which its reading of a photo, without the
    /// provider, never adds to.
    pub readings: ReadingsOfTheStation<SqliteReadingLedger>,
    /// The documents the core wrote, held until printed or saved, as the application holds them.
    pub documents: WrittenDocuments,
}

impl Shell {
    /// The shell on `database`, of `station`, at the system's time or, given a day, at noon of that
    /// day at the venue: its clock and today at the venue both answer it (see `ShellTime`).
    pub async fn new(
        database: Database,
        station: StationId,
        day: Option<CalendarDay>,
    ) -> Result<Self, DayWithoutNoon> {
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(day, SystemClock, &database).await?;
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
        );
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let forecast = ForecastOfTheStation::of_the_person_at_the_station(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
        );
        let journal = Journal::on(&database, station, Arc::clone(&station_time));
        let readings = ReadingsOfTheStation {
            ledger: SqliteReadingLedger::on(&database),
            clock: Arc::clone(&clock),
            station_time: Arc::clone(&station_time),
        };
        // As the application starts them: those still to read read again now, those waiting for
        // the network every minute.
        let invoices = InvoiceReadings::on(
            &database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
            JourneysInvoiceReading,
        );
        let started = invoices.clone();
        tokio::spawn(async move {
            if let Err(error) = started.read_again_at_start().await {
                eprintln!("comptoir: the invoices to read were not read again: {error}");
            }
            started.wait_for_the_network(NETWORK_WAIT_INTERVAL).await;
        });
        Ok(Self {
            database,
            purchasing,
            recipes,
            venue,
            forecast,
            journal,
            clock,
            station_time,
            keys: JourneysKeyStore::default(),
            key_check: JourneysKeyCheck,
            photos: PhotoReader::new(JourneysPreparation, JourneysSheetReading),
            invoices,
            chosen_invoice_files: ChosenInvoiceFiles::default(),
            updates: UpdatesInBackground::new(
                semver::Version::parse(env!("CARGO_PKG_VERSION"))
                    .unwrap_or_else(|_| semver::Version::new(0, 0, 0)),
            ),
            readings,
            documents: WrittenDocuments::new(Arc::new(UuidV7Generator)),
        })
    }
}

/// The routes of the shell listening at `address`: `POST /invoke/{command}`, and every other path
/// the built interface of `web`, its page for a path that is no file, so that a screen opens at
/// its own address. A request is answered only when it names the shell's own address (see
/// `Loopback`).
pub fn router(shell: Arc<Shell>, web: &Path, address: SocketAddr) -> Router {
    let page = ServeFile::new(web.join("index.html"));
    Router::new()
        .route("/invoke/{command}", post(invoke))
        .fallback_service(ServeDir::new(web).fallback(page))
        .layer(middleware::from_fn_with_state(
            Arc::new(Loopback::of(address)),
            only_from_the_loopback,
        ))
        .with_state(shell)
}

/// The names of the shell's own address, which a page it served sends: `127.0.0.1:<port>` and
/// `localhost:<port>`, as a `Host`, and with `http://` as an `Origin`.
struct Loopback {
    hosts: [String; 2],
    origins: [String; 2],
}

impl Loopback {
    fn of(address: SocketAddr) -> Self {
        let port = address.port();
        let hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
        let origins = hosts.clone().map(|host| format!("http://{host}"));
        Self { hosts, origins }
    }
}

/// Refuses, with a `403`, a request whose `Host` is not the shell's own address (a page of another
/// site that a name resolved to the loopback), or whose `Origin` is another site's (a page of
/// another site that posts to the shell); and, with a `415`, a call of `invoke` that is not JSON, the
/// one kind of request a page of another site could send without asking first.
async fn only_from_the_loopback(
    State(loopback): State<Arc<Loopback>>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    let named = |name, allowed: &[String]| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| allowed.iter().any(|one| one == value))
    };
    if !named(header::HOST, &loopback.hosts) {
        return (StatusCode::FORBIDDEN, "not the address of the shell").into_response();
    }
    if headers.contains_key(header::ORIGIN) && !named(header::ORIGIN, &loopback.origins) {
        return (StatusCode::FORBIDDEN, "another origin than the shell's").into_response();
    }
    if request.uri().path().starts_with("/invoke/") && !is_json(headers) {
        return (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "a command is called with JSON",
        )
            .into_response();
    }
    next.run(request).await
}

/// Whether a request says its body is JSON: `application/json`, with or without parameters.
fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
}

/// A call of `invoke`: the body is the object of the arguments the interface gave it, as Tauri
/// receives it (none for a command without arguments). The answer of the operation is the body
/// of a `200`; its error, the `ErrorDto` the command answers, the body of a `422`, as JSON both.
/// A call Tauri would refuse before any command runs (a command it does not have, arguments it
/// cannot read) answers a bare text, as Tauri's IPC rejects with one.
async fn invoke(
    State(shell): State<Arc<Shell>>,
    Segment(command): Segment<String>,
    body: Bytes,
) -> Response {
    let arguments = if body.is_empty() {
        serde_json::Value::Object(serde_json::Map::new())
    } else {
        match serde_json::from_slice(&body) {
            Ok(arguments) => arguments,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("invalid args of the command {command}: {e}"),
                )
                    .into_response();
            }
        }
    };
    match dispatch(&shell, &command, arguments).await {
        Ok(answer) => axum::Json(answer).into_response(),
        Err(Failure::Answered(error)) => {
            (StatusCode::UNPROCESSABLE_ENTITY, axum::Json(error)).into_response()
        }
        Err(Failure::UnknownCommand(command)) => (
            StatusCode::NOT_FOUND,
            format!("command {command} not found"),
        )
            .into_response(),
        Err(Failure::Unreadable(why)) => (StatusCode::BAD_REQUEST, why).into_response(),
    }
}
