//! The port between the MCP tools and whatever talks to Alpaca.
//!
//! Tools call these traits only. Implementations return Alpaca's response as plain JSON,
//! so response shapes pass through unchanged and need no mirroring here.

use async_trait::async_trait;
use serde_json::Value;

use crate::params::*;

/// A failure reaching or using the Alpaca API, independent of the SDK behind it.
#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    /// Alpaca answered with an error status.
    #[error("Alpaca API error (HTTP {status}, code {code}): {message}")]
    Api {
        status: u16,
        code: u32,
        message: String,
    },
    /// Missing or rejected credentials.
    #[error("authentication failed: {0}")]
    Auth(String),
    /// Network, TLS or timeout problems.
    #[error("could not reach Alpaca: {0}")]
    Transport(String),
    /// The tool input could not be turned into a valid request.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// Anything else, e.g. an unexpected response shape.
    #[error("{0}")]
    Other(String),
}

pub type GatewayResult = Result<Value, GatewayError>;

/// Account, orders, positions, assets and other Trading API operations.
#[async_trait]
pub trait TradingGateway: Send + Sync + 'static {
    async fn get_account(&self) -> GatewayResult;
    async fn get_positions(&self) -> GatewayResult;
    async fn get_position(&self, symbol_or_asset_id: &str) -> GatewayResult;
    async fn get_orders(&self, p: &GetOrdersParams) -> GatewayResult;
    async fn get_order(&self, p: &GetOrderParams) -> GatewayResult;
    async fn get_asset(&self, symbol_or_asset_id: &str) -> GatewayResult;
    async fn get_clock(&self) -> GatewayResult;
    async fn get_calendar(&self, p: &GetCalendarParams) -> GatewayResult;
    async fn get_portfolio_history(&self, p: &PortfolioHistoryParams) -> GatewayResult;
    async fn get_account_activities(&self, p: &AccountActivitiesParams) -> GatewayResult;
    async fn get_watchlists(&self) -> GatewayResult;
    async fn get_option_contracts(&self, p: &OptionContractsParams) -> GatewayResult;

    async fn submit_order(&self, p: &SubmitOrderParams) -> GatewayResult;
    async fn replace_order(&self, p: &ReplaceOrderParams) -> GatewayResult;
    async fn cancel_order(&self, order_id: &str) -> GatewayResult;
    async fn cancel_all_orders(&self) -> GatewayResult;
    async fn close_position(&self, p: &ClosePositionParams) -> GatewayResult;
    async fn close_all_positions(&self, p: &CloseAllPositionsParams) -> GatewayResult;
}

/// Historical market data: bars, quotes, snapshots, option chains, news, screeners.
#[async_trait]
pub trait MarketDataGateway: Send + Sync + 'static {
    async fn get_stock_bars(&self, p: &StockBarsParams) -> GatewayResult;
    async fn get_stock_latest_quote(&self, p: &StockSymbolsParams) -> GatewayResult;
    async fn get_stock_latest_trade(&self, p: &StockSymbolsParams) -> GatewayResult;
    async fn get_stock_snapshot(&self, p: &StockSymbolsParams) -> GatewayResult;
    async fn get_crypto_bars(&self, p: &CryptoBarsParams) -> GatewayResult;
    async fn get_crypto_latest_quote(&self, p: &CryptoSymbolsParams) -> GatewayResult;
    async fn get_crypto_snapshot(&self, p: &CryptoSymbolsParams) -> GatewayResult;
    async fn get_option_chain(&self, p: &OptionChainParams) -> GatewayResult;
    async fn get_option_snapshot(&self, p: &OptionSymbolsParams) -> GatewayResult;
    async fn get_news(&self, p: &NewsParams) -> GatewayResult;
    async fn get_most_actives(&self, p: &MostActivesParams) -> GatewayResult;
    async fn get_market_movers(&self, p: &MarketMoversParams) -> GatewayResult;
}
