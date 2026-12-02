//! The rmcp server: tool routing, safety gating and result formatting.

mod data;
mod trading;

use std::sync::Arc;

use rmcp::{
    handler::server::router::tool::ToolRouter,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool_handler, ServerHandler,
};

use crate::{
    gateway::{GatewayResult, MarketDataGateway, TradingGateway},
    params::StockFeed,
};

/// Which Alpaca trading environment the gateways talk to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Paper,
    Live,
}

impl std::fmt::Display for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Environment::Paper => "paper",
            Environment::Live => "LIVE",
        })
    }
}

#[derive(Debug, Clone)]
pub struct ServerOptions {
    pub environment: Environment,
    /// Leave out every tool that places, changes or cancels orders or closes positions.
    pub read_only: bool,
    /// Feed used by stock data tools when the caller does not pick one.
    pub default_stock_feed: StockFeed,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            environment: Environment::Paper,
            read_only: false,
            default_stock_feed: StockFeed::Iex,
        }
    }
}

/// MCP server exposing Alpaca trading and market-data tools.
#[derive(Clone)]
pub struct AlpacaMcpServer {
    trading: Arc<dyn TradingGateway>,
    data: Arc<dyn MarketDataGateway>,
    options: ServerOptions,
    tool_router: ToolRouter<Self>,
}

impl AlpacaMcpServer {
    pub fn new(
        trading: Arc<dyn TradingGateway>,
        data: Arc<dyn MarketDataGateway>,
        options: ServerOptions,
    ) -> Self {
        let mut tool_router = Self::trading_read_router() + Self::market_data_router();
        if !options.read_only {
            tool_router += Self::trading_write_router();
        }
        Self {
            trading,
            data,
            options,
            tool_router,
        }
    }

    pub fn options(&self) -> &ServerOptions {
        &self.options
    }

    /// Names of the tools this server lists, sorted.
    pub fn tool_names(&self) -> Vec<String> {
        self.tool_router
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect()
    }

    fn instructions(&self) -> String {
        let mut s = format!(
            "Alpaca Markets tools. Trading environment: {env}. ",
            env = self.options.environment
        );
        if self.options.read_only {
            s.push_str("Read-only mode: order and position-changing tools are disabled. ");
        } else {
            match self.options.environment {
                Environment::Live => s.push_str(
                    "LIVE account: every order and position change uses REAL money and can \
                     lose it; filled trades cannot be undone. ",
                ),
                Environment::Paper => {
                    s.push_str("Paper account: orders are simulated and use no real money. ")
                }
            }
            s.push_str(
                "Before calling any tool that places, replaces or cancels orders or closes \
                 positions, state the exact action (symbol, side, quantity, order type, price) \
                 and get the user's explicit confirmation. Never trade on your own initiative. ",
            );
        }
        s.push_str(
            "Market data, news and screener results may be delayed, incomplete or wrong. \
             Nothing from these tools, or your analysis of it, is financial, investment, tax \
             or legal advice; do not present it as such. ",
        );
        s.push_str(
            "Quantities and prices are decimal strings (\"1.5\"). Times are RFC 3339 \
             (\"2026-01-02T15:04:05Z\"); dates are YYYY-MM-DD. Responses are Alpaca's JSON.",
        );
        s
    }

    /// Refuses a mutating call when read-only. The tool is already left out of the
    /// router in that case; this guards against a client calling it anyway.
    fn guard_write(&self) -> Option<CallToolResult> {
        self.options
            .read_only
            .then(|| error_result("this server is read-only; the tool is disabled"))
    }
}

pub(crate) fn respond(result: GatewayResult) -> CallToolResult {
    match result {
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(value.to_string())]),
        Err(e) => error_result(e.to_string()),
    }
}

pub(crate) fn error_result(msg: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(msg.into())])
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AlpacaMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("alpacars-mcp", env!("CARGO_PKG_VERSION"))
                    .with_title("Alpaca Markets"),
            )
            .with_instructions(self.instructions())
    }
}
