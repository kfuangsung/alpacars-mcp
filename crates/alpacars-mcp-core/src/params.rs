//! Tool input types: the MCP contract clients see.
//!
//! These types belong to this crate, not to any Alpaca SDK. Enum values are Alpaca's own
//! wire strings, so an adapter can turn them into SDK types without depending on how the
//! SDK names its variants. Decimals are strings (`"1.5"`), to avoid float rounding on
//! quantities and prices. Times are RFC 3339 (`"2026-01-02T15:04:05Z"`), and dates are
//! `YYYY-MM-DD`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// ── Enums (values are Alpaca wire strings) ──────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    Market,
    Limit,
    Stop,
    StopLimit,
    TrailingStop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimeInForce {
    /// Valid for the trading day.
    Day,
    /// Good until cancelled.
    Gtc,
    /// Market/limit on open.
    Opg,
    /// Market/limit on close.
    Cls,
    /// Immediate or cancel.
    Ioc,
    /// Fill or kill.
    Fok,
    /// Good till date: open until `expires_at`. Event contracts only, and not accepted by
    /// `replace_order`.
    Gtd,
}

/// The side of an event contract (prediction market) an order trades.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EventOutcome {
    Yes,
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatusFilter {
    Open,
    Closed,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContractType {
    Call,
    Put,
}

/// Stock market-data feed. `iex` is free; `sip` needs a paid subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StockFeed {
    Iex,
    Sip,
    DelayedSip,
    Boats,
    Overnight,
}

/// Options market-data feed. `indicative` is free; `opra` needs a subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OptionsFeed {
    Opra,
    Indicative,
}

/// Corporate-action adjustment for stock bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Adjustment {
    #[serde(rename = "raw")]
    Raw,
    #[serde(rename = "split")]
    Split,
    #[serde(rename = "dividend")]
    Dividend,
    #[serde(rename = "spin-off")]
    SpinOff,
    #[serde(rename = "all")]
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MostActivesBy {
    Volume,
    Trades,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarketType {
    Stocks,
    Crypto,
}

/// Resolution of each point in the portfolio-history series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum PortfolioTimeframe {
    #[serde(rename = "1Min")]
    OneMin,
    #[serde(rename = "5Min")]
    FiveMin,
    #[serde(rename = "15Min")]
    FifteenMin,
    #[serde(rename = "1H")]
    OneHour,
    #[serde(rename = "1D")]
    OneDay,
}

/// Unit of a bar timeframe; the serialized names are Alpaca's (`Min`, `Hour`, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeframeUnit {
    #[serde(rename = "Min")]
    Minute,
    #[serde(rename = "Hour")]
    Hour,
    #[serde(rename = "Day")]
    Day,
    #[serde(rename = "Week")]
    Week,
    #[serde(rename = "Month")]
    Month,
}

/// A parsed bar timeframe such as `5Min` or `1Day`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeframe {
    pub amount: u32,
    pub unit: TimeframeUnit,
}

impl std::str::FromStr for Timeframe {
    type Err = String;

    /// Parses `<amount><unit>`, where unit is `Min`, `Hour`, `Day`, `Week` or `Month`
    /// (also `T`/`H`/`D`/`W`/`M`, case-insensitive).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let split = s
            .find(|c: char| !c.is_ascii_digit())
            .ok_or_else(|| format!("timeframe `{s}` has no unit (e.g. `1Day`)"))?;
        let (num, unit) = s.split_at(split);
        let amount: u32 = if num.is_empty() {
            1
        } else {
            num.parse()
                .map_err(|_| format!("timeframe `{s}` has an invalid amount"))?
        };
        if amount == 0 {
            return Err(format!("timeframe `{s}` must have a positive amount"));
        }
        let unit = match unit.to_ascii_lowercase().as_str() {
            "min" | "t" | "minute" => TimeframeUnit::Minute,
            "hour" | "h" => TimeframeUnit::Hour,
            "day" | "d" => TimeframeUnit::Day,
            "week" | "w" => TimeframeUnit::Week,
            "month" | "m" => TimeframeUnit::Month,
            _ => {
                return Err(format!(
                    "timeframe `{s}` has an unknown unit; use Min, Hour, Day, Week or Month"
                ))
            }
        };
        Ok(Self { amount, unit })
    }
}

// ── Trading ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SymbolOrAssetIdParams {
    /// Ticker symbol (e.g. `AAPL`, `BTC/USD`, an OCC option symbol) or asset UUID.
    pub symbol_or_asset_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct GetOrdersParams {
    /// Which orders to list. Defaults to `open`.
    pub status: Option<OrderStatusFilter>,
    /// Maximum number of orders (default 50, max 500).
    pub limit: Option<u32>,
    /// Only orders submitted after this time (RFC 3339).
    pub after: Option<String>,
    /// Only orders submitted until this time (RFC 3339).
    pub until: Option<String>,
    /// Sort by submission time. Defaults to `desc`.
    pub direction: Option<SortDirection>,
    /// Only orders for these symbols.
    pub symbols: Option<Vec<String>>,
    /// Only orders on this side.
    pub side: Option<OrderSide>,
    /// Roll up multi-leg orders under `legs`.
    pub nested: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct GetOrderParams {
    /// Alpaca order ID (UUID). Give this or `client_order_id`.
    pub order_id: Option<String>,
    /// Your client order ID. Give this or `order_id`.
    pub client_order_id: Option<String>,
}

impl GetOrderParams {
    pub fn validate(&self) -> Result<(), String> {
        match (&self.order_id, &self.client_order_id) {
            (Some(_), None) | (None, Some(_)) => Ok(()),
            _ => Err("give exactly one of `order_id` or `client_order_id`".into()),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct GetCalendarParams {
    /// First date (YYYY-MM-DD). Defaults to today.
    pub start: Option<String>,
    /// Last date (YYYY-MM-DD).
    pub end: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioHistoryParams {
    /// Duration such as `1D`, `1W`, `1M`, `3M`, `1A` (year). Defaults to `1M`.
    pub period: Option<String>,
    /// Resolution of each point.
    pub timeframe: Option<PortfolioTimeframe>,
    /// Start of the window (RFC 3339). Don't combine with both `period` and `end`.
    pub start: Option<String>,
    /// End of the window (RFC 3339).
    pub end: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AccountActivitiesParams {
    /// Activity type codes, e.g. `FILL`, `DIV`, `TRANS`, `FEE`, `INT`.
    pub activity_types: Option<Vec<String>>,
    /// Only activities on this date (YYYY-MM-DD).
    pub date: Option<String>,
    /// Only activities after this time (RFC 3339).
    pub after: Option<String>,
    /// Only activities until this time (RFC 3339).
    pub until: Option<String>,
    /// Defaults to `desc`.
    pub direction: Option<SortDirection>,
    /// Page size (default 50, max 100).
    pub page_size: Option<u32>,
    /// `id` of the last activity on the previous page.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OptionContractsParams {
    /// Underlying symbols, e.g. `["AAPL"]`.
    pub underlying_symbols: Vec<String>,
    /// Exact expiration date (YYYY-MM-DD).
    pub expiration_date: Option<String>,
    /// Expiration on or after (YYYY-MM-DD).
    pub expiration_date_gte: Option<String>,
    /// Expiration on or before (YYYY-MM-DD).
    pub expiration_date_lte: Option<String>,
    /// `call` or `put`.
    #[serde(rename = "type")]
    pub contract_type: Option<ContractType>,
    /// Minimum strike, decimal string.
    pub strike_price_gte: Option<String>,
    /// Maximum strike, decimal string.
    pub strike_price_lte: Option<String>,
    /// Max contracts (default 100, max 10000).
    pub limit: Option<u32>,
    /// `next_page_token` from a previous response.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SubmitOrderParams {
    /// Symbol, e.g. `AAPL`, `BTC/USD`, or an OCC option symbol.
    pub symbol: String,
    pub side: Option<OrderSide>,
    /// Defaults to `market`.
    #[serde(rename = "type")]
    pub order_type: Option<OrderType>,
    /// Defaults to `day`. Crypto requires `gtc` or `ioc`. `gtd` is for event contracts
    /// and needs `expires_at`.
    pub time_in_force: Option<TimeInForce>,
    /// Quantity as a decimal string (fractional allowed for eligible assets). Give this
    /// or `notional`.
    pub qty: Option<String>,
    /// Dollar amount to trade (market orders only). Give this or `qty`.
    pub notional: Option<String>,
    /// Required for `limit` and `stop_limit`.
    pub limit_price: Option<String>,
    /// Required for `stop` and `stop_limit`.
    pub stop_price: Option<String>,
    /// For `trailing_stop`: trail in dollars. Give this or `trail_percent`.
    pub trail_price: Option<String>,
    /// For `trailing_stop`: trail in percent. Give this or `trail_price`.
    pub trail_percent: Option<String>,
    /// Allow execution in extended hours (limit + day orders only).
    pub extended_hours: Option<bool>,
    /// Your own unique ID for this order (max 128 chars).
    pub client_order_id: Option<String>,
    /// Bracket order: take-profit limit price. Makes this a bracket order with `stop_loss_stop_price`.
    pub take_profit_limit_price: Option<String>,
    /// Bracket/stop-loss leg: stop price.
    pub stop_loss_stop_price: Option<String>,
    /// Bracket/stop-loss leg: optional limit price (stop-limit stop loss).
    pub stop_loss_limit_price: Option<String>,
    /// Event contracts (prediction markets) only, and required on them: `yes` or `no`.
    /// Event contract orders are `limit` orders with a whole-number `qty` and a
    /// `limit_price` from 0.01 to 0.99. Paper trading only for now.
    pub event_outcome: Option<EventOutcome>,
    /// When a `gtd` order expires (RFC 3339, in the future). Required with `gtd`, and
    /// rejected with any other `time_in_force`.
    pub expires_at: Option<String>,
}

impl SubmitOrderParams {
    pub fn order_type(&self) -> OrderType {
        self.order_type.unwrap_or(OrderType::Market)
    }

    pub fn time_in_force(&self) -> TimeInForce {
        self.time_in_force.unwrap_or(TimeInForce::Day)
    }

    /// Checks the combinations Alpaca would reject, so the caller gets a precise message
    /// without a round trip.
    pub fn validate(&self) -> Result<(), String> {
        if self.symbol.trim().is_empty() {
            return Err("`symbol` is required".into());
        }
        if self.side.is_none() {
            return Err("`side` is required (`buy` or `sell`)".into());
        }
        match (&self.qty, &self.notional) {
            (Some(_), Some(_)) => return Err("give `qty` or `notional`, not both".into()),
            (None, None) => return Err("give `qty` or `notional`".into()),
            _ => {}
        }
        let ty = self.order_type();
        if self.notional.is_some() && ty != OrderType::Market {
            return Err("`notional` is only supported on market orders".into());
        }
        if matches!(ty, OrderType::Limit | OrderType::StopLimit) && self.limit_price.is_none() {
            return Err("`limit_price` is required for limit and stop_limit orders".into());
        }
        if matches!(ty, OrderType::Stop | OrderType::StopLimit) && self.stop_price.is_none() {
            return Err("`stop_price` is required for stop and stop_limit orders".into());
        }
        if ty == OrderType::TrailingStop
            && self.trail_price.is_none() == self.trail_percent.is_none()
        {
            return Err(
                "trailing_stop needs exactly one of `trail_price` or `trail_percent`".into(),
            );
        }
        if self.stop_loss_limit_price.is_some() && self.stop_loss_stop_price.is_none() {
            return Err("`stop_loss_limit_price` needs `stop_loss_stop_price`".into());
        }
        let gtd = self.time_in_force() == TimeInForce::Gtd;
        if gtd && self.expires_at.is_none() {
            return Err("`gtd` orders need `expires_at`".into());
        }
        if !gtd && self.expires_at.is_some() {
            return Err("`expires_at` is only allowed with `time_in_force` `gtd`".into());
        }
        if gtd && self.event_outcome.is_none() {
            return Err(
                "`gtd` is only for event contract orders, which need `event_outcome`".into(),
            );
        }
        if self.event_outcome.is_some() {
            self.validate_event_contract()?;
        }
        Ok(())
    }

    fn validate_event_contract(&self) -> Result<(), String> {
        if self.order_type() != OrderType::Limit {
            return Err("event contract orders must be `limit` orders".into());
        }
        let whole = self
            .qty
            .as_deref()
            .is_some_and(|q| !q.is_empty() && q.bytes().all(|b| b.is_ascii_digit()));
        if !whole {
            return Err("event contract orders need a whole-number `qty`".into());
        }
        let price_ok = self
            .limit_price
            .as_deref()
            .and_then(|p| p.parse::<f64>().ok())
            .is_some_and(|p| (0.01..=0.99).contains(&p));
        if !price_ok {
            return Err("event contract `limit_price` must be from 0.01 to 0.99".into());
        }
        if self.extended_hours == Some(true) {
            return Err("event contract orders can't use `extended_hours`".into());
        }
        if self.take_profit_limit_price.is_some() || self.stop_loss_stop_price.is_some() {
            return Err("event contract orders can't have bracket legs".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ReplaceOrderParams {
    /// Alpaca order ID (UUID) of the open order to replace.
    pub order_id: String,
    pub qty: Option<String>,
    /// Any value but `gtd`, which can't be set or changed on a replacement.
    pub time_in_force: Option<TimeInForce>,
    pub limit_price: Option<String>,
    pub stop_price: Option<String>,
    /// New trail (dollars or percent, matching the original order).
    pub trail: Option<String>,
    pub client_order_id: Option<String>,
}

impl ReplaceOrderParams {
    pub fn validate(&self) -> Result<(), String> {
        if self.time_in_force == Some(TimeInForce::Gtd) {
            return Err("`gtd` can't be set or changed on a replacement".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OrderIdParams {
    /// Alpaca order ID (UUID).
    pub order_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ClosePositionParams {
    /// Ticker symbol or asset UUID of the position.
    pub symbol_or_asset_id: String,
    /// Close only this many shares/contracts. Don't combine with `percentage`.
    pub qty: Option<String>,
    /// Close this percent of the position (0-100). Don't combine with `qty`.
    pub percentage: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct CloseAllPositionsParams {
    /// Also cancel all open orders first. Defaults to false.
    pub cancel_orders: Option<bool>,
}

// ── Market data ─────────────────────────────────────────────────────────────────────────

/// Default number of bars returned when `limit` is omitted.
pub const DEFAULT_BARS_LIMIT: u32 = 100;
/// Default number of news articles returned when `limit` is omitted.
pub const DEFAULT_NEWS_LIMIT: u32 = 10;
/// Default number of option-chain snapshots returned when `limit` is omitted.
pub const DEFAULT_CHAIN_LIMIT: u32 = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct StockBarsParams {
    /// Symbols, e.g. `["AAPL", "MSFT"]`.
    pub symbols: Vec<String>,
    /// `<n><unit>` with unit Min, Hour, Day, Week or Month, e.g. `1Day`, `15Min`.
    /// Defaults to `1Day`.
    pub timeframe: Option<String>,
    /// Start (RFC 3339). Alpaca defaults to the start of the current day, so pass this to
    /// get history.
    pub start: Option<String>,
    /// End (RFC 3339). Defaults to now.
    pub end: Option<String>,
    /// Maximum bars in this page, across all symbols (default 100, max 10000).
    pub limit: Option<u32>,
    /// `asc` (default) returns the oldest bars first; `desc` the newest.
    pub sort: Option<SortDirection>,
    /// Defaults to the server's configured feed.
    pub feed: Option<StockFeed>,
    /// Corporate-action adjustments. Defaults to `raw`.
    pub adjustment: Option<Vec<Adjustment>>,
    /// `next_page_token` from the previous response, to fetch the next page.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct StockSymbolsParams {
    /// Symbols, e.g. `["AAPL", "MSFT"]`.
    pub symbols: Vec<String>,
    /// Defaults to the server's configured feed.
    pub feed: Option<StockFeed>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct CryptoBarsParams {
    /// Pairs, e.g. `["BTC/USD", "ETH/USD"]`.
    pub symbols: Vec<String>,
    /// `<n><unit>` with unit Min, Hour, Day, Week or Month. Defaults to `1Day`.
    pub timeframe: Option<String>,
    /// Start (RFC 3339). Pass this to get history.
    pub start: Option<String>,
    /// End (RFC 3339).
    pub end: Option<String>,
    /// Maximum bars in this page, across all symbols (default 100, max 10000).
    pub limit: Option<u32>,
    /// `asc` (default) returns the oldest bars first; `desc` the newest.
    pub sort: Option<SortDirection>,
    /// `next_page_token` from the previous response, to fetch the next page.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct CryptoSymbolsParams {
    /// Pairs, e.g. `["BTC/USD"]`.
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OptionChainParams {
    /// Underlying symbol, e.g. `AAPL`.
    pub underlying_symbol: String,
    /// `call` or `put`.
    #[serde(rename = "type")]
    pub contract_type: Option<ContractType>,
    /// Minimum strike.
    pub strike_price_gte: Option<f64>,
    /// Maximum strike.
    pub strike_price_lte: Option<f64>,
    /// Exact expiration (YYYY-MM-DD).
    pub expiration_date: Option<String>,
    /// Expiration on or after (YYYY-MM-DD).
    pub expiration_date_gte: Option<String>,
    /// Expiration on or before (YYYY-MM-DD).
    pub expiration_date_lte: Option<String>,
    /// Maximum snapshots in this page (default 100, max 1000).
    pub limit: Option<u32>,
    /// Defaults to `indicative` (free).
    pub feed: Option<OptionsFeed>,
    /// `next_page_token` from the previous response, to fetch the next page.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OptionSymbolsParams {
    /// OCC option symbols, e.g. `["AAPL260116C00200000"]`.
    pub symbols: Vec<String>,
    /// Defaults to `indicative` (free).
    pub feed: Option<OptionsFeed>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct NewsParams {
    /// Only news about these symbols. Omit for all news.
    pub symbols: Option<Vec<String>>,
    /// Start (RFC 3339).
    pub start: Option<String>,
    /// End (RFC 3339).
    pub end: Option<String>,
    /// Maximum articles in this page (default 10, max 50).
    pub limit: Option<u32>,
    /// Defaults to `desc` (newest first).
    pub sort: Option<SortDirection>,
    /// Include full article bodies (large). Defaults to false.
    pub include_content: Option<bool>,
    /// `next_page_token` from the previous response, to fetch the next page.
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MostActivesParams {
    /// Rank by `volume` (default) or `trades`.
    pub by: Option<MostActivesBy>,
    /// Number of stocks (default 10, max 100).
    pub top: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct MarketMoversParams {
    /// `stocks` (default) or `crypto`.
    pub market_type: Option<MarketType>,
    /// Number of gainers and losers each (default 10, max 50).
    pub top: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeframe_parses_alpaca_and_short_forms() {
        let tf: Timeframe = "15Min".parse().unwrap();
        assert_eq!(
            tf,
            Timeframe {
                amount: 15,
                unit: TimeframeUnit::Minute
            }
        );
        let tf: Timeframe = "1day".parse().unwrap();
        assert_eq!(tf.unit, TimeframeUnit::Day);
        let tf: Timeframe = "Hour".parse().unwrap();
        assert_eq!(
            tf,
            Timeframe {
                amount: 1,
                unit: TimeframeUnit::Hour
            }
        );
        assert!("0Day".parse::<Timeframe>().is_err());
        assert!("5".parse::<Timeframe>().is_err());
        assert!("5Fortnight".parse::<Timeframe>().is_err());
    }

    fn order() -> SubmitOrderParams {
        SubmitOrderParams {
            symbol: "AAPL".into(),
            side: Some(OrderSide::Buy),
            qty: Some("1".into()),
            ..Default::default()
        }
    }

    #[test]
    fn submit_order_validation() {
        assert!(order().validate().is_ok());
        let mut o = order();
        o.notional = Some("100".into());
        assert!(o.validate().unwrap_err().contains("not both"));
        let mut o = order();
        o.order_type = Some(OrderType::Limit);
        assert!(o.validate().unwrap_err().contains("limit_price"));
        let mut o = order();
        o.order_type = Some(OrderType::TrailingStop);
        assert!(o.validate().unwrap_err().contains("trail"));
        let mut o = order();
        o.side = None;
        assert!(o.validate().is_err());
        let mut o = order();
        o.qty = None;
        o.notional = Some("50".into());
        o.order_type = Some(OrderType::Limit);
        o.limit_price = Some("1".into());
        assert!(o.validate().unwrap_err().contains("market"));
    }

    fn event_order() -> SubmitOrderParams {
        SubmitOrderParams {
            symbol: "KXFEDDECISION-26DEC-H0".into(),
            side: Some(OrderSide::Buy),
            order_type: Some(OrderType::Limit),
            qty: Some("10".into()),
            limit_price: Some("0.42".into()),
            event_outcome: Some(EventOutcome::Yes),
            ..Default::default()
        }
    }

    #[test]
    fn event_contract_validation() {
        assert!(event_order().validate().is_ok());
        let mut o = event_order();
        o.order_type = Some(OrderType::Market);
        o.limit_price = None;
        assert!(o.validate().unwrap_err().contains("limit"));
        let mut o = event_order();
        o.qty = Some("1.5".into());
        assert!(o.validate().unwrap_err().contains("whole-number"));
        let mut o = event_order();
        o.limit_price = Some("1".into());
        assert!(o.validate().unwrap_err().contains("0.01 to 0.99"));
        let mut o = event_order();
        o.extended_hours = Some(true);
        assert!(o.validate().unwrap_err().contains("extended_hours"));
        let mut o = event_order();
        o.stop_loss_stop_price = Some("0.2".into());
        assert!(o.validate().unwrap_err().contains("bracket"));
    }

    #[test]
    fn gtd_needs_expires_at_and_an_event_contract() {
        let mut o = event_order();
        o.time_in_force = Some(TimeInForce::Gtd);
        assert!(o.validate().unwrap_err().contains("expires_at"));
        o.expires_at = Some("2026-12-31T21:00:00Z".into());
        assert!(o.validate().is_ok());
        o.event_outcome = None;
        assert!(o.validate().unwrap_err().contains("event_outcome"));
        let mut o = event_order();
        o.expires_at = Some("2026-12-31T21:00:00Z".into());
        assert!(o.validate().unwrap_err().contains("only allowed"));
    }

    #[test]
    fn replace_order_rejects_gtd() {
        let mut p = ReplaceOrderParams {
            order_id: "x".into(),
            time_in_force: Some(TimeInForce::Gtc),
            ..Default::default()
        };
        assert!(p.validate().is_ok());
        p.time_in_force = Some(TimeInForce::Gtd);
        assert!(p.validate().unwrap_err().contains("gtd"));
    }

    #[test]
    fn get_order_needs_exactly_one_id() {
        assert!(GetOrderParams::default().validate().is_err());
        assert!(GetOrderParams {
            order_id: Some("a".into()),
            client_order_id: Some("b".into())
        }
        .validate()
        .is_err());
        assert!(GetOrderParams {
            order_id: Some("a".into()),
            client_order_id: None
        }
        .validate()
        .is_ok());
    }
}
