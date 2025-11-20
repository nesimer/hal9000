use clap::Parser;
use rmcp::ServiceExt;

mod config;
mod server;
mod error;
mod types;

/// Main entry point for HAL 9000 MCP server
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Set up logging with tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_writer(std::io::stderr)
        .init();

    tracing::info!("Starting HAL 9000 MCP server...");

    // 2. Parse command-line arguments into configuration
    let cfg = config::Config::try_parse()
    .inspect_err(|e| 
        error::ServerError::initialization(format!("Failed to parse configuration: {}", e)).traced()
    )?;

    // 3. Initialize and run the MCP server
    let server = server::HAL9000::new(cfg)
        .serve(rmcp::transport::stdio())
        .await
        .inspect_err(|e| 
            error::ServerError::startup(format!("Failed to start server: {:?}", e)).traced()
        )?;

    // 4. Wait for the server to shut down gracefully
    server.waiting()
    .await
    .inspect_err(|e| 
        error::ServerError::runtime(format!("Failed to wait for server shutdown: {:?}", e)).traced()
    )?;

    tracing::info!("HAL 9000 MCP server has shut down successfully.");
    Ok(())
}