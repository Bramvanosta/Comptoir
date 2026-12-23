//! The local MCP server, `comptoir-mcp`: the assistant's client starts it on the station and
//! speaks to it over its standard input and output, without sign-in. It opens the station's
//! database only at the schema it was built for, never migrates it, and stops when the
//! application migrates it under it. It writes JSON-RPC alone on its standard output and what it
//! says to a person on its standard error, which the client keeps in its logs. See
//! `docs/mcp-tools.md`.

/// The ports of the forecast composed on the contexts of the assistant, `$ports` bound to them
/// for `$body`, as the commands compose them on the states of the application.
macro_rules! assistant_forecast_ports {
    ($server:expr, |$ports:ident| $body:expr) => {{
        let writes = $server.forecast_contexts();
        crate::forecast_ports!(
            writes.purchasing,
            writes.recipes,
            writes.venue,
            writes.forecast,
            |$ports| $body
        )
    }};
}

mod activity;
pub mod actor;
pub mod answers;
pub mod calls;
mod deletions;
mod doses;
mod forecast;
mod forecast_requests;
mod forecast_writes;
pub mod guide;
mod in_one_call;
mod invoices;
mod moves;
pub mod opening;
mod profitability;
mod profitability_writes;
mod purchasing;
mod recipes;
pub mod server;
mod supplier_report;

use std::time::Duration;

use rmcp::service::{RoleServer, ServerInitializeError, ServiceExt};
use rmcp::transport::IntoTransport;

pub use opening::{Stop, WATCH, Watch};
pub use server::{ComptoirMcp, Writes};

/// How a served session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The client closed the session.
    Closed,
    /// The application migrated the database: the calls under way ended, or their time ran
    /// out, and no other started.
    Migrated,
}

/// Serves `server` over `transport` until the client closes it, or until the application
/// migrates the database, read every `watch.every`: then no call starts, those under way end
/// within `watch.grace`, their answers are sent, and the session ends.
pub async fn serve<T, E, A>(
    server: ComptoirMcp,
    transport: T,
    watch: Watch,
) -> Result<Ended, Box<dyn std::error::Error + Send + Sync>>
where
    T: IntoTransport<RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let watched = server.clone();
    let migrated = async move {
        opening::until_migrated(watched.database(), watch.every).await;
        watched.calls().stop(watch.grace).await;
    };
    tokio::pin!(migrated);
    let running = tokio::select! {
        running = server.serve(transport) => match running {
            Ok(running) => running,
            // A client that closes before its first request other than a discovery.
            Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(Ended::Closed),
            Err(e) => return Err(e.into()),
        },
        () = &mut migrated => return Ok(Ended::Migrated),
    };
    let token = running.cancellation_token();
    let waiting = running.waiting();
    tokio::pin!(waiting);
    tokio::select! {
        quit = &mut waiting => {
            quit?;
            return Ok(Ended::Closed);
        }
        () = &mut migrated => {}
    }
    token.cancel();
    // The answers of the calls that ended are sent before the session closes.
    let _ = tokio::time::timeout(DRAIN, waiting).await;
    Ok(Ended::Migrated)
}

/// How long the answers of the calls that ended may take to be sent once the session is told to
/// close; rmcp gives them two seconds itself.
const DRAIN: Duration = Duration::from_secs(5);
