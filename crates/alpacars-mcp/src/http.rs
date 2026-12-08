//! The Streamable HTTP transport: rmcp's [`StreamableHttpService`] at `/mcp`, behind an
//! optional bearer token.

use std::{future::Future, sync::Arc};

use alpacars_mcp_core::AlpacaMcpServer;
use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    Router,
};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use tokio_util::sync::CancellationToken;

use crate::config::{HttpConfig, DEFAULT_ALLOWED_HOSTS, ENV_ALLOWED_HOSTS};

/// Path the MCP endpoint is served at.
pub const MCP_PATH: &str = "/mcp";

/// Builds the HTTP app. Each MCP session gets its own clone of `server`, which shares the
/// gateways. Cancelling `shutdown` ends every open session.
pub fn router(server: AlpacaMcpServer, config: &HttpConfig, shutdown: CancellationToken) -> Router {
    let mut rmcp_config = StreamableHttpServerConfig::default()
        .with_allowed_hosts(config.allowed_hosts.clone())
        .with_cancellation_token(shutdown);
    // With no allow-list, refuse any request that carries an Origin header: MCP clients
    // don't send one, and a web page the user happens to visit would.
    rmcp_config = if config.allowed_origins.is_empty() {
        rmcp_config.enforce_origin_validation()
    } else {
        rmcp_config.with_allowed_origins(config.allowed_origins.clone())
    };

    let mcp = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        rmcp_config,
    );
    let app = Router::new().route_service(MCP_PATH, mcp);
    match &config.token {
        Some(token) => app.layer(middleware::from_fn_with_state(
            Arc::<str>::from(token.as_str()),
            require_bearer,
        )),
        None => app,
    }
}

/// Serves [`router`] on `config.bind` until `shutdown` resolves.
pub async fn serve(
    server: AlpacaMcpServer,
    config: &HttpConfig,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    let addr = listener.local_addr()?;
    let token = CancellationToken::new();
    let app = router(server, config, token.clone());
    tracing::info!(
        url = %format!("http://{addr}{MCP_PATH}"),
        bearer_token = config.token.is_some(),
        "listening for Streamable HTTP"
    );
    if !addr.ip().is_loopback() && config.allowed_hosts == DEFAULT_ALLOWED_HOSTS {
        tracing::warn!(
            "{ENV_ALLOWED_HOSTS} is unset, so only requests addressed to localhost are \
             accepted; set it to the host name clients use to reach {addr}"
        );
    }
    if config.token.is_none() {
        tracing::warn!(
            "no ALPACARS_MCP_HTTP_TOKEN set: any program on this machine that can reach \
             {addr} can use these tools"
        );
    }
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown.await;
            token.cancel();
        })
        .await?;
    Ok(())
}

async fn require_bearer(State(token): State<Arc<str>>, req: Request, next: Next) -> Response {
    let presented = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            let (scheme, rest) = v.split_once(' ')?;
            scheme.eq_ignore_ascii_case("bearer").then(|| rest.trim())
        });
    match presented {
        Some(p) if constant_time_eq(p.as_bytes(), token.as_bytes()) => next.run(req).await,
        _ => (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "missing or invalid bearer token",
        )
            .into_response(),
    }
}

/// Compares without stopping at the first differing byte, so response timing doesn't
/// reveal how much of a guessed token was right.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn token_comparison() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secreT"));
        assert!(!constant_time_eq(b"secret", b"secret!"));
        assert!(!constant_time_eq(b"", b"x"));
    }
}
