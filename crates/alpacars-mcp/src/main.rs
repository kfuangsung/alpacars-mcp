use std::sync::Arc;

use alpacars_mcp::{
    adapter::AlpacarsGateway,
    config::{Command, Config, Transport, USAGE},
    http,
};
use alpacars_mcp_core::{AlpacaMcpServer, Environment};
use rmcp::{transport::stdio, ServiceExt};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = match Config::parse(std::env::args().skip(1), |k| std::env::var(k).ok()) {
        Ok(Command::Run(config)) => config,
        Ok(Command::Help) => {
            println!("{USAGE}");
            return Ok(());
        }
        Ok(Command::Version) => {
            println!("alpacars-mcp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };

    // stdout carries the MCP protocol, so logs go to stderr.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let options = config.options.clone();
    let paper = options.environment == Environment::Paper;
    let gateway = Arc::new(AlpacarsGateway::new(&config.key, &config.secret, paper)?);
    if !paper {
        tracing::warn!(
            read_only = options.read_only,
            "LIVE trading environment: orders use real money and you are responsible for every \
             order placed through this server"
        );
    }
    tracing::info!(
        environment = %options.environment,
        read_only = options.read_only,
        transport = match config.transport {
            Transport::Stdio => "stdio",
            Transport::Http(_) => "http",
        },
        "starting alpacars-mcp {}",
        env!("CARGO_PKG_VERSION")
    );

    let server = AlpacaMcpServer::new(gateway.clone(), gateway, options);
    match &config.transport {
        Transport::Stdio => {
            let service = server.serve(stdio()).await?;
            service.waiting().await?;
        }
        Transport::Http(http_config) => {
            http::serve(server, http_config, async {
                let _ = tokio::signal::ctrl_c().await;
                tracing::info!("shutting down");
            })
            .await?;
        }
    }
    Ok(())
}
