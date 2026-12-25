//! What the tests of the MCP server share: its real binary started on a throwaway data folder, the
//! database of that folder at a schema they choose, and rmcp's client.

#![allow(dead_code)]

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use comptoir_journal::StationId;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::shells::mcp::{self, ComptoirMcp, Ended, Watch, opening};
use comptoir_lib::startup::DATA_FOLDER_VARIABLE;
use comptoir_sqlite::{DATABASE_FILE, Database, MIGRATIONS};
use rmcp::RoleClient;
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ClientCapabilities, ClientConfig, ContentBlock,
    Implementation,
};
use rmcp::service::{RunningService, ServiceExt};
use rmcp::transport::TokioChildProcess;
use serde_json::Value;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};
use tokio::io::AsyncReadExt;
use tokio::process::{ChildStderr, Command};

/// A migration version far above any the application will ship: the mark of a newer version.
pub const NEWER_SCHEMA: i64 = 99_999_999_999_999;

/// The name a client declares in the tests, an example.
pub const CLIENT_NAME: &str = "Assistant exemple";

/// The tools of Recipes and of the material cost, by name.
pub const RECIPES_TOOLS: [&str; 15] = [
    "add_component",
    "add_step",
    "change_category",
    "change_component",
    "change_recipe",
    "change_step",
    "create_category",
    "create_recipe",
    "duplicate_recipe",
    "list_categories",
    "list_recipes",
    "move_category",
    "move_step",
    "read_recipe",
    "read_recipe_label",
];

/// The reading tools of M2, by name.
pub const PROFITABILITY_READING_TOOLS: [&str; 6] = [
    "list_channels",
    "read_appliances",
    "read_fixed_charges",
    "read_full_cost",
    "read_products_of_channel",
    "read_venue",
];

/// The writing tools of M2, by name, with whether each changes an existing object (CPT-14.11), the
/// corrections of a dated value and the renamings among them (CPT-16.15).
pub const PROFITABILITY_WRITING_TOOLS: [(&str, bool); 22] = [
    ("add_fixed_charge_amount", false),
    ("add_packaging", false),
    ("change_appliance", true),
    ("change_channel", true),
    ("change_packaging_quantity", true),
    ("change_product_vat_rate", true),
    ("change_selling_price", true),
    ("change_venue", true),
    ("correct_fixed_charge_amount", true),
    ("correct_kwh_price", true),
    ("correct_production_hours", true),
    ("correct_target_hourly_rate", true),
    ("create_appliance", false),
    ("create_channel", false),
    ("create_fixed_charge", false),
    ("link_name_to_appliance", true),
    ("rename_appliance", true),
    ("rename_fixed_charge", true),
    ("sell_product", false),
    ("set_kwh_price", false),
    ("set_production_hours", false),
    ("set_target_hourly_rate", false),
];

/// The tools of the deletions and the removals, by name: each asks a request to validate
/// (CPT-16.3).
pub const DELETION_TOOLS: [&str; 17] = [
    "delete_appliance",
    "delete_article",
    "delete_channel",
    "delete_fixed_charge",
    "delete_offer",
    "delete_recipe",
    "delete_supplier",
    "delete_variant",
    "remove_component",
    "remove_fixed_charge_amount",
    "remove_kwh_price",
    "remove_packaging",
    "remove_production_hours",
    "remove_purchase_price",
    "remove_step",
    "remove_target_hourly_rate",
    "stop_selling",
];

/// The tools that write many objects in one call, each as one request to validate (CPT-16.12).
pub const IN_ONE_CALL_TOOLS: [&str; 2] = ["add_supplier_prices", "create_whole_recipe"];

/// The reading tools of M3, each with the topic of the guide that names it (CPT-16.5).
pub const M3_READING_TOOLS: [(&str, &str); 6] = [
    ("list_changes", "conventions"),
    ("list_requests", "conventions"),
    ("read_supplier_report", "purchasing"),
    ("read_purchases_of_supplier", "purchasing"),
    ("compare_offers_of_article", "purchasing"),
    ("read_last_price_change_of_article", "purchasing"),
];

/// The reading tools of the invoices and the spending, each named in the topic `purchasing`
/// (CPT-29.10).
pub const M5_READING_TOOLS: [&str; 3] = ["list_invoices", "read_invoice", "read_spending"];

/// The reading tools of the forecast, each named in the topic `forecast` (CPT-27.17).
pub const FORECAST_READING_TOOLS: [&str; 18] = [
    "read_forecast",
    "read_calendar",
    "list_forecast_sales",
    "read_forecast_sale",
    "list_forecast_charges",
    "read_forecast_charge",
    "read_staff_member",
    "list_investments",
    "read_investment",
    "read_financing",
    "read_loan",
    "read_forecast_summary",
    "read_forecast_year",
    "read_forecast_cash",
    "read_forecast_three_years",
    "list_scenarios",
    "read_scenario",
    "read_sensitivity",
];

/// The deletions and the removals of the forecast, each asked as a request and named in the topic
/// `forecast` (CPT-27.34).
pub const FORECAST_DELETION_TOOLS: [&str; 9] = [
    "delete_forecast_sale",
    "delete_forecast_charge",
    "remove_charge_change",
    "delete_staff_member",
    "delete_investment",
    "delete_loan",
    "delete_aid",
    "delete_scenario",
    "remove_scenario_change",
];

/// The writing tools of the forecast, each with whether it changes an existing object
/// (`destructiveHint`), each named in the topic `forecast` (CPT-27.34).
pub const FORECAST_WRITING_TOOLS: [(&str, bool); 22] = [
    ("start_forecast", false),
    ("change_forecast", true),
    ("add_forecast_sale", false),
    ("change_forecast_sale", true),
    ("switch_forecast_market", true),
    ("take_last_year_spread", true),
    ("change_calendar_month", true),
    ("add_forecast_charge", false),
    ("change_forecast_charge", true),
    ("add_charge_change", false),
    ("add_staff_member", false),
    ("change_staff_member", true),
    ("add_investment", false),
    ("change_investment", true),
    ("change_own_contribution", true),
    ("add_loan", false),
    ("change_loan", true),
    ("add_aid", false),
    ("change_aid", true),
    ("create_scenario", false),
    ("rename_scenario", true),
    ("add_scenario_change", false),
];

/// How long a server or a binary may take to answer, to see a migration or to stop, far above
/// what it takes.
pub const AT_MOST: Duration = Duration::from_secs(30);

/// What `future` gives, within `AT_MOST`, or the test fails saying what it waited for.
pub async fn within<T>(waited_for: &str, future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(AT_MOST, future)
        .await
        .unwrap_or_else(|_| panic!("{waited_for}: still waiting after {AT_MOST:?}"))
}

/// The binary, built by Cargo for the tests of the crate, on `folder` alone: a development build
/// takes the folder `COMPTOIR_DATA_FOLDER` names, and its home and the folder of the
/// applications' data are `folder` too, so that nothing in the binary can reach the data of the
/// machine. A release build would ignore the variable: the tests refuse to run in one.
#[expect(
    clippy::assertions_on_constants,
    reason = "the profile of the build is the constant the tests refuse to run under"
)]
pub fn binary_on(folder: &Path) -> Command {
    assert!(
        cfg!(debug_assertions),
        "the tests of comptoir-mcp drive a development build alone: a release would open the \
         application's own data folder"
    );
    let mut command = Command::new(env!("CARGO_BIN_EXE_comptoir-mcp"));
    command
        .env(DATA_FOLDER_VARIABLE, folder)
        .env("HOME", folder)
        .env("XDG_DATA_HOME", folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    command
}

/// The database of `folder` as the application leaves it: migrated, its station made, closed.
pub async fn data_at_the_current_schema(folder: &Path) -> StationId {
    let database = Database::open(folder).await.expect("the database opens");
    let station = database
        .station(&UuidV7Generator)
        .await
        .expect("the station is made");
    database.close().await;
    station
}

/// The database of `folder` as an older version of the application left it: every migration but
/// the newest applied.
pub async fn data_at_an_older_schema(folder: &Path) {
    let older = Migrator::with_migrations(
        MIGRATIONS
            .iter()
            .take(MIGRATIONS.iter().count() - 1)
            .cloned()
            .collect(),
    );
    let database = Database::open_with(folder, &older)
        .await
        .expect("the database opens at the older schema");
    database.close().await;
}

/// Records a migration this version does not know in the database of `folder`, as a newer version
/// of the application does when it migrates it.
pub async fn migrate_as_a_newer_version(folder: &Path) {
    // One connection, closed alone, writes the journal back and removes it, as `Database::close`
    // does; the connections of a pool closing together could leave it beside the file.
    let mut connection = SqliteConnectOptions::new()
        .filename(folder.join(DATABASE_FILE))
        .connect()
        .await
        .expect("the database opens");
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
         VALUES (?, 'an example of a newer migration', 1, x'00', 0)",
    )
    .bind(NEWER_SCHEMA)
    .execute(&mut connection)
    .await
    .expect("the newer migration is recorded");
    connection.close().await.expect("the database closes");
}

/// The configuration of a client that declares `name`.
pub fn client_declaring(name: &str) -> ClientConfig {
    ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new(name, "1.0.0"),
    )
}

/// The variable that sets the day of a development build of the binary.
pub const DAY_VARIABLE: &str = "COMPTOIR_MCP_DAY";

/// rmcp's client, declaring `name`, started on the binary on `folder`, with the binary's standard
/// error.
pub async fn client_on(
    folder: &Path,
    name: &str,
) -> (RunningService<RoleClient, ClientConfig>, ChildStderr) {
    client_of(binary_on(folder), name).await
}

/// rmcp's client, declaring `name`, started on the binary on `folder` at noon of `day` at the
/// venue (`2026-11-30`, an example), with the binary's standard error.
pub async fn client_on_the_day(
    folder: &Path,
    name: &str,
    day: &str,
) -> (RunningService<RoleClient, ClientConfig>, ChildStderr) {
    let mut binary = binary_on(folder);
    binary.env(DAY_VARIABLE, day);
    client_of(binary, name).await
}

async fn client_of(
    binary: Command,
    name: &str,
) -> (RunningService<RoleClient, ClientConfig>, ChildStderr) {
    let (transport, stderr) = TokioChildProcess::builder(binary)
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let client = within(
        "the client initializes",
        client_declaring(name).serve(transport),
    )
    .await
    .expect("the client initializes");
    (client, stderr.expect("the standard error of the binary"))
}

/// The server of the library on the database of `folder`, served in this process over a pipe
/// whose other end is given, until its session ends, watched as `watch` says.
pub async fn server_in_this_process(
    folder: &Path,
    watch: Watch,
) -> (
    ComptoirMcp,
    tokio::io::DuplexStream,
    tokio::task::JoinHandle<Ended>,
) {
    server_of_this_process_serving(folder, watch, |server| server).await
}

/// [`server_in_this_process`], the server made by `made` from the one of the binary.
pub async fn server_of_this_process_serving(
    folder: &Path,
    watch: Watch,
    made: impl FnOnce(ComptoirMcp) -> ComptoirMcp,
) -> (
    ComptoirMcp,
    tokio::io::DuplexStream,
    tokio::task::JoinHandle<Ended>,
) {
    let (database, station) = within("the database opens", opening::open_current(folder))
        .await
        .expect("the database opens at the current schema");
    let server = made(ComptoirMcp::new(database, station));
    let (client_end, server_end) = tokio::io::duplex(64 * 1024);
    let served = tokio::spawn(mcp::serve(server.clone(), server_end, watch));
    let served = tokio::spawn(async move {
        served
            .await
            .expect("the session runs")
            .expect("the session ends without failing")
    });
    (server, client_end, served)
}

/// Everything a stream says until it ends.
pub async fn read_to_end(mut stream: impl tokio::io::AsyncRead + Unpin) -> String {
    let mut text = String::new();
    stream
        .read_to_string(&mut text)
        .await
        .expect("the stream is read");
    text
}

/// rmcp's client of the binary.
pub type Client = RunningService<RoleClient, ClientConfig>;

/// What the tool answers to the arguments.
pub async fn called(client: &Client, tool: &'static str, arguments: Value) -> CallToolResult {
    let Value::Object(arguments) = arguments else {
        panic!("the arguments of a tool are an object");
    };
    within(
        "the tool answers",
        client.call_tool(CallToolRequestParams::new(tool).with_arguments(arguments)),
    )
    .await
    .unwrap_or_else(|e| panic!("{tool} answers: {e}"))
}

/// The JSON a tool answered, which it did not refuse.
pub async fn answered(client: &Client, tool: &'static str, arguments: Value) -> Value {
    let answer = called(client, tool, arguments).await;
    assert_ne!(answer.is_error, Some(true), "{tool}: {answer:?}");
    let [ContentBlock::Text(text)] = answer.content.as_slice() else {
        panic!("one text answered: {answer:?}");
    };
    serde_json::from_str(&text.text).expect("JSON")
}

/// The refusal a tool answered and its message: a result marked as an error, whose first text is
/// the message, a sentence, and whose second text and structured content are the refusal.
pub fn refusal_of(answer: &CallToolResult) -> (Value, String) {
    assert_eq!(answer.is_error, Some(true), "{answer:?}");
    let [ContentBlock::Text(message), ContentBlock::Text(json)] = answer.content.as_slice() else {
        panic!("two texts answered: {answer:?}");
    };
    let structured = answer.structured_content.clone().expect("structured");
    let json: Value = serde_json::from_str(&json.text).expect("JSON");
    assert_eq!(json, structured, "{answer:?}");
    assert_eq!(structured["message"], message.text.as_str(), "{answer:?}");
    assert!(message.text.ends_with('.'), "{answer:?}");
    (structured, message.text.clone())
}

/// A value of the wire as JSON.
pub fn json_of(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).expect("JSON")
}

/// The answer of a tool without the decimal texts it adds beside each ratio: what the operation
/// answers.
pub fn without_rounded(mut value: Value) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(object) => {
                object.remove("rounded");
                object.values_mut().for_each(strip);
            }
            Value::Array(values) => values.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut value);
    value
}

/// The actor of every entry of the journal, in their order.
pub async fn actors_journaled(folder: &Path) -> Vec<(String, Option<String>)> {
    let pool = sqlx::SqlitePool::connect_with(
        SqliteConnectOptions::new().filename(folder.join(DATABASE_FILE)),
    )
    .await
    .expect("the database opens");
    let actors =
        sqlx::query_as("SELECT actor_kind, actor_name FROM change_entry ORDER BY recording_number")
            .fetch_all(&pool)
            .await
            .expect("the entries");
    pool.close().await;
    actors
}

/// The kind and the action of every entry of the journal, in their order.
pub async fn entries_journaled(folder: &Path) -> Vec<(String, String)> {
    let pool = sqlx::SqlitePool::connect_with(
        SqliteConnectOptions::new().filename(folder.join(DATABASE_FILE)),
    )
    .await
    .expect("the database opens");
    let entries =
        sqlx::query_as("SELECT object_kind, action FROM change_entry ORDER BY recording_number")
            .fetch_all(&pool)
            .await
            .expect("the entries");
    pool.close().await;
    entries
}

pub async fn closed(client: Client) {
    within("the client closes", client.cancel())
        .await
        .expect("the client closes");
}
