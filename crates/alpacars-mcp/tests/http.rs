//! The Streamable HTTP transport, end to end over a real socket: bearer token, Host and
//! Origin checks, and an MCP session that lists the tools.

use std::sync::Arc;

use alpacars_mcp::{adapter::AlpacarsGateway, config::HttpConfig, http};
use alpacars_mcp_core::{AlpacaMcpServer, ServerOptions};
use reqwest::{Client, RequestBuilder, StatusCode};
use tokio_util::sync::CancellationToken;

const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{
  "protocolVersion":"2025-06-18","capabilities":{},
  "clientInfo":{"name":"test","version":"0"}}}"#;

struct Running {
    url: String,
    client: Client,
    shutdown: CancellationToken,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

impl Running {
    fn post(&self, body: &'static str) -> RequestBuilder {
        self.client
            .post(&self.url)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(body)
    }
}

async fn start(token: Option<&str>, allowed_origins: &[&str]) -> Running {
    // Nothing in these tests reaches Alpaca; the URL only has to parse.
    let gateway = Arc::new(
        AlpacarsGateway::with_base_urls("k", "s", "http://127.0.0.1:9", "http://127.0.0.1:9")
            .unwrap(),
    );
    let server = AlpacaMcpServer::new(gateway.clone(), gateway, ServerOptions::default());
    let config = HttpConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        token: token.map(String::from),
        allowed_hosts: vec!["127.0.0.1".into()],
        allowed_origins: allowed_origins.iter().map(|s| s.to_string()).collect(),
    };
    let listener = tokio::net::TcpListener::bind(config.bind).await.unwrap();
    let addr = listener.local_addr().unwrap();
    let shutdown = CancellationToken::new();
    let app = http::router(server, &config, shutdown.clone());
    let stop = shutdown.clone();
    tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(stop.cancelled_owned())
            .await
            .unwrap();
    });
    Running {
        url: format!("http://{addr}{}", http::MCP_PATH),
        client: Client::new(),
        shutdown,
    }
}

#[tokio::test]
async fn session_lists_tools() {
    let s = start(None, &[]).await;
    let init = s.post(INIT).send().await.unwrap();
    assert_eq!(init.status(), StatusCode::OK);
    let session = init
        .headers()
        .get("mcp-session-id")
        .expect("session id")
        .to_str()
        .unwrap()
        .to_string();
    assert!(init.text().await.unwrap().contains("alpacars-mcp"));

    let ack = s
        .post(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
        .header("mcp-session-id", &session)
        .send()
        .await
        .unwrap();
    assert_eq!(ack.status(), StatusCode::ACCEPTED);

    let list = s
        .post(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .header("mcp-session-id", &session)
        .send()
        .await
        .unwrap();
    assert_eq!(list.status(), StatusCode::OK);
    let body = list.text().await.unwrap();
    assert!(body.contains("get_account"), "{body}");
    assert!(body.contains("submit_order"), "{body}");
}

#[tokio::test]
async fn bearer_token_is_required_when_set() {
    let s = start(Some("s3cret"), &[]).await;
    let none = s.post(INIT).send().await.unwrap();
    assert_eq!(none.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(none.headers()["www-authenticate"], "Bearer");

    let wrong = s.post(INIT).bearer_auth("nope").send().await.unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);

    let right = s.post(INIT).bearer_auth("s3cret").send().await.unwrap();
    assert_eq!(right.status(), StatusCode::OK);
}

#[tokio::test]
async fn foreign_host_and_origin_are_refused() {
    let s = start(None, &[]).await;
    let host = s
        .post(INIT)
        .header("host", "evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(host.status(), StatusCode::FORBIDDEN);

    let origin = s
        .post(INIT)
        .header("origin", "https://evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(origin.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn listed_origin_is_accepted() {
    let s = start(None, &["http://localhost:6274"]).await;
    let ok = s
        .post(INIT)
        .header("origin", "http://localhost:6274")
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    let other = s
        .post(INIT)
        .header("origin", "http://localhost:9999")
        .send()
        .await
        .unwrap();
    assert_eq!(other.status(), StatusCode::FORBIDDEN);
}
