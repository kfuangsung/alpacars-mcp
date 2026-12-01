use alpacars::data::historical::{
    crypto::{CryptoLatestRequest, CryptoSnapshotRequest},
    option::OptionSnapshotRequest,
    screener::{MarketMoversRequest, MostActivesRequest},
    stock::{StockLatestRequest, StockSnapshotRequest},
};
use alpacars_mcp_core::{params::*, GatewayError, GatewayResult, MarketDataGateway};
use async_trait::async_trait;
use serde::Serialize;

use super::{convert::*, AlpacarsGateway};

// ── Single-page queries ─────────────────────────────────────────────────────────────────
//
// These go through alpacars' `RestClient`, which supplies auth and retry, but request
// exactly one page. MCP enum values serialize to Alpaca's wire strings, so they go into
// the query as they are.

#[derive(Serialize)]
struct BarsQuery<'a> {
    symbols: String,
    timeframe: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<SortDirection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    feed: Option<StockFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    adjustment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<&'a str>,
}

#[derive(Serialize)]
struct NewsQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    symbols: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<SortDirection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<&'a str>,
}

#[derive(Serialize)]
struct ChainQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    feed: Option<OptionsFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    contract_type: Option<ContractType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    strike_price_gte: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    strike_price_lte: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration_date: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration_date_gte: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration_date_lte: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<&'a str>,
}

/// Normalizes a timeframe to Alpaca's form, e.g. `15min` → `15Min`.
fn timeframe(tf: Option<&String>) -> Result<String, GatewayError> {
    let tf: Timeframe = match tf {
        Some(s) => s.parse().map_err(GatewayError::InvalidInput)?,
        None => Timeframe {
            amount: 1,
            unit: TimeframeUnit::Day,
        },
    };
    let unit = serde_json::to_value(tf.unit).map_err(|e| GatewayError::Other(e.to_string()))?;
    Ok(format!(
        "{}{}",
        tf.amount,
        unit.as_str().unwrap_or_default()
    ))
}

/// Validates an optional RFC 3339 time and returns it unchanged.
fn time<'a>(field: &str, s: &'a Option<String>) -> Result<Option<&'a str>, GatewayError> {
    if let Some(s) = s {
        timestamp(field, s)?;
    }
    Ok(s.as_deref())
}

/// Validates an optional YYYY-MM-DD date and returns it unchanged.
fn day<'a>(field: &str, s: &'a Option<String>) -> Result<Option<&'a str>, GatewayError> {
    if let Some(s) = s {
        date(field, s)?;
    }
    Ok(s.as_deref())
}

#[async_trait]
impl MarketDataGateway for AlpacarsGateway {
    async fn get_stock_bars(&self, p: &StockBarsParams) -> GatewayResult {
        let adjustment = p
            .adjustment
            .as_ref()
            .map(|a| {
                a.iter()
                    .map(|a| {
                        serde_json::to_value(a).map(|v| v.as_str().unwrap_or_default().to_owned())
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map(|v| v.join(","))
            })
            .transpose()
            .map_err(|e| GatewayError::Other(e.to_string()))?;
        let q = BarsQuery {
            symbols: csv(&p.symbols),
            timeframe: timeframe(p.timeframe.as_ref())?,
            start: time("start", &p.start)?,
            end: time("end", &p.end)?,
            limit: p.limit,
            sort: p.sort,
            feed: p.feed,
            adjustment,
            page_token: p.page_token.as_deref(),
        };
        self.pages
            .v2
            .get_raw("/stocks/bars", Some(&q))
            .await
            .map_err(error)
    }

    async fn get_stock_latest_quote(&self, p: &StockSymbolsParams) -> GatewayResult {
        let req = StockLatestRequest {
            symbols: p.symbols.clone(),
            feed: opt_wire(p.feed.as_ref())?,
            ..Default::default()
        };
        json(self.stock.get_stock_latest_quote(&req).await)
    }

    async fn get_stock_latest_trade(&self, p: &StockSymbolsParams) -> GatewayResult {
        let req = StockLatestRequest {
            symbols: p.symbols.clone(),
            feed: opt_wire(p.feed.as_ref())?,
            ..Default::default()
        };
        json(self.stock.get_stock_latest_trade(&req).await)
    }

    async fn get_stock_snapshot(&self, p: &StockSymbolsParams) -> GatewayResult {
        let req = StockSnapshotRequest {
            symbols: p.symbols.clone(),
            feed: opt_wire(p.feed.as_ref())?,
            ..Default::default()
        };
        json(self.stock.get_stock_snapshot(&req).await)
    }

    async fn get_crypto_bars(&self, p: &CryptoBarsParams) -> GatewayResult {
        let q = BarsQuery {
            symbols: csv(&p.symbols),
            timeframe: timeframe(p.timeframe.as_ref())?,
            start: time("start", &p.start)?,
            end: time("end", &p.end)?,
            limit: p.limit,
            sort: p.sort,
            feed: None,
            adjustment: None,
            page_token: p.page_token.as_deref(),
        };
        self.pages
            .v1beta3
            .get_raw("/crypto/us/bars", Some(&q))
            .await
            .map_err(error)
    }

    async fn get_crypto_latest_quote(&self, p: &CryptoSymbolsParams) -> GatewayResult {
        let req = CryptoLatestRequest {
            symbols: p.symbols.clone(),
            ..Default::default()
        };
        json(self.crypto.get_crypto_latest_quote(&req).await)
    }

    async fn get_crypto_snapshot(&self, p: &CryptoSymbolsParams) -> GatewayResult {
        let req = CryptoSnapshotRequest {
            symbols: p.symbols.clone(),
            ..Default::default()
        };
        json(self.crypto.get_crypto_snapshot(&req).await)
    }

    async fn get_option_chain(&self, p: &OptionChainParams) -> GatewayResult {
        let q = ChainQuery {
            feed: p.feed,
            limit: p.limit,
            contract_type: p.contract_type,
            strike_price_gte: p.strike_price_gte,
            strike_price_lte: p.strike_price_lte,
            expiration_date: day("expiration_date", &p.expiration_date)?,
            expiration_date_gte: day("expiration_date_gte", &p.expiration_date_gte)?,
            expiration_date_lte: day("expiration_date_lte", &p.expiration_date_lte)?,
            page_token: p.page_token.as_deref(),
        };
        let underlying = p.underlying_symbol.trim();
        if underlying.is_empty()
            || !underlying
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.')
        {
            return Err(GatewayError::InvalidInput(format!(
                "`underlying_symbol`: `{underlying}` is not a ticker"
            )));
        }
        self.pages
            .v1beta1
            .get_raw(&format!("/options/snapshots/{underlying}"), Some(&q))
            .await
            .map_err(error)
    }

    async fn get_option_snapshot(&self, p: &OptionSymbolsParams) -> GatewayResult {
        let req = OptionSnapshotRequest {
            symbols: p.symbols.clone(),
            feed: opt_wire(p.feed.as_ref())?,
            ..Default::default()
        };
        json(self.option.get_option_snapshot(&req).await)
    }

    async fn get_news(&self, p: &NewsParams) -> GatewayResult {
        let q = NewsQuery {
            symbols: p.symbols.as_deref().map(csv),
            start: time("start", &p.start)?,
            end: time("end", &p.end)?,
            limit: p.limit,
            sort: p.sort,
            include_content: p.include_content,
            page_token: p.page_token.as_deref(),
        };
        self.pages
            .v1beta1
            .get_raw("/news", Some(&q))
            .await
            .map_err(error)
    }

    async fn get_most_actives(&self, p: &MostActivesParams) -> GatewayResult {
        let req = MostActivesRequest {
            by: opt_wire(p.by.as_ref())?,
            top: p.top,
            ..Default::default()
        };
        json(self.screener.get_most_actives(&req).await)
    }

    async fn get_market_movers(&self, p: &MarketMoversParams) -> GatewayResult {
        let req = MarketMoversRequest {
            market_type: opt_wire(p.market_type.as_ref())?,
            top: p.top,
            ..Default::default()
        };
        json(self.screener.get_market_movers(&req).await)
    }
}
