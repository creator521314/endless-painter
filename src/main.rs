mod server;

use endless_painter::canvas;
use endless_painter::error;
use endless_painter::history;
use endless_painter::session;

use rmcp::{transport::stdio, ServiceExt};

use crate::server::EndlessPainterServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing for diagnostics (writes to stderr so stdout is clean for MCP)
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Endless Painter MCP server starting...");

    let service = EndlessPainterServer::new()
        .serve(stdio())
        .await
        .inspect_err(|e| tracing::error!("Failed to start server: {e:?}"))?;

    tracing::info!("Server running. Waiting for client connections...");
    service.waiting().await?;

    Ok(())
}
