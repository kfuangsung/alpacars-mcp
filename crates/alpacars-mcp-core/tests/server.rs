//! Drives the server through a real MCP client over an in-memory transport, with a fake
//! gateway standing in for Alpaca.

use std::sync::{Arc, Mutex};

use alpacars_mcp_core::{
    params::*, AlpacaMcpServer, Environment, GatewayError, GatewayResult, MarketDataGateway,
    ServerOptions, TradingGateway,
};
use async_trait::async_trait;
use rmcp::{
    model::{CallToolRequestParams, CallToolResult},
    service::RunningService,
    RoleClient, ServiceExt,
};
use serde_json::{json, Value};

/// Records each call as `name` plus the JSON of its argument, and answers with `reply`.
#[derive(Default)]
struct Fake {
    calls: Mutex<Vec<(String, Value)>>,
    fail: bool,
}

impl Fake {
    fn record(&self, name: &str, arg: Value) -> GatewayResult {
        self.calls.lock().unwrap().push((name.to_string(), arg));
        if self.fail {
            Err(GatewayError::Api {
                status: 403,
                code: 40310000,
                message: "insufficient buying power".into(),
            })
        } else {
            Ok(json!({ "called": name }))
        }
    }

    fn last(&self) -> (String, Value) {
        self.calls
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("no gateway call")
    }

    fn count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

#[async_trait]
impl TradingGateway for Fake {
    async fn get_account(&self) -> GatewayResult {
        self.record("get_account", Value::Null)
    }
    async fn get_positions(&self) -> GatewayResult {
        self.record("get_positions", Value::Null)
    }
    async fn get_position(&self, s: &str) -> GatewayResult {
        self.record("get_position", serde_json::to_value(s).unwrap())
    }
    async fn get_orders(&self, p: &GetOrdersParams) -> GatewayResult {
        self.record("get_orders", serde_json::to_value(p).unwrap())
    }
    async fn get_order(&self, p: &GetOrderParams) -> GatewayResult {
        self.record("get_order", serde_json::to_value(p).unwrap())
    }
    async fn get_asset(&self, s: &str) -> GatewayResult {
        self.record("get_asset", serde_json::to_value(s).unwrap())
    }
    async fn get_clock(&self) -> GatewayResult {
        self.record("get_clock", Value::Null)
    }
    async fn get_calendar(&self, p: &GetCalendarParams) -> GatewayResult {
        self.record("get_calendar", serde_json::to_value(p).unwrap())
    }
    async fn get_portfolio_history(&self, p: &PortfolioHistoryParams) -> GatewayResult {
        self.record("get_portfolio_history", serde_json::to_value(p).unwrap())
    }
    async fn get_account_activities(&self, p: &AccountActivitiesParams) -> GatewayResult {
        self.record("get_account_activities", serde_json::to_value(p).unwrap())
    }
    async fn get_watchlists(&self) -> GatewayResult {
        self.record("get_watchlists", Value::Null)
    }
    async fn get_option_contracts(&self, p: &OptionContractsParams) -> GatewayResult {
        self.record("get_option_contracts", serde_json::to_value(p).unwrap())
    }
    async fn submit_order(&self, p: &SubmitOrderParams) -> GatewayResult {
        self.record("submit_order", serde_json::to_value(p).unwrap())
    }
    async fn replace_order(&self, p: &ReplaceOrderParams) -> GatewayResult {
        self.record("replace_order", serde_json::to_value(p).unwrap())
    }
    async fn cancel_order(&self, id: &str) -> GatewayResult {
        self.record("cancel_order", serde_json::to_value(id).unwrap())
    }
    async fn cancel_all_orders(&self) -> GatewayResult {
        self.record("cancel_all_orders", Value::Null)
    }
    async fn close_position(&self, p: &ClosePositionParams) -> GatewayResult {
        self.record("close_position", serde_json::to_value(p).unwrap())
    }
    async fn close_all_positions(&self, p: &CloseAllPositionsParams) -> GatewayResult {
        self.record("close_all_positions", serde_json::to_value(p).unwrap())
    }
}

#[async_trait]
impl MarketDataGateway for Fake {
    async fn get_stock_bars(&self, p: &StockBarsParams) -> GatewayResult {
        self.record("get_stock_bars", serde_json::to_value(p).unwrap())
    }
    async fn get_stock_latest_quote(&self, p: &StockSymbolsParams) -> GatewayResult {
        self.record("get_stock_latest_quote", serde_json::to_value(p).unwrap())
    }
    async fn get_stock_latest_trade(&self, p: &StockSymbolsParams) -> GatewayResult {
        self.record("get_stock_latest_trade", serde_json::to_value(p).unwrap())
    }
    async fn get_stock_snapshot(&self, p: &StockSymbolsParams) -> GatewayResult {
        self.record("get_stock_snapshot", serde_json::to_value(p).unwrap())
    }
    async fn get_crypto_bars(&self, p: &CryptoBarsParams) -> GatewayResult {
        self.record("get_crypto_bars", serde_json::to_value(p).unwrap())
    }
    async fn get_crypto_latest_quote(&self, p: &CryptoSymbolsParams) -> GatewayResult {
        self.record("get_crypto_latest_quote", serde_json::to_value(p).unwrap())
    }
    async fn get_crypto_snapshot(&self, p: &CryptoSymbolsParams) -> GatewayResult {
        self.record("get_crypto_snapshot", serde_json::to_value(p).unwrap())
    }
    async fn get_option_chain(&self, p: &OptionChainParams) -> GatewayResult {
        self.record("get_option_chain", serde_json::to_value(p).unwrap())
    }
    async fn get_option_snapshot(&self, p: &OptionSymbolsParams) -> GatewayResult {
        self.record("get_option_snapshot", serde_json::to_value(p).unwrap())
    }
    async fn get_news(&self, p: &NewsParams) -> GatewayResult {
        self.record("get_news", serde_json::to_value(p).unwrap())
    }
    async fn get_most_actives(&self, p: &MostActivesParams) -> GatewayResult {
        self.record("get_most_actives", serde_json::to_value(p).unwrap())
    }
    async fn get_market_movers(&self, p: &MarketMoversParams) -> GatewayResult {
        self.record("get_market_movers", serde_json::to_value(p).unwrap())
    }
}

const WRITE_TOOLS: &[&str] = &[
    "cancel_all_orders",
    "cancel_order",
    "close_all_positions",
    "close_position",
    "replace_order",
    "submit_order",
];

struct Harness {
    fake: Arc<Fake>,
    client: RunningService<RoleClient, ()>,
}

async fn start(options: ServerOptions, fail: bool) -> Harness {
    let fake = Arc::new(Fake {
        fail,
        ..Default::default()
    });
    let server = AlpacaMcpServer::new(fake.clone(), fake.clone(), options);
    let (server_io, client_io) = tokio::io::duplex(1 << 16);
    tokio::spawn(async move {
        let running = server.serve(server_io).await.expect("server start");
        let _ = running.waiting().await;
    });
    let client = ().serve(client_io).await.expect("client start");
    Harness { fake, client }
}

impl Harness {
    async fn call(&self, name: &'static str, args: Value) -> CallToolResult {
        let mut params = CallToolRequestParams::new(name);
        if let Value::Object(map) = args {
            params = params.with_arguments(map);
        }
        self.client.call_tool(params).await.expect("call_tool")
    }

    async fn tool_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .client
            .list_all_tools()
            .await
            .unwrap()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect();
        names.sort();
        names
    }
}

fn text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test]
async fn lists_all_tools_by_default() {
    let h = start(ServerOptions::default(), false).await;
    let names = h.tool_names().await;
    assert_eq!(names.len(), 30, "{names:?}");
    for w in WRITE_TOOLS {
        assert!(names.iter().any(|n| n == w), "missing {w}");
    }
}

#[tokio::test]
async fn read_only_hides_write_tools() {
    let options = ServerOptions {
        read_only: true,
        ..Default::default()
    };
    let h = start(options, false).await;
    let names = h.tool_names().await;
    assert_eq!(names.len(), 30 - WRITE_TOOLS.len());
    for w in WRITE_TOOLS {
        assert!(!names.iter().any(|n| n == w), "{w} should be hidden");
    }
    // Calling a hidden tool anyway is refused and never reaches the gateway.
    // An unrouted tool is a protocol error; either way it must not succeed.
    let params =
        CallToolRequestParams::new("cancel_all_orders").with_arguments(serde_json::Map::new());
    if let Ok(r) = h.client.call_tool(params).await {
        assert_eq!(r.is_error, Some(true));
    }
    assert_eq!(h.fake.count(), 0);
}

#[tokio::test]
async fn write_tools_carry_destructive_annotation() {
    let h = start(ServerOptions::default(), false).await;
    for tool in h.client.list_all_tools().await.unwrap() {
        let ann = tool.annotations.as_ref().expect("annotations");
        let is_write = WRITE_TOOLS.contains(&tool.name.as_ref());
        assert_eq!(
            ann.destructive_hint == Some(true),
            is_write,
            "{}",
            tool.name
        );
        assert_eq!(ann.read_only_hint == Some(true), !is_write, "{}", tool.name);
    }
}

#[tokio::test]
async fn passes_json_through_on_success() {
    let h = start(ServerOptions::default(), false).await;
    let r = h.call("get_account", json!({})).await;
    assert_eq!(r.is_error, Some(false));
    let body: Value = serde_json::from_str(&text(&r)).unwrap();
    assert_eq!(body, json!({ "called": "get_account" }));
}

#[tokio::test]
async fn gateway_errors_become_tool_errors() {
    let h = start(ServerOptions::default(), true).await;
    let r = h
        .call(
            "submit_order",
            json!({ "symbol": "AAPL", "side": "buy", "qty": "1" }),
        )
        .await;
    assert_eq!(r.is_error, Some(true));
    assert!(
        text(&r).contains("insufficient buying power"),
        "{}",
        text(&r)
    );
}

#[tokio::test]
async fn invalid_order_is_rejected_before_the_gateway() {
    let h = start(ServerOptions::default(), false).await;
    let r = h
        .call(
            "submit_order",
            json!({ "symbol": "AAPL", "side": "buy", "qty": "1", "type": "limit" }),
        )
        .await;
    assert_eq!(r.is_error, Some(true));
    assert!(text(&r).contains("limit_price"));
    assert_eq!(h.fake.count(), 0);
}

#[tokio::test]
async fn submit_order_forwards_params() {
    let h = start(ServerOptions::default(), false).await;
    let r = h
        .call(
            "submit_order",
            json!({
                "symbol": "AAPL", "side": "buy", "type": "limit", "qty": "2",
                "limit_price": "150.5", "time_in_force": "gtc"
            }),
        )
        .await;
    assert_eq!(r.is_error, Some(false), "{}", text(&r));
    let (name, arg) = h.fake.last();
    assert_eq!(name, "submit_order");
    assert_eq!(arg["type"], "limit");
    assert_eq!(arg["limit_price"], "150.5");
    assert_eq!(arg["time_in_force"], "gtc");
}

#[tokio::test]
async fn submit_order_forwards_event_contract_fields() {
    let h = start(ServerOptions::default(), false).await;
    let r = h
        .call(
            "submit_order",
            json!({
                "symbol": "KXFEDDECISION-26DEC-H0", "side": "buy", "type": "limit",
                "qty": "10", "limit_price": "0.42", "event_outcome": "no",
                "time_in_force": "gtd", "expires_at": "2026-12-31T21:00:00Z"
            }),
        )
        .await;
    assert_eq!(r.is_error, Some(false), "{}", text(&r));
    let (_, arg) = h.fake.last();
    assert_eq!(arg["event_outcome"], "no");
    assert_eq!(arg["time_in_force"], "gtd");
    assert_eq!(arg["expires_at"], "2026-12-31T21:00:00Z");
}

#[tokio::test]
async fn replace_order_rejects_gtd_before_the_gateway() {
    let h = start(ServerOptions::default(), false).await;
    let r = h
        .call(
            "replace_order",
            json!({ "order_id": "61e69015-8549-4bfd-b9c3-01e75843f47d", "time_in_force": "gtd" }),
        )
        .await;
    assert_eq!(r.is_error, Some(true));
    assert!(text(&r).contains("gtd"));
    assert_eq!(h.fake.count(), 0);
}

#[tokio::test]
async fn data_tools_fill_defaults() {
    let options = ServerOptions {
        default_stock_feed: StockFeed::Sip,
        ..Default::default()
    };
    let h = start(options, false).await;
    h.call("get_stock_bars", json!({ "symbols": ["AAPL"] }))
        .await;
    let (_, arg) = h.fake.last();
    assert_eq!(arg["limit"], DEFAULT_BARS_LIMIT);
    assert_eq!(arg["feed"], "sip");

    h.call("get_news", json!({})).await;
    assert_eq!(h.fake.last().1["limit"], DEFAULT_NEWS_LIMIT);
}

#[tokio::test]
async fn bad_timeframe_and_empty_symbols_are_rejected() {
    let h = start(ServerOptions::default(), false).await;
    let r = h
        .call(
            "get_stock_bars",
            json!({ "symbols": ["AAPL"], "timeframe": "3Fortnights" }),
        )
        .await;
    assert_eq!(r.is_error, Some(true));
    let r = h.call("get_stock_snapshot", json!({ "symbols": [] })).await;
    assert_eq!(r.is_error, Some(true));
    assert_eq!(h.fake.count(), 0);
}

#[tokio::test]
async fn get_order_requires_exactly_one_id() {
    let h = start(ServerOptions::default(), false).await;
    let r = h.call("get_order", json!({})).await;
    assert_eq!(r.is_error, Some(true));
    let r = h
        .call("get_order", json!({ "client_order_id": "abc" }))
        .await;
    assert_eq!(r.is_error, Some(false));
}

#[tokio::test]
async fn instructions_carry_disclaimers_for_each_mode() {
    let instructions = |options: ServerOptions| async move {
        let h = start(options, false).await;
        h.client
            .peer_info()
            .and_then(|i| i.instructions.clone())
            .expect("instructions")
    };

    let live = instructions(ServerOptions {
        environment: Environment::Live,
        ..Default::default()
    })
    .await;
    assert!(live.contains("REAL money"), "{live}");
    assert!(live.contains("explicit confirmation"), "{live}");
    assert!(live.contains("is financial, investment"), "{live}");

    let paper = instructions(ServerOptions::default()).await;
    assert!(paper.contains("Paper account"), "{paper}");
    assert!(paper.contains("explicit confirmation"), "{paper}");
    assert!(paper.contains("is financial, investment"), "{paper}");

    let read_only = instructions(ServerOptions {
        read_only: true,
        ..Default::default()
    })
    .await;
    assert!(read_only.contains("Read-only"), "{read_only}");
    assert!(!read_only.contains("explicit confirmation"), "{read_only}");
    assert!(
        read_only.contains("is financial, investment"),
        "{read_only}"
    );
}
