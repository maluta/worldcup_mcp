//! `worldcup-mcp` — a stdio Model Context Protocol server exposing FIFA World
//! Cup statistics from the football-data.org v4 API.
//!
//! Architecture:
//! * [`client`]   — the HTTP layer (auth, rate limiting, retries, cache).
//! * [`models`]   — serde types that both parse upstream JSON and trim output.
//! * [`validate`] — pure input-validation helpers.
//! * [`tools`]    — the MCP tool surface built on the `rmcp` SDK.
//! * [`error`]    — error types and their mapping onto MCP errors.

mod client;
mod error;
mod models;
mod tools;
mod validate;

use anyhow::Context;
use rmcp::transport::stdio;
use rmcp::ServiceExt;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use crate::client::{ClientConfig, FootballClient};
use crate::tools::WorldCupServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    // Build the API client. This fails fast (before we speak MCP) if the token
    // is missing, so misconfiguration surfaces immediately on stderr.
    let config = ClientConfig::from_env();
    let client = FootballClient::from_env(config)
        .context("failed to initialize football-data.org client")?;

    tracing::info!("starting worldcup-mcp stdio server");

    // Serve the MCP protocol over stdio. stdout carries the protocol stream;
    // all logging goes to stderr (configured below), so the two never collide.
    let service = WorldCupServer::new(client)
        .serve(stdio())
        .await
        .context("failed to start MCP stdio service")?;

    // Block until the client disconnects or the stream closes.
    service.waiting().await.context("MCP service error")?;

    tracing::info!("worldcup-mcp server shut down");
    Ok(())
}

/// Initialize structured logging to **stderr only**.
///
/// stdout is reserved for the MCP JSON-RPC stream; writing logs there would
/// corrupt the protocol. The log level is controlled by `RUST_LOG`
/// (default `info`).
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stderr)
                .with_ansi(false)
                .with_target(false),
        )
        .with(filter)
        .init();
}
