use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router, ErrorData,
};

use super::{error_result, respond, AlpacaMcpServer};
use crate::params::*;

type ToolResult = Result<CallToolResult, ErrorData>;

#[tool_router(router = trading_read_router, vis = "pub(super)")]
impl AlpacaMcpServer {
    /// Account summary: cash, buying power, equity, status and trading restrictions.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_account(&self) -> ToolResult {
        Ok(respond(self.trading.get_account().await))
    }

    /// All open positions with quantity, cost basis, market value and unrealized P/L.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_positions(&self) -> ToolResult {
        Ok(respond(self.trading.get_positions().await))
    }

    /// The open position in one symbol or asset.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_position(&self, Parameters(p): Parameters<SymbolOrAssetIdParams>) -> ToolResult {
        Ok(respond(
            self.trading.get_position(&p.symbol_or_asset_id).await,
        ))
    }

    /// List orders, open by default and newest first.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_orders(&self, Parameters(p): Parameters<GetOrdersParams>) -> ToolResult {
        Ok(respond(self.trading.get_orders(&p).await))
    }

    /// One order, by Alpaca order ID or by client order ID.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_order(&self, Parameters(p): Parameters<GetOrderParams>) -> ToolResult {
        if let Err(e) = p.validate() {
            return Ok(error_result(e));
        }
        Ok(respond(self.trading.get_order(&p).await))
    }

    /// Asset details: tradability, fractionability, shortability, exchange, class.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_asset(&self, Parameters(p): Parameters<SymbolOrAssetIdParams>) -> ToolResult {
        Ok(respond(self.trading.get_asset(&p.symbol_or_asset_id).await))
    }

    /// Whether the US equity market is open now, and the next open and close times.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_clock(&self) -> ToolResult {
        Ok(respond(self.trading.get_clock().await))
    }

    /// US equity market trading days with open and close times.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_calendar(&self, Parameters(p): Parameters<GetCalendarParams>) -> ToolResult {
        Ok(respond(self.trading.get_calendar(&p).await))
    }

    /// Account equity and profit/loss over time.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_portfolio_history(
        &self,
        Parameters(p): Parameters<PortfolioHistoryParams>,
    ) -> ToolResult {
        Ok(respond(self.trading.get_portfolio_history(&p).await))
    }

    /// Account activities: fills, dividends, transfers, fees and more, newest first.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_account_activities(
        &self,
        Parameters(p): Parameters<AccountActivitiesParams>,
    ) -> ToolResult {
        Ok(respond(self.trading.get_account_activities(&p).await))
    }

    /// All watchlists on the account.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_watchlists(&self) -> ToolResult {
        Ok(respond(self.trading.get_watchlists().await))
    }

    /// Search option contracts by underlying, expiration, type and strike.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_option_contracts(
        &self,
        Parameters(p): Parameters<OptionContractsParams>,
    ) -> ToolResult {
        if p.underlying_symbols.is_empty() {
            return Ok(error_result("`underlying_symbols` must not be empty"));
        }
        Ok(respond(self.trading.get_option_contracts(&p).await))
    }
}

#[tool_router(router = trading_write_router, vis = "pub(super)")]
impl AlpacaMcpServer {
    /// Place an order for a stock, crypto pair, option contract or event contract. Supports
    /// market, limit, stop, stop_limit and trailing_stop orders, and brackets via
    /// `take_profit_limit_price` and `stop_loss_stop_price`. `side` is required. An event
    /// contract (prediction market, paper only for now) order needs `event_outcome` and is
    /// a limit order; `gtd` with `expires_at` keeps it open until a set time.
    #[tool(annotations(destructive_hint = true, open_world_hint = true))]
    async fn submit_order(&self, Parameters(p): Parameters<SubmitOrderParams>) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        if let Err(e) = p.validate() {
            return Ok(error_result(e));
        }
        Ok(respond(self.trading.submit_order(&p).await))
    }

    /// Change the quantity, prices or time in force of an open order. Alpaca replaces it
    /// with a new order and returns that order.
    #[tool(annotations(destructive_hint = true, open_world_hint = true))]
    async fn replace_order(&self, Parameters(p): Parameters<ReplaceOrderParams>) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        if let Err(e) = p.validate() {
            return Ok(error_result(e));
        }
        Ok(respond(self.trading.replace_order(&p).await))
    }

    /// Cancel one open order.
    #[tool(annotations(
        destructive_hint = true,
        idempotent_hint = true,
        open_world_hint = true
    ))]
    async fn cancel_order(&self, Parameters(p): Parameters<OrderIdParams>) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        Ok(respond(self.trading.cancel_order(&p.order_id).await))
    }

    /// Cancel ALL open orders.
    #[tool(annotations(
        destructive_hint = true,
        idempotent_hint = true,
        open_world_hint = true
    ))]
    async fn cancel_all_orders(&self) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        Ok(respond(self.trading.cancel_all_orders().await))
    }

    /// Close (liquidate) a position, fully or partially, with a market order.
    #[tool(annotations(destructive_hint = true, open_world_hint = true))]
    async fn close_position(&self, Parameters(p): Parameters<ClosePositionParams>) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        if p.qty.is_some() && p.percentage.is_some() {
            return Ok(error_result("give `qty` or `percentage`, not both"));
        }
        Ok(respond(self.trading.close_position(&p).await))
    }

    /// Close (liquidate) ALL positions with market orders.
    #[tool(annotations(destructive_hint = true, open_world_hint = true))]
    async fn close_all_positions(
        &self,
        Parameters(p): Parameters<CloseAllPositionsParams>,
    ) -> ToolResult {
        if let Some(refused) = self.guard_write() {
            return Ok(refused);
        }
        Ok(respond(self.trading.close_all_positions(&p).await))
    }
}
