use rmcp::{
    handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router, ErrorData,
};

use super::{error_result, respond, AlpacaMcpServer};
use crate::params::*;

type ToolResult = Result<CallToolResult, ErrorData>;

fn require_symbols(symbols: &[String]) -> Result<(), CallToolResult> {
    if symbols.is_empty() {
        Err(error_result("`symbols` must not be empty"))
    } else {
        Ok(())
    }
}

fn check_timeframe(tf: Option<&str>) -> Result<(), CallToolResult> {
    match tf {
        Some(tf) => tf.parse::<Timeframe>().map(|_| ()).map_err(error_result),
        None => Ok(()),
    }
}

#[tool_router(router = market_data_router, vis = "pub(super)")]
impl AlpacaMcpServer {
    /// Historical OHLCV bars for stocks, one page at a time. Pass `start` to get history;
    /// use `sort: desc` with `limit` for the most recent bars. If `next_page_token` is set
    /// in the response, pass it as `page_token` for more.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_stock_bars(&self, Parameters(mut p): Parameters<StockBarsParams>) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols).and(check_timeframe(p.timeframe.as_deref())) {
            return Ok(e);
        }
        p.limit.get_or_insert(DEFAULT_BARS_LIMIT);
        p.feed.get_or_insert(self.options.default_stock_feed);
        Ok(respond(self.data.get_stock_bars(&p).await))
    }

    /// Latest bid/ask quote for stocks.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_stock_latest_quote(
        &self,
        Parameters(mut p): Parameters<StockSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        p.feed.get_or_insert(self.options.default_stock_feed);
        Ok(respond(self.data.get_stock_latest_quote(&p).await))
    }

    /// Latest trade (last price) for stocks.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_stock_latest_trade(
        &self,
        Parameters(mut p): Parameters<StockSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        p.feed.get_or_insert(self.options.default_stock_feed);
        Ok(respond(self.data.get_stock_latest_trade(&p).await))
    }

    /// Snapshot for stocks: latest trade and quote, current minute bar, daily bar and
    /// previous daily bar.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_stock_snapshot(
        &self,
        Parameters(mut p): Parameters<StockSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        p.feed.get_or_insert(self.options.default_stock_feed);
        Ok(respond(self.data.get_stock_snapshot(&p).await))
    }

    /// Historical OHLCV bars for crypto pairs (e.g. `BTC/USD`), one page at a time. Pass
    /// `next_page_token` from the response as `page_token` for more.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_crypto_bars(&self, Parameters(mut p): Parameters<CryptoBarsParams>) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols).and(check_timeframe(p.timeframe.as_deref())) {
            return Ok(e);
        }
        p.limit.get_or_insert(DEFAULT_BARS_LIMIT);
        Ok(respond(self.data.get_crypto_bars(&p).await))
    }

    /// Latest bid/ask quote for crypto pairs.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_crypto_latest_quote(
        &self,
        Parameters(p): Parameters<CryptoSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        Ok(respond(self.data.get_crypto_latest_quote(&p).await))
    }

    /// Snapshot for crypto pairs: latest trade and quote, minute bar and daily bars.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_crypto_snapshot(
        &self,
        Parameters(p): Parameters<CryptoSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        Ok(respond(self.data.get_crypto_snapshot(&p).await))
    }

    /// Option chain for an underlying: snapshots (quote, trade, greeks, implied
    /// volatility) of its contracts, filtered by type, strike and expiration. Narrow with
    /// filters; pass `next_page_token` from the response as `page_token` for more.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_option_chain(
        &self,
        Parameters(mut p): Parameters<OptionChainParams>,
    ) -> ToolResult {
        if p.underlying_symbol.trim().is_empty() {
            return Ok(error_result("`underlying_symbol` is required"));
        }
        p.limit.get_or_insert(DEFAULT_CHAIN_LIMIT);
        p.feed.get_or_insert(OptionsFeed::Indicative);
        Ok(respond(self.data.get_option_chain(&p).await))
    }

    /// Snapshots (quote, trade, greeks, implied volatility) for specific option contracts.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_option_snapshot(
        &self,
        Parameters(mut p): Parameters<OptionSymbolsParams>,
    ) -> ToolResult {
        if let Err(e) = require_symbols(&p.symbols) {
            return Ok(e);
        }
        p.feed.get_or_insert(OptionsFeed::Indicative);
        Ok(respond(self.data.get_option_snapshot(&p).await))
    }

    /// Market news articles, newest first, optionally filtered by symbol. Pass
    /// `next_page_token` from the response as `page_token` for more.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_news(&self, Parameters(mut p): Parameters<NewsParams>) -> ToolResult {
        p.limit.get_or_insert(DEFAULT_NEWS_LIMIT);
        Ok(respond(self.data.get_news(&p).await))
    }

    /// Most active stocks today by volume or trade count.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_most_actives(&self, Parameters(p): Parameters<MostActivesParams>) -> ToolResult {
        Ok(respond(self.data.get_most_actives(&p).await))
    }

    /// Top gainers and losers today, for stocks or crypto.
    #[tool(annotations(read_only_hint = true, open_world_hint = true))]
    async fn get_market_movers(&self, Parameters(p): Parameters<MarketMoversParams>) -> ToolResult {
        Ok(respond(self.data.get_market_movers(&p).await))
    }
}
