//! The MCP surface of `alpacars-mcp`: tool definitions, input schemas and the gateway
//! traits they call.
//!
//! This crate deliberately does not depend on any Alpaca SDK. The binary crate supplies a
//! [`TradingGateway`] and a [`MarketDataGateway`] backed by `alpacars`, so changes in that
//! SDK stay inside the binary's adapter and never reach the tool contract defined here.

pub mod gateway;
pub mod params;
pub mod server;

pub use gateway::{GatewayError, GatewayResult, MarketDataGateway, TradingGateway};
pub use server::{AlpacaMcpServer, Environment, ServerOptions};
