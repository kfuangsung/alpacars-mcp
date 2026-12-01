//! Anti-corruption layer: the only module in this workspace that uses `alpacars`.
//!
//! It implements the `alpacars-mcp-core` gateway traits. When alpacars changes, this is
//! the code that changes with it. The tool contract in the core crate stays the same.
//!
//! Requests are built with alpacars constructors or `..Default::default()`, so a new
//! optional field in an SDK request type doesn't break the build.
#![allow(clippy::needless_update)]

mod convert;
mod data;
mod trading;

use alpacars::{
    common::{base_url, RestClient},
    data::historical::{
        crypto::CryptoHistoricalDataClient, option::OptionHistoricalDataClient,
        screener::ScreenerClient, stock::StockHistoricalDataClient,
    },
    trading::client::TradingClient,
    AlpacaError,
};

/// Alpaca access backed by alpacars. Implements both gateway traits.
pub struct AlpacarsGateway {
    trading: TradingClient,
    stock: StockHistoricalDataClient,
    crypto: CryptoHistoricalDataClient,
    option: OptionHistoricalDataClient,
    screener: ScreenerClient,
    /// Raw clients for the endpoints alpacars auto-paginates (bars, news, option chain).
    /// Its typed methods fetch every page, which can be thousands of records. A tool needs
    /// one bounded page plus a `next_page_token`.
    pages: PageClients,
}

struct PageClients {
    v2: RestClient,
    v1beta1: RestClient,
    v1beta3: RestClient,
}

impl PageClients {
    fn new(key: &str, secret: &str, data_url: &str) -> Result<Self, AlpacaError> {
        let client = |version: &str| {
            RestClient::new(
                Some(key.to_string()),
                Some(secret.to_string()),
                None,
                data_url.to_string(),
                version.to_string(),
                false,
            )
        };
        Ok(Self {
            v2: client("v2")?,
            v1beta1: client("v1beta1")?,
            v1beta3: client("v1beta3")?,
        })
    }
}

impl AlpacarsGateway {
    /// Connects to Alpaca's paper (`paper = true`) or live trading API and the market
    /// data API.
    pub fn new(key: &str, secret: &str, paper: bool) -> Result<Self, AlpacaError> {
        Ok(Self {
            trading: TradingClient::new(key, secret, paper)?,
            stock: StockHistoricalDataClient::new(Some(key), Some(secret), false)?,
            crypto: CryptoHistoricalDataClient::new(Some(key), Some(secret))?,
            option: OptionHistoricalDataClient::new(Some(key), Some(secret))?,
            screener: ScreenerClient::new(Some(key), Some(secret))?,
            pages: PageClients::new(key, secret, base_url::DATA)?,
        })
    }

    /// Points every client at custom base URLs, e.g. a mock server in tests.
    pub fn with_base_urls(
        key: &str,
        secret: &str,
        trading_url: &str,
        data_url: &str,
    ) -> Result<Self, AlpacaError> {
        Ok(Self {
            trading: TradingClient::new_with_url(key, secret, trading_url)?,
            stock: StockHistoricalDataClient::new_with_url(key, secret, data_url)?,
            crypto: CryptoHistoricalDataClient::new_with_url(key, secret, data_url)?,
            option: OptionHistoricalDataClient::new_with_url(key, secret, data_url)?,
            screener: ScreenerClient::new_with_url(key, secret, data_url)?,
            pages: PageClients::new(key, secret, data_url)?,
        })
    }
}
